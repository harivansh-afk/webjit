//! Shared mechanical safety checks for atlas compilation and execution.
use graphql_parser::query::{parse_query, Definition, OperationDefinition};
use serde_json::Value;
fn string(v: &Value) -> &str {
    v.as_str().unwrap_or("")
}
fn words(text: &str) -> Vec<String> {
    static CAMEL: std::sync::LazyLock<regex::Regex> =
        std::sync::LazyLock::new(|| regex::Regex::new(r"([a-z0-9])([A-Z])").unwrap());
    static WORD: std::sync::LazyLock<regex::Regex> =
        std::sync::LazyLock::new(|| regex::Regex::new(r"[A-Za-z0-9]+").unwrap());
    WORD.find_iter(&CAMEL.replace_all(text, "$1 $2"))
        .map(|m| m.as_str().to_lowercase())
        .collect()
}
pub fn denied(text: &str) -> bool {
    let decoded = percent_encoding::percent_decode_str(text).decode_utf8_lossy();
    words(&decoded).iter().any(|word| {
        let word = word.trim_end_matches('s');
        matches!(
            word,
            "auth"
                | "authentication"
                | "authorize"
                | "authorization"
                | "oauth"
                | "account"
                | "login"
                | "logout"
                | "signin"
                | "signout"
                | "signup"
                | "register"
                | "password"
                | "session"
                | "token"
                | "credential"
                | "cart"
                | "checkout"
                | "payment"
                | "pay"
                | "purchase"
                | "buy"
                | "order"
                | "subscribe"
                | "subscription"
                | "unsubscribe"
                | "billing"
                | "delete"
                | "remove"
                | "erase"
                | "create"
                | "update"
                | "edit"
                | "insert"
                | "save"
                | "set"
                | "add"
                | "write"
                | "upload"
                | "submit"
                | "reset"
                | "revoke"
                | "destroy"
                | "enable"
                | "disable"
                | "invite"
                | "accept"
                | "approve"
                | "reject"
                | "activate"
                | "deactivate"
                | "change"
                | "sign"
                | "unfollow"
                | "unlike"
                | "send"
                | "post"
                | "put"
                | "patch"
                | "cancel"
                | "confirm"
                | "reserve"
                | "follow"
                | "favorite"
                | "wishlist"
                | "like"
                | "vote"
                | "donate"
                | "telemetry"
                | "analytic"
                | "beacon"
                | "tracking"
                | "track"
                | "collect"
                | "event"
                | "metric"
                | "advert"
                | "advertising"
                | "ad"
                | "doubleclick"
                | "pixel"
                | "impression"
                | "log"
        )
    })
}

/// `order` is a sorting query key, while /orders and action=order remain unsafe.
pub fn denied_query(key: &str, value: &str) -> bool {
    (key != "order" && denied(key))
        || matches!(key, "action" | "operation" | "op" | "method" | "order") && denied(value)
}

pub fn gql_safe(body: &Value) -> bool {
    let Ok(doc) = parse_query::<String>(string(&body["query"])) else {
        return false;
    };
    let ops: Vec<_> = doc
        .definitions
        .iter()
        .filter_map(|d| {
            if let Definition::Operation(o) = d {
                Some(o)
            } else {
                None
            }
        })
        .collect();
    let name = body["operationName"].as_str();
    let selected: Vec<_> = ops
        .iter()
        .filter(|o| {
            name.is_none_or(|name| match o {
                OperationDefinition::Query(q) => q.name.as_deref() == Some(name),
                OperationDefinition::Mutation(q) => q.name.as_deref() == Some(name),
                OperationDefinition::Subscription(q) => q.name.as_deref() == Some(name),
                _ => false,
            })
        })
        .collect();
    selected.len() == 1
        && matches!(
            selected[0],
            OperationDefinition::Query(_) | OperationDefinition::SelectionSet(_)
        )
}

/// GraphQL GET transports carry the operation in the URL instead of a body.
pub fn url_graphql(raw: &str) -> Value {
    let Ok(url) = url::Url::parse(raw) else {
        return Value::Null;
    };
    let pairs = url
        .query_pairs()
        .collect::<std::collections::BTreeMap<_, _>>();
    let query = pairs.get("query").map(|s| s.trim()).unwrap_or("");
    if !url.path().to_lowercase().contains("graphql") && parse_query::<String>(query).is_err() {
        return Value::Null;
    }
    if !pairs.contains_key("query") && !pairs.contains_key("operationName") {
        return Value::Null;
    }
    let mut graph = serde_json::json!({});
    for key in ["query", "operationName", "variables", "extensions"] {
        if let Some(v) = pairs.get(key) {
            graph[key] = if matches!(key, "variables" | "extensions") {
                serde_json::from_str(v).unwrap_or(Value::Null)
            } else {
                Value::String(v.to_string())
            };
        }
    }
    graph
}
