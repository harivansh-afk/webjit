use super::*;

#[tokio::test]
#[ignore = "requires the disposable build-3 browser at BDU_CDP; no model calls"]
async fn vision_capture_visibility() -> Result<()> {
    let browser = Browser::connect(&std::env::var("BDU_CDP")?).await?;
    for hidden in [true, false] {
        let target = browser
            .conn
            .send(
                "Target.createTarget",
                json!({"url":"about:blank", "hidden":hidden, "background":true}),
                None,
            )
            .await?;
        let id = target["targetId"].as_str().unwrap();
        let result: Result<()> = async {
            let surface = ChromeSurface::attach(&browser, id, false).await?;
            anyhow::ensure!(surface.page.agent_available().await?, "native Agent protocol unavailable");
            surface.page.cmd("Emulation.setDeviceMetricsOverride", json!({"width":1280,"height":900,"deviceScaleFactor":1,"mobile":false})).await?;
            surface.page.eval("document.body.innerHTML='<main style=\"background:#ff0000;width:100%;height:800px\"><h1>VISION RENDER CHECK 42</h1><button onclick=\"this.textContent=123\">Click me</button></main>'").await?;
            surface.settle().await?;
            let shot = tokio::time::timeout(std::time::Duration::from_secs(10), crate::screenshot::capture_vision(&surface)).await??;
            assert_eq!((shot.width, shot.height), (1280,900));
            std::fs::write(format!("/tmp/bdu-vision/hidden-{hidden}.jpg"), &shot.bytes)?;
            let brief = surface.verified_brief(3000).await?;
            println!("hidden={hidden} bytes={} brief={brief}",shot.bytes.len());
            let mut exec = Executor::new(Arc::new(surface));
            let out = tokio::time::timeout(std::time::Duration::from_secs(12),exec.run(&parse("click button\nread result = button\nreturn {result}")?,HashMap::new())).await?;
            println!("hidden={hidden} action_status={:?} reason={} answer={}",out.status,out.reason,out.answer);
            if !hidden { assert_eq!(out.answer,"123"); }
            Ok(())
        }.await;
        browser.close_target(id).await?;
        if hidden {
            if let Err(e) = result {
                println!("hidden=true unsupported: {e}");
            }
        } else {
            result?;
        }
    }
    Ok(())
}
