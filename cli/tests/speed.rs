//! Coordinate regression; runs only on a disposable headless profile.
use webjit_cdp::Browser;
use serde_json::Value;
use std::process::{Command, Output};

fn command(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_webjit"))
        .args(["--session", "speed", "--profile", "--json"])
        .args(args)
        .output()
        .unwrap()
}
fn ok(args: &[&str]) -> Value {
    let output = command(args);
    assert!(
        output.status.success(),
        "{args:?}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    eprintln!("{args:?}: {}", String::from_utf8_lossy(&output.stderr));
    serde_json::from_slice(&output.stdout).unwrap()
}
struct Close;
impl Drop for Close {
    fn drop(&mut self) {
        command(&["close"]);
    }
}

#[tokio::test(flavor = "multi_thread")]
#[ignore = "requires exclusive access to WEBJIT_SESSION=speed on WEBJIT_CDP"]
async fn click_below_fold_uses_document_coordinates_for_hit_test() -> anyhow::Result<()> {
    let _close = Close;
    let html = r#"<!doctype html><title>Below-fold target</title>
      <main style="height:4500px"><button style="position:absolute;top:3000px;left:100px"
      onclick="this.dataset.clicked='yes'"><span>Deep target</span></button></main>"#;
    let encoded: String = html.bytes().map(|b| format!("%{b:02X}")).collect();
    let url = format!("data:text/html,{encoded}");
    ok(&["open", &url]);
    let clicked = ok(&["click", "button \"Deep target\""]);
    assert_eq!(clicked["effect"]["dom_mutated"], true);
    let browser = Browser::connect(&std::env::var("WEBJIT_CDP")?).await?;
    let target = browser
        .targets()
        .await?
        .into_iter()
        .find(|t| t.url == url)
        .unwrap();
    let page = browser.attach(&target.id).await?;
    assert!(page.eval("scrollY").await?.as_f64().unwrap() > 2000.0);
    assert_eq!(
        page.eval("document.querySelector('button').dataset.clicked")
            .await?,
        "yes"
    );
    Ok(())
}
