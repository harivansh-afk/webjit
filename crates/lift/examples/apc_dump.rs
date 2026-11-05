//! Dump the exact experimental CDP response; always closes its own tab.
use anyhow::Result;
use webjit_cdp::Browser;
use serde_json::json;
#[tokio::main]
async fn main() -> Result<()> {
    let browser =
        Browser::connect(&std::env::var("WEBJIT_CDP").unwrap_or("http://127.0.0.1:19222".into()))
            .await?;
    let target = browser
        .new_target(
            &std::env::args()
                .nth(1)
                .unwrap_or("https://example.com".into()),
            true,
        )
        .await?;
    let result = async {
        let page = browser.attach(&target).await?;
        tokio::time::sleep(std::time::Duration::from_secs(2)).await;
        let response = page
            .cmd(
                "Page.getAnnotatedPageContent",
                json!({"includeActionableInformation":true}),
            )
            .await?;
        if std::env::var_os("APC_DECODE").is_some() {
            println!("{:#?}", webjit_lift::apc::decode(&response)?);
        } else {
            println!("{}", serde_json::to_string_pretty(&response)?);
        }
        Ok(())
    }
    .await;
    browser.close_target(&target).await?;
    result
}
