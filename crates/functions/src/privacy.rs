//! Same publication boundary as JIT slice 3: credential shapes, not general PII.
use serde_json::{json, Value};
use webjit_core::url::Url;
pub(crate) fn credential(key: &str) -> bool {
    let key: String = key
        .chars()
        .filter(char::is_ascii_alphanumeric)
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
    .any(|s| key.contains(s))
}
fn secret(s: &str) -> bool {
    let lower = s.to_ascii_lowercase();
    lower.starts_with("bearer ")
        || lower.starts_with("basic ")
        || s.starts_with("sk-")
        || s.starts_with("ghp_")
        || s.starts_with("github_pat_")
        || s.starts_with("eyJ") && s.split('.').count() == 3
}
fn placeholder(v: &Value) -> Value {
    match v {
        Value::Bool(_) => json!(false),
        Value::Number(_) => json!(0),
        Value::Null => Value::Null,
        Value::Array(a) => a.iter().map(placeholder).collect(),
        Value::Object(o) => {
            Value::Object(o.iter().map(|(k, v)| (k.clone(), placeholder(v))).collect())
        }
        _ => json!("[redacted]"),
    }
}
pub(crate) fn scrub_named(name: &str, value: &mut Value) {
    if credential(name) {
        *value = placeholder(value);
    } else {
        scrub(value);
    }
}
pub(crate) fn scrub(value: &mut Value) {
    match value {
        Value::Object(o) => {
            let named = ["name", "target", "field"]
                .iter()
                .any(|key| o.get(*key).and_then(Value::as_str).is_some_and(credential));
            if o.get("kind").and_then(Value::as_str) == Some("js") {
                if let Some(target) = o.get_mut("target") {
                    *target = json!("[redacted]");
                }
            }
            for (key, v) in o {
                if key == "headers" {
                    *v = webjit_cdp::recording::redact(v);
                } else if key == "response_schema" {
                    scrub_schema(v);
                } else if key == "template" {
                    if let Some(s) = v.as_str() {
                        *v = json!(route(s));
                    }
                } else if credential(key)
                    || named && matches!(key.as_str(), "value" | "text" | "example" | "default")
                {
                    *v = placeholder(v);
                } else {
                    scrub(v);
                }
            }
        }
        Value::Array(a) => {
            for v in a {
                scrub(v);
            }
        }
        Value::String(s) => {
            if secret(s) {
                *s = "[redacted]".into();
            } else if let Ok(mut decoded) = serde_json::from_str::<Value>(s) {
                if decoded.is_object() || decoded.is_array() {
                    scrub(&mut decoded);
                    *s = decoded.to_string();
                }
            } else if let Ok(mut u) = Url::parse(s) {
                if matches!(u.scheme(), "http" | "https") {
                    let _ = u.set_username("");
                    let _ = u.set_password(None);
                    u.set_fragment(None);
                    let path = route(u.path());
                    u.set_path(&path);
                    let pairs = u
                        .query_pairs()
                        .map(|(k, v)| (k.to_string(), v.to_string()))
                        .collect::<Vec<_>>();
                    if u.query().is_some() {
                        let mut q = u.query_pairs_mut();
                        q.clear();
                        for (k, v) in pairs {
                            q.append_pair(
                                &k,
                                if credential(&k) || secret(&v) {
                                    "[redacted]"
                                } else {
                                    &v
                                },
                            );
                        }
                    }
                    *s = u.into();
                }
            } else if s.contains('=') {
                // Parse form bodies via URL query parsing without a separate encoder.
                if let Ok(mut u) = Url::parse(&format!("https://redact.invalid/?{s}")) {
                    let pairs = u
                        .query_pairs()
                        .map(|(k, v)| (k.to_string(), v.to_string()))
                        .collect::<Vec<_>>();
                    if pairs.iter().any(|(k, v)| credential(k) || secret(v)) {
                        {
                            let mut q = u.query_pairs_mut();
                            q.clear();
                            for (k, v) in pairs {
                                q.append_pair(
                                    &k,
                                    if credential(&k) || secret(&v) {
                                        "[redacted]"
                                    } else {
                                        &v
                                    },
                                );
                            }
                        }
                        *s = u.query().unwrap_or_default().into();
                    }
                }
            }
        }
        _ => {}
    }
}

fn route(raw: &str) -> String {
    let mut previous = false;
    raw.split('/')
        .map(|part| {
            let hide = previous || secret(part);
            previous = credential(part);
            if hide && !part.starts_with('{') {
                "[redacted]"
            } else {
                part
            }
        })
        .collect::<Vec<_>>()
        .join("/")
}
fn scrub_schema(schema: &mut Value) {
    if let Value::Object(o) = schema {
        for key in [
            "example",
            "examples",
            "default",
            "enum",
            "const",
            "description",
        ] {
            o.shift_remove(key);
        }
        if let Some(props) = o.get_mut("properties").and_then(Value::as_object_mut) {
            for child in props.values_mut() {
                scrub_schema(child);
            }
        }
        if let Some(items) = o.get_mut("items") {
            scrub_schema(items);
        }
        for key in ["anyOf", "oneOf", "allOf"] {
            if let Some(choices) = o.get_mut(key).and_then(Value::as_array_mut) {
                for child in choices {
                    scrub_schema(child);
                }
            }
        }
    }
}
