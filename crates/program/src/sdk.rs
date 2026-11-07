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
mod authorize;
mod catalog;
mod fingerprint;
mod prelude;
mod schema;
pub use catalog::lock_disable_marker;
pub use fingerprint::fingerprint;
pub use prelude::{argument_help, prelude};
pub use schema::{rows, validate};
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
/// Bind values once with location-aware encoding. No replacement in operation text.
pub fn request(
    endpoint: &Value,
    args: &std::collections::BTreeMap<String, Value>,
) -> Result<(String, String, Value), String> {
    let mut path = endpoint["template"]
        .as_str()
        .ok_or("endpoint lacks template")?
        .split('?')
        .next()
        .unwrap()
        .to_owned();
    let mut pairs = Vec::new();
    let mut graph = endpoint["graphql"].clone();
    let mut body = endpoint["body"].clone();
    for p in endpoint["params"]
        .as_array()
        .ok_or("endpoint lacks params")?
    {
        let name = p["name"].as_str().ok_or("endpoint parameter lacks name")?;
        let python_name = p["python_name"].as_str().unwrap_or(name);
        let value = args
            .get(python_name)
            .or_else(|| args.get(name))
            .ok_or_else(|| format!("missing endpoint parameter {python_name}"))?;
        let text = |v: &Value| {
            v.as_str()
                .map(str::to_owned)
                .unwrap_or_else(|| v.to_string())
        };
        match p["location"].as_str() {
            Some("path") => {
                let value = text(value);
                if matches!(value.as_str(), "." | "..") {
                    return Err("dot path segment refused; supply an item id".into());
                }
                let encoded = percent_encoding::utf8_percent_encode(
                    &value,
                    percent_encoding::NON_ALPHANUMERIC,
                )
                .to_string();
                path = path.replace(&format!("{{{name}}}"), &encoded);
            }
            Some("query") => {
                for value in value
                    .as_array()
                    .map(Vec::as_slice)
                    .unwrap_or_else(|| std::slice::from_ref(value))
                {
                    pairs.push((name.to_owned(), text(value)));
                }
            }
            Some("body") if graph.is_object() => {
                if !graph["variables"].is_object() {
                    graph["variables"] = serde_json::json!({});
                }
                graph["variables"][name] = value.clone();
            }
            _ => {
                return Err(
                    "unsupported endpoint parameter location; recompile its recording".into(),
                )
            }
        }
    }
    let method = endpoint["method"]
        .as_str()
        .ok_or("endpoint lacks method")?
        .to_string();
    if !graph.is_null() {
        if method == "GET" {
            for (name, value) in graph.as_object().ok_or("invalid GraphQL descriptor")? {
                pairs.push((
                    name.clone(),
                    value
                        .as_str()
                        .map(str::to_owned)
                        .unwrap_or_else(|| value.to_string()),
                ));
            }
            body = Value::Null;
        } else {
            body = graph;
        }
    }
    let origin = endpoint["origin"].as_str().ok_or("endpoint lacks origin")?;
    let mut url = url::Url::parse(&format!("{origin}{path}")).map_err(|e| e.to_string())?;
    if !pairs.is_empty() {
        url.query_pairs_mut().extend_pairs(pairs);
    }
    Ok((url.to_string(), method, body))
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
        let root = std::env::temp_dir().join(format!(
            "webjit-sdk-unit-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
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
