//! Exploration reuses the native recorder, including its body limits and HTML lifts.
//! Preserve the Python exploration recorder's broader credential-header redaction.
use serde_json::{json, Value};
pub fn headers(value: &Value) -> Value {
    let mut out = value.as_object().cloned().unwrap_or_default();
    for (name, value) in &mut out {
        let key = name.to_lowercase();
        if ["cookie", "authorization", "token", "api-key", "secret"]
            .iter()
            .any(|part| key.contains(part))
        {
            *value = json!("<redacted>");
        }
    }
    Value::Object(out)
}
pub fn records(conn: &webjit_cdp::Connection) -> Vec<Value> {
    let mut rows = conn.recording.lock().unwrap().rows.clone();
    for row in &mut rows {
        for part in ["request", "response"] {
            row[part]["headers"] = headers(&row[part]["headers"]);
        }
    }
    rows
}
