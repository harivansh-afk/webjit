//! SDK write policy around CDP's canonical process HTTP engine.
use reqwest::Url;
use serde_json::{json, Value};
use std::collections::HashMap;
pub use webjit_cdp::transport::{Session, BODY_LIMIT, REDIRECT_LIMIT};
use webjit_cdp::Page;
pub fn query_safe(graph: &Value) -> bool {
    use sha2::{Digest, Sha256};
    crate::replay::gql_safe(graph)
        && graph["extensions"]["persistedQuery"]["sha256Hash"]
            .as_str()
            .is_none_or(|hash| {
                graph["query"]
                    .as_str()
                    .is_some_and(|q| format!("{:x}", Sha256::digest(q.as_bytes())) == hash)
            })
}
pub fn url_graphql(raw: &str) -> Value {
    let graph = crate::replay::url_graphql(raw);
    if !graph.is_null() {
        return graph;
    }
    let Ok(url) = Url::parse(raw) else {
        return Value::Null;
    };
    let pairs: HashMap<_, _> = url.query_pairs().collect();
    if !pairs.contains_key("extensions") {
        return Value::Null;
    }
    let mut graph = json!({});
    for name in ["query", "operationName", "variables", "extensions"] {
        if let Some(v) = pairs.get(name) {
            graph[name] = if matches!(name, "variables" | "extensions") {
                serde_json::from_str(v).unwrap_or(Value::Null)
            } else {
                json!(v)
            };
        }
    }
    graph
}

/// Persisted hashes with no parsed operation are unproven, so require write permission.
/// A hash plus a query is checked against the actual operation, never its name.
pub fn is_write(url: &str, method: &str, body: &Value) -> bool {
    let body = body
        .as_str()
        .and_then(|s| serde_json::from_str::<Value>(s).ok())
        .unwrap_or_else(|| body.clone());
    let graph = if body.is_object()
        && (body.get("query").is_some()
            || body.get("extensions").is_some()
            || body.get("operationName").is_some())
    {
        body
    } else {
        url_graphql(url)
    };
    if !graph.is_null() {
        return !query_safe(&graph);
    }
    !matches!(method.to_ascii_uppercase().as_str(), "GET" | "HEAD")
}
/// A per-run guard. Record before sending: even a timed-out write may have committed.
pub fn guard_write(
    seen: &mut HashMap<String, String>,
    url: &str,
    method: &str,
    body: &Value,
    allow: bool,
    again: bool,
) -> Result<bool, String> {
    use sha2::{Digest, Sha256};
    let write = is_write(url, method, body);
    if !write {
        return Ok(false);
    }
    if !allow {
        return Err(
            "fetch requires allow_write=True for writes or unproven GraphQL operations".into(),
        );
    }
    let mut canonical = body
        .as_str()
        .and_then(|s| serde_json::from_str::<Value>(s).ok())
        .unwrap_or_else(|| body.clone());
    canonical.sort_all_objects();
    let mut normalized = Url::parse(url)
        .map_err(|e| format!("invalid write URL: {e}; use a complete HTTP(S) URL"))?;
    normalized.set_fragment(None);
    let key = format!(
        "_webjit_write_{:x}",
        Sha256::digest(
            format!("{} {normalized} {canonical}", method.to_ascii_uppercase()).as_bytes()
        )
    );
    if seen.insert(key, "attempted".into()).is_some() && !again {
        return Err("identical write already attempted in this program run; inspect the result, or pass again=True explicitly".into());
    }
    Ok(true)
}
/// Resolve the URL before classifying GraphQL writes, including relative URLs.
#[allow(clippy::too_many_arguments)]
pub async fn execute(
    session: &impl Session,
    url: &str,
    method: &str,
    body: Value,
    headers: Value,
    allow_write: bool,
    allowed: Vec<String>,
    options: Value,
) -> Result<Value, String> {
    webjit_cdp::transport::execute(
        session,
        url,
        method,
        body,
        headers,
        |url, method, body| {
            let write = is_write(url, method, body);
            if write && !allow_write {
                return Err(
                    "fetch requires allow_write=True for writes or unproven GraphQL operations"
                        .into(),
                );
            }
            Ok(write)
        },
        allowed,
        options,
    )
    .await
}
#[allow(clippy::too_many_arguments)]
pub async fn fetch(
    page: &Page,
    url: &str,
    method: &str,
    body: Value,
    headers: Value,
    allow_write: bool,
    allowed: Vec<String>,
    options: Value,
) -> Result<Value, String> {
    let result = execute(
        page,
        url,
        method,
        body.clone(),
        headers,
        allow_write,
        allowed,
        options,
    )
    .await?;
    webjit_cdp::transport::record_response(page, url, method, &body, &result).await?;
    Ok(result)
}
#[cfg(test)]
#[path = "sdk_fetch_tests.rs"]
mod tests;
