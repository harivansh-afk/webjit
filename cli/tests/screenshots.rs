//! Explicit live check: WEBJIT_CDP must point to a disposable headless Chromium.
use anyhow::{ensure, Result};
use base64::Engine;
use serde_json::{json, Value};
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};
use tokio::net::TcpListener;
use tokio::process::Command;

async fn cli(cdp: &str, session: &str, args: &[&str]) -> Result<Value> {
    let output = Command::new(env!("CARGO_BIN_EXE_webjit"))
        .args(["--json", "--session", session])
        .args(args)
        .env("WEBJIT_CDP", cdp)
        .output()
        .await?;
    ensure!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    Ok(serde_json::from_slice(&output.stdout)?)
}

async fn mock(
    listener: TcpListener,
    openai: bool,
    programs: Vec<String>,
    language: &str,
) -> Result<Vec<Value>> {
    let mut requests = Vec::new();
    for program in programs {
        let (socket, _) = listener.accept().await?;
        let mut socket = BufReader::new(socket);
        let mut length = 0;
        loop {
            let mut line = String::new();
            ensure!(
                socket.read_line(&mut line).await? > 0,
                "closed HTTP request"
            );
            if line == "\r\n" {
                break;
            }
            if let Some(n) = line.to_lowercase().strip_prefix("content-length:") {
                length = n.trim().parse()?;
            }
        }
        let mut body = vec![0; length];
        socket.read_exact(&mut body).await?;
        requests.push(serde_json::from_slice(&body)?);
        let args = json!({"language":language,"program":program}).to_string();
        let events = if openai {
            vec![
                json!({"choices":[{"index":0,"delta":{"tool_calls":[{"index":0,"id":"call_1","type":"function","function":{"name":"run_program","arguments":args}}]}}]}),
                json!({"choices":[{"index":0,"delta":{},"finish_reason":"tool_calls"}]}),
            ]
        } else {
            vec![
                json!({"type":"message_start","message":{"usage":{"input_tokens":0}}}),
                json!({"type":"content_block_start","index":0,"content_block":{"type":"tool_use","id":"call_1","name":"run_program","input":{}}}),
                json!({"type":"content_block_delta","index":0,"delta":{"type":"input_json_delta","partial_json":args}}),
                json!({"type":"content_block_stop","index":0}),
                json!({"type":"message_stop"}),
            ]
        };
        let mut wire = events
            .iter()
            .map(|v| format!("data: {v}\n\n"))
            .collect::<String>();
        if openai {
            wire.push_str("data: [DONE]\n\n");
        }
        socket.write_all(format!("HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{wire}", wire.len()).as_bytes()).await?;
    }
    Ok(requests)
}

#[tokio::test]
#[ignore = "requires disposable headless Chromium at WEBJIT_CDP; uses a local mock model, no tokens"]
async fn viewport_jpeg_and_program_reentry() -> Result<()> {
    let cdp = std::env::var("WEBJIT_CDP")?;
    let session = format!("screenshot-live-{}", std::process::id());
    let url = "data:text/html,<h1>Canvas chart</h1><canvas id='c' width='400' height='200'></canvas><script>c.getContext('2d').fillRect(10,10,200,100)</script>";
    cli(&cdp, &session, &["open", url]).await?;
    let browser = webjit_cdp::Browser::connect(&cdp).await?;
    let target = browser
        .targets()
        .await?
        .into_iter()
        .find(|t| t.url == url)
        .unwrap();
    let page = browser.attach(&target.id).await?;
    // Exercise scaling, rather than relying on Chromium's default small viewport.
    page.cmd(
        "Emulation.setDeviceMetricsOverride",
        json!({"width":1600,"height":900,"deviceScaleFactor":1,"mobile":false}),
    )
    .await?;
    let result: Result<()> = async {
        let shot = cli(&cdp, &session, &["screenshot"]).await?;
        assert_eq!(
            (shot["width"].as_u64(), shot["height"].as_u64()),
            (Some(1280), Some(720))
        );
        let path = shot["path"].as_str().unwrap();
        let bytes = std::fs::read(path)?;
        std::fs::remove_file(path)?;
        assert_eq!(shot["bytes"], bytes.len());
        assert_eq!(&bytes[..3], &[0xff, 0xd8, 0xff]);
        for (openai, language) in [(false, "dsl"), (true, "dsl"), (false, "py"), (true, "py")] {
            let listener = TcpListener::bind("127.0.0.1:0").await?;
            let base = format!("http://{}", listener.local_addr()?);
            let programs = if language == "py" {
                vec![
                    format!("navigate({url:?})\nscreenshot()\nt = read('heading')"),
                    "done('The canvas contains a black rectangle.')".into(),
                ]
            } else {
                vec![
                    format!("navigate {url}\nscreenshot\nread t = heading"),
                    "return The canvas contains a black rectangle.".into(),
                ]
            };
            let server =
                tokio::spawn(async move { mock(listener, openai, programs, language).await });
            let output = Command::new(env!("CARGO_BIN_EXE_webjit"))
                .args([
                    "--json",
                    "--verbose",
                    "--session",
                    &session,
                    "run",
                    "Describe the canvas chart",
                    "--max-calls",
                    "2",
                ])
                .env("WEBJIT_CDP", &cdp)
                .env("WEBJIT_NO_REGISTRY", "1")
                .env("WEBJIT_PROVIDER", if openai { "openai" } else { "anthropic" })
                .env("WEBJIT_LANG", language)
                .env("OPENAI_API_KEY", "mock")
                .env("ANTHROPIC_API_KEY", "mock")
                .env("OPENAI_BASE_URL", &base)
                .env("ANTHROPIC_BASE_URL", &base)
                .env_remove("WEBJIT_NO_SCREENSHOT")
                .env_remove("WEBJIT_SCREENSHOT_ALWAYS")
                .output()
                .await?;
            ensure!(
                output.status.success(),
                "{}",
                String::from_utf8_lossy(&output.stderr)
            );
            let result: Value = serde_json::from_slice(&output.stdout)?;
            assert_eq!(result["success"], true, "{result}");
            assert_eq!(result["screenshots"], 1);
            assert!(result["screenshot_bytes"].as_u64().unwrap() > 0);
            let requests = server.await??;
            let messages = requests[1]["messages"].as_array().unwrap();
            let images: Vec<_> = messages
                .iter()
                .filter_map(|m| m["content"].as_array())
                .flatten()
                .filter(|b| b["type"] == "image" || b["type"] == "image_url")
                .collect();
            assert_eq!(images.len(), 1, "{language} openai={openai}");
            let encoded = if openai {
                images[0]["image_url"]["url"]
                    .as_str()
                    .unwrap()
                    .strip_prefix("data:image/jpeg;base64,")
                    .unwrap()
            } else {
                images[0]["source"]["data"].as_str().unwrap()
            };
            assert!(base64::engine::general_purpose::STANDARD
                .decode(encoded)?
                .starts_with(&[0xff, 0xd8, 0xff]));
            assert_eq!(
                messages.last().unwrap()["content"][0]["text"],
                format!("SCREENSHOT attached (viewport at {url})")
            );
            assert!(String::from_utf8_lossy(&output.stderr).contains("re-entry: 1 image block"));
        }
        Ok(())
    }
    .await;
    cli(&cdp, &session, &["close"]).await?;
    result
}

#[tokio::test]
#[ignore = "requires disposable headless Chromium at WEBJIT_CDP; local mock model, no tokens"]
async fn program_observations_trace() -> Result<()> {
    let cdp = std::env::var("WEBJIT_CDP")?;
    let session = format!("trace-live-{}", std::process::id());
    cli(
        &cdp,
        &session,
        &["open", "data:text/html,<main><h1>Trace heading</h1></main>"],
    )
    .await?;
    let result: Result<()> = async {
        for language in ["dsl", "py"] {
            let programs = if language == "py" {
                vec![
                    "observed = read('heading')".to_string(),
                    "final = read('heading')\ndone(f'Observed heading: {final}')".to_string(),
                ]
            } else {
                vec![
                    "read observed = heading".to_string(),
                    "read final = heading\nreturn Observed heading: {final}".to_string(),
                ]
            };
            for max_calls in [1, 2] {
                let listener = TcpListener::bind("127.0.0.1:0").await?;
                let base = format!("http://{}", listener.local_addr()?);
                let server = tokio::spawn(mock(
                    listener,
                    false,
                    programs[..max_calls].to_vec(),
                    language,
                ));
                let output = Command::new(env!("CARGO_BIN_EXE_webjit"))
                    .args([
                        "--json",
                        "--session",
                        &session,
                        "run",
                        "Report the heading.",
                        "--max-calls",
                        &max_calls.to_string(),
                    ])
                    .env("WEBJIT_CDP", &cdp)
                    .env("WEBJIT_NO_REGISTRY", "1")
                    .env("WEBJIT_NO_SCREENSHOT", "1")
                    .env("WEBJIT_PROVIDER", "anthropic")
                    .env("WEBJIT_LANG", language)
                    .env("ANTHROPIC_API_KEY", "mock")
                    .env_remove("ANTHROPIC_AUTH_TOKEN")
                    .env("ANTHROPIC_BASE_URL", &base)
                    .output()
                    .await?;
                ensure!(
                    output.status.success(),
                    "{}",
                    String::from_utf8_lossy(&output.stderr)
                );
                let result: Value = serde_json::from_slice(&output.stdout)?;
                assert_eq!(result["success"], max_calls == 2, "{result}");
                let requests = server.await??;
                if max_calls == 1 {
                    assert_eq!(requests.len(), 1);
                    assert_eq!(result["trace"].as_array().unwrap().len(), 1);
                    assert_eq!(result["trace"][0]["returned_to_model"], false);
                    assert!(result["trace"][0]["tool_result"]
                        .as_str()
                        .unwrap()
                        .contains("Trace heading"));
                    continue;
                }
                let feedback = requests[1]["messages"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .filter_map(|message| message["content"].as_array())
                    .flatten()
                    .find(|block| block["type"] == "tool_result")
                    .unwrap()["content"]
                    .as_str()
                    .unwrap()
                    .to_string();
                assert!(feedback.contains("Trace heading"));
                let trace = result["trace"].as_array().unwrap();
                assert_eq!(trace.len(), 2);
                assert_eq!(trace[0]["program"], programs[0]);
                assert_eq!(
                    trace[0]["tool_result"],
                    feedback.chars().take(4000).collect::<String>()
                );
                assert_eq!(trace[0]["returned_to_model"], true);
                assert_eq!(trace[1]["returned_to_model"], false);
                assert_eq!(trace[1]["program_index"], 2);
                assert!(trace[1]["tool_result"]
                    .as_str()
                    .unwrap()
                    .contains("Trace heading"));
            }
        }
        Ok(())
    }
    .await;
    cli(&cdp, &session, &["close"]).await?;
    result
}
