use crate::*;
use quick_xml::{events::Event, Reader};
use serde_json::json;
use std::collections::{BTreeSet, VecDeque};

pub struct Sitemap;
const MAX_DOCUMENTS: usize = 6;
#[derive(Debug, Default, PartialEq, Eq)]
pub struct SitemapDocument {
    pub urls: Vec<String>,
    pub children: Vec<String>,
}
/// Parse complete XML only; do not turn a truncated index or arbitrary HTML into URLs.
pub fn parse_sitemap(xml: &str) -> Result<SitemapDocument> {
    anyhow::ensure!(
        xml.len() <= MAX_BYTES,
        "sitemap exceeds 1 MiB; select a smaller child map"
    );
    let mut reader = Reader::from_str(xml);
    reader.config_mut().trim_text(true);
    let mut stack: Vec<String> = vec![];
    let mut out = SitemapDocument::default();
    let mut root = String::new();
    let mut loc = String::new();
    loop {
        match reader
            .read_event()
            .context("invalid sitemap XML; use a complete sitemap")?
        {
            Event::Start(e) => {
                let name = String::from_utf8_lossy(e.local_name().as_ref()).to_string();
                if stack.is_empty() {
                    anyhow::ensure!(root.is_empty(), "multiple sitemap roots; use valid XML");
                    root = name.clone();
                }
                if name == "loc" {
                    loc.clear();
                }
                stack.push(name);
            }
            Event::Text(t) if stack.last().is_some_and(|n| n == "loc") => {
                loc.push_str(&t.unescape()?)
            }
            Event::CData(t) if stack.last().is_some_and(|n| n == "loc") => {
                loc.push_str(std::str::from_utf8(t.as_ref())?)
            }
            Event::End(_) => {
                if stack.last().is_some_and(|n| n == "loc") && stack.len() == 3 {
                    let target = if root == "sitemapindex" && stack[1] == "sitemap" {
                        &mut out.children
                    } else if root == "urlset" && stack[1] == "url" {
                        &mut out.urls
                    } else {
                        stack.pop();
                        continue;
                    };
                    if target.len() < MAX_ROWS && http_url(loc.trim()).is_ok() {
                        target.push(loc.trim().to_string());
                    }
                }
                stack.pop();
            }
            Event::DocType(_) => anyhow::bail!("sitemap DTD is unsupported; use plain URL XML"),
            Event::Eof => break,
            _ => {}
        }
    }
    anyhow::ensure!(
        stack.is_empty() && matches!(root.as_str(), "urlset" | "sitemapindex"),
        "sitemap is incomplete or not URL XML; select a valid sitemap"
    );
    out.urls.sort();
    out.urls.dedup();
    out.children.sort();
    out.children.dedup();
    Ok(out)
}
pub fn robots_sitemaps(text: &str) -> Vec<String> {
    text.lines()
        .take(10000)
        .filter_map(|l| {
            let (key, value) = l.split_once(':')?;
            (key.trim().eq_ignore_ascii_case("sitemap") && http_url(value.trim()).is_ok())
                .then(|| value.trim().to_owned())
        })
        .take(MAX_DOCUMENTS)
        .collect()
}
/// Collapse IDs and likely slugs; keep leading route nouns, locale and file endpoints.
pub fn url_template(raw: &str) -> Option<String> {
    let u = http_url(raw).ok()?;
    let segments: Vec<_> = u.path_segments()?.filter(|s| !s.is_empty()).collect();
    let parts: Vec<_> = segments
        .iter()
        .enumerate()
        .map(|(i, s)| {
            if s.chars().all(|c| c.is_ascii_digit()) {
                "{id}"
            } else if i > 0
                && !s.contains('.')
                && (s.contains('-')
                    || s.len() > 24
                    || (i + 1 == segments.len() && segments.len() > 1))
            {
                "{slug}"
            } else {
                s
            }
        })
        .collect();
    Some(format!(
        "{}/{}",
        u.origin().ascii_serialization(),
        parts.join("/")
    ))
}
async fn get(page: &Page, url: &str) -> Result<String> {
    // Use the product's transport itself: GET, write disabled, no added origins,
    // CDP cookies, checked redirect hops, streaming decoded-byte limit of 1 MiB.
    let response = tokio::time::timeout(
        Duration::from_secs(4),
        page.fetch(url, "GET", Value::Null, json!({}), false, vec![]),
    )
    .await
    .context("sitemap GET timed out; try a smaller map")??;
    let status = response["status"].as_u64().unwrap_or(0);
    anyhow::ensure!(
        (200..300).contains(&status),
        "sitemap GET returned HTTP {status}; try a public sitemap"
    );
    let text = response["body"]
        .as_str()
        .context("sitemap response is not text; use an XML sitemap")?;
    anyhow::ensure!(
        text.len() <= MAX_BYTES,
        "sitemap exceeds 1 MiB; select a smaller map"
    );
    Ok(text.into())
}
#[async_trait]
impl Provider for Sitemap {
    fn name(&self) -> Source {
        Source::Sitemap
    }
    fn cost_class(&self) -> CostClass {
        CostClass::BoundedGet
    }
    async fn extract(&self, page: &Page) -> Result<Vec<Record>> {
        let report = self.extract_report(page).await?;
        anyhow::ensure!(
            report.diagnostics.is_empty(),
            "partial sitemap collection; call extract_report for records and diagnostics: {}",
            report.diagnostics.join("; ")
        );
        Ok(report.records)
    }
    async fn extract_report(&self, page: &Page) -> Result<Collection> {
        let url = page.eval("location.href").await?;
        let base = http_url(url.as_str().unwrap_or(""))?;
        let mut queue = VecDeque::from([base.join("/sitemap.xml")?.to_string()]);
        let mut diagnostics = vec![];
        match get(page, base.join("/robots.txt")?.as_str()).await {
            Ok(text) => queue.extend(robots_sitemaps(&text)),
            Err(e) => diagnostics.push(format!("robots: {e:#}")),
        }
        let mut seen = BTreeSet::new();
        let mut records = vec![];
        let mut bytes = 0;
        while let Some(url) = queue.pop_front() {
            if seen.len() >= MAX_DOCUMENTS {
                break;
            }
            let candidate = http_url(&url)?;
            // Robots/index content cannot grant another origin permission.
            if candidate.origin() != base.origin() || !seen.insert(url.clone()) {
                continue;
            }
            let document = async {
                let text = get(page, &url).await?;
                bytes += text.len();
                anyhow::ensure!(
                    bytes <= 3 * MAX_BYTES,
                    "sitemap collection exceeds 3 MiB; select a smaller map"
                );
                parse_sitemap(&text)
            }
            .await;
            match document {
                Ok(doc) => {
                    queue.extend(doc.children.into_iter().take(MAX_DOCUMENTS));
                    if !doc.urls.is_empty() {
                        records.push(Record::new(
                            Source::Sitemap,
                            base.as_str(),
                            "sitemap",
                            url,
                            json!(doc.urls),
                        )?);
                    }
                }
                Err(e) => diagnostics.push(format!("{url}: {e:#}")),
            }
        }
        if records.is_empty() && !diagnostics.is_empty() {
            anyhow::bail!("{}", diagnostics.join("; "));
        }
        if !queue.is_empty() {
            diagnostics.push("sitemap document budget reached; select a smaller child map for complete discovery".into());
        }
        Ok(Collection {
            records,
            diagnostics,
            ..Collection::default()
        })
    }
}
