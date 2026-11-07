//! Local, conservative replay classification. No credentials, cache, or network.
use crate::{array, generate, string, template, truth};
use anyhow::Context;
use serde_json::{json, Value};

/// Match URL/operation words, including camelCase and percent-encoded routes.
pub fn denied(text: &str) -> bool {
    webjit_program::replay::denied(text)
}

pub fn replay_reason(e: &Value) -> Option<&'static str> {
    let origins = e
        .get("observed_origins")
        .cloned()
        .unwrap_or_else(|| json!([e["page_origin"]]));
    if !array(&origins).contains(&e["origin"]) {
        return Some("unobserved origin");
    }
    if truth(&e["graphql"]) {
        if !template::gql_safe(&e["graphql"]) {
            return Some("GraphQL is not a proven query");
        }
        if array(&e["response_samples"])
            .iter()
            .all(|s| truth(&s["errors"]))
        {
            return Some("no error-free GraphQL response sample");
        }
    } else if e["method"] != "GET" {
        return Some("only GET or GraphQL queries can replay");
    }
    let route = format!(
        "{} {} {} {}",
        string(&e["origin"]),
        string(&e["template"]).split('?').next().unwrap_or(""),
        string(&e["graphql"]["operationName"]),
        string(&e["graphql"]["query"])
    );
    if denied(&route)
        || array(&e["params"]).iter().any(|p| {
            p["location"] == "query" && webjit_program::replay::denied_query(string(&p["name"]), "")
        })
        || array(&e["examples"]).iter().any(|q| {
            // Inspect actual paths too: template merging must not conceal a write route.
            url::Url::parse(string(&q["url"])).is_ok_and(|u| {
                denied(u.path())
                    || u.query_pairs()
                        .any(|(k, v)| webjit_program::replay::denied_query(&k, &v))
            })
        })
    {
        return Some("write, authentication, or telemetry route");
    }
    if !matches!(
        e["response_format"].as_str().unwrap_or("json"),
        "json" | "html-lift"
    ) {
        return Some("response is not JSON or lifted HTML");
    }
    if !truth(&e["response_samples"]) {
        return Some("no successful complete response sample");
    }
    let (_, row) = generate::row_shape(&e["response_schema"]);
    if !array(&e["response_samples"])
        .iter()
        .any(|s| s.is_object() || s.is_array())
        || !(row["type"] == "object"
            && row["properties"].as_object().is_some_and(|p| !p.is_empty())
            || !row["type"].is_null() && e["response_schema"]["type"] == "array")
    {
        return Some("no detectable row array or object payload");
    }
    None
}

pub fn label(endpoints: &mut [Value]) -> anyhow::Result<()> {
    crate::format::endpoints(endpoints, false)
        .context("label input; repair the indexed endpoint")?;
    for e in endpoints {
        let safe = replay_reason(e).is_none();
        let (_, row) = generate::row_shape(&e["response_schema"]);
        let search = array(&e["params"]).iter().any(|p| {
            matches!(
                string(&p["name"]),
                "q" | "query" | "search" | "searchTerm" | "searchQuery"
            )
        });
        let sem = if search {
            "search"
        } else if e["response_format"] == "html-lift"
            || row == e["response_schema"] && e["response_schema"]["type"] == "object"
            || string(&e["template"])
                .split('?')
                .next()
                .unwrap_or("")
                .contains('{')
        {
            "detail"
        } else {
            "list"
        };
        e["data"] = json!(safe);
        e["safe"] = json!(safe);
        e["semantics"] = json!(sem);
        for key in [
            "data_probability",
            "safe_probability",
            "semantics_probability",
            "field_labels",
        ] {
            e.as_object_mut().unwrap().shift_remove(key);
        }
        if let Some(params) = e["params"].as_array_mut() {
            for p in params {
                let name = string(&p["name"]);
                p["semantics"] = json!(match name {
                    "q" | "query" | "search" | "searchTerm" | "searchQuery" => "query",
                    "page" | "offset" | "start" => "page",
                    "size" | "limit" | "per_page" | "pageSize" => "size",
                    "cursor" | "after" | "before" | "next" => "token",
                    "sort" | "orderBy" => "sort",
                    "id" => "id",
                    _ if p["location"] == "path" => "id",
                    _ => "other",
                });
                p.as_object_mut().unwrap().shift_remove("probability");
            }
        }
    }
    Ok(())
}
