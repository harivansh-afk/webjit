use crate::{array, generate, label, schema, sorted_json, string, template};
use anyhow::{ensure, Context, Result};
use serde_json::{json, Value};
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
    use std::io::Write;
    let tmp = path.with_file_name(format!(
        "{}.tmp",
        path.file_name()
            .context("missing file name")?
            .to_string_lossy()
    ));
    let mut f = std::fs::OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .mode(0o600)
        .open(&tmp)?;
    f.write_all(text.as_bytes())?;
    f.sync_all()?;
    std::fs::rename(tmp, path)?;
    Ok(())
}
pub fn read_json(path: &Path, default: Value) -> Result<Value> {
    if path.exists() {
        Ok(serde_json::from_slice(&std::fs::read(path)?)?)
    } else {
        Ok(default)
    }
}
pub fn records(path: &Path) -> Result<Vec<Value>> {
    std::fs::read_to_string(path)?
        .lines()
        .filter(|l| !l.is_empty())
        .map(|l| Ok(serde_json::from_str(l)?))
        .collect()
}
pub fn route_pattern(template: &str) -> regex::Regex {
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
    regex::Regex::new(&pattern).unwrap()
}
pub(crate) fn matches(e: &Value, r: &Value) -> bool {
    let req = &r["request"];
    let Ok(u) = Url::parse(string(&req["url"])) else {
        return false;
    };
    req["method"] == e["method"]
        && e["origin"] == u.origin().ascii_serialization()
        && e["response_format"].as_str().unwrap_or("json")
            == if template::is_ssr(r) {
                "html-lift"
            } else {
                "json"
            }
        && route_pattern(string(&e["template"])).is_match(u.path())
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
        && req["post_data"] == e["body"]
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
    private_dir(dest)?;
    let sanitized: Vec<_> = records
        .iter()
        .map(|r| {
            let mut r = r.clone();
            for part in ["request", "response"] {
                r[part]["headers"] = webjit_cdp::recording::redact(&r[part]["headers"]);
            }
            r
        })
        .collect();
    let records = sanitized.as_slice();
    let start = Instant::now();
    // Detached ingest repairs legacy atlases without parsing unbounded history.
    // Keep only freshly recorded contracts when the old host exceeded the cap.
    let oversized = std::fs::metadata(dest.join("endpoints.json"))
        .is_ok_and(|m| m.len() > webjit_program::sdk::ATLAS_BYTES as u64);
    let old = if oversized {
        json!([])
    } else {
        read_json(&dest.join("endpoints.json"), json!([]))?
    };
    let mut endpoints = array(&old).to_vec();
    for e in &mut endpoints {
        if let Some(examples) = e["examples"].as_array_mut() {
            for q in examples {
                q["headers"] = webjit_cdp::recording::redact(&q["headers"]);
            }
        }
    }
    let mut unknown = vec![];
    let mut buckets: Vec<(Value, Vec<Value>)> = vec![];
    for r in records.iter().filter(|r| template::successful(r)) {
        if let Some(e) = endpoints.iter().find(|e| matches(e, r)) {
            if let Some((_, rows)) = buckets.iter_mut().find(|(id, _)| id == &e["id"]) {
                rows.push(r.clone());
            } else {
                buckets.push((e["id"].clone(), vec![r.clone()]));
            }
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
    let new: Vec<_> = incoming
        .iter()
        .filter(|e| !endpoints.iter().any(|p| p["id"] == e["id"]))
        .cloned()
        .collect();
    for e in incoming {
        if let Some(previous) = endpoints.iter_mut().find(|p| p["id"] == e["id"]) {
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
            for key in ["examples", "triggered_by", "observed_origins"] {
                let mut unique: Vec<(String, Value)> = vec![];
                for v in array(&previous[key]).iter().chain(array(&e[key])) {
                    let token = sorted_json(v);
                    if let Some((_, old)) = unique.iter_mut().find(|(k, _)| *k == token) {
                        *old = v.clone()
                    } else {
                        unique.push((token, v.clone()));
                    }
                }
                let skip = unique.len().saturating_sub(20);
                previous[key] = json!(unique
                    .into_iter()
                    .skip(skip)
                    .map(|(_, v)| v)
                    .collect::<Vec<_>>());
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
            endpoints.push(new.iter().find(|n| n["id"] == e["id"]).unwrap().clone());
        }
    }
    let skip = endpoints.len().saturating_sub(512);
    endpoints.drain(..skip);
    label::label(&mut endpoints);
    generate::generate(&mut endpoints);
    generate::generate_monty(&mut endpoints);
    for e in &mut endpoints {
        e.as_object_mut()
            .unwrap()
            .shift_remove("pagination_observations");
    }
    // Count serialized bytes, not endpoints: a single inferred schema/sample
    // can dwarf hundreds of normal contracts. Preserve recent small contracts.
    endpoints.retain(|e| serde_json::to_vec(e).is_ok_and(|b| b.len() <= 512 * 1024));
    while serde_json::to_vec_pretty(&endpoints)?.len() > webjit_program::sdk::ATLAS_BYTES {
        endpoints.remove(0);
    }
    let sdk = generate::generate(&mut endpoints);
    let monty = generate::generate_monty(&mut endpoints);
    let metadata = serde_json::to_string_pretty(&endpoints)?;
    anyhow::ensure!(
        metadata.len() <= webjit_program::sdk::ATLAS_BYTES,
        "generated atlas exceeds its byte budget; use smaller recordings"
    );
    atomic(&dest.join("sdk.monty.py"), &monty)?;
    atomic(
        &dest.join("sdk_brief.md"),
        &endpoints
            .iter()
            .filter(|e| e["generated"] == true)
            .map(|e| format!("{}\n{}", string(&e["signature"]), string(&e["docstring"])))
            .collect::<Vec<_>>()
            .join("\n\n"),
    )?;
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
        json!({"compile_s":start.elapsed().as_secs_f64(),"new_endpoints":new.len(),"endpoints":endpoints.len()}),
        endpoints,
    ))
}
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
        let Some(host) = u
            .host_str()
            .filter(|h| !matches!(*h, "." | "..") && !h.contains('/'))
        else {
            continue;
        };
        if let Some((_, rs)) = groups.iter_mut().find(|(h, _)| h == host) {
            rs.push(row)
        } else {
            groups.push((host.into(), vec![row]));
        }
    }
    let mut reports = vec![];
    for (host, rows) in groups {
        let dest = atlas.join(&host);
        private_dir(&dest)?;
        let _lock = lock(&dest.join(".compile.lock"), false).await?;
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
        let mut history = vec![];
        for path in files(&retained, "jsonl")? {
            history.extend(records(&path)?);
        }
        match compile_host(&history, &dest).await {
            Ok(details) => {
                report
                    .as_object_mut()
                    .unwrap()
                    .extend(details.as_object().unwrap().clone());
                report["status"] = json!("ok");
            }
            Err(e) => report["error"] = json!(e.to_string()),
        }
        let logs = dest.join("compile-runs.jsonl");
        let mut lines = std::fs::read_to_string(&logs)
            .unwrap_or_default()
            .lines()
            .map(str::to_owned)
            .collect::<Vec<_>>();
        lines.push(report.to_string());
        let skip = lines.len().saturating_sub(20);
        atomic(&logs, &(lines[skip..].join("\n") + "\n"))?;
        let saved = files(&retained, "jsonl")?;
        for p in saved.iter().take(if report["status"] == "ok" {
            saved.len()
        } else {
            saved.len().saturating_sub(20)
        }) {
            std::fs::remove_file(p)?;
        }
        reports.push(report);
    }
    atomic(
        &recording.with_file_name("atlas.json"),
        &serde_json::to_string_pretty(&reports)?,
    )?;
    ensure!(
        reports.iter().all(|r| r["status"] == "ok"),
        "ingest failed; raw recording retained for retry"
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
        let dest = atlas.join(host.as_ref());
        private_dir(&dest)?;
        let _lock = lock(&dest.join(".compile.lock"), false).await?;
        let retained = dest.join("recordings");
        private_dir(&retained)?;
        let text = std::fs::read_to_string(&path)?;
        use sha2::Digest;
        let digest = format!("{:x}", sha2::Sha256::digest(text.as_bytes()));
        atomic(
            &retained.join(format!("import-{}.jsonl", &digest[..20])),
            &text,
        )?;
        let mut rows = vec![];
        for p in files(&retained, "jsonl")? {
            rows.extend(records(&p)?);
        }
        reports.push(compile_host(&rows, &dest).await?);
        if let Some(out) = out {
            let output = out.join(host.as_ref());
            private_dir(&output)?;
            if output.canonicalize()? != dest.canonicalize()? {
                for name in ["sdk.py", "sdk.monty.py", "sdk_brief.md", "endpoints.json"] {
                    std::fs::copy(dest.join(name), output.join(name))?;
                }
            }
        }
    }
    Ok(json!(reports))
}
