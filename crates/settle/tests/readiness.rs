//! Offline live tests: use an isolated stock Chromium via WEBJIT_CDP.
use anyhow::Result;
use serde_json::json;
use std::time::Duration;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use webjit_cdp::Browser;
use webjit_settle::Settler;

#[tokio::test]
#[ignore = "requires disposable stock Chromium at WEBJIT_CDP"]
async fn worker_and_bounded_background_network_keep_content_fences() -> Result<()> {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
    let base = format!("http://{}", listener.local_addr()?);
    let release = std::sync::Arc::new(tokio::sync::Notify::new());
    let held = release.clone();
    let server = tokio::spawn(async move {
        let mut handlers = tokio::task::JoinSet::new();
        loop {
            tokio::select! {
                connection = listener.accept() => {
                    let Ok((mut stream, _)) = connection else { break };
                    let held = held.clone();
                    handlers.spawn(async move {
                        let mut bytes = [0; 8192];
                        let n = stream.read(&mut bytes).await.unwrap_or(0);
                        let request = String::from_utf8_lossy(&bytes[..n]);
                        let path = request.split_whitespace().nth(1).unwrap_or("/");
                        if path == "/slow-body" {
                            let _ = stream.write_all(b"HTTP/1.1 200 OK\r\nContent-Type: text/plain\r\nContent-Length: 5\r\nConnection: close\r\n\r\n").await;
                            tokio::time::sleep(Duration::from_millis(600)).await;
                            let _ = stream.write_all(b"FRESH").await;
                            return;
                        }
                        let (mime, body) = if path == "/worker.js" {
                            ("text/javascript", "setTimeout(()=>postMessage('WORKER-FRESH'),250)".to_string())
                        } else if path == "/held" {
                            held.notified().await;
                            ("text/plain", "BACKGROUND".to_string())
                        } else if path == "/slow" {
                            // Inside the 500 ms data cohort, past the 100 ms post-load tail.
                            tokio::time::sleep(Duration::from_millis(400)).await;
                            ("text/plain", "FRESH".to_string())
                        } else {
                            let script = match path {
                                "/worker" => "main.textContent='Loading…';const w=new Worker('/worker.js');w.onmessage=e=>main.textContent=e.data;",
                                "/foreign" => "const frame=document.createElement('iframe');frame.sandbox='';frame.src=location.origin.replace('127.0.0.1','localhost')+'/child';main.append(frame);",
                                "/sameframe" => "const frame=document.createElement('iframe');frame.src='/busy';main.append(frame);",
                                "/load-timer" => "onload=()=>setTimeout(()=>main.textContent='FRESH',300);",
                                "/load-fetch" => "onload=()=>fetch('/slow').then(r=>r.text()).then(t=>main.textContent=t);",
                                "/frame-callback" => "requestAnimationFrame(()=>main.textContent='FRESH');",
                                "/idle-callback" => "requestIdleCallback(()=>main.textContent='FRESH');",
                                "/timer-chain" => "setTimeout(()=>queueMicrotask(()=>setTimeout(()=>main.textContent='FRESH',300)),300);",
                                "/busy" => "onload=()=>{main.setAttribute('aria-busy','true');fetch('/slow').then(r=>r.text()).then(t=>{main.textContent=t;main.removeAttribute('aria-busy')})};",
                                "/scheduled" => "onload=()=>setTimeout(()=>fetch('/slow').then(r=>r.text()).then(t=>main.textContent=t),0);",
                                _ => "",
                            };
                            ("text/html", format!("<!doctype html><main>INITIAL</main><script>const main=document.querySelector('main');{script}</script>"))
                        };
                        let response = format!("HTTP/1.1 200 OK\r\nContent-Type: {mime}; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",body.len());
                        let _ = stream.write_all(response.as_bytes()).await;
                    });
                }
                _ = handlers.join_next(), if !handlers.is_empty() => {}
            }
        }
    });
    let browser = Browser::connect(&std::env::var("WEBJIT_CDP")?).await?;
    let target = browser.new_target("about:blank", true).await?;
    let result = async {
        let page = browser.attach(&target).await?;
        let settler = Settler::attach(page.clone()).await?;
        let (mut events, session) = page.events();
        for (path, expected) in [("worker", "WORKER-FRESH"),
            ("foreign", "INITIAL"),
            ("sameframe", "INITIAL"), ("background", "INITIAL"),
            ("background-timer", "INITIAL"), ("body-consumer", "FRESH"),
            ("frame-callback", "FRESH"), ("idle-callback", "FRESH"),
            ("load-timer", "FRESH"), ("load-fetch", "FRESH"),
            ("timer-chain", "FRESH"), ("busy", "FRESH"), ("scheduled", "FRESH")] {
            page.cmd("Page.navigate", json!({"url":format!("{base}/{path}")})).await?;
            if matches!(path, "background" | "background-timer" | "body-consumer") {
                assert!(settler.settle().await?, "initial document load");
                page.eval(match path {
                    "background" => "fetch('/held');void 0",
                    "body-consumer" => "fetch('/slow-body').then(r=>r.text()).then(t=>document.querySelector('main').textContent=t);void 0",
                    _ => "setTimeout(()=>{},60000);void 0",
                }).await?;
            }
            let ready = settler.settle().await?;
            if !ready {
                let state = page.eval("JSON.stringify({state:document.readyState,pending:__webjitQuiet.pending,version:__webjitQuiet.version,certified:__webjitQuiet.certified,ready:__webjitQuiet.ready(),busy:__webjitQuiet.scanBusy(),frames:Array.from(document.querySelectorAll('iframe')).map(f=>{const d=f.contentDocument,q=d?.defaultView?.__webjitQuiet;return {state:d?.readyState,pending:q?.pending,version:q?.version,certified:q?.certified,ready:q?.ready(),text:d?.body?.innerText}})})").await?;
                let mut pending = std::collections::BTreeMap::new();
                while let Ok(event) = events.try_recv() {
                    if event.session.as_deref() != Some(session.as_str()) { continue; }
                    let id = event.params["requestId"].as_str().unwrap_or_default().to_owned();
                    match event.method.as_str() {
                        "Network.requestWillBeSent" => { pending.insert(id,event.params); }
                        "Network.loadingFinished" | "Network.loadingFailed" => { pending.remove(&id); }
                        "Page.frameDetached" => { pending.retain(|_,p| p["frameId"] != event.params["frameId"]); }
                        _ => {}
                    }
                }
                panic!("{path} did not settle: {state}; pending {pending:?}");
            }
            assert_eq!(page.eval("document.querySelector('main').textContent").await?, expected, "{path}");
            if path == "background" {
                // The response is released only after readiness: no timing race.
                release.notify_one();
            }
            if path == "sameframe" {
                assert_eq!(page.eval("document.querySelector('iframe').contentDocument.querySelector('main').textContent").await?, "FRESH");
            }
        }
        // Input dispatch keeps its data requests blocking for the whole cohort
        // window, even after the page-load tail.
        settler.mark_action(None).await?;
        page.eval("document.querySelector('main').textContent='ACTION-STALE';fetch('/slow').then(r=>r.text()).then(t=>document.querySelector('main').textContent=t);void 0").await?;
        assert!(settler.settle().await?);
        assert_eq!(page.eval("document.querySelector('main').textContent").await?, "FRESH");
        Ok::<_, anyhow::Error>(())
    }.await;
    let closed = browser.close_target(&target).await;
    server.abort();
    closed?;
    result
}
