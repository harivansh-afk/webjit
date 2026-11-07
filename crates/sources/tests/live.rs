//! Explicit browser acceptance. Every target/context is owned and disposed, even on errors.
mod support;
use anyhow::{Context, Result};
use serde_json::{json, Value};
use sources::*;
use std::time::Duration;
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpListener,
};
use webjit_cdp::{Browser, Page};

async fn owned_page(browser: &Browser, url: &str) -> Result<(String, Page)> {
    let context = browser
        .conn
        .send("Target.createBrowserContext", json!({}), None)
        .await?;
    let context = context["browserContextId"]
        .as_str()
        .context("browser context missing")?
        .to_owned();
    let result = async {
        let target = browser
            .conn
            .send(
                "Target.createTarget",
                json!({"url":"about:blank","browserContextId":context}),
                None,
            )
            .await?;
        let page = browser
            .attach(target["targetId"].as_str().context("target missing")?)
            .await?;
        let nav = tokio::time::timeout(
            Duration::from_secs(12),
            page.cmd("Page.navigate", json!({"url":url})),
        )
        .await
        .context("navigation timed out")??;
        anyhow::ensure!(nav.get("errorText").is_none(), "navigation failed: {nav}");
        Ok(page)
    }
    .await;
    match result {
        Ok(page) => Ok((context, page)),
        Err(e) => {
            browser
                .conn
                .send(
                    "Target.disposeBrowserContext",
                    json!({"browserContextId":context}),
                    None,
                )
                .await?;
            Err(e)
        }
    }
}
fn fixture_html(name: &str, fixture: &Value) -> String {
    let item = &fixture["snapshot"]["items"][0];
    let value = &item["value"];
    let path = item["path"].as_str().unwrap();
    if name == "microdata" {
        return "<div itemscope itemtype='https://schema.org/Product'><span itemprop='name'>Desk</span><meta itemprop='price' content='12'></div>".into();
    }
    if name.starts_with("jsonld-") {
        return format!("<script type='application/ld+json'>{value}</script>");
    }
    if name == "inline" {
        return format!("<script id='catalog' type='application/json'>{value}</script>");
    }
    if name == "astro" {
        let encoded =
            json!({"products":[1,[[0,{"id":[0,"p1"],"name":[0,"Desk"],"price":[0,12]}]]]})
                .to_string()
                .replace('"', "&quot;");
        return format!("<astro-island props=\"{encoded}\"></astro-island>");
    }
    format!("<script>window[{}]={value};</script>", json!(path))
}
async fn fixture_server() -> Result<(String, tokio::task::JoinHandle<()>)> {
    let listener = TcpListener::bind("127.0.0.1:0").await?;
    let base = format!("http://{}", listener.local_addr()?);
    let server_base = base.clone();
    let task = tokio::spawn(async move {
        loop {
            let Ok((mut stream, _)) = listener.accept().await else {
                break;
            };
            let server_base = server_base.clone();
            tokio::spawn(async move {
                let mut request = vec![0; 8192];
                let Ok(n) = stream.read(&mut request).await else {
                    return;
                };
                let text = String::from_utf8_lossy(&request[..n]);
                let path = text
                    .split_whitespace()
                    .nth(1)
                    .unwrap_or("/")
                    .trim_start_matches('/');
                let html = support::fixtures()
                    .into_iter()
                    .find(|(name, _)| *name == path)
                    .map(|(name, f)| fixture_html(name, &f))
                    .unwrap_or_else(|| match path {
                        "robots.txt" => format!("User-agent: *\nSitemap: {server_base}/sitemap.xml\n"),
                        "sitemap.xml" => format!("<sitemapindex><sitemap><loc>{server_base}/products.xml</loc></sitemap></sitemapindex>"),
                        "products.xml" => include_str!("fixtures/sitemap.xml").into(),
                        _ => String::new(),
                    });
                let reply = format!("HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{html}",html.len());
                let _ = stream.write_all(reply.as_bytes()).await;
            });
        }
    });
    Ok((base, task))
}
#[tokio::test]
#[ignore = "requires isolated WEBJIT_CDP and public network; runs 13 local fixtures and 3 census sites"]
async fn live_three_census_sites() -> Result<()> {
    let endpoint =
        std::env::var("WEBJIT_CDP").context("set WEBJIT_CDP to an isolated owned browser")?;
    let endpoint_url = url::Url::parse(&endpoint)?;
    anyhow::ensure!(
        matches!(
            endpoint_url.host_str(),
            Some("127.0.0.1" | "localhost" | "[::1]")
        ) && endpoint_url.port_or_known_default() != Some(19222),
        "use an owned loopback browser; daily browser port 19222 is forbidden"
    );
    let browser = Browser::connect(&endpoint).await?;
    anyhow::ensure!(
        browser
            .targets()
            .await?
            .iter()
            .all(|t| t.kind != "page"
                || matches!(t.url.as_str(), "about:blank" | "chrome://newtab/")),
        "browser contains existing pages; start an isolated browser"
    );
    let (base, server) = fixture_server().await?;
    let result = async {
        for (name, fixture) in support::fixtures() {
            let (context, page) = owned_page(&browser, &format!("{base}/{name}")).await?;
            let check = async {
                tokio::time::sleep(Duration::from_millis(150)).await;
                let provider: Box<dyn Provider> = if fixture["source"] == "hydration" {
                    Box::new(Hydration)
                } else {
                    Box::new(JsonLd)
                };
                let records = provider.extract(&page).await?;
                let functions = compile(&records, webjit_jit::schema::build);
                let expected = fixture["expected"].as_object().unwrap();
                anyhow::ensure!(
                    functions.len() == expected.len(),
                    "fixture {name}: {functions:?}"
                );
                for f in &functions {
                    anyhow::ensure!(
                        Some(f.rows.len() as u64) == expected[&f.name].as_u64(),
                        "fixture {name}: {f:?}"
                    );
                }
                println!(
                    "fixture {name}: {} functions, rows verified",
                    functions.len()
                );
                Ok::<_, anyhow::Error>(())
            }
            .await;
            browser
                .conn
                .send(
                    "Target.disposeBrowserContext",
                    json!({"browserContextId":context}),
                    None,
                )
                .await?;
            check?;
        }
        let (context,page) = owned_page(&browser,&format!("{base}/discovery")).await?;
        let check = async {
            let records = Sitemap.extract(&page).await?;
            let functions = compile(&records,webjit_jit::schema::build);
            anyhow::ensure!(functions.len() == 1 && functions[0].rows.len() == 3 && functions[0].url_templates.len() == 2,"sitemap index fixture: {functions:?}");
            anyhow::ensure!(functions[0].answer_weight == 0.0,"sitemap must stay discovery-only");
            println!("fixture sitemap-index: sitemap.urls(pattern: str) -> list[str]: 3 rows, 2 templates; GET/index expansion verified");
            Ok::<_,anyhow::Error>(())
        }.await;
        browser.conn.send("Target.disposeBrowserContext",json!({"browserContextId":context}),None).await?;
        check?;
        for site in [
            "https://www.apple.com/",
            "https://en.wikipedia.org/wiki/Hello,_world",
            "https://mega.io/",
        ] {
            let (context, page) = owned_page(&browser, site).await?;
            let check = async {
                tokio::time::sleep(Duration::from_secs(4)).await;
                let _ = page.cmd("Page.stopLoading", json!({})).await;
                let collection = collect(&page, false, webjit_jit::schema::build).await;
                println!("site {site}");
                for f in &collection.functions {
                    println!(
                        "  {}: {} rows [{}]",
                        f.signature,
                        f.rows.len(),
                        f.provenance.source.name()
                    );
                }
                for d in &collection.diagnostics {
                    println!("  diagnostic: {d}");
                }
                anyhow::ensure!(
                    !collection.functions.is_empty(),
                    "no functions on {site}; see diagnostics/challenge state"
                );
                Ok::<_, anyhow::Error>(())
            }
            .await;
            browser
                .conn
                .send(
                    "Target.disposeBrowserContext",
                    json!({"browserContextId":context}),
                    None,
                )
                .await?;
            check?;
        }
        Ok::<_, anyhow::Error>(())
    }
    .await;
    server.abort();
    result
}

/// Disposable local browser + loopback HTTP only; no public-site acceptance.
#[tokio::test]
#[ignore = "requires isolated WEBJIT_CDP; offline source collection and legacy sitemap HTTP adapter"]
async fn local_collection_and_sitemap_shared_transport() -> Result<()> {
    let endpoint =
        std::env::var("WEBJIT_CDP").context("set WEBJIT_CDP to an isolated owned browser")?;
    let endpoint_url = url::Url::parse(&endpoint)?;
    anyhow::ensure!(
        matches!(
            endpoint_url.host_str(),
            Some("127.0.0.1" | "localhost" | "[::1]")
        ) && endpoint_url.port_or_known_default() != Some(19222),
        "use an isolated loopback browser, never port 19222"
    );
    let browser = Browser::connect(&endpoint).await?;
    let (base, server) = fixture_server().await?;
    let result = async {
        for (name, fixture) in support::fixtures() {
            let (context, page) = owned_page(&browser, &format!("{base}/{name}")).await?;
            let check = async {
                tokio::time::timeout(Duration::from_secs(3), page.eval("new Promise(resolve => document.readyState === 'complete' ? resolve(true) : window.addEventListener('load', () => resolve(true), {once:true}))")).await.context("local fixture did not finish loading")??;
                let collection = collect(&page, false, webjit_jit::schema::build).await;
                anyhow::ensure!(
                    collection.diagnostics.is_empty(),
                    "{name}: {:?}",
                    collection.diagnostics
                );
                let expected = fixture["expected"].as_object().unwrap();
                anyhow::ensure!(
                    collection.functions.len() == expected.len(),
                    "{name}: {:?}",
                    collection.functions
                );
                for f in collection.functions {
                    anyhow::ensure!(
                        Some(f.rows.len() as u64) == expected[&f.name].as_u64(),
                        "{name}: wrong rows for {}",
                        f.name
                    );
                }
                Ok::<_, anyhow::Error>(())
            }
            .await;
            browser
                .conn
                .send(
                    "Target.disposeBrowserContext",
                    json!({"browserContextId":context}),
                    None,
                )
                .await?;
            check?;
        }
        let (context, page) = owned_page(&browser, &format!("{base}/discovery")).await?;
        let check = async {
            let collection = collect(&page, true, webjit_jit::schema::build).await;
            anyhow::ensure!(
                collection.diagnostics.is_empty(),
                "{:?}",
                collection.diagnostics
            );
            let f = collection
                .functions
                .iter()
                .find(|f| f.provenance.source == Source::Sitemap)
                .context("sitemap adapter returned no URL snapshot")?;
            anyhow::ensure!(
                f.discovery_only
                    && f.answer_weight == 0.0
                    && f.rows.len() == 3
                    && f.url_templates.len() == 2,
                "invalid sitemap snapshot: {f:?}"
            );
            let recording = page.conn.recording.lock().unwrap();
            anyhow::ensure!(
                recording
                    .rows
                    .iter()
                    .filter(|r| r["request"]["method"] == "GET")
                    .count()
                    >= 3,
                "legacy adapter did not record robots/index/child GETs"
            );
            Ok::<_, anyhow::Error>(())
        }
        .await;
        browser
            .conn
            .send(
                "Target.disposeBrowserContext",
                json!({"browserContextId":context}),
                None,
            )
            .await?;
        check
    }
    .await;
    server.abort();
    result
}
