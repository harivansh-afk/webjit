//! Agent-facing page brief and data discovery. No extra browser navigation or sleeps.
use serde_json::Value;
use webjit_core::Surface;

pub async fn page(surface: &crate::surface::ChromeSurface) -> anyhow::Result<String> {
    let tree = surface.tree().await?;
    let compact = webjit_lift::compact(&tree, 1500, false);
    let mut text = format!(
        "url: {}\ntitle: {}\n{}",
        tree.url,
        tree.title,
        compact
            .lines()
            .filter(|l| !l.starts_with("url ") && !l.starts_with("title "))
            .collect::<Vec<_>>()
            .join("\n")
    );
    if !text.lines().any(|line| line.starts_with("structure:")) {
        let prefix = format!("url: {}\ntitle: {}\n", tree.url, tree.title);
        text = text.replacen(&prefix, &format!("{prefix}structure: document\n"), 1);
    }
    text.push_str("\ndata:");
    let requests = surface.requests(None).await?;
    let current_page = {
        let recording = surface.page.conn.recording.lock().unwrap();
        recording
            .rows
            .iter()
            .filter(|row| row["session"] == surface.page.session)
            .map(|row| {
                row["page_url"]
                    .as_str()
                    .is_some_and(|u| u.split('#').next() == tree.url.split('#').next())
            })
            .collect::<Vec<_>>()
    };
    let requests = Value::Array(
        requests
            .as_array()
            .into_iter()
            .flatten()
            .zip(current_page)
            .filter(|(_, current)| *current)
            .map(|(request, _)| request.clone())
            .collect(),
    );
    let data = data_summary(&requests);
    text.push_str(if data.is_empty() { " none" } else { "\n" });
    text.push_str(&data);
    text.push_str("\nsdk:");
    match webjit_program::sdk::Sdk::from_user_dir(&tree.url) {
        Ok(Some(sdk)) => {
            for endpoint in sdk.endpoints.iter().filter(|e| e["generated"] == true) {
                let signature = endpoint["signature"].as_str().unwrap_or("");
                let function = endpoint["function"].as_str().unwrap_or("");
                let params = endpoint["params"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .map(|p| p["python_name"].as_str().unwrap_or("arg"))
                    .collect::<Vec<_>>()
                    .join(", ");
                let signature = if signature.is_empty() {
                    format!("{function}({params})")
                } else {
                    signature.to_owned()
                };
                let fields = endpoint["row_fields"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .map(|f| {
                        format!(
                            "{}: {}",
                            f["name"].as_str().unwrap_or("?"),
                            f["type"].as_str().unwrap_or("Any")
                        )
                    })
                    .collect::<Vec<_>>()
                    .join(", ");
                text.push_str(&format!("\nsite.{signature} -> [{fields}]"));
            }
        }
        Ok(None) => text.push_str(" none"),
        Err(error) => text.push_str(&format!(" unavailable: {error}")),
    }
    Ok(text)
}

fn rows(value: &Value) -> Option<&Vec<Value>> {
    match value {
        Value::Array(a) => Some(a),
        Value::Object(o) => o.values().filter_map(rows).max_by_key(|a| a.len()),
        _ => None,
    }
}
fn template(raw: &str) -> String {
    let Ok(mut url) = reqwest::Url::parse(raw) else {
        return raw.to_owned();
    };
    let path = url
        .path()
        .split('/')
        .map(|p| {
            if !p.is_empty()
                && (p.chars().all(|c| c.is_ascii_digit())
                    || (p.len() >= 16 && p.chars().all(|c| c.is_ascii_hexdigit() || c == '-')))
            {
                "{id}"
            } else {
                p
            }
        })
        .collect::<Vec<_>>()
        .join("/");
    let query = url
        .query_pairs()
        .map(|(k, _)| format!("{k}={{{k}}}"))
        .collect::<Vec<_>>()
        .join("&");
    url.set_query(None);
    url.set_fragment(None);
    // Compose explicitly so braces stay readable rather than URL-encoded.
    format!(
        "{}{}{}",
        url.origin().ascii_serialization(),
        path,
        if query.is_empty() {
            String::new()
        } else {
            format!("?{query}")
        }
    )
}
fn data_summary(requests: &Value) -> String {
    let mut lines = std::collections::BTreeSet::new();
    for request in requests.as_array().into_iter().flatten() {
        let body = &request["body"];
        if !body.is_array() && !body.is_object() {
            continue;
        }
        let array = rows(body);
        let row = array.and_then(|a| a.first()).unwrap_or(body);
        let fields = row
            .as_object()
            .map(|o| {
                let mut keys = o.keys().cloned().collect::<Vec<_>>();
                keys.sort();
                keys.join(", ")
            })
            .unwrap_or_default();
        lines.insert(format!(
            "{} {} | fields: {} | rows: {}",
            request["method"].as_str().unwrap_or("GET"),
            template(request["url"].as_str().unwrap_or("")),
            fields,
            array.map_or(1, Vec::len)
        ));
    }
    lines.into_iter().take(16).collect::<Vec<_>>().join("\n")
}

#[cfg(test)]
mod tests {
    #[test]
    fn summarizes_json_and_graphql_without_dumping_rows() {
        let requests = serde_json::json!([
            {"method":"POST","url":"https://api.test/graphql","body":{"data":{"items":[{"title":"private title", "price":42}]}}},
            {"method":"GET","url":"https://api.test/books/123?q=secret","body":[{"name":"x"},{"name":"y"}]},
            {"url":"https://api.test/","body":"<html>"}
        ]);
        let s = super::data_summary(&requests);
        assert!(s.contains("POST https://api.test/graphql | fields: price, title | rows: 1"));
        assert!(s.contains("GET https://api.test/books/{id}?q={q} | fields: name | rows: 2"));
        assert!(!s.contains("secret") && !s.contains("private title") && !s.contains("html"));
    }
}
