//! Local per-host SDK metadata. Loading never executes CPython or contacts a model.
use serde_json::Value;
use std::path::Path;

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
impl Sdk {
    pub fn load(root: &Path, url: &str) -> Result<Option<Self>, String> {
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
        if !dir.join("sdk.py").is_file() {
            return Ok(None);
        }
        // Bind the recorded metadata to the runtime ABI without rewriting the frozen atlas.
        // Pass-three sdk_monty.py contains CPython-only pagination generators.
        if !dir.join("sdk_monty.py").exists() && !dir.join("sdk.monty.py").exists() {
            return Err(format!("SDK {host}: missing Monty target"));
        }
        let metadata: Value = serde_json::from_str(
            &std::fs::read_to_string(dir.join("endpoints.json")).map_err(|e| e.to_string())?,
        )
        .map_err(|e| e.to_string())?;
        let mut endpoints = metadata
            .as_array()
            .or_else(|| metadata["endpoints"].as_array())
            .ok_or("atlas endpoints must be an array")?
            .clone();
        let origins = atlas_origins(&metadata);
        for e in &mut endpoints {
            e["observed_origins"] = serde_json::json!(origins);
        }
        if let Ok(recording) = std::fs::read_to_string(dir.join("answerability.json")) {
            let recording: Value = serde_json::from_str(&recording).map_err(|e| e.to_string())?;
            for e in &mut endpoints {
                if let Some(c) = recording["candidates"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .find(|c| {
                        c["function"] == e["answerable"]["function"]
                            && c["args"] == e["answerable"]["args"]
                            && c["replayed"] == true
                    })
                {
                    e["recorded_first_row"] = c["rows"][0].clone();
                }
            }
        }
        let source = prelude(&endpoints)?;
        Ok(Some(Self { source, endpoints }))
    }
    pub fn from_user_dir(url: &str) -> Result<Option<Self>, String> {
        if std::env::var("WEBJIT_SDK").as_deref() == Ok("0") {
            return Ok(None);
        }
        let home = std::env::var("HOME").map_err(|e| e.to_string())?;
        let root = std::env::var("WEBJIT_ATLAS_DIR")
            .map(std::path::PathBuf::from)
            .unwrap_or_else(|_| Path::new(&home).join(".local/share/webjit/atlas"));
        Self::load(&root, url)
    }
    pub fn functions(&self) -> Vec<(String, String)> {
        self.endpoints
            .iter()
            .filter(|e| e["generated"] == true)
            .filter_map(|e| {
                Some((
                    e["function"].as_str()?.into(),
                    format!(
                        "{} -> list[dict]; {}; {}; {}",
                        e["signature"].as_str()?.split(" -> ").next()?,
                        e["semantics"].as_str().unwrap_or("data"),
                        e["template"].as_str()?,
                        e["params"]
                            .as_array()
                            .into_iter()
                            .flatten()
                            .map(|p| format!(
                                "{}: {}; example {}",
                                p["python_name"].as_str().unwrap_or(""),
                                p["semantics"].as_str().unwrap_or(""),
                                p["example"]
                            ))
                            .collect::<Vec<_>>()
                            .join("; ")
                    ),
                ))
            })
            .collect()
    }
    pub fn examples(&self, preferred: Option<&str>) -> String {
        let mut examples: Vec<_> = self
            .endpoints
            .iter()
            .filter(|e| {
                e["generated"] == true
                    && e["answerable"]["p"].as_f64().unwrap_or(0.0) >= 0.9
                    && e["answerable"]["function"] == e["function"]
                    && !e["recorded_first_row"].is_null()
            })
            .collect();
        examples.sort_by_key(|e| e["function"].as_str() != preferred);
        examples
            .iter()
            .map(|e| {
                let args = e["params"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .zip(e["answerable"]["args"].as_array().into_iter().flatten())
                    .map(|(p, v)| {
                        format!(
                            "{}={}",
                            p["python_name"].as_str().unwrap_or(""),
                            python_literal(v)
                        )
                    })
                    .collect::<Vec<_>>()
                    .join(", ");
                format!(
                    "example: rows = site.{}({args})  # recording -> [{}]",
                    e["function"].as_str().unwrap_or(""),
                    e["recorded_first_row"]
                )
            })
            .collect::<Vec<_>>()
            .join("\n")
            .chars()
            .take(400)
            .collect()
    }
    /// Origin policy is independent of whether SDK execution is enabled.
    pub fn origins_from_user_dir(url: &str) -> Vec<String> {
        let Ok(url) = url::Url::parse(url) else {
            return vec![];
        };
        let Some(host) = url.host_str() else {
            return vec![];
        };
        let root = std::env::var("WEBJIT_ATLAS_DIR")
            .map(std::path::PathBuf::from)
            .unwrap_or_else(|_| {
                Path::new(&std::env::var("HOME").unwrap_or_default()).join(".local/share/webjit/atlas")
            });
        std::fs::read_to_string(root.join(host).join("endpoints.json"))
            .ok()
            .and_then(|s| serde_json::from_str::<Value>(&s).ok())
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
                let Some(text) = value.as_str() else { continue };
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
                if key.starts_with("sec-")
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
        if !e["graphql"].is_null() {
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
        if !matches!(method, "GET" | "HEAD")
            && e["graphql"].is_null()
            && !(e["safe"] == true && e["safe_probability"].as_f64().unwrap_or(0.0) > 0.9)
        {
            return Err("SDK replay rejected: unsafe method".into());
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
            .map(|n| format!(r#", {n}="__WEBJIT_MISSING__""#))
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
            serde_json::json!({"accept":"application/json", "pelmorex-client":"web", "x-api-key":"public-client-id", "content-type":"application/json"})
        );
        assert_eq!(
            options,
            serde_json::json!({"page_origin":"https://page.test", "mode":"cors", "referrer":"https://page.test/route", "send_origin":true})
        );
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
    fn worked_examples_use_recording_arguments_and_threshold() {
        let mut e = serde_json::json!({"generated":true,"function":"search_titles","params":[{"python_name":"q"}],"answerable":{"function":"search_titles","args":["Heat 1995"],"p":0.9},"recorded_first_row":{"title":"Heat","year":"1995"}});
        let mut sdk = Sdk {
            source: String::new(),
            endpoints: vec![e.clone()],
        };
        let text = sdk.examples(None);
        assert!(text.contains("site.search_titles(q=\"Heat 1995\")"));
        assert!(text.contains("1995") && text.contains("recording"));
        e["recorded_first_row"]["title"] = serde_json::json!("猫".repeat(800));
        sdk.endpoints = vec![e];
        assert!(sdk.examples(None).chars().count() <= 400);
        sdk.endpoints[0]["answerable"]["p"] = serde_json::json!(0.89);
        assert!(sdk.examples(None).is_empty());
    }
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
