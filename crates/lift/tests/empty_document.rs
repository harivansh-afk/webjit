//! Empty-tab observation must preserve semantics after script population.
use anyhow::Result;
use webjit_cdp::Browser;

#[tokio::test]
#[ignore = "requires disposable stock Chromium at WEBJIT_CDP"]
async fn empty_tab_then_script_populated_controls() -> Result<()> {
    let browser = Browser::connect(&std::env::var("WEBJIT_CDP")?).await?;
    let target = browser.new_target("about:blank", true).await?;
    let result = async {
        let page = browser.attach(&target).await?;
        page.cmd("Emulation.setFocusEmulationEnabled", serde_json::json!({"enabled":true})).await?;
        let tree = webjit_lift::snapshot(&page).await?;
        assert_eq!(webjit_lift::completeness(&tree, None)["complete"], true);
        assert!(tree.root.children.is_empty());
        page.eval("document.body.innerHTML='<button>Continue</button>';void 0").await?;
        page.eval("new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(() => resolve(true))))").await?;
        let tree = webjit_lift::snapshot(&page).await?;
        assert_eq!(webjit_lift::completeness(&tree, None)["complete"], true);
        assert!(tree.root.walk().any(|n| n.role == "button" && n.name == "Continue"));
        // A stylesheet can produce visible content without any body children.
        // It must not take the pristine-empty fast path.
        page.eval(r#"document.body.replaceChildren();
            document.adoptedStyleSheets = [new CSSStyleSheet()];
            document.adoptedStyleSheets[0].replaceSync('body::before { content: "Generated content"; }');void 0"#).await?;
        page.eval("new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(() => resolve(true))))").await?;
        let tree = webjit_lift::snapshot(&page).await?;
        assert!(tree.root.text().contains("Generated content"));
        Ok::<_, anyhow::Error>(())
    }
    .await;
    browser.close_target(&target).await?;
    result
}
