use anyhow::{Context, Result};
use scraper::{ElementRef, Html, Selector};
use serde_json::{json, Value};
use std::collections::{BTreeMap, HashSet};
use url::Url;
fn selector(s: &str) -> Selector {
    Selector::parse(s).unwrap()
}
fn hidden(e: ElementRef<'_>) -> bool {
    e.ancestors()
        .filter_map(ElementRef::wrap)
        .chain([e])
        .any(|e| {
            matches!(
                e.value().name(),
                "script" | "style" | "noscript" | "template" | "svg" | "header" | "nav" | "footer"
            ) || e.value().attr("hidden").is_some()
                || e.value().attr("aria-hidden") == Some("true")
        })
}
fn clean(e: ElementRef<'_>) -> String {
    e.descendants()
        .filter(|n| n.value().is_text() && !n.ancestors().filter_map(ElementRef::wrap).any(hidden))
        .filter_map(|n| n.value().as_text())
        .map(|t| t.to_string())
        .collect::<Vec<_>>()
        .join(" ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}
pub fn lift_html(html: &str, url: &str) -> Result<Value> {
    let tree = Html::parse_document(html);
    let base = Url::parse(url)?;
    let title = tree
        .select(&selector("title"))
        .next()
        .map(|e| e.text().collect::<String>().trim().to_owned())
        .unwrap_or_default();
    let root = tree
        .select(&selector("main,[role=main]"))
        .find(|e| !hidden(*e))
        .or_else(|| {
            tree.select(&selector("article,#main,#content,.main-content"))
                .find(|e| !hidden(*e))
        })
        .or_else(|| tree.select(&selector("body")).next())
        .context("SSR response has no document body")?;
    let headings: Vec<_> = root
        .select(&selector("h1,h2,h3,h4,h5,h6,[role=heading]"))
        .filter(|e| !hidden(*e))
        .map(clean)
        .filter(|s| !s.is_empty())
        .collect();
    let mut links = vec![];
    let mut seen = HashSet::new();
    for e in root.select(&selector("a[href]")).filter(|e| !hidden(*e)) {
        let text = clean(e);
        if let Ok(href) = base.join(e.value().attr("href").unwrap_or("")) {
            if !text.is_empty()
                && matches!(href.scheme(), "http" | "https")
                && seen.insert((text.clone(), href.to_string()))
            {
                links.push(json!({"text":text,"href":href.to_string()}));
            }
        }
    }
    let mut tables = vec![];
    for table in root.select(&selector("table")).filter(|e| !hidden(*e)) {
        let rows: Vec<_> = table.select(&selector("tr")).collect();
        let mut grid = BTreeMap::new();
        for (ri, row) in rows.iter().enumerate() {
            let mut ci = 0;
            for cell in row.select(&selector("th,td")) {
                while grid.contains_key(&(ri, ci)) {
                    ci += 1;
                }
                let width = cell.value().attr("colspan").unwrap_or("1").parse::<i64>();
                let height = cell.value().attr("rowspan").unwrap_or("1").parse::<i64>();
                let (w, h) = match (width, height) {
                    (Ok(w), Ok(h)) => (w.clamp(1, 100) as usize, h.clamp(1, 100) as usize),
                    _ => (1, 1),
                };
                for dy in 0..h {
                    for dx in 0..w {
                        grid.insert((ri + dy, ci + dx), clean(cell));
                    }
                }
                ci += w;
            }
        }
        let width = grid.keys().map(|(_, c)| c + 1).max().unwrap_or(0);
        tables.push(
            (0..rows.len())
                .map(|r| {
                    (0..width)
                        .map(|c| grid.get(&(r, c)).cloned().unwrap_or_default())
                        .collect::<Vec<_>>()
                })
                .collect::<Vec<_>>(),
        );
    }
    let mut blocks = vec![];
    for e in root
        .select(&selector("p,li,dt,dd,pre,blockquote,address"))
        .filter(|e| !hidden(*e))
        .chain([root])
    {
        let text = clean(e);
        if !text.is_empty() && !blocks.contains(&text) {
            blocks.push(text);
        }
    }
    Ok(
        json!({"title":title,"headings":headings,"links":links,"tables":tables,"text_blocks":blocks}),
    )
}
