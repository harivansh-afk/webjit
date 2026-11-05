//! Local-only training records. No browser, model, or network work here.
use anyhow::{Context, Result};
use clap::Subcommand;
use serde_json::{json, Value};
use std::{
    collections::BTreeMap,
    fs,
    io::Write,
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
};

pub type Audit = Option<Arc<Mutex<Vec<Value>>>>;
pub fn audit() -> Audit {
    (std::env::var("WEBJIT_TRAJECTORIES").as_deref() != Ok("0"))
        .then(|| Arc::new(Mutex::new(Vec::new())))
}
pub fn event(audit: &Audit, event: impl FnOnce() -> Value) {
    if let Some(events) = audit {
        events.lock().unwrap().push(event());
    }
}
pub fn root() -> PathBuf {
    std::env::var_os("WEBJIT_TRAJECTORY_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            PathBuf::from(std::env::var_os("HOME").unwrap_or_default())
                .join(".local/share/webjit/trajectories")
        })
}
const LIMIT: usize = 64 * 1024;

/// Redact structured headers using the recorder's exact rules. Embedded headers
/// are conservatively redacted as entire lines (including quoted Python/JSON).
fn sanitize(value: &mut Value, path: &str, truncated: &mut Vec<String>, secrets: &[String]) {
    match value {
        Value::Object(map) => {
            if map.get("type").and_then(Value::as_str) == Some("base64") {
                if let Some(data) = map.get_mut("data") {
                    let bytes = data.as_str().map_or(0, str::len);
                    *data = json!("<image omitted>");
                    map.insert("encoded_bytes".into(), json!(bytes));
                }
            }
            if let Some(Value::String(url)) = map.get_mut("url") {
                if url.starts_with("data:image/") {
                    let bytes = url.len();
                    *url = "<image omitted>".into();
                    map.insert("encoded_bytes".into(), json!(bytes));
                }
            }
            let clean = webjit_cdp::recording::redact(&Value::Object(map.clone()));
            for (key, child) in map {
                if clean[key] == "<redacted>" {
                    *child = json!("<redacted>");
                }
                sanitize(
                    child,
                    &format!("{path}/{}", key.replace('~', "~0").replace('/', "~1")),
                    truncated,
                    secrets,
                );
                if matches!(key.as_str(), "result" | "value" | "body")
                    && (child.is_array() || child.is_object())
                {
                    let encoded = child.to_string();
                    if encoded.len() > LIMIT {
                        let mut end = LIMIT;
                        while !encoded.is_char_boundary(end) {
                            end -= 1;
                        }
                        *child = json!({"value":&encoded[..end], "truncated":true, "encoding":"json_prefix"});
                        truncated.push(format!("{path}/{key}"));
                    }
                }
            }
        }
        Value::Array(items) => {
            for (i, child) in items.iter_mut().enumerate() {
                sanitize(child, &format!("{path}/{i}"), truncated, secrets);
            }
        }
        Value::String(text) => {
            static HEADER: std::sync::OnceLock<regex::Regex> = std::sync::OnceLock::new();
            let header = HEADER.get_or_init(|| regex::Regex::new(r#"(?i)\b(cookie2?|set-cookie2?|authorization|proxy-authorization)\b[^\r\n]*[:=]"#).unwrap());
            *text = text
                .split_inclusive('\n')
                .map(|line| {
                    if header.is_match(line) {
                        if line.ends_with('\n') {
                            "<redacted header line>\n".to_owned()
                        } else {
                            "<redacted header line>".to_owned()
                        }
                    } else {
                        line.to_owned()
                    }
                })
                .collect();
            for secret in secrets {
                *text = text.replace(secret, "<redacted>");
            }
            if text.len() > LIMIT {
                let mut end = LIMIT;
                while !text.is_char_boundary(end) {
                    end -= 1;
                }
                text.truncate(end);
                truncated.push(path.to_owned());
            }
        }
        _ => {}
    }
}
fn private_dir(path: &Path) -> Result<()> {
    fs::create_dir_all(path)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(path, fs::Permissions::from_mode(0o700))?;
    }
    Ok(())
}
fn private_file(path: &Path) -> Result<fs::File> {
    let mut options = fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    Ok(options.open(path)?)
}
pub fn persist(root: &Path, mut record: Value) -> Result<PathBuf> {
    let secrets: Vec<_> = std::env::vars()
        .filter(|(k, v)| {
            !v.is_empty()
                && (k.ends_with("_API_KEY")
                    || k.ends_with("_AUTH_TOKEN")
                    || k.ends_with("_PASSWORD"))
        })
        .map(|(_, v)| v)
        .collect();
    let mut truncated = Vec::new();
    sanitize(&mut record, "", &mut truncated, &secrets);
    record["truncated"] = json!(!truncated.is_empty());
    record["truncated_values"] = json!(truncated);
    let date = record["date"].as_str().context("missing date")?;
    let id = record["run_id"].as_str().context("missing run id")?;
    anyhow::ensure!(
        date.bytes().all(|b| b.is_ascii_digit() || b == b'-')
            && id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-'),
        "invalid trajectory identity"
    );
    private_dir(root)?;
    let dir = root.join(date);
    private_dir(&dir)?;
    let path = dir.join(format!("{id}.json"));
    let tmp = dir.join(format!(".{id}.tmp"));
    let result = (|| -> Result<()> {
        let mut file = private_file(&tmp)?;
        writeln!(file, "{}", webjit_cdp::recording::jsonl(&record)?)?;
        file.sync_all()?;
        // Never replace an existing run, even on an identity collision.
        fs::hard_link(&tmp, &path)?;
        Ok(())
    })();
    let _ = fs::remove_file(tmp);
    result?;
    Ok(path)
}

pub struct Run {
    pub audit: Audit,
    id: String,
    date: String,
}
impl Run {
    pub fn new() -> Self {
        let now = chrono::Utc::now();
        Self {
            audit: audit(),
            id: format!(
                "{}-{}",
                now.timestamp_nanos_opt().unwrap(),
                std::process::id()
            ),
            date: now.format("%Y-%m-%d").to_string(),
        }
    }
    pub fn finish(&self, goal: &str, start_url: &str, session: &str, result: &mut Value) {
        let Some(events) = &self.audit else {
            return;
        };
        let recording = result["requests_path"]
            .as_str()
            .and_then(|p| Path::new(p).parent())
            .and_then(Path::file_name)
            .map(|s| s.to_string_lossy().into_owned());
        let mut record = result.clone();
        record["schema_version"] = json!(1);
        record["webjit_commit"] = json!(env!("WEBJIT_COMMIT"));
        record["run_id"] = json!(self.id);
        record["date"] = json!(self.date);
        record["goal"] = json!(goal);
        let events = events.lock().unwrap();
        let observed_url = events.iter().rev().find_map(|e| e["start_url"].as_str());
        record["start_url"] = json!(observed_url.unwrap_or(start_url));
        record["session"] = json!(session);
        record["recording_id"] = json!(recording);
        record["final_return"] = if result["success"] == true && result["warm_accepted"] != true {
            events
                .iter()
                .rev()
                .find(|e| {
                    e["action"] == "done"
                        || (e["kind"] == "statement"
                            && e["synthetic"] != true
                            && e["statement"]
                                .as_str()
                                .is_some_and(|s| s.starts_with("return ")))
                })
                .cloned()
                .unwrap_or(Value::Null)
        } else {
            Value::Null
        };
        record["evidence_contract_verdict"] = if result["best_effort"] == true {
            json!("best_effort_unverified")
        } else if result["warm_accepted"] == true {
            json!("warm_accepted")
        } else if record["final_return"].is_null() {
            json!("no_accepted_return")
        } else if record["final_return"]["evidence_required"] == false {
            json!("not_required")
        } else {
            record["final_return"]["evidence_contract_verdict"].clone()
        };
        record["events"] = json!(*events);
        match persist(&root(), record) {
            Ok(path) => {
                result["trajectory_path"] = json!(path);
                result["run_id"] = json!(self.id);
            }
            Err(e) => eprintln!("trajectory not saved: {e}"),
        }
    }
}

#[derive(Subcommand)]
pub enum Command {
    Stats {
        #[arg(long)]
        since: Option<String>,
    },
    Export {
        #[arg(long)]
        jsonl: PathBuf,
        #[arg(long)]
        judged_only: bool,
    },
}
fn records(root: &Path, since: Option<&str>) -> Result<Vec<Value>> {
    if let Some(date) = since {
        chrono::NaiveDate::parse_from_str(date, "%Y-%m-%d")
            .context("--since must be YYYY-MM-DD")?;
    }
    let mut paths = Vec::new();
    if !root.exists() {
        return Ok(vec![]);
    }
    for day in fs::read_dir(root)? {
        let day = day?;
        let name = day.file_name().to_string_lossy().into_owned();
        if !day.file_type()?.is_dir() || since.is_some_and(|s| name.as_str() < s) {
            continue;
        }
        for file in fs::read_dir(day.path())? {
            let path = file?.path();
            if path.extension().is_some_and(|e| e == "json")
                && path.file_name().unwrap() != "judge.json"
            {
                paths.push(path);
            }
        }
    }
    paths.sort();
    paths
        .into_iter()
        .map(|path| {
            let mut record: Value = serde_json::from_slice(&fs::read(&path)?)
                .with_context(|| format!("read {}", path.display()))?;
            let judges = path.with_file_name("judge.json");
            if judges.exists() {
                let judges: Value = serde_json::from_slice(&fs::read(judges)?)?;
                if let Some(judge) = record["run_id"].as_str().and_then(|id| judges.get(id)) {
                    record["judge"] = judge.clone();
                }
            }
            Ok(record)
        })
        .collect()
}
fn aggregate(rows: &[&Value]) -> Value {
    let judged: Vec<_> = rows.iter().filter(|r| r["judge"].is_object()).collect();
    let mean = |key: &str| {
        if rows.is_empty() {
            Value::Null
        } else {
            json!(
                rows.iter()
                    .map(|r| r[key].as_f64().unwrap_or(0.))
                    .sum::<f64>()
                    / rows.len() as f64
            )
        }
    };
    let pass = |key: &str| {
        if judged.is_empty() {
            Value::Null
        } else {
            json!(
                judged
                    .iter()
                    .filter(|r| r["judge"][key]["verdict"] == true)
                    .count() as f64
                    / judged.len() as f64
            )
        }
    };
    json!({"count":rows.len(),"judged_count":judged.len(),"judge_a_pass_rate":pass("judge_a"),
        "judge_b_pass_rate":pass("judge_b"),"calls_per_run":mean("model_calls"),
        "input_tokens_per_run":mean("input_tokens"),"output_tokens_per_run":mean("output_tokens")})
}
fn stats(rows: &[Value]) -> Value {
    let mut sites: BTreeMap<String, Vec<&Value>> = BTreeMap::new();
    for row in rows {
        let site = row["start_url"]
            .as_str()
            .and_then(|s| reqwest::Url::parse(s).ok())
            .and_then(|u| u.host_str().map(str::to_owned))
            .unwrap_or_else(|| "unknown".into());
        sites.entry(site).or_default().push(row);
    }
    let mut result = aggregate(&rows.iter().collect::<Vec<_>>());
    result["by_site"] = json!(sites
        .into_iter()
        .map(|(site, rows)| (site, aggregate(&rows)))
        .collect::<BTreeMap<_, _>>());
    result
}
fn export(rows: &[Value], path: &Path, judged_only: bool) -> Result<usize> {
    // Refuse overwriting any existing data, including an input trajectory.
    let mut file = private_file(path)?;
    let mut count = 0;
    for row in rows
        .iter()
        .filter(|r| !judged_only || r["judge"].is_object())
    {
        writeln!(file, "{}", webjit_cdp::recording::jsonl(row)?)?;
        count += 1;
    }
    file.sync_all()?;
    Ok(count)
}
pub fn run(command: &Command) -> Result<Value> {
    match command {
        Command::Stats { since } => Ok(stats(&records(&root(), since.as_deref())?)),
        Command::Export { jsonl, judged_only } => {
            let count = export(&records(&root(), None)?, jsonl, *judged_only)?;
            Ok(json!({"exported":count,"path":jsonl}))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn temp() -> PathBuf {
        let p = std::env::temp_dir().join(format!(
            "webjit-trajectory-test-{}-{}",
            std::process::id(),
            chrono::Utc::now().timestamp_nanos_opt().unwrap()
        ));
        fs::create_dir_all(&p).unwrap();
        p
    }
    #[test]
    fn disabled_collection_does_not_build_payloads() {
        event(&None, || panic!("disabled audit must be lazy"));
    }
    #[test]
    fn image_metadata_and_structured_read_limits() {
        let mut value = json!({"source":{"type":"base64","data":"private-image","media_type":"image/png"},
            "image_url":{"url":"data:image/png;base64,private-image"},
            "result": vec!["abcd"; 20000], "escaped":"headers[\"Cookie\"] = 'private'"});
        let mut flags = vec![];
        sanitize(&mut value, "", &mut flags, &[]);
        assert!(!value.to_string().contains("private"));
        assert_eq!(value["source"]["encoded_bytes"], 13);
        assert_eq!(value["result"]["truncated"], true);
        assert!(value["result"]["value"].as_str().unwrap().len() <= LIMIT);
        assert!(flags.contains(&"/result".to_owned()));
    }
    #[test]
    fn redact_and_bound_utf8_values() {
        let mut v = json!({"headers":{"Authorization":"private","COOKIE":"secret","Accept":"ok"},
            "program":"fetch(headers={'Cookie': 'private'})\nread('title')", "large":"界".repeat(30000),"token":"api-secret"});
        let mut flags = vec![];
        sanitize(&mut v, "", &mut flags, &["api-secret".into()]);
        assert!(!v.to_string().contains("private"));
        assert!(!v.to_string().contains("secret"));
        assert_eq!(v["headers"]["Accept"], "ok");
        assert!(v["program"].as_str().unwrap().contains("read('title')"));
        assert!(v["large"].as_str().unwrap().len() <= LIMIT);
        assert_eq!(flags, vec!["/large"]);
    }
    #[test]
    fn writer_stats_export_and_date_filter() {
        let root = temp();
        let row = json!({"schema_version":1,"date":"2026-11-05","run_id":"one","start_url":"https://example.com/a",
            "model_calls":2,"input_tokens":100,"output_tokens":10,"answer":"a\u{2028}b"});
        let path = persist(&root, row.clone()).unwrap();
        assert!(persist(&root, row).is_err());
        fs::write(
            path.with_file_name("judge.json"),
            r#"{"one":{"judge_a":{"verdict":true},"judge_b":{"verdict":false}}}"#,
        )
        .unwrap();
        let rows = records(&root, None).unwrap();
        let summary = stats(&rows);
        assert_eq!(summary["count"], 1);
        assert_eq!(summary["judged_count"], 1);
        assert_eq!(summary["judge_a_pass_rate"], 1.0);
        assert_eq!(summary["by_site"]["example.com"]["calls_per_run"], 2.0);
        assert_eq!(summary["input_tokens_per_run"], 100.0);
        assert!(records(&root, Some("2026-11-06")).unwrap().is_empty());
        assert!(records(&root, Some("bad")).is_err());
        let output = root.join("export.jsonl");
        assert_eq!(export(&rows, &output, true).unwrap(), 1);
        assert_eq!(fs::read_to_string(&output).unwrap().lines().count(), 1);
        assert!(export(&rows, &output, false).is_err());
        let mut unjudged = rows[0].clone();
        unjudged.as_object_mut().unwrap().remove("judge");
        assert_eq!(
            export(&[unjudged], &root.join("empty.jsonl"), true).unwrap(),
            0
        );
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            assert_eq!(
                fs::metadata(path).unwrap().permissions().mode() & 0o777,
                0o600
            );
        }
        fs::remove_dir_all(root).unwrap();
    }
}
