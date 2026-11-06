//! Explicit live check: WEBJIT_CDP must point to a disposable headless Chromium.
use anyhow::{ensure, Result};
use serde_json::{json, Value};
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

#[tokio::test]
#[ignore = "requires disposable headless Chromium at WEBJIT_CDP"]
async fn viewport_jpeg_and_program_capture() -> Result<()> {
    let cdp = std::env::var("WEBJIT_CDP")?;
    let session = format!("screenshot-live-{}", std::process::id());
    let url = format!("data:text/html,<h1>Canvas chart</h1><canvas id='c' width='400' height='200'></canvas><script>c.getContext('2d').fillRect(10,10,200,100)</script>#{session}");
    cli(&cdp, &session, &["open", &url]).await?;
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
        let program = "screenshot()\nread('heading')\ndone('Captured the canvas')";
        let source = std::env::temp_dir().join(format!("{session}.py"));
        std::fs::write(&source, program)?;
        let captured = cli(&cdp, &session, &["program", source.to_str().unwrap()]).await;
        std::fs::remove_file(source)?;
        let captured = captured?;
        assert_eq!(captured["success"], true, "{captured}");
        assert_eq!(captured["screenshots"], 1);
        Ok(())
    }
    .await;
    cli(&cdp, &session, &["close"]).await?;
    result
}
