//! Publication policy: raw recordings are private, bounded retry input. Published
//! contracts redact credential-shaped keys/values; this is not general PII removal.
use serde_json::{json, Value};
pub(crate) fn credential(key: &str) -> bool {
    let key: String = key
        .chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect();
    [
        "password",
        "passwd",
        "secret",
        "token",
        "credential",
        "authorization",
        "cookie",
        "apikey",
        "sessionid",
        "csrf",
        "xsrf",
    ]
    .iter()
    .any(|word| key.contains(word))
}
fn secret(value: &str) -> bool {
    let lower = value.to_ascii_lowercase();
    lower.starts_with("bearer ")
        || lower.starts_with("basic ")
        || value.starts_with("sk-")
        || value.starts_with("ghp_")
        || value.starts_with("github_pat_")
        || (value.starts_with("eyJ") && value.split('.').count() == 3)
}
fn placeholder(value: &Value) -> Value {
    match value {
        Value::Bool(_) => json!(false),
        Value::Number(_) => json!(0),
        Value::Array(a) => json!(a.iter().map(placeholder).collect::<Vec<_>>()),
        Value::Object(o) => {
            Value::Object(o.iter().map(|(k, v)| (k.clone(), placeholder(v))).collect())
        }
        Value::Null => Value::Null,
        _ => json!("[redacted]"),
    }
}
fn url(raw: &str) -> Option<String> {
    let mut u = url::Url::parse(raw).ok()?;
    if !matches!(u.scheme(), "http" | "https") {
        return None;
    }
    let _ = u.set_username("");
    let _ = u.set_password(None);
    u.set_fragment(None);
    let path = route(u.path());
    u.set_path(&path);
    if u.query().is_some() {
        let pairs: Vec<_> = u
            .query_pairs()
            .map(|(k, v)| (k.into_owned(), v.into_owned()))
            .collect();
        let mut query = u.query_pairs_mut();
        query.clear();
        for (k, v) in pairs {
            query.append_pair(
                &k,
                if credential(&k) || secret(&v) {
                    "[redacted]"
                } else {
                    &v
                },
            );
        }
    }
    Some(u.into())
}
pub(crate) fn scrub(value: &mut Value) {
    match value {
        Value::Object(object) => {
            let named_credential = ["name", "target", "field"].iter().any(|key| {
                object
                    .get(*key)
                    .and_then(Value::as_str)
                    .is_some_and(credential)
            });
            if object.get("kind").and_then(Value::as_str) == Some("js") {
                if let Some(target) = object.get_mut("target") {
                    *target = json!("[redacted]");
                }
            }
            for (key, v) in object {
                if key == "response_schema" {
                    scrub_schema(v);
                } else if key == "template" {
                    if let Some(s) = v.as_str() {
                        *v = json!(route(s));
                    }
                } else if key == "headers" {
                    *v = webjit_cdp::recording::redact(v);
                } else if credential(key)
                    || named_credential && matches!(key.as_str(), "value" | "text" | "example")
                {
                    *v = placeholder(v);
                } else {
                    scrub(v);
                }
            }
        }
        Value::Array(array) => {
            for value in array {
                scrub(value);
            }
        }
        Value::String(s) => {
            if secret(s) {
                *s = "[redacted]".into();
            } else if let Ok(mut decoded) = serde_json::from_str::<Value>(s) {
                if decoded.is_array() || decoded.is_object() {
                    let before = decoded.clone();
                    scrub(&mut decoded);
                    if decoded != before {
                        *s = crate::python_json(&decoded);
                    }
                }
            } else if s.starts_with("http://") || s.starts_with("https://") {
                if let Some(clean) = url(s) {
                    // Preserve byte identity of ordinary examples (URL encoding can differ).
                    let parsed = url::Url::parse(s).unwrap();
                    if route(parsed.path()) != parsed.path()
                        || !parsed.username().is_empty()
                        || parsed.password().is_some()
                        || parsed.fragment().is_some()
                        || parsed
                            .query_pairs()
                            .any(|(k, v)| credential(&k) || secret(&v))
                    {
                        *s = clean;
                    }
                }
            } else if s.contains('=') {
                let pairs: Vec<_> = url::form_urlencoded::parse(s.as_bytes())
                    .into_owned()
                    .collect();
                if pairs.iter().any(|(k, _)| credential(k)) {
                    let mut encoded = url::form_urlencoded::Serializer::new(String::new());
                    for (k, v) in pairs {
                        encoded.append_pair(
                            &k,
                            if credential(&k) || secret(&v) {
                                "[redacted]"
                            } else {
                                &v
                            },
                        );
                    }
                    *s = encoded.finish();
                }
            }
        }
        _ => {}
    }
}
fn route(raw: &str) -> String {
    let mut previous = false;
    raw.split('/')
        .map(|segment| {
            let sensitive = previous || secret(segment);
            previous = credential(segment);
            if sensitive && !segment.starts_with('{') {
                "[redacted]"
            } else {
                segment
            }
        })
        .collect::<Vec<_>>()
        .join("/")
}
pub(crate) fn endpoint(e: &mut Value) {
    scrub(e);
    if let Some(params) = e["params"].as_array_mut() {
        for p in params {
            if credential(crate::string(&p["name"])) {
                p["example"] = placeholder(&p["example"]);
            }
        }
    }
    // Recomputed from sanitized material; legacy generated prose may contain secrets.
    if let Some(object) = e.as_object_mut() {
        object.shift_remove("docstring");
    }
}

fn scrub_schema(value: &mut Value) {
    if let Some(object) = value.as_object_mut() {
        // Visit schema nodes, not property-name maps: fields named description,
        // default or token remain part of the response ABI.
        for key in [
            "example",
            "examples",
            "default",
            "enum",
            "const",
            "description",
        ] {
            object.shift_remove(key);
        }
        if let Some(properties) = object.get_mut("properties").and_then(Value::as_object_mut) {
            for schema in properties.values_mut() {
                scrub_schema(schema);
            }
        }
        if let Some(schema) = object.get_mut("items") {
            scrub_schema(schema);
        }
        for key in ["anyOf", "allOf", "oneOf"] {
            if let Some(choices) = object.get_mut(key).and_then(Value::as_array_mut) {
                for schema in choices {
                    scrub_schema(schema);
                }
            }
        }
    }
}
