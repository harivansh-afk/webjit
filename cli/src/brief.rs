//! Agent-facing page brief and data discovery. No extra browser navigation or sleeps.
use serde_json::Value;
use sources as webjit_sources;
use webjit_core::Surface;

pub struct PageBrief {
    pub text: String,
    pub url: String,
    pub title: String,
    pub completeness: Value,
}

#[cfg(test)]
pub async fn page(
    surface: &crate::surface::ChromeSurface,
    goal: Option<&str>,
) -> anyhow::Result<String> {
    Ok(observe(surface, goal).await?.text)
}

pub async fn observe(
    surface: &crate::surface::ChromeSurface,
    goal: Option<&str>,
) -> anyhow::Result<PageBrief> {
    let _profile = crate::profile::span("brief");
    let tree = surface.tree().await?;
    let compact = {
        let _profile = crate::profile::span("compact");
        webjit_lift::compact_observation(&tree, 1500, false)
    };
    let mut text = format!(
        "url: {}\ntitle: {}\n{}",
        tree.url,
        tree.title,
        compact
            .text
            .lines()
            .filter(|l| !l.starts_with("url ") && !l.starts_with("title "))
            .collect::<Vec<_>>()
            .join("\n")
    );
    if !text.lines().any(|line| line.starts_with("structure:")) {
        let prefix = format!("url: {}\ntitle: {}\n", tree.url, tree.title);
        text = text.replacen(&prefix, &format!("{prefix}structure: document\n"), 1);
    }
    text.push_str("\nfetch(url, method='GET', headers=None, body=None) -> {status, headers, body (parsed JSON or str), text, json}\ndata:");
    let _data_profile = crate::profile::span("brief.data");
    surface.page.conn.flush_recording().await;
    let (data, mut records) = {
        let recording = surface.page.conn.recording.lock().unwrap();
        let mut lines = std::collections::BTreeSet::new();
        let mut records = Vec::new();
        let mut bytes = 0usize;
        // Select before cloning. Compiler material is capped independently of
        // the recording's connection-wide budget; summaries parse only current
        // page JSON, once, without first duplicating all response bodies.
        for row in recording
            .rows
            .iter()
            .rev()
            .filter(|row| row["session"] == surface.page.session)
            .take(128)
        {
            if row["page_url"]
                .as_str()
                .is_some_and(|u| u.split('#').next() == tree.url.split('#').next())
                && row["response"]["mime"]
                    .as_str()
                    .is_some_and(|m| m.contains("json"))
            {
                let summary = surface.with_response_body(&row["response"], |body| {
                    summary(
                        row["request"]["method"].as_str().unwrap_or("GET"),
                        row["request"]["url"].as_str().unwrap_or(""),
                        body,
                    )
                });
                if let Some(summary) = summary {
                    if lines.len() < 16 {
                        lines.insert(summary);
                    }
                }
            }
            let size =
                crate::surface::value_allocation(row).saturating_add(std::mem::size_of::<Value>());
            if bytes.saturating_add(size) <= 8 * 1024 * 1024 {
                bytes += size;
                records.push(row.clone());
            }
        }
        records.reverse();
        (lines.into_iter().collect::<Vec<_>>().join("\n"), records)
    };
    text.push_str(if data.is_empty() { " none" } else { "\n" });
    text.push_str(&data);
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
    let source_section = source_reads(&ranked, 700usize.saturating_sub(sdk.chars().count() + 12));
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
    let platform = if tree.url.starts_with("https://") || tree.url.starts_with("http://") {
        store.platform(&tree.url, &records)?
    } else {
        None
    };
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
    let completeness = compact.completeness;
    Ok(PageBrief {
        text,
        url: tree.url,
        title: tree.title,
        completeness,
    })
}

fn source_reads(ranked: &[(webjit_sources::FunctionBrief, f64)], budget: usize) -> String {
    let mut out = String::new();
    for (source, _) in ranked.iter().take(8) {
        let path = source
            .record_paths
            .first()
            .map(String::as_str)
            .unwrap_or("");
        let expression = if let Some(path) = path.strip_prefix("script/") {
            let id = path.split('/').next().unwrap_or("");
            if id.parse::<usize>().is_ok() {
                format!("JSON.parse(document.querySelectorAll('script[type=\"application/json\"]')[{id}].textContent)")
            } else {
                format!(
                    "JSON.parse(document.getElementById({}).textContent)",
                    serde_json::json!(id)
                )
            }
        } else if let Some(path) = path.strip_prefix("jsonld/") {
            let index = path.split('/').next().unwrap_or("0");
            if index.parse::<usize>().is_err() {
                continue;
            }
            format!("JSON.parse(document.querySelectorAll('script[type=\"application/ld+json\"]')[{index}].textContent)")
        } else if source.provenance.source == webjit_sources::Source::Hydration
            && path.starts_with("__")
        {
            format!(
                "window[{}]",
                serde_json::json!(path.split('/').next().unwrap_or(path))
            )
        } else {
            // Microdata/Astro and future providers still have a live DOM read.
            // The snapshot's generated name is never advertised as a callable.
            String::new()
        };
        if source.discovery_only {
            continue;
        }
        let recipe = if expression.is_empty() {
            "read_lines('main')".into()
        } else {
            format!("js({})", serde_json::to_string(&expression).unwrap())
        };
        let line = format!(
            "[{} snapshot] {} rows; read: {}\n",
            source.provenance.source.name(),
            source.rows.len(),
            recipe
        );
        if out.chars().count() + line.chars().count() > budget {
            break;
        }
        out.push_str(&line);
    }
    out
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
fn summary(method: &str, url: &str, body: &Value) -> Option<String> {
    if !body.is_array() && !body.is_object() {
        return None;
    }
    let array = rows(body);
    let row = array.and_then(|a| a.first()).unwrap_or(body);
    let fields = row
        .as_object()
        .map(|o| {
            let mut keys = o.keys().map(String::as_str).collect::<Vec<_>>();
            keys.sort_unstable();
            keys.join(", ")
        })
        .unwrap_or_default();
    Some(format!(
        "{} {} | fields: {} | rows: {}",
        method,
        template(url),
        fields,
        array.map_or(1, Vec::len)
    ))
}
#[cfg(test)]
fn data_summary(requests: &Value) -> String {
    requests
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|request| {
            summary(
                request["method"].as_str().unwrap_or("GET"),
                request["url"].as_str().unwrap_or(""),
                &request["body"],
            )
        })
        .collect::<std::collections::BTreeSet<_>>()
        .into_iter()
        .take(16)
        .collect::<Vec<_>>()
        .join("\n")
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

#[cfg(test)]
mod source_contract_tests {
    use super::*;
    fn source() -> Vec<(webjit_sources::FunctionBrief, f64)> {
        let record = webjit_sources::Record {
            source: webjit_sources::Source::Hydration,
            path: "script/__NEXT_DATA__".into(),
            value: serde_json::json!({"props":{"items":[{"label":"SOURCE-READ-17"}]}}),
            bytes: 64,
            provenance: webjit_sources::Provenance {
                source: webjit_sources::Source::Hydration,
                host: "source.test".into(),
                platform: "next".into(),
                extracted_at: 1,
            },
            page_url: "https://source.test/".into(),
        };
        webjit_sources::compile(&[record], webjit_jit::schema::build)
            .into_iter()
            .map(|s| (s, 1.))
            .collect()
    }
    #[test]
    fn source_descriptions_advertise_live_recipes_instead_of_namespaces() {
        let text = source_reads(&source(), 700);
        assert!(text.contains("read: js("), "{text}");
        assert!(text.contains("getElementById"), "{text}");
        assert!(!text.contains("hydration.items("));
    }
    #[tokio::test]
    #[ignore = "requires disposable stock Chromium at WEBJIT_CDP"]
    async fn advertised_hydration_recipe_executes_in_current_program_runtime() -> anyhow::Result<()>
    {
        let browser = webjit_cdp::Browser::connect(&std::env::var("WEBJIT_CDP")?).await?;
        let target = browser.new_target("about:blank", true).await?;
        let result=async {
            let surface=std::sync::Arc::new(crate::surface::ChromeSurface::attach(&browser,&target,false).await?);
            surface.navigate("data:text/html,<main>Source fixture</main><script id=__NEXT_DATA__ type=application/json>{\"props\":{\"items\":[{\"label\":\"SOURCE-READ-17\"}]}}</script>").await?;
            let text=source_reads(&source(),700);
            let recipe=text.lines().next().unwrap().split_once("read: ").unwrap().1;
            let result=webjit_program::Executor::new(surface).run_python(&format!("data={recipe}\ndone(data['props']['items'][0]['label'])")).await;
            anyhow::ensure!(result.status==webjit_program::Status::Done,"{}",result.reason);
            anyhow::ensure!(result.answer=="SOURCE-READ-17","{}",result.answer);
            Ok(())
        }.await;
        browser.close_target(&target).await?;
        result
    }
}
