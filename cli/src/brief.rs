//! Page observation, passive compilation and one bounded function hint.
use serde_json::Value;
use sources as webjit_sources;
use webjit_core::Surface;

pub struct PageBrief {
    pub text: String,
    pub url: String,
    pub title: String,
    pub completeness: Value,
}
pub async fn observe(
    surface: &crate::surface::ChromeSurface,
    goal: Option<&str>,
) -> anyhow::Result<PageBrief> {
    let _profile = crate::profile::span("brief");
    let tree = surface.tree().await?;
    let compact = webjit_lift::compact_observation(&tree, 1500, false);
    let atlas = webjit_core::atlas_dir();
    let mut hint = "functions: none".to_owned();
    if tree.url.starts_with("https://") || tree.url.starts_with("http://") {
        surface.page.conn.flush_recording().await;
        let mut records = records(surface);
        let tags = surface.page.eval(r#"Array.from(document.querySelectorAll('meta[name="generator"],script[src]')).slice(0,128).map(e=>e.cloneNode(false).outerHTML).join('\n').slice(0,65536)"#).await?;
        records.push(serde_json::json!({"origin":tree.url,"page_url":tree.url,
            "request":{"url":tree.url,"method":"GET"},
            "response":{"status":surface.document_status().await?.unwrap_or(0),"mime":"text/html","body":tags}}));
        webjit_jit::platform::observe_at(&atlas, &tree.url, &records).await?;
        crate::functions::ingest(&tree.url, &records, &[])?;
        let collection =
            webjit_sources::collect(&surface.page, false, webjit_jit::schema::build).await;
        webjit_sources::ingest(
            &atlas,
            &tree.url,
            &collection.records,
            webjit_jit::schema::build,
        )?;
        let functions = crate::functions::store()?;
        for record in collection
            .records
            .iter()
            .filter(|r| r.source != webjit_sources::Source::Sitemap)
        {
            for function in webjit_functions::from_provider(record)? {
                functions.upsert(function)?;
            }
        }
        let graph = graph::Store::open(&atlas);
        let platform = graph.platform(&tree.url, &records)?;
        let observed = if graph::blocked_page(&tree).is_none()
            && !tree
                .root
                .states
                .iter()
                .any(|s| matches!(s.as_str(), "partial" | "pending_render"))
        {
            Some(graph.observe(&tree, platform.as_deref(), &records)?.id)
        } else {
            None
        };
        hint = functions.catalog(&tree.url)?.brief_section(
            &tree.url,
            goal.unwrap_or_default(),
            observed.as_deref(),
            1400,
        );
    }
    let structure = compact
        .text
        .lines()
        .filter(|l| !l.starts_with("url ") && !l.starts_with("title "))
        .collect::<Vec<_>>()
        .join("\n");
    Ok(PageBrief {
        text: page_text(&hint, &tree.url, &tree.title, &structure),
        url: tree.url,
        title: tree.title,
        completeness: compact.completeness,
    })
}
/// Saved capabilities lead the brief so a warm visit sees them before the tree.
pub fn page_text(hint: &str, url: &str, title: &str, structure: &str) -> String {
    let fallback = if structure.lines().any(|l| l.starts_with("structure:")) {
        ""
    } else {
        "structure: document\n"
    };
    format!(
        "{hint}\nurl: {url}\ntitle: {title}\n{fallback}{structure}\nfetch(url, method='GET', headers=None, body=None) -> {{status, headers, body (parsed JSON or str), text, json}}"
    )
}
pub fn records(surface: &crate::surface::ChromeSurface) -> Vec<Value> {
    let recording = surface.page.conn.recording.lock().unwrap();
    let mut records = Vec::new();
    let mut bytes = 0usize;
    for row in recording
        .rows
        .iter()
        .rev()
        .filter(|r| r["session"] == surface.page.session)
        .take(128)
    {
        let size = crate::surface::value_allocation(row);
        if bytes.saturating_add(size) > 8 * 1024 * 1024 {
            continue;
        }
        bytes += size;
        records.push(row.clone());
    }
    records.reverse();
    records
}
#[cfg(test)]
mod tests {
    #[test]
    fn saved_capabilities_lead_the_brief_and_absence_is_one_line() {
        let present = super::page_text(
            "functions: book_price(p1:str='Dune') -> object; task: price of Dune; run book_price(p1='Dune'), or look(url, task)",
            "https://books.test/",
            "Books",
            "structure: tables: 1\ne1 heading \"Books\"",
        );
        assert!(present.starts_with("functions: book_price("), "{present}");
        assert_eq!(present.lines().nth(1), Some("url: https://books.test/"));
        assert!(
            !present.lines().any(|l| l.trim_end().ends_with(':')),
            "{present}"
        );
        let absent = super::page_text("functions: none", "https://books.test/", "Books", "");
        assert!(
            absent.starts_with(
                "functions: none\nurl: https://books.test/\ntitle: Books\nstructure: document\n"
            ),
            "{absent}"
        );
        assert!(
            !absent.lines().any(|l| l.trim_end().ends_with(':')),
            "{absent}"
        );
    }
}
