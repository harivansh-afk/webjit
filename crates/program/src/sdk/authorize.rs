use super::catalog::read_disabled;
use super::*;
impl Sdk {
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
            .ok_or_else(|| format!("unknown SDK endpoint {id}; look at the current page and use an advertised site function"))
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
            let failures = read_disabled(Path::new(file))?;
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
