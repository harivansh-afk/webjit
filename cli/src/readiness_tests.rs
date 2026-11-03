//! No-model regression fixtures on an explicitly supplied disposable Chrome.
use crate::surface::ChromeSurface;
use anyhow::Result;
use bdu_cdp::Browser;
use bdu_core::{Surface, Target};
use bdu_program::{parse, Executor, Status};
use std::{
    collections::HashMap,
    sync::Arc,
    time::{Duration, Instant},
};
use tokio::io::{AsyncReadExt, AsyncWriteExt};

#[tokio::test]
#[ignore = "requires private headless Chrome at BDU_CDP (19239); no model calls"]
async fn delayed_document_xhr_read_and_spinner_cap() -> Result<()> {
    let endpoint = std::env::var("BDU_CDP")?;
    assert!(endpoint.ends_with(":19239"));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
    let root = format!("http://{}", listener.local_addr()?);
    let server = tokio::spawn(async move {
        while let Ok((mut socket, _)) = listener.accept().await {
            tokio::spawn(async move {
                let mut buf = [0; 4096];
                let n = socket.read(&mut buf).await.unwrap_or(0);
                let request = String::from_utf8_lossy(&buf[..n]);
                let path = request.split_whitespace().nth(1).unwrap_or("/");
                let body = match path {
                    "/stream" => "<title>Stream</title><main>Streaming content</main>",
                    "/xhr" => r#"<title>XHR</title><button onclick="const x=new XMLHttpRequest();x.open('GET','/data');x.onload=()=>document.querySelector('main').innerHTML=x.responseText;x.send()">Fetch</button><main aria-busy="true">Loading</main><script>new MutationObserver(()=>{if(document.querySelector('li'))document.querySelector('main').removeAttribute('aria-busy')}).observe(document.querySelector('main'),{childList:true})</script>"#,
                    "/data" => "<ul><li>XHR result</li></ul>",
                    "/timer" => r#"<title>Timer</title><nav>Already here</nav><main></main><script>window.render=()=>setTimeout(()=>document.querySelector('main').innerHTML='<ul><li>Delayed result</li></ul>',600)</script>"#,
                    "/spinner" => "<title>Spinner</title><main><div role='progressbar'>Loading...</div></main>",
                    _ => "<main>Ready</main>",
                };
                if path == "/data" {
                    tokio::time::sleep(Duration::from_millis(600)).await;
                }
                let header = format!("HTTP/1.1 200 OK\r\nContent-Type: text/html\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",body.len());
                let _ = socket.write_all(header.as_bytes()).await;
                if path == "/stream" {
                    tokio::time::sleep(Duration::from_millis(600)).await;
                }
                let _ = socket.write_all(body.as_bytes()).await;
            });
        }
    });
    let browser = Browser::connect(&endpoint).await?;
    let id = browser.new_target("about:blank", false).await?;
    let result: Result<()> = async {
        let surface = Arc::new(ChromeSurface::attach(&browser, &id, false).await?);
        surface.navigate(&format!("{root}/stream")).await?;
        assert!(surface.settle().await?);
        assert_eq!(surface.page.eval("document.readyState").await?, "complete");
        assert!(surface
            .tree()
            .await?
            .root
            .text()
            .contains("Streaming content"));
        // Arm delayed rendering only after settle, isolating readiness at the read
        // from any help supplied by either engine's action wait.
        for read in [
            "read result = main",
            "read all result = list",
            "read lines result = list",
            "expect text \"Delayed result\"\nread result = main",
            "expect list\nread result = main",
        ] {
            surface.navigate(&format!("{root}/timer")).await?;
            surface.settle().await?;
            surface.page.eval("render()").await?;
            let began = Instant::now();
            let outcome = Executor::new(surface.clone())
                .run(
                    &parse(&format!("{read}\nreturn {{result}}"))?,
                    HashMap::new(),
                )
                .await;
            assert_eq!(outcome.status, Status::Done, "{read}: {}", outcome.reason);
            assert!(outcome.answer.contains("Delayed result"), "{outcome:?}");
            assert!(began.elapsed() >= Duration::from_millis(500));
            assert!(began.elapsed() < Duration::from_secs(3));
        }
        // DOM can become ready inside the normal 500 ms snapshot cache window.
        surface.navigate(&format!("{root}/timer")).await?;
        surface.settle().await?;
        surface.tree().await?;
        surface.page.eval("setTimeout(()=>document.querySelector('main').innerHTML='<ul><li>Cached race result</li></ul>',100)").await?;
        tokio::time::sleep(Duration::from_millis(150)).await;
        let fresh = surface.read_tree(None, false, None).await?;
        assert!(fresh.root.text().contains("Cached race result"));
        surface.navigate(&format!("{root}/xhr")).await?;
        surface.settle().await?;
        let outcome = Executor::new(surface.clone())
            .run(
                &parse("click button Fetch\nread result = list\nreturn {result}")?,
                HashMap::new(),
            )
            .await;
        assert_eq!(outcome.status, Status::Done, "{}", outcome.reason);
        assert!(outcome.answer.contains("XHR result"));
        // Never resolve a spinner as evidence; the deadline is shared across retries.
        surface.navigate(&format!("{root}/spinner")).await?;
        surface.settle().await?;
        let began = Instant::now();
        let target = Target {
            role: "main".into(),
            name: String::new(),
            index: 0,
            r#ref: None,
            variable: None,
        };
        let error = surface
            .read_tree(Some(&target), false, None)
            .await
            .unwrap_err();
        assert!(
            error.to_string().starts_with("no element matches main"),
            "{error}"
        );
        assert!(began.elapsed() >= Duration::from_millis(2900));
        assert!(began.elapsed() < Duration::from_millis(3600));
        Ok(())
    }
    .await;
    browser.close_target(&id).await?;
    server.abort();
    result
}
