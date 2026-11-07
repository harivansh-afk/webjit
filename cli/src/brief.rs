//! Agent-facing page brief and data discovery. No extra browser navigation or sleeps.
use serde_json::Value;
use sources as webjit_sources;
use webjit_core::Surface;

pub async fn page(
    surface: &crate::surface::ChromeSurface,
    goal: Option<&str>,
) -> anyhow::Result<String> {
    let _profile = crate::profile::span("brief");
    let tree = surface.tree().await?;
    let compact = {
        let _profile = crate::profile::span("compact");
        webjit_lift::compact(&tree, 1500, false)
    };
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
    let _data_profile = crate::profile::span("brief.data");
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
    let mut records = {
        let recording = surface.page.conn.recording.lock().unwrap();
        recording
            .rows
            .iter()
            .filter(|row| row["session"] == surface.page.session)
            .cloned()
            .collect::<Vec<_>>()
    };
    drop(_data_profile);
    let _sources_profile = crate::profile::span("brief.sources");
    let atlas = webjit_program::sdk::atlas_root();
    if tree.url.starts_with("https://") || tree.url.starts_with("http://") {
        // A cached/large document may not have a recorded response body yet.
        // Inspect only generator metadata and script sources, never article text.
        let tags = surface.page.eval(r#"Array.from(document.querySelectorAll('meta[name="generator"],script[src]')).slice(0,128).map(e=>e.cloneNode(false).outerHTML).join('\n').slice(0,65536)"#).await?;
        records.push(serde_json::json!({"origin":tree.url,"page_url":tree.url,
            "request":{"url":tree.url,"method":"GET"},
            "response":{"status":surface.document_status().await?.unwrap_or(0),"mime":"text/html","body":tags}}));
        webjit_jit::platform::observe_at(&atlas, &tree.url, &records).await?;
    }
    let sdk = webjit_jit::brief_section(&tree.url, &records, 500);
    let ranked = if tree.url.starts_with("https://") || tree.url.starts_with("http://") {
        let sources =
            webjit_sources::collect(&surface.page, false, webjit_jit::schema::build).await;
        webjit_sources::ingest(
            &atlas,
            &tree.url,
            &sources.records,
            webjit_jit::schema::build,
        )?;
        webjit_sources::Weights::open(&atlas).rank(&tree.url)?
    } else {
        Vec::new()
    };
    let source_section =
        webjit_sources::brief_section(&ranked, 700usize.saturating_sub(sdk.chars().count() + 12));
    if !sdk.is_empty() {
        text.push('\n');
        text.push_str(&sdk);
    }
    if !source_section.is_empty() {
        text.push_str("\nsources:\n");
        text.push_str(&source_section);
    }
    if let Some(goal) = goal {
        if let Some(section) = webjit_registry::brief_section(tree.url.as_str(), goal) {
            text.push('\n');
            text.push_str(&section);
        }
    }
    let store = graph::Store::open(&atlas);
    let platform = store.platform(&tree.url, &records)?;
    // Observe the actual tree before retrieval, including a first visit to a host.
    if (tree.url.starts_with("https://") || tree.url.starts_with("http://"))
        && graph::blocked_page(&tree).is_none()
        && !tree
            .root
            .states
            .iter()
            .any(|s| matches!(s.as_str(), "partial" | "pending_render"))
    {
        let observed = store.observe(&tree, platform.as_deref(), &records)?;
        let section = store.brief_from(
            reqwest::Url::parse(&tree.url)?.host_str().unwrap_or(""),
            &observed.id,
            goal.unwrap_or("find read paragraph"),
            240,
        )?;
        if !section.is_empty() {
            text.push('\n');
            text.push_str(&section);
        }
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
