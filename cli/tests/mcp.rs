//! Live stdio smoke test. Build the release binary first; uses only its own session tab.
mod support;
use std::path::PathBuf;
use std::process::Stdio;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde_json::{json, Value};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::process::{Child, ChildStdin, ChildStdout, Command};

struct Client {
    child: Child,
    input: Option<ChildStdin>,
    output: BufReader<ChildStdout>,
}

impl Client {
    async fn send(&mut self, message: Value) -> anyhow::Result<()> {
        let input = self.input.as_mut().unwrap();
        input.write_all(format!("{message}\n").as_bytes()).await?;
        input.flush().await?;
        Ok(())
    }

    async fn request(&mut self, id: u64, method: &str, params: Value) -> anyhow::Result<Value> {
        self.send(json!({"jsonrpc":"2.0", "id":id, "method":method, "params":params}))
            .await?;
        tokio::time::timeout(Duration::from_secs(60), async {
            loop {
                let mut line = String::new();
                anyhow::ensure!(
                    self.output.read_line(&mut line).await? > 0,
                    "server closed stdout"
                );
                let value: Value = serde_json::from_str(&line)?;
                if value["id"] == id {
                    anyhow::ensure!(value.get("error").is_none(), "{value}");
                    return Ok(value["result"].clone());
                }
            }
        })
        .await?
    }

    async fn call(&mut self, id: u64, name: &str, arguments: Value) -> anyhow::Result<Value> {
        self.request(
            id,
            "tools/call",
            json!({"name":name, "arguments":arguments}),
        )
        .await
    }
}

#[tokio::test]
#[ignore = "requires disposable Chromium at WEBJIT_CDP and cargo build --release"]
async fn mcp_stdio_smoke() -> anyhow::Result<()> {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
    let url = format!("http://{}", listener.local_addr()?);
    let server = tokio::spawn(async move {
        while let Ok((mut stream, _)) = listener.accept().await {
            tokio::spawn(async move {
                let mut request = [0; 4096];
                let n = stream.read(&mut request).await.unwrap_or(0);
                let api = String::from_utf8_lossy(&request[..n]).starts_with("GET /api ");
                let (mime, body) = if api {
                    (
                        "application/json",
                        r#"{"items":[{"name":"Marie Curie","price":42}]}"#,
                    )
                } else {
                    (
                        "text/html",
                        r#"<title>Fixture</title><h1>Invoice</h1><p>Total: 42</p><button onclick="this.textContent='Clicked 17'">Start</button><script>fetch('/api')</script>"#,
                    )
                };
                let response = format!("HTTP/1.1 200 OK\r\nContent-Type: {mime}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len());
                let _ = stream.write_all(response.as_bytes()).await;
            });
        }
    });
    let cdp = std::env::var("WEBJIT_CDP")?;
    let binary = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../target/release/webjit");
    let data = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../.local")
        .join(format!("mcp-live-{}", std::process::id()));
    let session = format!(
        "mcp-{}-{}",
        std::process::id(),
        SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos()
    );
    let mut child = Command::new(&binary)
        .arg("mcp")
        .env("WEBJIT_CDP", &cdp)
        .env("XDG_DATA_HOME", &data)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::inherit())
        .kill_on_drop(true)
        .spawn()?;
    let mut client = Client {
        input: child.stdin.take(),
        output: BufReader::new(child.stdout.take().unwrap()),
        child,
    };
    client.request(1, "initialize", json!({"protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"live","version":"1"}})).await?;
    client
        .send(json!({"jsonrpc":"2.0","method":"notifications/initialized"}))
        .await?;
    let task = format!("Read invoice total at {url}");
    let result: anyhow::Result<()> = async {
        let brief = client.call(2, "look", json!({"url":url,"task":task,"session":session})).await?;
        assert!(brief.get("structuredContent").is_none());
        let text = brief["content"][0]["text"].as_str().unwrap();
        for section in ["url:", "title:", "structure:", "data:", "sdk:", "fields: name, price | rows: 1"] { assert!(text.contains(section), "{text}"); }
        let done = client.call(3, "do", json!({"program":"done(read('main'))","task":task,"session":session})).await?;
        let text = done["content"][0]["text"].as_str().unwrap();
        assert!(text.contains("42") && !text.contains("unverified:"), "{text}");
        // New code for a saved task must run rather than replay the old answer.
        let changed = client.call(40, "do", json!({"program":"read('main')\ndone('999')","task":task,"session":session})).await?;
        let changed_text = changed["content"][0]["text"].as_str().unwrap();
        assert!(changed_text.contains("unverified: 999") && !changed_text.starts_with("replayed"), "{changed_text}");
        let replay = client.call(4, "look", json!({"url":url,"task":task,"session":session})).await?;
        assert!(replay["content"][0]["text"].as_str().unwrap().starts_with("replayed ("), "{replay}");
        let fetched = client.call(5, "do", json!({"program":format!("done(str(fetch('{url}/api')))"),"task":format!("Read JSON at {url}"),"session":session})).await?;
        assert!(fetched["content"][0]["text"].as_str().unwrap().contains("Marie Curie"), "{fetched}");
        let bad_task = format!("Read unsupported total at {url}");
        let unverified = client.call(6, "do", json!({"program":"read('main')\ndone('999')","task":bad_task,"session":session})).await?;
        assert!(unverified["content"][0]["text"].as_str().unwrap().contains("unverified: 999"));
        let miss = client.call(7, "look", json!({"task":bad_task,"session":session})).await?;
        assert!(!miss["content"][0]["text"].as_str().unwrap().starts_with("replayed"));
        let failure = client.call(8, "do", json!({"program":"click('button missing')","task":format!("Find missing button at {url}"),"session":session})).await?;
        assert_eq!(failure["isError"], true);
        let text = failure["content"][0]["text"].as_str().unwrap();
        assert!(text.contains("DEOPT at step") && text.contains("LookupError") && text.contains("data:"));
        let shot = client.call(9, "screenshot", json!({"session":session})).await?;
        assert_eq!(shot["content"][0]["type"], "image");
        let repair_task = format!("Click Start at {url} and report its button text");
        let failed = client.call(10, "do", json!({"program":format!("navigate('{url}')\nclick('button Start')\nread('heading missing')"),"task":repair_task,"session":session})).await?;
        assert_eq!(failed["isError"], true);
        let repaired = client.call(11, "do", json!({"program":"done(read('button \"Clicked 17\"'))","task":repair_task,"session":session})).await?;
        assert_ne!(repaired["isError"], true, "{repaired}");
        let replay = client.call(12, "look", json!({"url":url,"task":repair_task,"session":session})).await?;
        let text = replay["content"][0]["text"].as_str().unwrap();
        assert!(text.starts_with("replayed (") && text.contains("Clicked 17"), "{text}");
        // Compiled functions must load for first-navigate programs and fresh-tab replay.
        let sdk_data = data.with_extension("sdk");
        let atlas = sdk_data.join("webjit/atlas/127.0.0.1");
        std::fs::create_dir_all(&atlas)?;
        let mut metadata: Value = serde_json::from_str(include_str!("../../crates/program/tests/fixtures/endpoints.json"))?;
        metadata[0]["origin"] = json!(url);
        metadata[0]["page_origin"] = json!(url);
        metadata[0]["observed_origins"] = json!([url]);
        metadata[0]["template"] = json!("/api");
        metadata[0]["response_schema"] = json!({"type":"object","required":["items"],"properties":{"items":{"type":"array","items":{"type":"object","required":["name","price"],"properties":{"name":{"type":"string"},"price":{"type":"integer"}}}}}});
        metadata[0]["row_fields"] = json!([{"name":"name","path":["name"],"type":"str"},{"name":"price","path":["price"],"type":"int"}]);
        std::fs::write(atlas.join("endpoints.json"), serde_json::to_vec(&metadata)?)?;
        std::fs::write(atlas.join("sdk.py"), "# fixture")?;
        std::fs::write(atlas.join("sdk.monty.py"), "# runtime builds from metadata")?;
        let sdk_program = sdk_data.join("task.py");
        std::fs::write(&sdk_program, format!("navigate('{url}')\nrows=site.search_e_test()\ndone(rows)"))?;
        let sdk_goal = format!("Read live API rows from {url}");
        let sdk_first = format!("{session}-sdk-first");
        let sdk_replay = format!("{session}-sdk-replay");
        let run = Command::new(&binary).args(["--cdp", &cdp, "--session", &sdk_first, "do", sdk_program.to_str().unwrap(), "--task", &sdk_goal])
            .env("XDG_DATA_HOME", &sdk_data).env("WEBJIT_JIT", "0").output().await?;
        let answer = String::from_utf8_lossy(&run.stdout);
        assert!(run.status.success() && answer.contains("Marie Curie") && answer.contains("42") && !answer.contains("unverified:"), "{answer} {:?}", run.stderr);
        let run = Command::new(&binary).args(["--cdp", &cdp, "--session", &sdk_replay, "look", &url, "--task", &sdk_goal])
            .env("XDG_DATA_HOME", &sdk_data).env("WEBJIT_JIT", "0").output().await?;
        let answer = String::from_utf8_lossy(&run.stdout);
        assert!(run.status.success() && answer.starts_with("replayed (") && answer.contains("Marie Curie"), "{answer} {:?}", run.stderr);
        for name in [&sdk_first, &sdk_replay] {
            Command::new(&binary).args(["--cdp", &cdp, "--session", name, "close"]).env("XDG_DATA_HOME", &sdk_data).output().await?;
        }
        std::fs::remove_dir_all(sdk_data)?;
        Ok(())
    }.await;
    drop(client.input.take());
    tokio::time::timeout(Duration::from_secs(10), client.child.wait()).await??;
    Command::new(&binary)
        .args(["--cdp", &cdp, "--session", &session, "close"])
        .env("XDG_DATA_HOME", &data)
        .output()
        .await?;
    server.abort();
    std::fs::remove_dir_all(data)?;
    result
}

#[tokio::test]
async fn mcp_lists_exact_whole_task_surface() -> anyhow::Result<()> {
    let data = support::unique_root("mcp-discovery");
    std::fs::create_dir_all(&data)?;
    let mut command = std::process::Command::new(env!("CARGO_BIN_EXE_webjit"));
    support::isolated(&mut command, &data)
        .arg("mcp")
        // Discovery must never launch a real browser or trigger installation.
        .env("WEBJIT_CHROMIUM", data.join("no-browser"));
    let mut child = Command::from(command)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::inherit())
        .kill_on_drop(true)
        .spawn()?;
    let mut client = Client {
        input: child.stdin.take(),
        output: BufReader::new(child.stdout.take().unwrap()),
        child,
    };
    let init = client
        .request(
            1,
            "initialize",
            json!({
                "protocolVersion":"2025-11-25", "capabilities":{},
                "clientInfo":{"name":"webjit-discovery-test", "version":"1"}
            }),
        )
        .await?;
    assert_eq!(init["serverInfo"]["name"], "webjit");
    client
        .send(json!({"jsonrpc":"2.0", "method":"notifications/initialized"}))
        .await?;
    let list = client.request(2, "tools/list", json!({})).await?;
    let mut names: Vec<_> = list["tools"]
        .as_array()
        .unwrap()
        .iter()
        .map(|tool| tool["name"].as_str().unwrap())
        .collect();
    names.sort();
    assert_eq!(names, ["do", "look", "screenshot"]);
    let tools = list["tools"].as_array().unwrap();
    let do_tool = tools.iter().find(|t| t["name"] == "do").unwrap();
    assert!(do_tool["inputSchema"]["required"]
        .as_array()
        .unwrap()
        .contains(&json!("task")));
    let bytes = serde_json::to_vec(&list)?.len() + init["instructions"].as_str().unwrap().len();
    assert!(bytes < 4000, "MCP contract grew to {bytes} bytes");
    println!("tools/list JSON + instructions: {bytes} bytes");
    println!("MCP initialize succeeded; tools/list: {}", names.join(", "));
    drop(client.input.take());
    assert!(
        tokio::time::timeout(Duration::from_secs(10), client.child.wait())
            .await??
            .success()
    );
    std::fs::remove_dir_all(data)?;
    Ok(())
}

/// Hermetic browser test: only the owned loopback fixture, no model or provider.
#[tokio::test]
#[ignore = "requires disposable stock Chromium; all HTTP is loopback"]
async fn mcp_unverified_fetch_compiles_before_the_next_look() -> anyhow::Result<()> {
    use tokio::io::AsyncReadExt;
    let root = support::unique_root("mcp-compilation");
    for dir in ["data", "state", "run"] {
        std::fs::create_dir_all(root.join(dir))?;
    }
    let binary = env!("CARGO_BIN_EXE_webjit");
    struct Cleanup(PathBuf);
    impl Drop for Cleanup {
        fn drop(&mut self) {
            let mut cmd = std::process::Command::new(env!("CARGO_BIN_EXE_webjit"));
            let _ = support::isolated(&mut cmd, &self.0)
                .args(["browser", "stop"])
                .output();
        }
    }
    let _cleanup = Cleanup(root.clone());
    let _port = std::net::TcpListener::bind("127.0.0.1:19223").ok();
    let mut start = std::process::Command::new(binary);
    support::isolated(&mut start, &root)
        .args(["browser", "start", "--headless"])
        .env(
            "WEBJIT_CHROMIUM",
            support::browser().map_err(anyhow::Error::msg)?,
        );
    let started = Command::from(start).output().await?;
    anyhow::ensure!(
        started.status.success(),
        "{}",
        String::from_utf8_lossy(&started.stderr)
    );
    drop(_port);
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
    let url = format!("http://{}", listener.local_addr()?);
    let server = tokio::spawn(async move {
        while let Ok((mut stream, _)) = listener.accept().await {
            tokio::spawn(async move {
                let mut raw = [0; 4096];
                let n = stream.read(&mut raw).await.unwrap_or(0);
                let api = String::from_utf8_lossy(&raw[..n]).contains("/latest.json?");
                let (mime, body) = if api {
                    (
                        "application/json",
                        r#"{"users":[{"username":"unrelated"}],"topic_list":{"topics":[{"id":7,"title":"Newest topic","created_at":"2026-11-07"}]}}"#,
                    )
                } else {
                    (
                        "text/html",
                        "<!doctype html><title>Topics</title><main>Local topics</main>",
                    )
                };
                let reply=format!("HTTP/1.1 200 OK\r\nContent-Type: {mime}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",body.len());
                let _ = stream.write_all(reply.as_bytes()).await;
            });
        }
    });
    let mut command = std::process::Command::new(binary);
    support::isolated(&mut command, &root)
        .arg("mcp")
        .env("WEBJIT_JIT", "1");
    let mut child = Command::from(command)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::from(std::fs::File::create(root.join("mcp.log"))?))
        .kill_on_drop(true)
        .spawn()?;
    let mut client = Client {
        input: child.stdin.take(),
        output: BufReader::new(child.stdout.take().unwrap()),
        child,
    };
    client.request(1,"initialize",json!({"protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"fixture","version":"1"}})).await?;
    client
        .send(json!({"jsonrpc":"2.0","method":"notifications/initialized"}))
        .await?;
    let task = "the newest topics and their titles";
    let program=format!("navigate('{url}')\nr=fetch('{url}/latest.json?order=created&ascending=false')\ndone('Invented result 999999')");
    let done = client
        .call(2, "do", json!({"program":program,"task":task}))
        .await?;
    assert!(
        done["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("unverified:"),
        "{done}"
    );
    assert!(!root.join("data/webjit/registry").exists());
    // No sleeps: the next call must join the background compiler, not race it.
    let look = client.call(3, "look", json!({"task":task})).await?;
    let text = look["content"][0]["text"].as_str().unwrap();
    let sdk = text.split("sdk:").nth(1).expect("SDK section");
    assert!(
        sdk.lines()
            .find(|s| s.contains("site."))
            .unwrap()
            .contains("site.latest_topics("),
        "{text}"
    );
    assert!(
        sdk.contains("ascending: bool") && sdk.contains("order: str"),
        "{text}"
    );
    std::fs::write(root.join("look.json"), serde_json::to_vec_pretty(&look)?)?;
    let logs = std::fs::read_dir(root.join("data/webjit/runs"))?
        .filter_map(Result::ok)
        .map(|e| e.path().join("ingest.log"))
        .filter(|p| p.exists())
        .collect::<Vec<_>>();
    assert!(logs.iter().any(|p| std::fs::read_to_string(p)
        .unwrap()
        .contains("\"status\":\"ok\"")));
    drop(client.input.take());
    tokio::time::timeout(Duration::from_secs(10), client.child.wait()).await??;
    server.abort();
    Ok(())
}
