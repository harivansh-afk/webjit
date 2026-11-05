//! Inspect differing interactive pairs on a public page; closes its own tab.
use anyhow::Result;
use webjit_cdp::Browser;
use std::collections::BTreeSet;
fn pairs(t: &webjit_core::Tree) -> BTreeSet<(String, String)> {
    t.root
        .walk()
        .filter(|n| {
            ["button", "link", "textbox", "combobox", "checkbox"].contains(&n.role.as_str())
        })
        .map(|n| (n.role.clone(), n.name.clone()))
        .collect()
}
#[tokio::main]
async fn main() -> Result<()> {
    let b = Browser::connect(&std::env::var("WEBJIT_CDP").unwrap_or("http://127.0.0.1:19222".into()))
        .await?;
    let id = b
        .new_target(&std::env::args().nth(1).unwrap(), true)
        .await?;
    let result = async {
        let p = b.attach(&id).await?;
        tokio::time::sleep(std::time::Duration::from_secs(3)).await;
        let a = pairs(&webjit_lift::ax_snapshot(&p).await?);
        let raw = webjit_lift::apc::raw_snapshot(&p).await?;
        if let Ok(path) = std::env::var("APC_LAYOUT_DUMP") {
            std::fs::write(
                path,
                serde_json::to_string(
                    &p.cmd(
                        "DOMSnapshot.captureSnapshot",
                        serde_json::json!({"computedStyles":["display","visibility"]}),
                    )
                    .await?,
                )?,
            )?;
        }
        if let Ok(path) = std::env::var("APC_DOM_DUMP") {
            std::fs::write(
                path,
                serde_json::to_string(
                    &p.cmd(
                        "DOM.getDocument",
                        serde_json::json!({"depth":-1,"pierce":true}),
                    )
                    .await?,
                )?,
            )?;
        }
        let c = pairs(&webjit_lift::apc::snapshot(&p).await?);
        println!(
            "AX only: {:#?}\nAPC only: {:#?}",
            a.difference(&c).collect::<Vec<_>>(),
            c.difference(&a).collect::<Vec<_>>()
        );
        if let Some(path) = std::env::args().nth(2) {
            std::fs::write(path, serde_json::to_string(&raw)?)?;
        }
        Ok(())
    }
    .await;
    b.close_target(&id).await?;
    result
}
