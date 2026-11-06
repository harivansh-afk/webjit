//! Exploration reuses the native recorder, including its body limits and HTML lifts.
//! Preserve the Python exploration recorder's broader credential-header redaction.
use serde_json::Value;
pub fn headers(value: &Value) -> Value {
    webjit_cdp::recording::redact(value)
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
