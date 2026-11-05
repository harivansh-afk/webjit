//! Local-only acceptance: an owned headless Chrome and an ephemeral HTTP fixture.
use anyhow::{Context, Result};
use webjit_core::{resolve, Surface};
use serde_json::{json, Value};
use std::{
    process::{Child, Command, Stdio},
    sync::Arc,
    time::Duration,
};
use tokio::io::{AsyncReadExt, AsyncWriteExt};

struct Chrome {
    child: Child,
    profile: std::path::PathBuf,
}
impl Drop for Chrome {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
        let _ = std::fs::remove_dir_all(&self.profile);
    }
}

#[tokio::test]
#[ignore = "requires a disposable headless Chromium; run explicitly with --ignored"]
async fn recorder_headless_chrome() -> Result<()> {
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)?
        .as_nanos();
    let profile = std::env::temp_dir().join(format!("webjit-recorder-test-{stamp}"));
    let child =
        Command::new(std::env::var("WEBJIT_TEST_CHROME").unwrap_or_else(|_| "chromium".into()))
            .args([
                "--headless=new",
                "--no-sandbox",
                "--disable-gpu",
                "--disable-extensions",
                "--no-proxy-server",
                "--no-first-run",
                "--remote-debugging-port=0",
            ])
            .arg(format!("--user-data-dir={}", profile.display()))
            .arg("about:blank")
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()?;
    let chrome = Chrome { child, profile };
    let port = tokio::time::timeout(Duration::from_secs(20), async {
        loop {
            if let Ok(port) = std::fs::read_to_string(chrome.profile.join("DevToolsActivePort")) {
                break port.lines().next().unwrap().to_string();
            }
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
    })
    .await?;
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
    let root = format!("http://{}", listener.local_addr()?);
    let remote = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
    let remote_origin = format!("http://{}", remote.local_addr()?);
    let remote_hits = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let hits = remote_hits.clone();
    let cors_origin = root.clone();
    let remote_server = tokio::spawn(async move {
        while let Ok((mut socket, _)) = remote.accept().await {
            let mut request = [0; 4096];
            let _ = socket.read(&mut request).await;
            hits.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            let response = format!("HTTP/1.1 200 OK\r\nAccess-Control-Allow-Origin: {cors_origin}\r\nAccess-Control-Allow-Credentials: true\r\nContent-Type: application/json\r\nContent-Length: 11\r\nConnection: close\r\n\r\n{{\"ok\":true}}");
            let _ = socket.write_all(response.as_bytes()).await;
            let _ = socket.shutdown().await;
        }
    });
    let redirect_origin = remote_origin.clone();
    let server = tokio::spawn(async move {
        while let Ok((mut socket, _)) = listener.accept().await {
            let redirect_origin = redirect_origin.clone();
            tokio::spawn(async move {
                let mut buf = Vec::new();
                loop {
                    let mut chunk = [0; 4096];
                    let n = socket.read(&mut chunk).await.unwrap_or(0);
                    if n == 0 {
                        return;
                    }
                    buf.extend_from_slice(&chunk[..n]);
                    if let Some(at) = buf.windows(4).position(|v| v == b"\r\n\r\n") {
                        let headers = String::from_utf8_lossy(&buf[..at]);
                        let length = headers
                            .lines()
                            .find_map(|l| {
                                l.split_once(':')
                                    .filter(|(k, _)| k.eq_ignore_ascii_case("content-length"))
                                    .and_then(|(_, v)| v.trim().parse::<usize>().ok())
                            })
                            .unwrap_or(0);
                        if buf.len() >= at + 4 + length {
                            break;
                        }
                    }
                }
                let request = String::from_utf8_lossy(&buf);
                let path = request.split_whitespace().nth(1).unwrap_or("/");
                let (mime, body) = match path {
                    "/" => ("text/html", r#"<title>Recorder</title><main><button onclick="const x=new XMLHttpRequest();x.open('GET','/api/search');x.setRequestHeader('Authorization','Bearer '+document.cookie);x.onload=()=>document.querySelector('output').textContent='Loaded';x.send()">Search</button><output></output></main>"#.to_string()),
                    "/large" => ("application/json", format!("[{}0]", "0,".repeat(600_000))),
                    "/text" => ("text/plain", "hello".into()),
                    _ => ("application/json", r#"{"items":[1,"two",true,null],"count":4}"#.into()),
                };
                let response = if path == "/sdk-json"
                    && (!request
                        .to_ascii_lowercase()
                        .contains("content-type: application/json")
                        || !request
                            .to_ascii_lowercase()
                            .contains("x-recorded: preserved"))
                {
                    "HTTP/1.1 415 Unsupported Media Type\r\nContent-Length: 0\r\nConnection: close\r\n\r\n".to_string()
                } else if path == "/allowed-redirect" {
                    "HTTP/1.1 302 Found\r\nLocation: /api/search\r\nContent-Length: 0\r\nConnection: close\r\n\r\n".to_string()
                } else if path == "/redirect" {
                    format!("HTTP/1.1 302 Found\r\nLocation: {redirect_origin}/forbidden\r\nContent-Length: 0\r\nConnection: close\r\n\r\n")
                } else {
                    format!("HTTP/1.1 200 OK\r\nContent-Type: {mime}\r\nSet-Cookie: secret=private-test; Path=/\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len())
                };
                let response = if request.starts_with("HEAD ") {
                    response.split_once("\r\n\r\n").unwrap().0.to_string() + "\r\n\r\n"
                } else {
                    response
                };
                // Small paced writes keep loopback fixtures reliable on the test host.
                let _ = socket.set_nodelay(true);
                for chunk in response.as_bytes().chunks(8192) {
                    if socket.write_all(chunk).await.is_err() {
                        return;
                    }
                    tokio::time::sleep(Duration::from_millis(1)).await;
                }
                let _ = socket.shutdown().await;
            });
        }
    });
    let browser = Arc::new(webjit_cdp::Browser::connect(&format!("http://127.0.0.1:{port}")).await?);
    let id = browser.new_target("about:blank", false).await?;
    let surface = Arc::new(crate::surface::ChromeSurface::attach(&browser, &id, false).await?);
    surface
        .navigate(&root)
        .await
        .context("fixture navigation")?;
    surface.settle().await.context("fixture settle")?;
    let tree = surface.tree().await?;
    let node = resolve(&tree, &webjit_program::parse_target("button Search")?)?;
    surface.click(node.r#ref).await.context("fixture click")?;
    let rows = surface.requests(Some("/api/search")).await?;
    assert_eq!(rows[0]["action"], 1, "{rows}");
    assert_eq!(rows[0]["body"]["count"], 4);
    {
        let log = browser.conn.recording.lock().unwrap();
        let xhr = log
            .rows
            .iter()
            .find(|r| r["request"]["resource_type"] == "XHR")
            .unwrap();
        assert_eq!(xhr["action"]["kind"], "click");
        assert_eq!(xhr["action"]["target"], "button \"Search\"");
        assert_eq!(xhr["request"]["headers"]["Authorization"], "<redacted>");
        assert!(log.rows[0]["action"].is_null());
        assert!(xhr["timing"]["started_ms"].as_u64() >= xhr["action"]["mark_ms"].as_u64());
    }
    let brief = surface.brief(1500).await.context("fixture brief")?;
    let baseline = webjit_lift::compact(&surface.tree().await?, 1500, false);
    if std::env::var("WEBJIT_BRIEF_DATA").ok().as_deref() == Some("1") {
        let without_hint = brief
            .lines()
            .filter(|l| !l.starts_with("data:"))
            .collect::<Vec<_>>()
            .join("\n");
        assert_eq!(without_hint.as_bytes(), baseline.as_bytes());
        assert!(brief.contains("\ndata:"));
    } else {
        assert_eq!(brief.as_bytes(), baseline.as_bytes());
    }
    let mut exec = webjit_program::Executor::new(surface.clone());
    let result = exec.run_python(r#"
rows = requests('/api/search')
assert rows[0]['body']['items'] == [1, 'two', True, None]
assert js('({text:"hello", n:42, yes:true, nil:null, a:[1,2]})') == {'text':'hello','n':42,'yes':True,'nil':None,'a':[1,2]}
assert js('123n') == '123'
assert js('(()=>{const x={a:1};return [x,x]})()') == [{'a':1},{'a':1}]
assert js('undefined') == 'undefined'
assert js('document.querySelector("button")') == '[object HTMLButtonElement]'
r = fetch('/api/search')
assert r['status'] == 200 and r['body']['count'] == 4
assert fetch('/text')['body'] == 'hello'
assert fetch('/allowed-redirect')['body']['count'] == 4
for url in ['https://example.invalid/no', '//example.invalid/no', '/redirect']:
    refused = False
    try:
        fetch(url)
    except RuntimeError:
        refused = True
    assert refused
refused = False
try:
    fetch('/write', method='POST')
except RuntimeError:
    refused = True
assert refused
assert fetch('/write', method='POST', body={'q':[1,2]}, headers={'X-Test':'yes'}, allow_write=True)['status'] == 200
assert fetch('/api/search', method='HEAD')['status'] == 200
done('verified')
"#).await;
    assert_eq!(
        result.status,
        webjit_program::Status::Done,
        "{}",
        result.reason
    );
    assert_eq!(result.answer, "verified");
    let endpoints = vec![
        json!({"id":"json-post","function":"json_post","generated":true,
        "params":[],"origin":root,"page_origin":root,"observed_origins":[root],"template":"/sdk-json","method":"POST",
        "examples":[{"url":format!("{root}/sdk-json"),"headers":{"X-Recorded":"preserved"}}],
        "body":"{\"query\":\"read only\"}","safe":true,"safe_probability":1.0,"response_format":"json",
        "response_schema":{"type":"object"},"row_path":[],"row_fields":[{"name":"count","path":["count"]}]}),
    ];
    let sdk = webjit_program::sdk::Sdk {
        source: webjit_program::sdk::prelude(&endpoints).map_err(anyhow::Error::msg)?,
        endpoints,
    };
    let mut sdk_exec = webjit_program::Executor::new(surface.clone()).with_sdk(Some(sdk));
    let sdk_result = sdk_exec
        .run_python(
            "rows = site.json_post()\nassert rows[0]['count'] == 4\ndone('JSON header preserved')",
        )
        .await;
    assert_eq!(
        sdk_result.status,
        webjit_program::Status::Done,
        "{}",
        sdk_result.reason
    );

    assert_eq!(
        remote_hits.load(std::sync::atomic::Ordering::SeqCst),
        0,
        "refused redirect must not reach the server"
    );
    // An explicit atlas origin permits a cross-origin redirect while preserving CORS.
    let value = surface
        .page
        .fetch(
            &format!("{root}/redirect"),
            "GET",
            Value::Null,
            Value::Null,
            false,
            vec![remote_origin.clone()],
        )
        .await?;
    assert_eq!(value["body"]["ok"], true);
    // The page itself requests another URL; runtime recording then allows that origin.
    surface
        .js(&format!(
            "fetch({}).then(r=>r.json())",
            json!(format!("{remote_origin}/observed"))
        ))
        .await?;
    let value = surface
        .fetch(
            &format!("{remote_origin}/live"),
            "GET",
            Value::Null,
            Value::Null,
            false,
        )
        .await?;
    assert_eq!(value["body"]["ok"], true);

    let result = exec.run(&webjit_program::parse("requests rows = /api/search\nfetch data = /api/search\njs title = document.title\nreturn {title}")?, Default::default()).await;
    assert_eq!(
        result.status,
        webjit_program::Status::Done,
        "{}",
        result.reason
    );
    assert_eq!(result.answer, "\"Recorder\"");
    assert_eq!(
        surface
            .page
            .eval("fetch('/large').then(r=>r.text()).then(t=>t.length)")
            .await
            .context("fixture large fetch")?,
        1_200_003
    );
    surface.settle().await.context("fixture settle")?;
    let session = format!("recorder-test-{stamp}");
    let path = crate::session::persist_requests(&session, &browser.conn).await?;
    assert_eq!(
        crate::session::requests_path(&session)?.to_string_lossy(),
        path
    );
    let contents = std::fs::read_to_string(&path)?;
    assert!(!contents.contains("private-test"));
    let rows: Vec<Value> = contents
        .lines()
        .map(serde_json::from_str)
        .collect::<std::result::Result<_, _>>()?;
    for (i, row) in rows.iter().enumerate() {
        assert_eq!(row["seq"], i + 1);
        assert_eq!(row.as_object().unwrap().len(), 8);
        assert_eq!(row["origin"], root);
        assert!(row["timing"]["finished_ms"].is_number(), "{row}");
        if row["response"]["headers"].get("Set-Cookie").is_some() {
            assert_eq!(row["response"]["headers"]["Set-Cookie"], "<redacted>");
        }
    }
    let large = rows
        .iter()
        .find(|r| r["request"]["url"] == format!("{root}/large"))
        .unwrap();
    assert!(large["response"]["body"].is_null());
    assert_eq!(large["response"]["body_truncated"], true);
    assert_eq!(surface.requests(Some("not-present")).await?, json!([]));
    browser.close_target(&id).await?;
    server.abort();
    remote_server.abort();
    std::fs::remove_dir_all(std::path::Path::new(&path).parent().unwrap())?;
    let index = crate::session::path(&session).with_extension("requests");
    std::fs::remove_file(index)?;
    Ok(())
}
