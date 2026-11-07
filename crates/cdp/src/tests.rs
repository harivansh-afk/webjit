use crate::connection::MAX_CDP_BYTES;
use crate::*;
use futures_util::{SinkExt, StreamExt};
use serde_json::{json, Value};
use std::{collections::HashMap, time::Duration};
use tokio_tungstenite::tungstenite::Message;

#[test]
fn navigation_accepts_hosts_and_preserves_explicit_schemes() {
    for (input, expected) in [
        ("example.com", "https://example.com"),
        (" example.com/path ", "https://example.com/path"),
        ("localhost:8080/path", "https://localhost:8080/path"),
        ("127.0.0.1:8080", "https://127.0.0.1:8080"),
        ("//example.com", "https://example.com"),
        ("http://example.com", "http://example.com"),
        ("about:blank", "about:blank"),
        ("data:text/html,hello", "data:text/html,hello"),
        ("file:///tmp/test.html", "file:///tmp/test.html"),
        ("https://[", "https://["),
    ] {
        assert_eq!(super::navigation_url(input), expected);
    }
}

fn fetch_allowed(raw: &str, allowed: &[String]) -> bool {
    reqwest::Url::parse(raw).is_ok_and(|u| transport::permitted(&u, allowed))
}
#[test]
fn fetch_origin_policy() {
    let allowed = vec!["https://site.test".into(), "https://api.site.test".into()];
    assert!(fetch_allowed(
        "https://api.site.test/redirect-target",
        &allowed
    ));
    for url in [
        "https://site.test.evil/x",
        "https://site.test:444/",
        "https://user@site.test/",
        "file:///tmp/x",
        "https://unobserved.test/",
    ] {
        assert!(!fetch_allowed(url, &allowed), "{url}");
    }
}

async fn actor_page(method: &'static str, params: Value, result: Value) -> Page {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    tokio::spawn(async move {
        let (stream, _) = listener.accept().await.unwrap();
        let mut ws = tokio_tungstenite::accept_async(stream).await.unwrap();
        let request = ws.next().await.unwrap().unwrap();
        let request: Value = serde_json::from_str(request.to_text().unwrap()).unwrap();
        assert_eq!(request["method"], method);
        assert_eq!(request["params"], params);
        assert_eq!(request["sessionId"], "actor-test");
        let response = if let Some(error) = result.get("mockError") {
            json!({"id": request["id"], "error": {"message": error}})
        } else {
            json!({"id": request["id"], "result": result})
        };
        ws.send(Message::Text(response.to_string())).await.unwrap();
        // Keep the peer alive while the client drains a large response.
        let _ = ws.next().await;
    });
    Page {
        conn: Connection::connect_ws(&format!("ws://{address}"))
            .await
            .unwrap(),
        session: "actor-test".into(),
        target: "target-test".into(),
    }
}

#[tokio::test]
async fn repeated_attachment_and_lift_enable_domains_once() {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let server = tokio::spawn(async move {
        let (stream, _) = listener.accept().await.unwrap();
        let mut ws = tokio_tungstenite::accept_async(stream).await.unwrap();
        let mut calls = HashMap::<String, usize>::new();
        while let Some(Ok(request)) = ws.next().await {
            let request: Value = serde_json::from_str(request.to_text().unwrap()).unwrap();
            let method = request["method"].as_str().unwrap();
            *calls.entry(method.to_string()).or_default() += 1;
            let result = if method == "Target.attachToTarget" {
                json!({"sessionId":"reused"})
            } else {
                json!({})
            };
            ws.send(Message::Text(
                json!({"id":request["id"],"result":result}).to_string(),
            ))
            .await
            .unwrap();
            if method == "Browser.getVersion" {
                break;
            }
        }
        calls
    });
    let browser = Browser {
        conn: Connection::connect_ws(&format!("ws://{address}"))
            .await
            .unwrap(),
    };
    let first = browser.attach("tab").await.unwrap();
    first.enable_accessibility().await.unwrap();
    let second = browser.attach("tab").await.unwrap();
    second.enable_accessibility().await.unwrap();
    assert_eq!(first.session, second.session);
    browser
        .conn
        .send("Browser.getVersion", json!({}), None)
        .await
        .unwrap();
    let calls = server.await.unwrap();
    assert_eq!(calls.len(), 8);
    assert!(calls.values().all(|n| *n == 1), "{calls:?}");
}

#[tokio::test]
async fn cdp_errors_keep_chromes_reason_and_next_step() {
    let page = actor_page(
        "Page.navigate",
        json!({"url":"https://["}),
        json!({"mockError":"Cannot navigate to invalid URL"}),
    )
    .await;
    let error = page
        .cmd("Page.navigate", json!({"url":"https://["}))
        .await
        .unwrap_err()
        .to_string();
    assert!(error.contains("Page.navigate"), "{error}");
    assert!(error.contains("Cannot navigate to invalid URL"), "{error}");
    assert!(error.contains("check the URL"), "{error}");
}

#[tokio::test]
async fn replies_larger_than_default_frame_limit_work() {
    let text = "x".repeat(17 * 1024 * 1024);
    let page = actor_page(
        "Accessibility.getFullAXTree",
        json!({}),
        json!({"text": text}),
    )
    .await;
    let reply = page
        .cmd("Accessibility.getFullAXTree", json!({}))
        .await
        .unwrap();
    assert_eq!(reply["text"].as_str().unwrap().len(), 17 * 1024 * 1024);
}

#[tokio::test]
async fn oversized_frame_reports_size_instead_of_connection_closed() {
    use tokio::io::AsyncWriteExt;
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    tokio::spawn(async move {
        let (stream, _) = listener.accept().await.unwrap();
        let mut ws = tokio_tungstenite::accept_async(stream).await.unwrap();
        let _ = ws.next().await.unwrap().unwrap();
        let mut header = vec![0x81, 127];
        header.extend_from_slice(&((MAX_CDP_BYTES + 1) as u64).to_be_bytes());
        ws.get_mut().write_all(&header).await.unwrap();
    });
    let conn = Connection::connect_ws(&format!("ws://{address}"))
        .await
        .unwrap();
    let error = conn
        .send("Accessibility.getFullAXTree", json!({}), None)
        .await
        .unwrap_err()
        .to_string();
    assert!(error.contains("256 MiB frame/message limit"), "{error}");
    assert!(error.contains("smaller page"), "{error}");
}

#[tokio::test]
async fn unavailable_body_does_not_delay_a_run_for_the_command_timeout() {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let server = tokio::spawn(async move {
        let (stream, _) = listener.accept().await.unwrap();
        let mut ws = tokio_tungstenite::accept_async(stream).await.unwrap();
        for (method, params) in [
            (
                "Network.requestWillBeSent",
                json!({"requestId":"r", "documentURL":"https://example.com/", "type":"XHR", "request":{"url":"https://example.com/api","method":"GET"}}),
            ),
            (
                "Network.responseReceived",
                json!({"requestId":"r","response":{"status":200,"mimeType":"application/json"}}),
            ),
            (
                "Network.loadingFinished",
                json!({"requestId":"r","encodedDataLength":100}),
            ),
        ] {
            ws.send(Message::Text(
                json!({"method":method,"params":params,"sessionId":"s"}).to_string(),
            ))
            .await
            .unwrap();
        }
        let request = ws.next().await.unwrap().unwrap();
        let request: Value = serde_json::from_str(request.to_text().unwrap()).unwrap();
        assert_eq!(request["method"], "Network.getResponseBody");
        // Keep the socket open but never answer the body request.
        std::future::pending::<()>().await;
    });
    let conn = Connection::connect_ws(&format!("ws://{address}"))
        .await
        .unwrap();
    tokio::time::timeout(Duration::from_secs(1), async {
        while conn.recording.lock().unwrap().bodies_pending == 0 {
            tokio::task::yield_now().await;
        }
    })
    .await
    .unwrap();
    let stable_budget = conn.recording_timeout + Duration::from_secs(1);
    tokio::time::timeout(stable_budget, conn.flush_recording()).await
            .expect("recording must finish after the body request timeout, independently of latency samples");
    assert_eq!(conn.recording.lock().unwrap().bodies_pending, 0);
    assert_eq!(
        conn.recording.lock().unwrap().rows[0]["response"]["body_truncated"],
        true
    );
    assert!(conn.pending.lock().unwrap().is_empty());
    server.abort();
}

#[tokio::test]
async fn agent_invoke_preserves_effect_in_one_command() {
    let action = json!({"click": {"button": "left", "count": 1}});
    let result =
        json!({"result": "kOk", "message": "", "effect": {"requiresPageStabilization": true}});
    let page = actor_page(
        "Agent.invoke",
        json!({"nodeId": 42, "action": action}),
        result.clone(),
    )
    .await;
    assert_eq!(page.agent_invoke(42, action).await.unwrap(), result);
}

#[tokio::test]
async fn agent_invoke_fails_closed_on_actor_failure_or_missing_code() {
    for result in [
        json!({"result": "kInvalidDomNodeId", "message": "stale node"}),
        json!({}),
    ] {
        let page = actor_page(
            "Agent.invoke",
            json!({"nodeId": 42, "action": {"mouseMove": {}}}),
            result,
        )
        .await;
        assert!(page
            .agent_invoke(42, json!({"mouseMove": {}}))
            .await
            .is_err());
    }
}

#[tokio::test]
async fn agent_wait_preserves_completion_and_timeout_reasons() {
    for reason in ["monitorCompleted", "timeout", "frameGone"] {
        let page = actor_page(
            "Agent.waitStable",
            json!({"timeoutMs": 1500}),
            json!({"reason": reason}),
        )
        .await;
        assert_eq!(page.agent_wait_stable(1500).await.unwrap(), reason);
    }
}
#[tokio::test]
async fn engine_discovery_handles_registration_and_preserves_real_errors() {
    for (reply, expected) in [
        (json!({"reason":"timeout"}), Some(true)),
        (
            json!({"mockError":"'Agent.waitStable' wasn't found"}),
            Some(false),
        ),
        (
            json!({"mockError":"Requires --enable-agent-protocol"}),
            Some(false),
        ),
        (json!({"mockError":"target crashed"}), None),
    ] {
        let page = actor_page("Agent.waitStable", json!({"timeoutMs":1}), reply).await;
        let actual = page.agent_available().await;
        match expected {
            Some(value) => assert_eq!(actual.unwrap(), value),
            None => assert!(actual.is_err()),
        }
    }
}

#[tokio::test]
async fn discovery_then_repeated_native_calls_keep_the_same_session() {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let server = tokio::spawn(async move {
        let (stream, _) = listener.accept().await.unwrap();
        let mut ws = tokio_tungstenite::accept_async(stream).await.unwrap();
        for method in [
            "Agent.waitStable",
            "Agent.invoke",
            "Agent.waitStable",
            "Agent.waitStable",
        ] {
            let request = ws.next().await.unwrap().unwrap();
            let request: Value = serde_json::from_str(request.to_text().unwrap()).unwrap();
            assert_eq!(request["method"], method);
            assert_eq!(request["sessionId"], "direct-test");
            let result = if method == "Agent.invoke" {
                json!({"result":"kOk","effect":{"requiresPageStabilization":true}})
            } else {
                json!({"reason":"monitorCompleted"})
            };
            ws.send(Message::Text(
                json!({"id":request["id"],"result":result}).to_string(),
            ))
            .await
            .unwrap();
        }
    });
    let page = Page {
        conn: Connection::connect_ws(&format!("ws://{address}"))
            .await
            .unwrap(),
        session: "direct-test".into(),
        target: "target-test".into(),
    };
    assert!(page.agent_available().await.unwrap());
    page.agent_invoke(42, json!({"click":{}})).await.unwrap();
    for _ in 0..2 {
        assert_eq!(
            page.agent_wait_stable(1000).await.unwrap(),
            "monitorCompleted"
        );
    }
    server.await.unwrap();
}

/// The sitemap adapter exercises the same real process HTTP engine as program's
/// loopback fetch corpus; only the Chrome command side is a fake peer.
#[tokio::test]
async fn page_fetch_adapter_uses_canonical_engine_and_rejects_writes() {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    let http = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let origin = format!("http://{}", http.local_addr().unwrap());
    let expected = origin.clone();
    let http_task = tokio::spawn(async move {
        let (mut socket, _) = http.accept().await.unwrap();
        let mut request = [0; 8192];
        let n = socket.read(&mut request).await.unwrap();
        let request = String::from_utf8_lossy(&request[..n]).to_ascii_lowercase();
        assert!(request.starts_with("get /sitemap.xml "), "{request}");
        assert!(request.contains("cookie: sid=current\r\n"), "{request}");
        assert!(
            request.contains(&format!("referer: {expected}/page\r\n")),
            "{request}"
        );
        assert!(!request.contains("secret-query"), "{request}");
        let body = "<?xml version=\"1.0\"?><urlset/>";
        socket.write_all(format!("HTTP/1.1 200 OK\r\nContent-Type: application/xml\r\nSet-Cookie: fresh=ok; HttpOnly\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len()).as_bytes()).await.unwrap();
    });
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let page_url = format!("{origin}/page?secret-query=private#fragment");
    let ws_task = tokio::spawn(async move {
        let (stream, _) = listener.accept().await.unwrap();
        let mut ws = tokio_tungstenite::accept_async(stream).await.unwrap();
        let mut cookie_set = false;
        while let Some(Ok(message)) = ws.next().await {
            let request: Value = serde_json::from_str(message.to_text().unwrap()).unwrap();
            let result = match request["method"].as_str().unwrap() {
                "Runtime.evaluate" if request["params"]["expression"] == "location.href" => {
                    json!({"result":{"value":page_url}})
                }
                "Runtime.evaluate" => {
                    json!({"result":{"value":{"url":page_url,"language":"en-US"}}})
                }
                "Browser.getVersion" => json!({"userAgent":"Chrome/fixture"}),
                "Network.getCookies" => {
                    json!({"cookies":[{"name":"sid","value":"current","path":"/"}]})
                }
                "Network.setCookie" => {
                    assert_eq!(request["params"]["name"], "fresh");
                    assert_eq!(request["params"]["httpOnly"], true);
                    cookie_set = true;
                    json!({"success":true})
                }
                other => panic!("unexpected Chrome command {other}"),
            };
            ws.send(Message::Text(
                json!({"id":request["id"],"result":result}).to_string(),
            ))
            .await
            .unwrap();
            if request["params"]["expression"] == "location.href" {
                assert!(cookie_set);
                break;
            }
        }
    });
    let page = Page {
        conn: Connection::connect_ws(&format!("ws://{address}"))
            .await
            .unwrap(),
        session: "sitemap".into(),
        target: "owned".into(),
    };
    assert!(page
        .fetch("/sitemap.xml", "POST", Value::Null, json!({}), true, vec![])
        .await
        .unwrap_err()
        .to_string()
        .contains("read-only"));
    let result = page
        .fetch("/sitemap.xml", "GET", Value::Null, json!({}), false, vec![])
        .await
        .unwrap();
    assert_eq!(result["status"], 200);
    assert_eq!(result["transport"], "process");
    assert_eq!(result["set_cookie_applied"], 1);
    assert_eq!(result["body"], "<?xml version=\"1.0\"?><urlset/>");
    assert_eq!(page.conn.recording.lock().unwrap().rows.len(), 1);
    http_task.await.unwrap();
    ws_task.await.unwrap();
}
