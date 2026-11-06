//! Live stdio smoke test. Build the release binary first; uses only its own session tab.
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
#[ignore = "requires WEBJIT_CDP and cargo build --release; run explicitly with --ignored"]
async fn mcp_stdio_smoke() -> anyhow::Result<()> {
    let cdp = std::env::var("WEBJIT_CDP")?;
    let binary = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../target/release/webjit");
    let data = std::env::temp_dir().join(format!("webjit-mcp-data-{}", std::process::id()));
    let mut child = Command::new(binary)
        .arg("mcp")
        .env("WEBJIT_CDP", cdp)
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
    let init = client
        .request(
            1,
            "initialize",
            json!({
                "protocolVersion":"2025-11-25", "capabilities":{},
                "clientInfo":{"name":"webjit-smoke", "version":"1"}
            }),
        )
        .await?;
    assert!(init["protocolVersion"].is_string());
    assert_eq!(init["serverInfo"]["name"], "webjit");
    assert!(init["capabilities"]["tools"].is_object());
    assert!(init["instructions"]
        .as_str()
        .is_some_and(|s| !s.is_empty() && s.len() < 2000));
    client
        .send(json!({"jsonrpc":"2.0", "method":"notifications/initialized"}))
        .await?;
    let list = client.request(2, "tools/list", json!({})).await?;
    let tools = list["tools"].as_array().unwrap();
    let names = [
        "program",
        "open",
        "snapshot",
        "screenshot",
        "click",
        "fill",
        "select",
        "press",
        "scroll",
        "get_text",
        "get_url",
        "title",
        "settle",
        "close",
    ];
    assert_eq!(tools.len(), names.len());
    assert!(tools.iter().all(|t| t["name"] != "run"));
    for name in names {
        let tool = tools.iter().find(|t| t["name"] == name).unwrap();
        assert!(tool["description"].as_str().is_some_and(|s| !s.is_empty()));
        assert_eq!(tool["inputSchema"]["type"], "object");
        for (param, schema) in tool["inputSchema"]["properties"].as_object().unwrap() {
            assert!(
                schema["description"]
                    .as_str()
                    .is_some_and(|d| !d.is_empty()),
                "{name}.{param} lacks description"
            );
        }
        println!(
            "{}: {}",
            name,
            tool["description"]
                .as_str()
                .unwrap()
                .split(". ")
                .next()
                .unwrap()
        );
    }
    let session = format!(
        "mcp-smoke-{}-{}",
        std::process::id(),
        SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos()
    );
    let blank = client
        .call(30, "get_url", json!({"session":session}))
        .await?;
    assert_eq!(blank["structuredContent"]["url"], "about:blank");
    // Always close our own tab before inspecting browser results, even if open failed.
    let opened = client
        .call(
            3,
            "open",
            json!({"url":"https://example.com", "session":session}),
        )
        .await;
    let url = client.call(4, "get_url", json!({"session":session})).await;
    let program = client
        .call(
            5,
            "program",
            json!({"program":"done('smoke')", "session":session}),
        )
        .await;
    let shot = client
        .call(7, "screenshot", json!({"session":session}))
        .await?;
    assert_ne!(shot["isError"], true);
    assert_eq!(shot["content"][0]["type"], "image");
    assert_eq!(shot["content"][0]["mimeType"], "image/jpeg");
    assert!(shot["content"][0]["data"]
        .as_str()
        .unwrap()
        .starts_with("/9j/"));
    let snapshot = client
        .call(8, "snapshot", json!({"session":session,"interactive":true}))
        .await?;
    assert!(snapshot["content"][0]["text"]
        .as_str()
        .unwrap()
        .starts_with("url: "));
    let cached_source = "require('report the information link')\nnavigate('https://example.com')\ninfo = read('link Learn more')\ndone('The information link is ' + info, proved={'r1':'read1'})";
    let args = json!({"session":session,"goal":"https://example.com report the information link","program":cached_source});
    let cached = client.call(9, "program", args.clone()).await?;
    assert_eq!(cached["structuredContent"]["ok"], true, "{cached}");
    assert_eq!(cached["structuredContent"]["replayed"], false);
    let replayed = client.call(10, "program", args).await?;
    assert_eq!(
        replayed["structuredContent"]["replayed"], true,
        "{replayed}"
    );
    assert_eq!(replayed["structuredContent"]["url"], "https://example.com/");
    println!("program result: {}", replayed["structuredContent"]);
    let closed = client.call(6, "close", json!({"session":session})).await?;
    assert_ne!(closed["isError"], true);
    assert_eq!(closed["structuredContent"]["closed"], true);
    let opened = opened?;
    assert_ne!(opened["isError"], true, "{opened}");
    assert!(opened["structuredContent"]["title"].is_string());
    assert!(opened["structuredContent"]["quiet"].is_boolean());
    let url = url?;
    assert_ne!(url["isError"], true, "{url}");
    assert_eq!(url["structuredContent"]["url"], "https://example.com/");
    let program = program?;
    let result = &program["structuredContent"];
    assert_eq!(result["success"], true, "{program}");
    assert_eq!(result["answer"], "smoke");
    assert!(result.get("model_calls").is_none());
    for name in ["wall_s", "deopts"] {
        assert!(result[name].is_number());
    }
    assert!(result["programs"].is_array());
    // EOF must end the server without a shutdown RPC.
    drop(client.input.take());
    assert!(
        tokio::time::timeout(Duration::from_secs(10), client.child.wait())
            .await??
            .success()
    );
    std::fs::remove_dir_all(data)?;
    Ok(())
}

#[tokio::test]
async fn mcp_lists_host_program_without_autonomous_run() -> anyhow::Result<()> {
    let mut child = Command::new(env!("CARGO_BIN_EXE_webjit"))
        .arg("mcp")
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
    let names: Vec<_> = list["tools"]
        .as_array()
        .unwrap()
        .iter()
        .map(|tool| tool["name"].as_str().unwrap())
        .collect();
    assert!(names.contains(&"program"));
    assert!(!names.contains(&"run"));
    println!("MCP initialize succeeded; tools/list: {}", names.join(", "));
    drop(client.input.take());
    assert!(
        tokio::time::timeout(Duration::from_secs(10), client.child.wait())
            .await??
            .success()
    );
    Ok(())
}
