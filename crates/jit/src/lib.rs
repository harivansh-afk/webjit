//! Recording compiler. Atlas identities and JSON schemas retain the original ABI.
pub mod schema;
pub mod ssr;
pub mod template;

use serde_json::Value;
pub(crate) fn string(v: &Value) -> &str {
    v.as_str().unwrap_or("")
}
pub(crate) fn array(v: &Value) -> &[Value] {
    v.as_array().map(Vec::as_slice).unwrap_or(&[])
}
pub(crate) fn truth(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::String(s) => !s.is_empty(),
        Value::Array(a) => !a.is_empty(),
        Value::Object(o) => !o.is_empty(),
        _ => true,
    }
}
/// Python json.dumps defaults, used in existing identities and evidence hashes.
pub fn python_json(v: &Value) -> String {
    json_text(v, true)
}
pub fn json_text(v: &Value, ascii: bool) -> String {
    match v {
        Value::Array(a) => format!(
            "[{}]",
            a.iter()
                .map(|v| json_text(v, ascii))
                .collect::<Vec<_>>()
                .join(", ")
        ),
        Value::Object(o) => format!(
            "{{{}}}",
            o.iter()
                .map(|(k, v)| format!(
                    "{}: {}",
                    json_text(&Value::String(k.clone()), ascii),
                    json_text(v, ascii)
                ))
                .collect::<Vec<_>>()
                .join(", ")
        ),
        Value::String(s) => {
            let encoded = serde_json::to_string(s).unwrap();
            if !ascii {
                return encoded;
            }
            let mut out = String::new();
            for c in encoded.chars() {
                if c.is_ascii() {
                    out.push(c)
                } else {
                    let mut buf = [0; 2];
                    for u in c.encode_utf16(&mut buf) {
                        out.push_str(&format!(r"\u{u:04x}"));
                    }
                }
            }
            out
        }
        _ => v.to_string(),
    }
}
pub fn sorted_json(v: &Value) -> String {
    let mut v = v.clone();
    v.sort_all_objects();
    python_json(&v)
}
pub mod explore;
pub mod generate;
pub mod ingest;
pub mod label;
pub mod naming;
pub mod pagination;
pub fn site_host(site: &str) -> anyhow::Result<String> {
    let u = url::Url::parse(site)?;
    anyhow::ensure!(
        matches!(u.scheme(), "http" | "https"),
        "site must be an HTTP(S) URL"
    );
    Ok(u.host_str()
        .ok_or_else(|| anyhow::anyhow!("missing host"))?
        .to_owned())
}
pub fn site_origin(site: &str) -> anyhow::Result<String> {
    site_host(site)?;
    Ok(url::Url::parse(site)?.origin().ascii_serialization())
}
// Most patterns are reused per endpoint/row. Cache compilation across the pipeline.
fn regex(pattern: &str) -> Result<regex::Regex, regex::Error> {
    static CACHE: std::sync::LazyLock<
        std::sync::Mutex<std::collections::HashMap<String, regex::Regex>>,
    > = std::sync::LazyLock::new(Default::default);
    let mut cache = CACHE.lock().unwrap();
    if let Some(re) = cache.get(pattern) {
        return Ok(re.clone());
    }
    let re = regex::Regex::new(pattern)?;
    cache.insert(pattern.into(), re.clone());
    Ok(re)
}
pub mod collect;

mod inline;
pub mod platform;
pub use inline::{
    brief_section, brief_section_at, inline_functions, inline_functions_at, prefetch_section,
    FunctionBrief,
};
