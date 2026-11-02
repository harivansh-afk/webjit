//! Dump the exact experimental CDP response; always closes its own tab.
use anyhow::Result;
use bdu_cdp::Browser;
use serde_json::json;
#[tokio::main]
async fn main() -> Result<()> {
    let browser = Browser::connect(&std::env::var("BDU_CDP").unwrap_or("http://127.0.0.1:19222".into())).await?;
    let target = browser.new_target("https://example.com", true).await?;
    let result = async {
        let page = browser.attach(&target).await?;
        tokio::time::sleep(std::time::Duration::from_secs(2)).await;
        let response = page.cmd("Page.getAnnotatedPageContent", json!({"includeActionableInformation":true})).await?;
        println!("{}", serde_json::to_string_pretty(&response)?);
        Ok(())
    }.await;
    browser.close_target(&target).await?;
    result
}
