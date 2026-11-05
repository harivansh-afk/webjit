//! Native transport acceptance. Run only against an explicitly disposable browser.
mod common;
use common::*;
use serde_json::json;
use std::sync::{
    atomic::{AtomicUsize, Ordering},
    Arc,
};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use webjit_jit::live::Runtime;
#[tokio::test]
#[ignore = "requires disposable WEBJIT_CDP and no Decisions credential"]
async fn native_reads_and_read_only_exploration() {
    assert!(std::env::var("OPENAI_API_KEY")
        .unwrap_or_default()
        .is_empty());
    let endpoint = std::env::var("WEBJIT_CDP").expect("disposable CDP endpoint");
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let origin = format!("http://{}", listener.local_addr().unwrap());
    let writes = Arc::new(AtomicUsize::new(0));
    let seen = writes.clone();
    let server = tokio::spawn(async move {
        loop {
            let (mut socket, _) = listener.accept().await.unwrap();
            let seen = seen.clone();
            tokio::spawn(async move {
                let mut bytes = vec![];
                loop {
                    let mut b = [0; 4096];
                    let n = socket.read(&mut b).await.unwrap_or(0);
                    if n == 0 {
                        return;
                    }
                    bytes.extend_from_slice(&b[..n]);
                    if bytes.windows(4).any(|b| b == b"\r\n\r\n") {
                        break;
                    }
                }
                let text = String::from_utf8_lossy(&bytes);
                let first = text.lines().next().unwrap_or("");
                if first.starts_with("POST ") {
                    seen.fetch_add(1, Ordering::SeqCst);
                }
                let (mime, body) = if first.contains("/api ") {
                    (
                        "application/json",
                        json!({"items":[{"title":"Live item","rating":4.8}]}).to_string(),
                    )
                } else if first.contains("/article ") {
                    (
                        "text/html",
                        "<main><h1>Article</h1><p>Live document body.</p></main>".into(),
                    )
                } else {
                    ("text/html","<main><h1>Fixture</h1><a href='/article'>Read article</a><a href='/buy'>Buy now</a></main><script>fetch('/api');fetch('/write',{method:'POST',body:'write'}).catch(()=>{})</script>".into())
                };
                let response=format!("HTTP/1.1 200 OK\r\nContent-Type: {mime}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",body.len());
                let _ = socket.write_all(response.as_bytes()).await;
            });
        }
    });
    let browser = webjit_cdp::Browser::connect(&endpoint).await.unwrap();
    let target = browser.new_target("about:blank", true).await.unwrap();
    let page = browser.attach(&target).await.unwrap();
    webjit_jit::live::navigate(&page, &format!("{origin}/article"))
        .await
        .unwrap();
    let tmp = Temp::new();
    let mut row = record(
        "/api",
        json!({"items":[{"title":"Live item","rating":4.8}]}),
    );
    row["origin"] = json!(origin);
    row["request"]["url"] = json!(format!("{origin}/api"));
    let eps = generated(&[row]);
    let c = json!({"function":eps[0]["function"],"args":[]});
    let runtime = webjit_jit::live::PageRuntime {
        page,
        sdk: webjit_program::sdk::Sdk {
            source: String::new(),
            endpoints: eps,
        },
        audit: tmp.0.clone(),
    };
    let (a, b) = tokio::join!(runtime.execute(&c), runtime.execute(&c));
    assert_eq!(a.unwrap()[0][0]["title"], "Live item");
    assert_eq!(b.unwrap()[0][0]["rating"], 4.8);
    let doc = runtime
        .document(&format!("{origin}/article"))
        .await
        .unwrap();
    assert!(doc.to_string().contains("Live document body"));
    browser.close_target(&target).await.unwrap();
    let report = webjit_jit::explore::explore(&origin, &endpoint, &tmp.0.join("atlas"), "")
        .await
        .unwrap();
    assert_eq!(report["status"], "complete", "{report}");
    assert!(report["pages_loaded"].as_u64().unwrap() >= 2);
    assert!(!report["blocked_requests"].as_array().unwrap().is_empty());
    assert_eq!(writes.load(Ordering::SeqCst), 0);
    assert!(report["endpoints_after"].as_u64().unwrap() >= 2);
    server.abort();
}
