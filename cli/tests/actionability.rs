//! Fixture-free acceptance against an existing Chrome. Creates only an actionability tab.
use std::process::{Command, Output};
use std::time::{Duration, Instant};

use webjit_cdp::Browser;
use serde_json::Value;

fn command(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_webjit"))
        .args(["--session", "actionability", "--json"])
        .args(args)
        .output()
        .expect("run webjit")
}
fn ok(args: &[&str]) -> Value {
    let output = command(args);
    assert!(
        output.status.success(),
        "{args:?}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    serde_json::from_slice(&output.stdout).expect("JSON response")
}
struct Close;
impl Drop for Close {
    fn drop(&mut self) {
        command(&["close"]);
    }
}

#[tokio::test]
#[ignore = "requires Chrome at WEBJIT_CDP (default http://127.0.0.1:19222)"]
async fn actionability_and_effects() {
    let _close = Close;
    let html = r#"<!doctype html><title>WEBJIT actionability acceptance</title>
      <style>
        #covered {position:fixed;left:10px;top:10px;width:120px;height:40px}
        #overlay {position:fixed;left:0;top:0;width:160px;height:70px;z-index:99;background:#ddd}
        main {margin-top:100px} main > * {display:block;margin-bottom:12px}
        @keyframes move {from {transform:translateX(0)} to {transform:translateX(120px)}}
        .moving {animation:move 300ms linear forwards}
      </style>
      <button id=covered>Covered</button><div id=overlay role=dialog aria-label="Blocking overlay"></div>
      <main><button disabled>Disabled</button>
      <button id=moving onclick="this.dataset.clicked=performance.now()">Moving</button>
      <input aria-label=Mask id=mask>
      <button onclick="this.dataset.clicked='yes'"><span>Child target</span></button>
      <div role=button id=inert style="width:150px;height:30px">No effect</div>
      <input aria-label=Check type=checkbox>
      <select aria-label=Choice><option>A</option><option>B</option></select>
      <button onclick="fetch('data:text/plain,ok')">Request</button>
      <a href=about:blank>Navigate</a>
      </main><script>
        let allowed=false; window.keydowns=0;
        mask.onkeydown=()=>{allowed=true;window.keydowns++};
        mask.onkeyup=()=>{allowed=false};
        mask.oninput=()=>{if(!allowed)mask.value=''};
      </script>"#;
    let encoded: String = html.bytes().map(|b| format!("%{b:02X}")).collect();
    let url = format!("data:text/html,{encoded}");
    ok(&["open", &url]);
    let browser = Browser::connect(
        &std::env::var("WEBJIT_CDP").unwrap_or_else(|_| "http://127.0.0.1:19222".into()),
    )
    .await
    .unwrap();
    let target = browser
        .targets()
        .await
        .unwrap()
        .into_iter()
        .find(|t| t.url == url)
        .unwrap();
    let page = browser.attach(&target.id).await.unwrap();
    let covered = command(&["click", "button \"Covered\""]);
    let error = String::from_utf8_lossy(&covered.stderr);
    assert!(!covered.status.success());
    assert!(
        error.contains("click intercepted by dialog \"Blocking overlay\""),
        "{error}"
    );
    let disabled = command(&["click", "button \"Disabled\""]);
    assert!(!disabled.status.success());
    assert!(String::from_utf8_lossy(&disabled.stderr).contains("target is disabled"));
    page.eval("window.started=performance.now();moving.className='moving'")
        .await
        .unwrap();
    let start = Instant::now();
    let moving = ok(&["click", "button \"Moving\""]);
    assert_eq!(moving["effect"]["dom_mutated"], true);
    let landed = page
        .eval("Number(moving.dataset.clicked)-started")
        .await
        .unwrap()
        .as_f64()
        .unwrap();
    assert!(
        landed >= 290.0,
        "click landed during animation at {landed} ms"
    );
    println!(
        "moving click landed at {landed:.1} ms; command {:?}",
        start.elapsed()
    );
    let filled = ok(&["fill", "textbox \"Mask\"", "1234"]);
    assert_eq!(filled["effect"]["value_changed"], true);
    assert_eq!(page.eval("mask.value").await.unwrap(), "1234");
    assert!(page.eval("keydowns").await.unwrap().as_u64().unwrap() >= 4);
    let child = ok(&["click", "button \"Child target\""]);
    assert_eq!(child["effect"]["dom_mutated"], true);
    let checked = ok(&["click", "checkbox \"Check\""]);
    assert_eq!(checked["effect"]["value_changed"], true);
    let selected = ok(&["select", "combobox \"Choice\"", "B"]);
    assert_eq!(selected["effect"]["value_changed"], true);
    let key = ok(&["key", "Tab"]);
    assert_eq!(key["effect"]["focus_moved"], true);
    let request = ok(&["click", "button \"Request\""]);
    assert_eq!(request["effect"]["request_started"], true);
    page.eval("document.activeElement.blur()").await.unwrap();
    let inert = ok(&["click", "button \"No effect\""]);
    assert!(inert["effect"]
        .as_object()
        .unwrap()
        .values()
        .all(|v| v == false));
    // One-shot remains permissive; strict program execution rejects the same target.
    let path = std::env::temp_dir().join(format!("webjit-actionability-{}.webjit", std::process::id()));
    std::fs::write(&path, "click button \"No effect\"\nreturn done\n").unwrap();
    let strict = ok(&["program", path.to_str().unwrap()]);
    std::fs::remove_file(path).unwrap();
    assert_eq!(strict["success"], false);
    assert!(strict["answer"]
        .as_str()
        .unwrap()
        .contains("click had no effect on button \"No effect\""));
    let navigation = ok(&["click", "link \"Navigate\""]);
    assert_eq!(navigation["effect"]["navigation_started"], true);
    assert_eq!(navigation["effect"]["url_changed"], true);
    // Both hit testing and input dispatch must stay correct after horizontal and vertical scroll.
    ok(&["open", "data:text/html,<style>body{width:3000px;height:5000px}button{position:absolute;left:2200px;top:4000px}</style><button onclick=\"this.textContent='Scrolled click worked'\">Far away</button>"]);
    let scrolled = ok(&["click", "button \"Far away\""]);
    assert_eq!(scrolled["effect"]["dom_mutated"], true);
    ok(&["close"]);
    ok(&[
        "--background",
        "open",
        "data:text/html,<button onclick=\"this.textContent='Clicked'\">Background</button>",
    ]);
    let background = ok(&["--background", "click", "button \"Background\""]);
    assert_eq!(background["effect"]["dom_mutated"], true);
    println!(
        "static --background click succeeded with focus emulation: {}",
        background["effect"]
    );
    println!("descendant hit, keyboard fallback and settled effects verified");
    assert!(start.elapsed() < Duration::from_secs(20));
}
