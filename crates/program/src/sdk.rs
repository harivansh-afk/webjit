//! Local per-host SDK metadata. Loading never executes CPython or contacts a model.
use serde_json::Value;
pub const ATLAS_BYTES: usize = 8 * 1024 * 1024;
use std::path::Path;
pub fn atlas_root() -> std::path::PathBuf {
    webjit_core::atlas_dir()
}
pub fn complete_response(response: &Value) -> Result<(), String> {
    if response["truncated"] == true || response["encoding_errors"] == true {
        return Err(serde_json::json!({"error":"incomplete_sdk_response","url":response["url"],"truncated":response["truncated"],"encoding_errors":response["encoding_errors"],"reason":response["truncation"],"next_step":"request a smaller result or use the page"}).to_string());
    }
    Ok(())
}

#[derive(Clone, Debug)]
pub struct Sdk {
    pub source: String,
    pub endpoints: Vec<Value>,
}
pub fn atlas_origins(value: &Value) -> Vec<String> {
    let endpoints = value.as_array().or_else(|| value["endpoints"].as_array());
    let mut origins: Vec<String> = value
        .get("origins")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .chain(endpoints.into_iter().flatten().flat_map(|e| {
            e["observed_origins"]
                .as_array()
                .into_iter()
                .flatten()
                .chain(e["origins"].as_array().into_iter().flatten())
        }))
        .filter_map(Value::as_str)
        .filter_map(|s| url::Url::parse(s).ok())
        .filter(|u| {
            matches!(u.scheme(), "http" | "https")
                && u.username().is_empty()
                && u.password().is_none()
        })
        .map(|u| u.origin().ascii_serialization())
        .collect();
    origins.sort();
    origins.dedup();
    origins
}
/// Identify software using only passive, same-origin visit evidence. Confidence is a
/// deterministic score (0..100), not a statistical probability. Conflicts fail closed.
pub fn fingerprint(records: &[Value], origin: &str) -> Value {
    use std::collections::{BTreeMap, BTreeSet};
    let mut hints: BTreeMap<&str, BTreeMap<String, u64>> = BTreeMap::new();
    let mut hint = |id: &'static str, score: u64, evidence: String| {
        hints.entry(id).or_default().insert(evidence, score);
    };
    let products = [
        ("mediawiki", "mediawiki"),
        ("discourse", "discourse"),
        ("wordpress", "wordpress"),
        ("shopify", "shopify"),
        ("gitlab", "gitlab"),
        ("mastodon", "mastodon"),
        ("lemmy", "lemmy"),
        ("canvas", "canvas lms"),
        ("moodle", "moodle"),
        ("ghost", "ghost"),
        ("jira-cloud", "jira"),
        ("confluence-cloud", "confluence"),
        ("zendesk", "zendesk"),
        ("greenhouse", "greenhouse"),
        ("lever", "lever"),
    ];
    let tags = regex::Regex::new(r"(?is)<meta\b[^>]*>").unwrap();
    let attrs = regex::Regex::new(r#"(?i)\b(name|content)\s*=\s*["']([^"']*)["']"#).unwrap();
    let scripts = regex::Regex::new(r#"(?is)<script\b[^>]*\bsrc\s*=\s*["']([^"']+)["']"#).unwrap();
    for r in records {
        let Ok(u) = url::Url::parse(r["request"]["url"].as_str().unwrap_or("")) else {
            continue;
        };
        if u.origin().ascii_serialization() != origin
            || !(200..300).contains(&r["response"]["status"].as_u64().unwrap_or(0))
        {
            continue;
        }
        if let Some(headers) = r["response"]["headers"].as_object() {
            for (name, value) in headers {
                let name = name.to_ascii_lowercase();
                if matches!(name.as_str(), "x-powered-by" | "x-generator" | "server") {
                    let value = value.as_str().unwrap_or("").to_ascii_lowercase();
                    for (id, marker) in products {
                        if value
                            .split(|c: char| !c.is_ascii_alphanumeric())
                            .collect::<Vec<_>>()
                            .windows(marker.split_whitespace().count())
                            .any(|w| w.join(" ") == marker)
                        {
                            hint(id, 95, format!("header:{name}:{marker}"));
                        }
                    }
                }
                if name == "x-discourse-route" {
                    hint("discourse", 95, "header:x-discourse-route".into());
                }
                if name == "x-shopify-stage" {
                    hint("shopify", 95, "header:x-shopify-stage".into());
                }
                if name == "x-gitlab-meta" {
                    hint("gitlab", 95, "header:x-gitlab-meta".into());
                }
            }
        }
        let body = r["response"]["body"].as_str().unwrap_or("");
        if r["response"]["mime"]
            .as_str()
            .unwrap_or("")
            .contains("html")
        {
            // Only inspect tags: arbitrary article text mentioning a product is not evidence.
            for tag in tags.find_iter(body) {
                let a: BTreeMap<_, _> = attrs
                    .captures_iter(tag.as_str())
                    .map(|c| (c[1].to_ascii_lowercase(), c[2].to_ascii_lowercase()))
                    .collect();
                if a.get("name").is_some_and(|n| n == "generator") {
                    for (id, marker) in products {
                        if a.get("content").is_some_and(|v| {
                            v == marker
                                || v.starts_with(&format!("{marker} "))
                                || v.starts_with(&format!("{marker}/"))
                        }) {
                            hint(id, 99, format!("meta:generator:{marker}"));
                        }
                    }
                }
            }
            for c in scripts.captures_iter(body) {
                let src = c[1].to_ascii_lowercase();
                for (id, marker) in [
                    ("discourse", "discourse-"),
                    ("mediawiki", "/w/load.php"),
                    ("wordpress", "/wp-includes/"),
                    ("shopify", "cdn.shopify.com/"),
                    ("gitlab", "/assets/webpack/"),
                    ("moodle", "/lib/javascript.php"),
                ] {
                    if src.contains(marker) {
                        hint(id, 80, format!("script:{marker}"));
                    }
                }
            }
        }
        let path = u.path();
        for (id, marker) in [
            ("discourse", "/assets/discourse-"),
            ("wordpress", "/wp-includes/"),
            ("moodle", "/lib/javascript.php"),
        ] {
            if path.contains(marker) {
                hint(id, 80, format!("script:{marker}"));
            }
        }
        for (id, matched, score) in [
            (
                "mediawiki",
                path == "/api.php"
                    || path.ends_with("/w/api.php")
                    || path.starts_with("/w/rest.php/")
                    || path.starts_with("/rest.php/"),
                92,
            ),
            ("wordpress", path.starts_with("/wp-json/"), 95),
            ("gitlab", path.starts_with("/api/v4/"), 65),
            (
                "mastodon",
                path == "/api/v1/instance" || path == "/api/v2/instance",
                75,
            ),
            ("discourse", path == "/latest.json", 75),
            ("shopify", path == "/products.json", 65),
            ("canvas", path.starts_with("/api/v1/courses"), 70),
            ("moodle", path == "/lib/ajax/service.php", 90),
            ("ghost", path.starts_with("/ghost/api/content/"), 95),
            (
                "lemmy",
                path.starts_with("/api/v3/") || path.starts_with("/api/v4/site"),
                50,
            ),
            ("jira-cloud", path.starts_with("/rest/api/3/"), 75),
            ("confluence-cloud", path.starts_with("/wiki/api/v2/"), 75),
            ("zendesk", path.starts_with("/api/v2/help_center/"), 95),
            ("greenhouse", path.starts_with("/v1/boards/"), 70),
            ("lever", path.starts_with("/v0/postings/"), 70),
        ] {
            if matched {
                hint(id, score, format!("path:{path}"));
            }
        }
        let j: Value = serde_json::from_str(body).unwrap_or(Value::Null);
        let first = j.as_array().and_then(|a| a.first()).unwrap_or(&j);
        for (id, matched) in [
            (
                "gitlab",
                first["path_with_namespace"].is_string()
                    && first["namespace"].is_object()
                    && first["web_url"].is_string(),
            ),
            (
                "canvas",
                first["course_code"].is_string()
                    && first["workflow_state"].is_string()
                    && first["enrollment_term_id"].is_number(),
            ),
            (
                "moodle",
                j["siteurl"].is_string() && j["sitename"].is_string() && j["functions"].is_array(),
            ),
            (
                "ghost",
                j["posts"]
                    .as_array()
                    .and_then(|a| a.first())
                    .is_some_and(|p| {
                        p["uuid"].is_string()
                            && p["slug"].is_string()
                            && p.get("feature_image").is_some()
                    })
                    && j["meta"]["pagination"].is_object(),
            ),
            (
                "mediawiki",
                j["query"]["searchinfo"].is_object() && j["query"]["search"].is_array()
                    || j["batchcomplete"].is_string() && j["query"].is_object(),
            ),
            (
                "discourse",
                j["topic_list"]["topics"].is_array() && j["users"].is_array(),
            ),
            (
                "wordpress",
                j["namespaces"].is_array() && j["routes"].is_object() && j["url"].is_string(),
            ),
            (
                "mastodon",
                j["uri"].is_string() && j["version"].is_string() && j["configuration"].is_object(),
            ),
            (
                "lemmy",
                j["site_view"]["site"].is_object() && j["version"].is_string(),
            ),
            (
                "shopify",
                j["products"].as_array().is_some_and(|p| {
                    p.first().is_some_and(|p| {
                        p["handle"].is_string()
                            && p["variants"].is_array()
                            && p["vendor"].is_string()
                    })
                }),
            ),
        ] {
            if matched {
                hint(id, 97, format!("json:{id}"));
            }
        }
    }
    let mut ranked: Vec<_> = hints
        .into_iter()
        .map(|(id, evidence)| {
            let score = evidence.values().copied().max().unwrap_or(0);
            let categories: BTreeSet<_> = evidence
                .keys()
                .filter_map(|s| s.split(':').next())
                .collect();
            (
                id,
                (score + (categories.len().saturating_sub(1) as u64 * 10)).min(100),
                evidence.keys().cloned().collect::<Vec<_>>(),
            )
        })
        .collect();
    ranked.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(b.0)));
    if let Some((id, score, evidence)) = ranked.first() {
        let trusted = *score >= 90 && !ranked.iter().skip(1).any(|r| r.1 >= 90);
        return serde_json::json!({"id":if trusted {Some(id)} else {None}, "confidence":score, "evidence":evidence, "conflicted":ranked.iter().filter(|r| r.1 >= 90).count() > 1});
    }
    serde_json::json!({"id":null,"confidence":0,"evidence":[]})
}

impl Sdk {
    pub fn load(root: &Path, url: &str) -> Result<Option<Self>, String> {
        match Self::load_inner(root, url) {
            Ok(sdk) => Ok(sdk),
            Err(error) => {
                eprintln!("SDK skipped: {error}; browser actions remain available; background ingest rebuilds oversized metadata");
                Ok(None)
            }
        }
    }

    fn load_inner(root: &Path, url: &str) -> Result<Option<Self>, String> {
        let Ok(url) = url::Url::parse(url) else {
            return Ok(None);
        };
        if !matches!(url.scheme(), "http" | "https") {
            return Ok(None);
        }
        let Some(host) = url.host_str() else {
            return Ok(None);
        };
        let dir = root.join(host);
        let mut endpoints = Vec::new();
        let mut origins = vec![url.origin().ascii_serialization()];
        if dir.join("sdk.py").is_file() {
            if !dir.join("sdk_monty.py").exists() && !dir.join("sdk.monty.py").exists() {
                return Err(format!("SDK {host}: missing Monty target"));
            }
            let metadata = read_optional(&dir.join("endpoints.json"))?;
            endpoints = metadata
                .as_array()
                .or_else(|| metadata["endpoints"].as_array())
                .ok_or("atlas endpoints must be an array")?
                .clone();
            origins.extend(atlas_origins(&metadata));
        }
        origins.sort();
        origins.dedup();
        for e in &mut endpoints {
            e["observed_origins"] = serde_json::json!(origins);
            let id = e["id"].as_str().unwrap_or("");
            if !id.is_empty() && id.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
                let endpoint_url = url::Url::parse(e["origin"].as_str().unwrap_or(""))
                    .unwrap_or_else(|_| url.clone());
                let disabled = dir.join("disabled").join(format!(
                    "{id}-{}-{}.json",
                    endpoint_url.scheme(),
                    endpoint_url.port_or_known_default().unwrap_or(0)
                ));
                if !read_optional(&disabled)?[e["origin"].as_str().unwrap_or("")].is_null() {
                    e["generated"] = serde_json::json!(false);
                }
                e["_disabled_file"] = serde_json::json!(disabled);
            }
        }
        let identities = read_optional(&dir.join("platform.json"))?;
        let identity = &identities[url.origin().ascii_serialization()];
        if let Some(platform) = identity["id"].as_str().filter(|id| {
            !id.is_empty()
                && id.chars().all(|c| c.is_ascii_lowercase() || c == '-')
                && identity["confidence"].as_u64().unwrap_or(0) >= 90
        }) {
            let shared = read_optional(
                &root
                    .join(".platforms")
                    .join(platform)
                    .join("endpoints.json"),
            )?;
            for e in shared.as_array().into_iter().flatten() {
                if e["generated"] != true
                    || e["method"] != "GET"
                    || e["response_format"] != "json"
                    || endpoints
                        .iter()
                        .any(|h| h["function"] == e["function"] || h["id"] == e["id"])
                {
                    continue;
                }
                let id = e["id"].as_str().unwrap_or("");
                if id.is_empty() || !id.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
                    continue;
                }
                let disabled = dir.join("disabled").join(format!(
                    "{id}-{}-{}.json",
                    url.scheme(),
                    url.port_or_known_default().unwrap_or(0)
                ));
                let failures = read_optional(&disabled)?;
                if !failures[url.origin().ascii_serialization()].is_null() {
                    continue;
                }
                let mut bound = e.clone();
                bound["origin"] = serde_json::json!(url.origin().ascii_serialization());
                bound["page_origin"] = bound["origin"].clone();
                bound["observed_origins"] = serde_json::json!(origins);
                // Never import headers, source-host examples, or source-host origin grants.
                bound["examples"] = serde_json::json!([]);
                bound["platform"] = serde_json::json!(platform);
                bound["_disabled_file"] = serde_json::json!(disabled);
                endpoints.push(bound);
            }
        }
        if endpoints.is_empty() {
            return Ok(None);
        }
        let source = prelude(&endpoints)?;
        Ok(Some(Self { source, endpoints }))
    }
    pub fn from_user_dir(url: &str) -> Result<Option<Self>, String> {
        let root = webjit_core::atlas_dir();
        Self::load(&root, url)
    }
    /// Origin policy is independent of whether SDK execution is enabled.
    pub fn origins_from_user_dir(url: &str) -> Vec<String> {
        let Ok(url) = url::Url::parse(url) else {
            return vec![];
        };
        let Some(host) = url.host_str() else {
            return vec![];
        };
        let root = webjit_core::atlas_dir();
        read_optional(&root.join(host).join("endpoints.json"))
            .ok()
            .map(|v| atlas_origins(&v))
            .unwrap_or_default()
    }
    pub fn allowed_origins(&self) -> Vec<String> {
        let mut origins: Vec<_> = self
            .endpoints
            .iter()
            .flat_map(|e| e["observed_origins"].as_array().into_iter().flatten())
            .filter_map(|v| v.as_str().map(str::to_owned))
            .collect();
        origins.sort();
        origins.dedup();
        origins
    }
    pub fn replay_options(&self, id: &str, url: &str) -> Result<(Value, Value), String> {
        let e = self.endpoint(id)?;
        let empty = Vec::new();
        let examples = e["examples"].as_array().unwrap_or(&empty);
        let q = examples
            .iter()
            .find(|q| q["url"] == url)
            .or_else(|| examples.first())
            .unwrap_or(&Value::Null);
        let mut headers = serde_json::Map::new();
        let mut options = serde_json::json!({"page_origin": e["page_origin"], "mode": "cors", "send_origin": q["resource_type"] != "Document"});
        if let Some(recorded) = q["headers"].as_object() {
            for (name, value) in recorded {
                let key = name.to_ascii_lowercase();
                if key.starts_with(':') {
                    continue;
                }
                let Some(text) = value.as_str() else { continue };
                if webjit_cdp::recording::session_header(&key) && !key.contains("cookie") {
                    if options["auth_headers"].is_null() {
                        options["auth_headers"] = serde_json::json!({});
                    }
                    options["auth_headers"][&key] =
                        webjit_cdp::recording::redact(&serde_json::json!({&key:text}))[&key]
                            .clone();
                }
                if text.contains("<redacted>") || text.contains('\r') || text.contains('\n') {
                    continue;
                }
                if key == "referer" {
                    options["referrer"] = value.clone();
                    continue;
                }
                if key == "sec-fetch-mode" && matches!(text, "cors" | "same-origin" | "no-cors") {
                    options["mode"] = value.clone();
                    options["send_origin"] = serde_json::json!(text == "cors");
                }
                // These belong to the browser/session, never to a frozen recording.
                if webjit_cdp::recording::session_header(&key)
                    || key.starts_with("sec-")
                    || key.starts_with("proxy-")
                    || key.contains("cookie")
                    || key.contains("authorization")
                    || key.contains("token")
                    || key.contains("secret")
                    || matches!(
                        key.as_str(),
                        "origin"
                            | "host"
                            | "user-agent"
                            | "connection"
                            | "content-length"
                            | "accept-encoding"
                            | "referer"
                            | "upgrade-insecure-requests"
                    )
                {
                    continue;
                }
                headers.insert(key, value.clone());
            }
        }
        Ok((Value::Object(headers), options))
    }
    pub fn endpoint(&self, id: &str) -> Result<&Value, String> {
        self.endpoints
            .iter()
            .find(|e| e["id"] == id && e["generated"] == true)
            .ok_or_else(|| "unknown SDK endpoint".into())
    }
    pub fn authorize_body(&self, id: &str, body: &Value) -> Result<(), String> {
        let e = self.endpoint(id)?;
        if !e["graphql"].is_null() && e["method"] != "GET" {
            let supplied: Value = if let Some(s) = body.as_str() {
                serde_json::from_str(s).map_err(|e| e.to_string())?
            } else {
                body.clone()
            };
            let mut expected = e["graphql"].clone();
            let mut actual = supplied;
            if let Some(o) = expected.as_object_mut() {
                o.remove("variables");
            }
            if let Some(o) = actual.as_object_mut() {
                o.remove("variables");
            }
            if actual != expected {
                return Err(
                    "SDK replay rejected: GraphQL operation differs from compiled query".into(),
                );
            }
        } else if body != &e["body"] {
            return Err("SDK replay rejected: body differs from compiled request".into());
        }
        Ok(())
    }
    pub fn authorize(&self, id: &str, raw: &str, method: &str) -> Result<(), String> {
        let e = self.endpoint(id)?;
        if let Some(file) = e["_disabled_file"].as_str() {
            let failures = read_optional(Path::new(file))?;
            if let Some(reason) = failures[e["origin"].as_str().unwrap_or("")].as_str() {
                return Err(format!("SDK platform function disabled for this host: {reason}; use the page or recompile this host"));
            }
        }
        let u = url::Url::parse(raw).map_err(|e| e.to_string())?;
        let origin = u.origin().ascii_serialization();
        if !matches!(u.scheme(), "https" | "http")
            || !u.username().is_empty()
            || u.password().is_some()
            || e["origin"] != origin
            || e["method"] != method
            || !e["observed_origins"]
                .as_array()
                .is_some_and(|a| a.iter().any(|v| v == &origin))
        {
            return Err("SDK replay rejected: unobserved origin or method".into());
        }
        if (!e["graphql"].is_null() && !crate::sdk_fetch::query_safe(&e["graphql"]))
            || (e["graphql"].is_null() && method != "GET")
        {
            return Err("SDK replay rejected: only GET or GraphQL queries can replay".into());
        }
        if !e["graphql"].is_null() && method == "GET" {
            let mut actual = crate::replay::url_graphql(raw);
            let mut expected = e["graphql"].clone();
            if let Some(o) = actual.as_object_mut() {
                o.remove("variables");
            }
            if let Some(o) = expected.as_object_mut() {
                o.remove("variables");
            }
            if actual != expected {
                return Err(
                    "SDK replay rejected: GraphQL operation differs from compiled query".into(),
                );
            }
        }
        if crate::replay::denied(u.path())
            || crate::replay::denied(e["graphql"]["operationName"].as_str().unwrap_or(""))
            || crate::replay::denied(e["graphql"]["query"].as_str().unwrap_or(""))
            || u.query_pairs().any(|(key, value)| {
                crate::replay::denied(&key)
                    || matches!(key.as_ref(), "action" | "operation" | "op" | "method")
                        && crate::replay::denied(&value)
            })
        {
            return Err("SDK replay rejected: write, authentication, or telemetry route".into());
        }
        let template = e["template"]
            .as_str()
            .ok_or("missing SDK template")?
            .split('?')
            .next()
            .unwrap();
        let pattern = template
            .split('/')
            .map(|p| {
                if p.starts_with('{') && p.ends_with('}') {
                    "[^/]+".into()
                } else {
                    regex::escape(p)
                }
            })
            .collect::<Vec<_>>()
            .join("/");
        if !regex::Regex::new(&format!("^{pattern}$"))
            .map_err(|e| e.to_string())?
            .is_match(u.path())
        {
            return Err("SDK replay rejected: URL does not match endpoint".into());
        }
        Ok(())
    }
}

fn read_optional(path: &Path) -> Result<Value, String> {
    use std::io::Read;
    match std::fs::File::open(path) {
        Ok(file) => {
            let mut bytes = Vec::new();
            file.take((ATLAS_BYTES + 1) as u64)
                .read_to_end(&mut bytes)
                .map_err(|e| format!("{}: {e}", path.display()))?;
            if bytes.len() > ATLAS_BYTES {
                return Err(format!(
                    "{}: atlas metadata exceeds 8 MiB; recompile this host from fresh recordings",
                    path.display()
                ));
            }
            serde_json::from_slice(&bytes).map_err(|e| format!("{}: {e}", path.display()))
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Value::Null),
        Err(e) => Err(format!("{}: {e}", path.display())),
    }
}
fn disable_platform(path: &Path, origin: &str, reason: &str) -> Result<(), String> {
    // One file per function and origin; serialize updates within this process.
    static LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let _lock = LOCK.lock().map_err(|e| e.to_string())?;
    let mut failures = read_optional(path)?;
    if failures.is_null() {
        failures = serde_json::json!({});
    }
    failures[origin] = serde_json::json!(reason);
    let parent = path.parent().ok_or("missing disable directory")?;
    std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    let tmp = path.with_extension(format!("{}.tmp", std::process::id()));
    use std::{io::Write, os::unix::fs::OpenOptionsExt};
    let mut output = std::fs::OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .mode(0o600)
        .open(&tmp)
        .map_err(|e| e.to_string())?;
    output
        .write_all(&serde_json::to_vec_pretty(&failures).map_err(|e| e.to_string())?)
        .map_err(|e| e.to_string())?;
    output.sync_all().map_err(|e| e.to_string())?;
    std::fs::rename(tmp, path).map_err(|e| e.to_string())
}

pub fn failure_class(error: &str) -> &'static str {
    if error.contains("missing arguments") || error.contains("Invalid parameter") {
        "arguments"
    } else if error.contains("SDK HTTP") {
        "http"
    } else if error.contains("not JSON or HTML") {
        "response_format"
    } else if error.contains("origin") || error.contains("Failed to fetch") {
        "fetch_or_origin"
    } else if error.contains("Timeout") {
        "timeout"
    } else {
        "sdk_runtime"
    }
}
fn python_literal(value: &Value) -> String {
    match value {
        Value::Null => "None".into(),
        Value::Bool(true) => "True".into(),
        Value::Bool(false) => "False".into(),
        Value::Array(a) => format!(
            "[{}]",
            a.iter().map(python_literal).collect::<Vec<_>>().join(", ")
        ),
        Value::Object(o) => format!(
            "{{{}}}",
            o.iter()
                .map(|(k, v)| format!(
                    "{}: {}",
                    serde_json::to_string(k).unwrap(),
                    python_literal(v)
                ))
                .collect::<Vec<_>>()
                .join(", ")
        ),
        _ => value.to_string(),
    }
}
pub fn argument_help(e: &Value) -> String {
    format!(
        "site.{} takes {}; example: site.{}({})",
        e["function"].as_str().unwrap_or(""),
        e["signature"].as_str().unwrap_or(""),
        e["function"].as_str().unwrap_or(""),
        e["params"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|p| format!(
                "{}={}",
                p["python_name"].as_str().unwrap_or(""),
                python_literal(&p["example"])
            ))
            .collect::<Vec<_>>()
            .join(", ")
    )
}
pub fn prelude(endpoints: &[Value]) -> Result<String, String> {
    let mut source = include_str!("sdk_prelude.py").to_owned();
    source.push_str("\nclass Site:\n");
    let mut count = 0;
    for e in endpoints.iter().filter(|e| e["generated"] == true) {
        let name = e["function"].as_str().ok_or("missing SDK function")?;
        let params = e["params"].as_array().ok_or("missing SDK parameters")?;
        let names: Vec<_> = params
            .iter()
            .map(|p| p["python_name"].as_str().unwrap_or(""))
            .collect();
        if std::iter::once(name)
            .chain(names.iter().copied())
            .any(|n| n.is_empty() || !n.chars().all(|c| c.is_ascii_alphanumeric() || c == '_'))
        {
            return Err("invalid SDK identifier".into());
        }
        let defaults = names
            .iter()
            .map(|n| format!(r#", {n}="__ARG_MISSING__""#))
            .collect::<String>();
        let id = e["id"].to_string();
        source.push_str(&format!("    def {name}(self{defaults}):\n        {}\n        values = [{}]\n        _sdk_start({id}, values)\n        return _invoke(json.loads({}), values, None)\n", serde_json::to_string(e["docstring"].as_str().unwrap_or("")).unwrap(), names.join(", "), serde_json::to_string(&Value::Object(e.as_object().unwrap().iter().filter(|(k,_)| ["id","origin","template","method","params","body","graphql","response_format","observed_origins"].contains(&k.as_str())).map(|(k,v)| (k.clone(),v.clone())).collect()).to_string()).unwrap()));
        count += 1;
    }
    if count == 0 {
        source.push_str("    pass\n");
    }
    source.push_str("\nsite = Site()\n");
    Ok(source)
}

/// Recheck in the host as well as the prelude: planner code cannot forge SDK evidence.
pub fn validate(value: &Value, schema: &Value, path: &str) -> Result<(), String> {
    if let Some(options) = schema["anyOf"].as_array() {
        if options.iter().any(|s| validate(value, s, path).is_ok()) {
            return Ok(());
        }
        return Err(format!(
            "SDK schema mismatch at {path}: no matching alternative"
        ));
    }
    let actual = match value {
        Value::Null => "null",
        Value::Bool(_) => "boolean",
        Value::String(_) => "string",
        Value::Array(_) => "array",
        Value::Object(_) => "object",
        Value::Number(n) if n.is_i64() || n.is_u64() => "integer",
        Value::Number(_) => "number",
    };
    let matches = |v: &Value| v == actual || (actual == "integer" && v == "number");
    if !schema["type"].is_null()
        && !matches(&schema["type"])
        && !schema["type"]
            .as_array()
            .is_some_and(|a| a.iter().any(matches))
    {
        return Err(format!(
            "SDK schema mismatch at {path}: expected {}, got {actual}",
            schema["type"]
        ));
    }
    if let Some(obj) = value.as_object() {
        if let Some(required) = schema["required"].as_array() {
            for key in required {
                if let Some(key) = key.as_str() {
                    if !obj.contains_key(key) {
                        return Err(format!("SDK schema mismatch at {path}: missing {key}"));
                    }
                }
            }
        }
        if let Some(props) = schema["properties"].as_object() {
            for (key, s) in props {
                if let Some(v) = obj.get(key) {
                    validate(v, s, &format!("{path}.{key}"))?;
                }
            }
        }
    }
    if let Some(a) = value.as_array() {
        for (i, v) in a.iter().enumerate() {
            validate(v, &schema["items"], &format!("{path}[{i}]"))?;
        }
    }
    Ok(())
}
fn at(value: &Value, path: &Value) -> Value {
    let mut v = value;
    if let Some(parts) = path.as_array() {
        for part in parts {
            v = &v[part.as_str().unwrap_or("")];
        }
    }
    v.clone()
}
pub fn rows(endpoint: &Value, response: &Value) -> Result<Value, String> {
    if let Some(file) = endpoint["_disabled_file"].as_str() {
        if let Err(reason) = validate(response, &endpoint["response_schema"], "$") {
            disable_platform(
                Path::new(file),
                endpoint["origin"].as_str().unwrap_or(""),
                &reason,
            )?;
            return Err(serde_json::json!({"error":"schema_drift","function":endpoint["function"],"reason":reason,"disabled_for_host":endpoint["origin"],"next_step":"function disabled for this host; use the page normally to record a fresh schema"}).to_string());
        }
    }
    let value = at(response, &endpoint["row_path"]);
    let items = value.as_array().cloned().unwrap_or_else(|| vec![value]);
    Ok(Value::Array(
        items
            .iter()
            .map(|row| {
                let fields = endpoint["row_fields"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(|f| Some((f["name"].as_str()?.to_string(), at(row, &f["path"]))))
                    .collect();
                Value::Object(fields)
            })
            .collect(),
    ))
}

#[cfg(test)]
mod tests {
    #[test]
    fn replay_headers_preserve_app_values_without_session_secrets() {
        let sdk = super::Sdk {
            source: String::new(),
            endpoints: vec![serde_json::json!({
                "id":"read", "generated":true, "page_origin":"https://page.test",
                "examples":[{"url":"https://api.test/read", "headers":{
                    "Accept":"application/json", "Pelmorex-Client":"web",
                    "X-API-Key":"public-client-id", "Content-Type":"application/json",
                    "Cookie":"session=private", "Authorization":"Bearer private",
                    "X-CSRF-Token":"private", "X-Redacted":"<redacted>",
                    "Sec-Fetch-Mode":"cors", "User-Agent":"old-browser",
                    "Origin":"https://wrong.test", "Referer":"https://page.test/route"
                }}]
            })],
        };
        let (headers, options) = sdk.replay_options("read", "https://api.test/read").unwrap();
        assert_eq!(
            headers,
            serde_json::json!({"accept":"application/json", "pelmorex-client":"web", "content-type":"application/json"})
        );
        assert_eq!(options["page_origin"], "https://page.test");
        assert_eq!(options["referrer"], "https://page.test/route");
        assert_eq!(options["mode"], "cors");
        assert_eq!(options["send_origin"], true);
        assert!(options["auth_headers"]["authorization"]
            .as_str()
            .unwrap()
            .starts_with("<redacted sha256:"));
        assert!(!options.to_string().contains("Bearer private"));
    }

    #[test]
    fn atlas_origin_formats() {
        let flat = serde_json::json!([{"observed_origins":["https://api.example/x", "https://api.example", "file:///tmp/x"]}]);
        assert_eq!(super::atlas_origins(&flat), vec!["https://api.example"]);
        let wrapped = serde_json::json!({"origins":["https://site.example"], "endpoints":flat});
        assert_eq!(
            super::atlas_origins(&wrapped),
            vec!["https://api.example", "https://site.example"]
        );
    }

    use super::*;
    #[test]
    fn host_loader_and_schema_errors() {
        let root = std::env::temp_dir().join(format!("webjit-sdk-unit-{}", std::process::id()));
        let dir = root.join("example.com");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("sdk.py"), "# CPython preserved").unwrap();
        std::fs::write(
            dir.join("sdk.monty.py"),
            include_str!("../tests/fixtures/sdk.monty.py"),
        )
        .unwrap();
        std::fs::write(
            dir.join("endpoints.json"),
            include_str!("../tests/fixtures/endpoints.json"),
        )
        .unwrap();
        for url in [
            "about:blank",
            "chrome://newtab",
            "data:text/html,x",
            "not a URL",
        ] {
            assert!(Sdk::load(&root, url).unwrap().is_none());
        }
        let sdk = Sdk::load(&root, "https://example.com/path")
            .unwrap()
            .unwrap();
        assert!(sdk.source.contains("site = Site()"));
        assert!(Sdk::load(&root, "https://other.example/path")
            .unwrap()
            .is_none());
        assert!(sdk
            .authorize("e_test", "https://example.com/api/search", "GET")
            .is_ok());
        for u in [
            "https://other.example/api/search",
            "https://example.com/write",
            "https://user@example.com/api/search",
        ] {
            assert!(sdk.authorize("e_test", u, "GET").is_err());
        }
        let schema = serde_json::json!({"type":"object","required":["count"],"properties":{"count":{"type":"integer"}}});
        assert!(validate(&serde_json::json!({"count":1}), &schema, "$").is_ok());
        assert!(validate(&serde_json::json!({"count":"one"}), &schema, "$")
            .unwrap_err()
            .contains("$.count"));
        assert!(validate(&serde_json::json!({}), &schema, "$")
            .unwrap_err()
            .contains("missing count"));
        std::fs::remove_dir_all(root).unwrap();
    }
}
