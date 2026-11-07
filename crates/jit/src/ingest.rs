use crate::{array, format, generate, label, retention, schema, sorted_json, string, template};
use anyhow::{ensure, Context, Result};
use serde_json::{json, Value};
use std::collections::{HashMap, HashSet};
use std::{
    os::{
        fd::AsRawFd,
        unix::fs::{OpenOptionsExt, PermissionsExt},
    },
    path::{Path, PathBuf},
    time::{Instant, SystemTime, UNIX_EPOCH},
};
use url::Url;
pub fn stamp() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos()
}
pub fn private_dir(path: &Path) -> Result<()> {
    std::fs::create_dir_all(path)?;
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o700))?;
    Ok(())
}
pub fn atomic(path: &Path, text: &str) -> Result<()> {
    crate::storage::atomic(path, text)
}
pub(crate) fn read_json(path: &Path, default: Value) -> Result<Value> {
    match crate::storage::read(path, webjit_program::sdk::ATLAS_BYTES) {
        Ok(bytes) => serde_json::from_slice(&bytes).with_context(|| {
            format!(
                "invalid JSON {}; inspect or move the original aside and recompile",
                path.display()
            )
        }),
        Err(e)
            if e.downcast_ref::<std::io::Error>()
                .is_some_and(|e| e.kind() == std::io::ErrorKind::NotFound) =>
        {
            Ok(default)
        }
        Err(e) => Err(e),
    }
}
// Browser recordings also contain data/blob/extension resources, which cannot
// become HTTP endpoints. Keep strict validation for malformed HTTP records.
fn non_http(row: &Value) -> bool {
    row["request"]["url"]
        .as_str()
        .and_then(|s| Url::parse(s).ok())
        .is_some_and(|u| !matches!(u.scheme(), "http" | "https"))
}
pub fn records(path: &Path) -> Result<Vec<Value>> {
    let bytes = crate::storage::read(path, retention::RECORD_BYTES)?;
    let text = std::str::from_utf8(&bytes)
        .with_context(|| format!("{} is not UTF-8; repair the recording", path.display()))?;
    let mut rows = vec![];
    for (index, line) in text.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        let row = (|| {
            ensure!(
                rows.len() < retention::RECORDS,
                "record count exceeds {}; split the recording",
                retention::RECORDS
            );
            let row: Value = serde_json::from_str(line)?;
            if non_http(&row) {
                return Ok(None);
            }
            format::record(&row)?;
            Ok(Some(row))
        })()
        .with_context(|| {
            format!(
                "{} record[{index}] (line {}); inspect this record or move the original aside",
                path.display(),
                index + 1
            )
        })?;
        if let Some(row) = row {
            rows.push(row);
        }
    }
    Ok(rows)
}
pub(crate) fn checked_route_pattern(template: &str) -> Result<regex::Regex> {
    ensure!(
        template.len() <= 16 * 1024,
        "route exceeds 16384 bytes; shorten the route before recompiling"
    );
    build_route_pattern(template)
        .context("route regex exceeds compiler limits; simplify the route and recompile")
}
// Compatibility adapter for graph callers. Compiler input uses the checked path.
pub fn route_pattern(template: &str) -> regex::Regex {
    checked_route_pattern(template).unwrap_or_else(|_| regex::Regex::new(r"$a").unwrap())
}
fn build_route_pattern(template: &str) -> std::result::Result<regex::Regex, regex::Error> {
    let path = template.split('?').next().unwrap_or("");
    let mut pattern = String::from("^");
    let slots = regex::Regex::new(r"\{[^}]+\}").unwrap();
    let mut end = 0;
    for m in slots.find_iter(path) {
        pattern.push_str(&regex::escape(&path[end..m.start()]));
        pattern.push_str("([^/]+)");
        end = m.end();
    }
    pattern.push_str(&regex::escape(&path[end..]));
    pattern.push('$');
    crate::regex(&pattern)
}
pub(crate) fn matches(e: &Value, r: &Value) -> bool {
    checked_route_pattern(string(&e["template"]))
        .is_ok_and(|pattern| matches_pattern(e, r, &pattern))
}
fn matches_pattern(e: &Value, r: &Value, pattern: &regex::Regex) -> bool {
    let req = &r["request"];
    let Ok(u) = Url::parse(string(&req["url"])) else {
        return false;
    };
    let mut body = req["post_data"].clone();
    crate::privacy::scrub(&mut body);
    req["method"] == e["method"]
        && e["origin"] == u.origin().ascii_serialization()
        && e["response_format"].as_str().unwrap_or("json")
            == if template::is_ssr(r) {
                "html-lift"
            } else {
                "json"
            }
        && pattern.is_match(u.path())
        && template::query(&u)
            .keys()
            .filter(|k| {
                e["graphql"].is_null()
                    || !matches!(
                        k.as_str(),
                        "query" | "operationName" | "variables" | "extensions"
                    )
            })
            .cloned()
            .collect::<std::collections::BTreeSet<_>>()
            == array(&e["params"])
                .iter()
                .filter(|p| p["location"] == "query")
                .map(|p| string(&p["name"]).to_owned())
                .collect()
        && body == e["body"]
}
fn disabled_file(dest: &Path, e: &Value) -> Option<PathBuf> {
    let u = Url::parse(string(&e["origin"])).ok()?;
    Some(dest.join("disabled").join(format!(
        "{}-{}-{}.json",
        string(&e["id"]),
        u.scheme(),
        u.port_or_known_default().unwrap_or(0)
    )))
}
fn browser_sample(r: &Value) -> bool {
    r["request"]["transport"] != "process"
        && r["action"]["kind"] != "fetch"
        && template::successful(r)
}
pub(crate) fn compile_host_local(records: &[Value], dest: &Path) -> Result<(Value, Vec<Value>)> {
    // Validate every outer shape before cloning, mutating, or publishing anything.
    ensure!(
        records.len() <= retention::RECORDS,
        "{} record count exceeds {}; split the recording",
        dest.display(),
        retention::RECORDS
    );
    let records: Vec<_> = records.iter().filter(|r| !non_http(r)).collect();
    let mut input_bytes = 0usize;
    for (index, row) in records.iter().enumerate() {
        format::record(row).with_context(|| {
            format!(
                "{} input record[{index}]; inspect or repair this record",
                dest.display()
            )
        })?;
        input_bytes = input_bytes.saturating_add(serde_json::to_vec(row)?.len());
        ensure!(
            input_bytes <= retention::HISTORY_BYTES as usize,
            "{} input record[{index}] exceeds the decoded recording budget; split the recording",
            dest.display()
        );
    }
    let descriptor = format::descriptor(&dest.join("format.json"))?;
    let recency_path = dest.join("recency.json");
    let recency = read_json(&recency_path, json!([]))?;
    ensure!(
        recency
            .as_array()
            .is_some_and(|a| a.iter().all(Value::is_string)),
        "{} must be an array of endpoint ids; move it aside and recompile",
        recency_path.display()
    );
    let path = dest.join("endpoints.json");
    let mut endpoints = format::catalog(read_json(&path, json!([]))?, &path, false)?;
    // Validate identity metadata before any catalog/artifact is replaced.
    format::identities(&dest.join("platform.json"))?;
    let sanitized: Vec<_> = records
        .iter()
        .map(|row| {
            let mut row = (**row).clone();
            for part in ["request", "response"] {
                row[part]["headers"] = webjit_cdp::recording::redact(&row[part]["headers"]);
            }
            row["response"]
                .as_object_mut()
                .unwrap()
                .shift_remove("compiler_decoded_format");
            row["response"]
                .as_object_mut()
                .unwrap()
                .shift_remove("compiler_decoded");
            // Decode/lift a response once for all downstream classifiers and templates.
            let decoded = template::response_value(&row);
            row["response"]["compiler_decoded"] = decoded;
            row["response"]["compiler_decoded_format"] = json!("webjit-response-v1");
            row
        })
        .collect();
    let records = sanitized.as_slice();
    let start = Instant::now();
    private_dir(dest)?;
    for endpoint in &mut endpoints {
        crate::privacy::endpoint(endpoint);
    }
    let mut unknown = vec![];
    let mut buckets: Vec<(Value, Vec<Value>)> = vec![];
    let mut bucket_index = HashMap::new();
    let mut endpoint_index: HashMap<String, usize> = endpoints
        .iter()
        .enumerate()
        .map(|(i, e)| (string(&e["id"]).to_owned(), i))
        .collect();
    let mut route_index: HashMap<String, Vec<usize>> = HashMap::new();
    let route_key = |method: &Value, origin: &str| format!("{} {origin}", string(method));
    for (i, e) in endpoints.iter().enumerate() {
        route_index
            .entry(route_key(&e["method"], string(&e["origin"])))
            .or_default()
            .push(i);
    }
    let patterns: Vec<_> = endpoints
        .iter()
        .map(|e| checked_route_pattern(string(&e["template"])))
        .collect::<Result<_>>()?;
    for r in records.iter().filter(|r| template::successful(r)) {
        let u = Url::parse(string(&r["request"]["url"]))?;
        let candidate = route_index
            .get(&route_key(
                &r["request"]["method"],
                &u.origin().ascii_serialization(),
            ))
            .into_iter()
            .flatten()
            .copied()
            .find(|i| {
                patterns[*i].is_match(u.path()) && matches_pattern(&endpoints[*i], r, &patterns[*i])
            });
        if let Some(i) = candidate {
            let e = &endpoints[i];
            // A rejected replay tier is not new schema evidence. Preserve the
            // browser-proven contract so the remembered working tier can run
            // again; fresh browser observations can still update that shape.
            if r["request"]["transport"] == "process"
                && webjit_program::sdk::validate(
                    &template::response_value(r),
                    &e["response_schema"],
                    "$",
                )
                .is_err()
            {
                continue;
            }
            let slot = *bucket_index
                .entry(string(&e["id"]).to_owned())
                .or_insert_with(|| {
                    buckets.push((e["id"].clone(), vec![]));
                    buckets.len() - 1
                });
            buckets[slot].1.push(r.clone());
        } else {
            unknown.push(r.clone())
        }
    }
    let mut incoming = template::templates(&unknown);
    for (id, rows) in buckets {
        for mut e in template::templates(&rows) {
            e["id"] = id.clone();
            incoming.push(e);
        }
    }
    let touched: HashSet<String> = incoming
        .iter()
        .map(|e| string(&e["id"]).to_owned())
        .collect();
    let new = incoming
        .iter()
        .filter(|e| !endpoint_index.contains_key(string(&e["id"])))
        .count();
    for e in incoming {
        if let Some(&i) = endpoint_index.get(string(&e["id"])) {
            let previous = &mut endpoints[i];
            for p in array(&e["params"]) {
                if let Some(old) = previous["params"]
                    .as_array_mut()
                    .unwrap()
                    .iter_mut()
                    .find(|old| old["name"] == p["name"] && old["location"] == p["location"])
                {
                    let typ = if old["type"] == p["type"] {
                        p["type"].clone()
                    } else if old["type"] == "list" || p["type"] == "list" {
                        json!("list")
                    } else {
                        json!("str")
                    };
                    old["example"] = if typ == "list" && !p["example"].is_array() {
                        json!([p["example"]])
                    } else {
                        p["example"].clone()
                    };
                    old["type"] = typ;
                }
            }
            if e["program_fetch"] == true {
                // A successful task supplies the first intentional row selection.
                // Do not retain a passive name such as list_latest for users.
                if previous["program_fetch"] != true {
                    previous.as_object_mut().unwrap().shift_remove("function");
                }
                previous["program_fetch"] = json!(true);
                previous["task"] = e["task"].clone();
            }
            for key in ["examples", "triggered_by", "observed_origins"] {
                let mut unique: Vec<Value> = vec![];
                let mut seen = HashSet::new();
                for v in array(&previous[key]).iter().chain(array(&e[key])) {
                    if seen.insert(sorted_json(v)) {
                        unique.push(v.clone());
                    }
                }
                let skip = unique.len().saturating_sub(20);
                previous[key] = json!(unique.into_iter().skip(skip).collect::<Vec<_>>());
            }
            let refresh = disabled_file(dest, previous).is_some_and(|p| p.exists())
                && records.iter().any(|r| browser_sample(r) && matches(&e, r));
            let merged = if refresh {
                e["response_schema"].clone()
            } else {
                schema::merge(&previous["response_schema"], &e["response_schema"])
            };
            let mut root = json!({"$schema":"http://json-schema.org/schema#"});
            for (key, value) in merged.as_object().unwrap() {
                if key != "$schema" {
                    root[key] = value.clone();
                }
            }
            previous["response_schema"] = root;
            if !array(&e["response_samples"]).is_empty() {
                previous["response_samples"] = e["response_samples"].clone();
            }
            previous["observations"] = json!(previous["observations"]
                .as_u64()
                .unwrap_or(0)
                .max(e["observations"].as_u64().unwrap_or(0)));
        } else {
            endpoint_index.insert(string(&e["id"]).to_owned(), endpoints.len());
            endpoints.push(e);
        }
    }
    for e in &mut endpoints {
        crate::privacy::endpoint(e);
    }
    label::label(&mut endpoints)?;
    generate::generate(&mut endpoints)?;
    for e in &mut endpoints {
        e.as_object_mut()
            .unwrap()
            .shift_remove("pagination_observations");
    }
    let ids: HashSet<_> = endpoints
        .iter()
        .map(|e| string(&e["id"]).to_owned())
        .collect();
    let mut recent: Vec<String> = array(&recency)
        .iter()
        .filter_map(Value::as_str)
        .filter(|id| ids.contains(*id) && !touched.contains(*id))
        .map(str::to_owned)
        .collect();
    for e in &endpoints {
        let id = string(&e["id"]).to_owned();
        if !recent.contains(&id) {
            recent.push(id);
        }
    }
    // Retain the original catalog order/ABI; select eviction by the separate LRU.
    retention::catalog_lru(&mut endpoints, &recent)?;
    let kept: HashSet<_> = endpoints
        .iter()
        .map(|e| string(&e["id"]).to_owned())
        .collect();
    recent.retain(|id| kept.contains(id));
    let sdk = generate::generate(&mut endpoints)?;
    let monty = generate::generate_monty(&mut endpoints)?;
    let metadata = serde_json::to_string_pretty(&endpoints)?;
    ensure!(
        metadata.len() <= webjit_program::sdk::ATLAS_BYTES,
        "{} exceeds atlas byte budget; use smaller recordings",
        path.display()
    );
    let mut brief_endpoints = endpoints
        .iter()
        .filter(|e| e["generated"] == true)
        .collect::<Vec<_>>();
    brief_endpoints.sort_by_key(|e| e["program_fetch"] != true);
    let brief = brief_endpoints
        .into_iter()
        .map(|e| format!("{}\n{}", string(&e["signature"]), string(&e["docstring"])))
        .collect::<Vec<_>>()
        .join("\n\n");
    let recency_text = serde_json::to_string(&recent)?;
    let descriptor_text = serde_json::to_string_pretty(&descriptor)?;
    retention::disabled(dest, &endpoints)?;
    retention::publication(
        dest,
        metadata.len()
            + sdk.len()
            + monty.len()
            + brief.len()
            + recency_text.len()
            + descriptor_text.len(),
    )?;
    atomic(&recency_path, &recency_text)?;
    atomic(&dest.join("format.json"), &descriptor_text)?;
    atomic(&dest.join("sdk.monty.py"), &monty)?;
    atomic(&dest.join("sdk_brief.md"), &brief)?;
    atomic(&dest.join("endpoints.json"), &metadata)?;
    atomic(&dest.join("sdk.py"), &sdk)?;
    // Only normal browser traffic re-enables a drifted function. A failed SDK replay
    // is not evidence that the browser's current contract has been learned again.
    for e in &endpoints {
        if records.iter().any(|r| browser_sample(r) && matches(e, r)) {
            if let Some(file) = disabled_file(dest, e) {
                match std::fs::remove_file(file) {
                    Ok(()) => {}
                    Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
                    Err(e) => return Err(e.into()),
                }
            }
        }
    }
    Ok((
        json!({"compile_s":start.elapsed().as_secs_f64(),"new_endpoints":new,"endpoints":endpoints.len()}),
        endpoints,
    ))
}
/// Compile under the caller's host `.compile.lock`. Ingest, import, inline,
/// exploration and graph seeding own that lock; do not acquire it recursively.
pub async fn compile_host(records: &[Value], dest: &Path) -> Result<Value> {
    let (mut report, endpoints) = compile_host_local(records, dest)?;
    report["platforms"] = crate::platform::publish(records, &endpoints, dest).await?;
    Ok(report)
}

pub async fn lock(path: &Path, nonblocking: bool) -> Result<Option<std::fs::File>> {
    let f = std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .mode(0o600)
        .open(path)?;
    loop {
        if unsafe { libc::flock(f.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) } == 0 {
            return Ok(Some(f));
        }
        let e = std::io::Error::last_os_error();
        if e.kind() != std::io::ErrorKind::WouldBlock {
            return Err(e.into());
        }
        if nonblocking {
            return Ok(None);
        }
        tokio::time::sleep(std::time::Duration::from_millis(25)).await;
    }
}
fn files(dir: &Path, extension: &str) -> Result<Vec<PathBuf>> {
    let mut files = std::fs::read_dir(dir)?
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == extension))
        .collect::<Vec<_>>();
    files.sort();
    Ok(files)
}
pub async fn ingest(recording: &Path, atlas: &Path) -> Result<Value> {
    let run_dir = recording
        .parent()
        .context("recording requires a parent directory")?;
    let _active = lock(&run_dir.join(".active.lock"), false).await?;
    // A detached handoff is protected by a pending lease until this lock is held.
    let _ = std::fs::remove_file(run_dir.join(".pending"));
    let mut groups: Vec<(String, Vec<Value>)> = vec![];
    for row in records(recording)? {
        let page = string(&row["origin"]);
        let page = if page.is_empty() {
            string(&row["page_url"])
        } else {
            page
        };
        let Ok(u) = Url::parse(page) else { continue };
        if !matches!(u.scheme(), "http" | "https") {
            continue;
        }
        let Ok(host) = webjit_core::url::site_key_for_url(&u) else {
            continue;
        };
        if let Some((_, rs)) = groups.iter_mut().find(|(h, _)| h == &host) {
            rs.push(row)
        } else {
            groups.push((host, vec![row]));
        }
    }
    let mut reports = vec![];
    for (host, rows) in groups {
        let dest = atlas.join(&host);
        private_dir(&dest)?;
        let _lock = lock(&dest.join(".compile.lock"), false).await?;
        retention::atlas(atlas, &dest)?;
        let retained = dest.join("recordings");
        private_dir(&retained)?;
        let run = recording
            .parent()
            .and_then(Path::file_name)
            .context("recording requires a run directory")?
            .to_string_lossy();
        let source = retained.join(format!("{run}.jsonl"));
        atomic(
            &source,
            &rows
                .iter()
                .map(|r| format!("{}\n", crate::python_json(r)))
                .collect::<String>(),
        )?;
        let mut report = json!({"host":host,"run":run,"recording":source,"status":"failed"});
        retention::history(&retained, false)?;
        let history = history(&retained);
        let result = match history {
            Ok(history) => compile_host(&history, &dest).await,
            Err(e) => Err(e),
        };
        match result {
            Ok(details) => {
                report
                    .as_object_mut()
                    .unwrap()
                    .extend(details.as_object().unwrap().clone());
                report["status"] = json!("ok");
            }
            Err(e) => report["error"] = json!(format!("{e:#}")),
        }
        let logs = dest.join("compile-runs.jsonl");
        let mut lines = if logs.exists() {
            String::from_utf8(crate::storage::read(&logs, 128 * 1024)?)?
                .lines()
                .map(str::to_owned)
                .collect::<Vec<_>>()
        } else {
            vec![]
        };
        // Reports can include paths; cap bytes as well as line count.
        let mut line = report.to_string();
        if line.len() > 4096 {
            line = json!({"status":report["status"],"error":"compiler report exceeded 4096 bytes; inspect the retained recording"}).to_string();
        }
        lines.push(line);
        let skip = lines.len().saturating_sub(20);
        atomic(&logs, &(lines[skip..].join("\n") + "\n"))?;
        retention::history(&retained, report["status"] == "ok")?;
        reports.push(report);
    }
    atomic(
        &recording.with_file_name("atlas.json"),
        &serde_json::to_string_pretty(&reports)?,
    )?;
    ensure!(
        reports.iter().all(|r| r["status"] == "ok"),
        "ingest {} failed: {}; raw recording retained for retry; inspect the indexed input or move the corrupt catalog aside",
        recording.display(), reports.iter().filter_map(|r| r["error"].as_str()).collect::<Vec<_>>().join("; ")
    );
    Ok(json!(reports))
}
pub async fn compile_all(
    input: &Path,
    atlas: &Path,
    out: Option<&Path>,
    only: Option<&str>,
) -> Result<Value> {
    let mut reports = vec![];
    for path in files(input, "jsonl")? {
        let host = path.file_stem().unwrap().to_string_lossy();
        if host.ends_with(".generic") || only.is_some_and(|s| s != host) {
            continue;
        }
        ensure!(
            !host.chars().all(|c| c == '.') && !host.starts_with('.'),
            "{} has an invalid host filename; rename the recording to HOST.jsonl",
            path.display()
        );
        let dest = atlas.join(host.as_ref());
        private_dir(&dest)?;
        let _lock = lock(&dest.join(".compile.lock"), false).await?;
        retention::atlas(atlas, &dest)?;
        let retained = dest.join("recordings");
        private_dir(&retained)?;
        let imported = records(&path)?;
        let text = imported
            .iter()
            .map(|r| format!("{}\n", crate::python_json(r)))
            .collect::<String>();
        use sha2::Digest;
        let digest = format!("{:x}", sha2::Sha256::digest(text.as_bytes()));
        atomic(
            &retained.join(format!("import-{}.jsonl", &digest[..20])),
            &text,
        )?;
        retention::history(&retained, false)?;
        let result = match history(&retained) {
            Ok(rows) => compile_host(&rows, &dest).await,
            Err(e) => Err(e),
        };
        retention::history(&retained, result.is_ok())?;
        reports.push(result?);
        if let Some(out) = out {
            let output = out.join(host.as_ref());
            private_dir(&output)?;
            if output.canonicalize()? != dest.canonicalize()? {
                for name in [
                    "format.json",
                    "sdk.py",
                    "sdk.monty.py",
                    "sdk_brief.md",
                    "endpoints.json",
                ] {
                    atomic(
                        &output.join(name),
                        &String::from_utf8(crate::storage::read(
                            &dest.join(name),
                            retention::HOST_BYTES as usize,
                        )?)?,
                    )?;
                }
            }
        }
    }
    Ok(json!(reports))
}

fn history(dir: &Path) -> Result<Vec<Value>> {
    let mut rows = vec![];
    for path in files(dir, "jsonl")? {
        let next = records(&path)?;
        ensure!(
            rows.len() + next.len() <= retention::RECORDS,
            "{} retained record count exceeds {}; move older retry files aside and retry",
            dir.display(),
            retention::RECORDS
        );
        rows.extend(next);
    }
    Ok(rows)
}
