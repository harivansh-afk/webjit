//! Explicit acceptance against a disposable stock Chromium; no external services.
mod common;
use anyhow::Result;
use common::*;
use serde_json::{json, Value};
use std::sync::{
    atomic::{AtomicUsize, Ordering},
    Arc,
};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use webjit_core::{Effect, Ref, Surface, SurfaceError, Tree};
use webjit_program::{Executor, Status};

struct BrowserSurface(webjit_cdp::Page);
fn error(e: anyhow::Error) -> SurfaceError {
    SurfaceError::Action(e.to_string())
}
#[async_trait::async_trait]
impl Surface for BrowserSurface {
    async fn tree(&self) -> Result<Tree, SurfaceError> {
        Ok(Tree {
            url: self.url().await?,
            ..Default::default()
        })
    }
    async fn brief(&self, _: usize) -> Result<String, SurfaceError> {
        Ok("Local fixture".into())
    }
    async fn url(&self) -> Result<String, SurfaceError> {
        Ok(self
            .0
            .eval("location.href")
            .await
            .map_err(error)?
            .as_str()
            .unwrap()
            .into())
    }
    async fn navigate(&self, url: &str) -> Result<(), SurfaceError> {
        self.0
            .cmd("Page.navigate", json!({"url":url}))
            .await
            .map_err(error)?;
        for _ in 0..100 {
            if self
                .0
                .eval("document.readyState === 'complete'")
                .await
                .map_err(error)?
                == true
            {
                return Ok(());
            }
            tokio::time::sleep(std::time::Duration::from_millis(25)).await;
        }
        Err(SurfaceError::Action("navigation deadline".into()))
    }
    async fn settle(&self) -> Result<bool, SurfaceError> {
        Ok(true)
    }
    async fn fetch(
        &self,
        url: &str,
        method: &str,
        body: Value,
        headers: Value,
        allow_write: bool,
    ) -> Result<Value, SurfaceError> {
        let allowed = self
            .0
            .conn
            .recording
            .lock()
            .unwrap()
            .observed_origins(&self.0.session);
        self.0
            .fetch(url, method, body, headers, allow_write, allowed)
            .await
            .map_err(error)
    }
    async fn sdk_fetch(
        &self,
        url: &str,
        method: &str,
        body: Value,
        headers: Value,
        options: Value,
    ) -> Result<Value, SurfaceError> {
        let allowed = self
            .0
            .conn
            .recording
            .lock()
            .unwrap()
            .observed_origins(&self.0.session);
        self.0
            .fetch_options(url, method, body, headers, true, allowed, options)
            .await
            .map_err(error)
    }
    async fn click(&self, _: Ref) -> Result<Effect, SurfaceError> {
        unreachable!()
    }
    async fn fill(&self, _: Ref, _: &str, _: bool) -> Result<Effect, SurfaceError> {
        unreachable!()
    }
    async fn select(&self, _: Ref, _: &str) -> Result<Effect, SurfaceError> {
        unreachable!()
    }
    async fn key(&self, _: &str) -> Result<Effect, SurfaceError> {
        unreachable!()
    }
    async fn scroll(&self, _: i64) -> Result<(), SurfaceError> {
        unreachable!()
    }
}

#[tokio::test]
#[ignore = "requires an isolated stock Chromium at WEBJIT_CDP"]
async fn cookie_authenticated_cross_origin_program_and_sdk() -> Result<()> {
    let cdp = std::env::var("WEBJIT_CDP")?;
    let api = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
    let api_origin = format!("http://{}", api.local_addr()?);
    let page_listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
    let page_origin = format!("http://{}", page_listener.local_addr()?);
    let hits = Arc::new(AtomicUsize::new(0));
    let seen = hits.clone();
    let expected_origin = page_origin.clone();
    let api_server = tokio::spawn(async move {
        loop {
            let (mut socket, _) = api.accept().await.unwrap();
            let seen = seen.clone();
            let expected = expected_origin.clone();
            tokio::spawn(async move {
                let mut buf = vec![0; 8192];
                let n = socket.read(&mut buf).await.unwrap();
                let text = String::from_utf8_lossy(&buf[..n]);
                let lower = text.to_lowercase();
                let path = text.split_whitespace().nth(1).unwrap_or("");
                let (status, mime, extra, body) = if path == "/seed" {
                    (
                        200,
                        "text/html",
                        "Set-Cookie: atlas_cookie=present; HttpOnly; SameSite=Lax; Path=/\r\n",
                        "<main>Cookie set by B</main>".to_owned(),
                    )
                } else if path.starts_with("/items?") && lower.contains("atlas_cookie=present") {
                    // Page requests can be blocked by CORS; process requests must retain page context.
                    if lower.contains("sec-fetch-mode:") { /* browser request */
                    } else {
                        assert!(lower.contains(&format!("origin: {expected}\r\n")));
                        assert!(lower.contains(&format!("referer: {expected}/")));
                        assert!(lower.contains("mozilla/5.0"));
                    }
                    let n = seen.fetch_add(1, Ordering::SeqCst) + 1;
                    (
                        200,
                        "application/json",
                        "",
                        json!({"items":[{"title":format!("Fresh {n}"),"revision":n}]}).to_string(),
                    )
                } else if path == "/oversized" {
                    (200, "application/json", "", "x".repeat(1024 * 1024 + 1))
                } else if path == "/redirect" {
                    (
                        302,
                        "text/plain",
                        "Location: http://127.0.0.1:1/forbidden\r\n",
                        String::new(),
                    )
                } else {
                    (
                        401,
                        "application/json",
                        "",
                        json!({"error":"cookie required"}).to_string(),
                    )
                };
                // Deliberately no Access-Control-Allow-* headers on any B response.
                let response=format!("HTTP/1.1 {status} Test\r\nContent-Type: {mime}\r\n{extra}Content-Length: {}\r\nConnection: close\r\n\r\n{body}",body.len());
                let _ = socket.write_all(response.as_bytes()).await;
            });
        }
    });
    let api_for_page = api_origin.clone();
    let page_server = tokio::spawn(async move {
        loop {
            let (mut socket, _) = page_listener.accept().await.unwrap();
            let mut buf = [0; 8192];
            let _ = socket.read(&mut buf).await;
            let body = format!("<main>Origin A</main><script>fetch('{api_for_page}/items?q=observed',{{credentials:'include'}}).catch(()=>{{}})</script>");
            let response=format!("HTTP/1.1 200 OK\r\nContent-Type: text/html\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",body.len());
            let _ = socket.write_all(response.as_bytes()).await;
        }
    });
    let browser = webjit_cdp::Browser::connect(&cdp).await?;
    let target = browser.new_target("about:blank", true).await?;
    let page = browser.attach(&target).await?;
    let surface = Arc::new(BrowserSurface(page.clone()));
    surface.navigate(&format!("{api_origin}/seed")).await?;
    surface.navigate(&format!("{page_origin}/")).await?;
    // Wait for the page script to observe B; a real browser fetch must fail CORS.
    for _ in 0..100 {
        if page
            .conn
            .recording
            .lock()
            .unwrap()
            .observed_origins(&page.session)
            .contains(&api_origin)
        {
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(20)).await;
    }
    assert_eq!(page.js(&format!("fetch('{api_origin}/items?q=blocked',{{credentials:'include'}}).then(()=>false).catch(()=>true)")).await?, true);
    let first = Executor::new(surface.clone()).with_sdk(None).run_python(&format!(
        "r = fetch('{api_origin}/items?q=recorded')\nassert r['status'] == 200\ndone(str(r['body']['items'][0]['revision']))")).await;
    assert_eq!(first.status, Status::Done, "{}", first.reason);
    let recorded_revision = first.answer.parse::<usize>()?;
    page.conn.flush_recording().await;
    let tmp = Temp::new();
    let atlas = tmp.0.join("atlas");
    let run = tmp.0.join("run");
    std::fs::create_dir_all(&run)?;
    let recording = run.join("requests.jsonl");
    let rows = webjit_jit::collect::records(&page.conn);
    std::fs::write(
        &recording,
        rows.iter()
            .map(|r| webjit_cdp::recording::jsonl(r).unwrap() + "\n")
            .collect::<String>(),
    )?;
    webjit_jit::ingest::ingest(&recording, &atlas).await?;
    let sdk = webjit_program::sdk::Sdk::load(&atlas, &page_origin)
        .map_err(anyhow::Error::msg)?
        .unwrap();
    let endpoint = sdk
        .endpoints
        .iter()
        .find(|e| {
            e["generated"] == true
                && e["origin"] == api_origin
                && e["template"].as_str().unwrap().starts_with("/items?")
        })
        .unwrap();
    let function = endpoint["function"].as_str().unwrap();
    let source = format!("rows = site.{function}('fresh')\nassert rows[0]['revision'] > {recorded_revision}\nr = fetch('{api_origin}/items?q=direct')\nassert r['status'] == 200\ndone(rows[0]['title'])");
    let fresh = Executor::new(surface.clone())
        .with_sdk(Some(sdk))
        .run_python(&source)
        .await;
    assert_eq!(fresh.status, Status::Done, "{}", fresh.reason);
    assert!(fresh.answer.starts_with("Fresh "));
    assert!(page
        .fetch(
            &format!("{api_origin}/items?q=write"),
            "POST",
            Value::Null,
            Value::Null,
            false,
            vec![api_origin.clone()]
        )
        .await
        .is_err());
    assert!(page
        .fetch(
            &format!("{api_origin}/oversized"),
            "GET",
            Value::Null,
            Value::Null,
            false,
            vec![api_origin.clone()]
        )
        .await
        .unwrap_err()
        .to_string()
        .contains("1 MiB"));
    assert!(page
        .fetch(
            &format!("{api_origin}/redirect"),
            "GET",
            Value::Null,
            Value::Null,
            false,
            vec![api_origin]
        )
        .await
        .unwrap_err()
        .to_string()
        .contains("refused redirect"));
    browser.close_target(&target).await?;
    api_server.abort();
    page_server.abort();
    Ok(())
}

/// A real recording program learns on A; B contributes only its first document.
/// In particular no response from B's API can train or repair the transferred SDK.
async fn platform_cross_host(
    source: &str,
    target: &str,
    route: &str,
    platform: &str,
) -> Result<()> {
    let cdp = std::env::var("WEBJIT_CDP")?;
    let browser = webjit_cdp::Browser::connect(&cdp).await?;
    let tab = browser.new_target("about:blank", true).await?;
    let page = browser.attach(&tab).await?;
    let surface = Arc::new(BrowserSurface(page.clone()));
    let tmp = Temp::new();
    let atlas = tmp.0.join("atlas");
    let visit = async {
        page.cmd("Page.navigate", json!({"url":format!("{source}/")})).await?;
        for _ in 0..200 {
            if page.eval("location.origin").await? == source && page.eval("document.readyState").await? == "complete" { break; }
            tokio::time::sleep(std::time::Duration::from_millis(50)).await;
        }
        assert_eq!(page.eval("location.origin").await?, source);
        // This is the normal read-only host program which learns a site's data call.
        let first = Executor::new(surface.clone()).with_sdk(None).run_python(&format!(
            "r = fetch({})\nassert r['status'] == 200\ndone('recorded')", json!(format!("{source}{route}"))
        )).await;
        assert_eq!(first.status, Status::Done, "{}", first.reason);
        page.conn.flush_recording().await;
        let recorded = webjit_jit::collect::records(&page.conn);
        let source_host = url::Url::parse(source)?.host_str().unwrap().to_owned();
        let report = webjit_jit::ingest::compile_host(&recorded, &atlas.join(source_host)).await?;
        assert_eq!(report["platforms"][source]["id"], platform);
        let shared_file = atlas.join(".platforms").join(platform).join("endpoints.json");
        let shared_before = std::fs::read(&shared_file)?;
        let shared: Vec<Value> = serde_json::from_slice(&shared_before)?;
        println!("compile_host={source} platform={platform} confidence={} signatures={}", report["platforms"][source]["confidence"], json!(shared.iter().map(|e| &e["signature"]).collect::<Vec<_>>()));
        let target_host = url::Url::parse(target)?.host_str().unwrap().to_owned();
        assert!(!atlas.join(&target_host).exists(), "B must be an unseen atlas host");
        page.cmd("Page.navigate", json!({"url":format!("{target}/")})).await?;
        for _ in 0..400 {
            if page.eval("location.origin").await? == target && page.eval("document.readyState").await? == "complete" { break; }
            tokio::time::sleep(std::time::Duration::from_millis(50)).await;
        }
        assert_eq!(page.eval("location.origin").await?, target);
        page.conn.flush_recording().await;
        let documents: Vec<_> = webjit_jit::collect::records(&page.conn).into_iter().filter(|r| {
            r["origin"] == target && r["request"]["resource_type"] == "Document"
                && r["response"]["mime"].as_str().unwrap_or("").contains("html")
        }).collect();
        assert!(!documents.is_empty(), "B's normal document must be recorded");
        let detected = webjit_jit::platform::fingerprint(&documents, target);
        assert_eq!(detected["id"], platform, "{detected}");
        // Passive registration after B's normal document visit. No B API is compiled.
        webjit_jit::ingest::compile_host(&documents, &atlas.join(&target_host)).await?;
        assert_eq!(std::fs::read(&shared_file)?, shared_before);
        let sdk = webjit_program::sdk::Sdk::load(&atlas, target).map_err(anyhow::Error::msg)?.unwrap();
        let e = sdk.endpoints.iter().find(|e| e["platform"] == platform && e["template"].as_str().unwrap().split('?').next() == route.split('?').next()).unwrap();
        assert_eq!(e["origin"], target);
        let function = e["function"].as_str().unwrap();
        let args = e["params"].as_array().unwrap().iter().map(|p| {
            // Cast numeric query examples to the generated argument types.
            let value = webjit_jit::pagination::cast(&p["example"], p["type"].as_str().unwrap()).unwrap_or(p["example"].clone());
            webjit_jit::naming::repr(&value)
        }).collect::<Vec<_>>().join(", ");
        let program = format!("rows = site.{function}({args})\nassert len(rows) > 0\ndone(str({{'row_count':len(rows), 'sample':rows[0]}}))");
        println!("target_host={target} platform={platform} confidence={} program={program}",detected["confidence"]);
        let result = Executor::new(surface).with_sdk(Some(sdk)).run_python(&program).await;
        println!("target_host={target} status={:?} result={} reason={}",result.status,result.answer,result.reason);
        assert_eq!(result.status, Status::Done, "{}", result.reason);
        let records = webjit_jit::collect::records(&page.conn);
        let request = records.iter().rev().find(|r| r["request"]["url"].as_str().is_some_and(|u| u.starts_with(target) && u.contains(route.split('?').next().unwrap()))).unwrap();
        assert_eq!(request["response"]["status"],200);
        assert!(request["request"]["url"].as_str().unwrap().starts_with(&format!("{target}/")));
        Ok::<_, anyhow::Error>(())
    }.await;
    browser.close_target(&tab).await?;
    visit
}

#[tokio::test]
#[ignore = "public MediaWiki hosts; requires isolated stock Chromium at WEBJIT_CDP"]
async fn mediawiki_cross_host_platform_program() -> Result<()> {
    platform_cross_host(
        "https://en.wikipedia.org",
        "https://www.mediawiki.org",
        "/w/api.php?action=query&list=search&srsearch=Rust&format=json&srlimit=3",
        "mediawiki",
    )
    .await
}

#[tokio::test]
#[ignore = "public WordPress hosts; requires isolated stock Chromium at WEBJIT_CDP"]
async fn wordpress_cross_host_platform_program() -> Result<()> {
    platform_cross_host(
        "https://wptavern.com",
        "https://ma.tt",
        "/wp-json/wp/v2/search?search=wordpress&per_page=3",
        "wordpress",
    )
    .await
}
