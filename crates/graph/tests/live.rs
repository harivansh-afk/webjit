//! Explicit public-host acceptance. Requires a disposable browser and opt-in.
use anyhow::{ensure, Context, Result};
use graph::{page_type, Store};
use serde_json::json;

#[tokio::test]
#[ignore = "public MediaWiki seed + independent target host; takes WEBJIT_CDP"]
async fn seed_mediawiki_then_route_on_another_host() -> Result<()> {
    let cdp = std::env::var("WEBJIT_CDP").context("set WEBJIT_CDP to a disposable browser")?;
    let address = url::Url::parse(&cdp)?;
    ensure!(
        address.port_or_known_default() != Some(19222),
        "refusing daily browser port 19222"
    );
    let browser = webjit_cdp::Browser::connect(&cdp).await?;
    ensure!(
        !browser.targets().await?.iter().any(|t| t.kind == "page"
            && !matches!(
                t.url.as_str(),
                "about:blank" | "chrome://newtab/" | "chrome://new-tab-page/"
            )),
        "use a disposable browser with no existing pages"
    );
    let atlas =
        std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../.local/live-graph-atlas");
    if atlas.exists() {
        std::fs::remove_dir_all(&atlas)?;
    }
    let seed = graph::seed(
        &atlas,
        "mediawiki",
        "https://en.wikipedia.org/wiki/Main_Page",
    )
    .await?;
    println!("seed={}", serde_json::to_string(&seed)?);
    let store = Store::open(&atlas);
    let shared = std::fs::read(atlas.join(".platforms/mediawiki/graph.json"))?;
    let context = browser
        .conn
        .send("Target.createBrowserContext", json!({}), None)
        .await?;
    let context_id = context["browserContextId"]
        .as_str()
        .context("browser context")?;
    let result = async {
        let target = browser
            .conn
            .send(
                "Target.createTarget",
                json!({"url":"about:blank","browserContextId":context_id}),
                None,
            )
            .await?;
        let page = browser
            .attach(target["targetId"].as_str().context("target id")?)
            .await?;
        let settle = webjit_settle::Settler::attach(page.clone()).await?;
        let (mut events, session) = page.events();
        let response = page
            .cmd(
                "Page.navigate",
                json!({"url":"https://www.mediawiki.org/wiki/MediaWiki"}),
            )
            .await?;
        ensure!(
            response["errorText"].is_null(),
            "navigation failed: {response}"
        );
        tokio::time::timeout(std::time::Duration::from_secs(20), async {
            let mut navigated = false;
            loop {
                let event = events.recv().await?;
                if event.session.as_deref() != Some(session.as_str()) {
                    continue;
                }
                if event.method == "Page.frameNavigated"
                    && event.params["frame"]["url"]
                        .as_str()
                        .is_some_and(|s| s.starts_with("https://www.mediawiki.org/"))
                {
                    navigated = true;
                }
                if navigated && event.method == "Page.loadEventFired" {
                    return Ok::<_, anyhow::Error>(());
                }
            }
        })
        .await
        .context("target load deadline exceeded")??;
        ensure!(settle.settle().await?, "target page has not settled");
        let tree = webjit_lift::ax_snapshot(&page).await?;
        std::fs::write(atlas.join("target-tree.txt"), tree.render())?;
        ensure!(
            graph::blocked_page(&tree).is_none(),
            "target host is blocked: {:?}; title={} url={}",
            graph::blocked_page(&tree),
            tree.title,
            tree.url
        );
        page.conn.flush_recording().await;
        let records = page.conn.recording.lock().unwrap().rows.clone();
        let identity = webjit_jit::platform::fingerprint(&records, "https://www.mediawiki.org");
        ensure!(
            identity["id"] == "mediawiki",
            "target fingerprint missing or conflicted: {identity}; run with recording enabled"
        );
        println!("target_fingerprint={identity}");
        let from = page_type(&tree, Some("mediawiki"));
        println!(
            "target_url={} page_type={}",
            tree.url,
            serde_json::to_string(&from)?
        );
        let paths = store.route(
            "mediawiki",
            &from.id,
            "find the page about X and read its first paragraph",
        )?;
        println!("routes={}", serde_json::to_string_pretty(&paths)?);
        ensure!(
            paths
                .first()
                .is_some_and(|p| p.labels.last().is_some_and(|l| l == "article")
                    && p.labels.iter().any(|l| l == "search results")
                    && p.destination_fields.iter().any(|f| f == "paragraph")
                    && p.actions.iter().any(|a| a.slot.as_deref() == Some("query"))),
            "cross-host route must go through search and reach paragraph fields"
        );
        ensure!(
            !atlas.join("www.mediawiki.org/graph.json").exists(),
            "target host must remain unseen"
        );
        ensure!(
            std::fs::read(atlas.join(".platforms/mediawiki/graph.json"))? == shared,
            "retrieval changed the source graph"
        );
        Ok::<_, anyhow::Error>(())
    }
    .await;
    let cleanup = browser
        .conn
        .send(
            "Target.disposeBrowserContext",
            json!({"browserContextId":context_id}),
            None,
        )
        .await;
    result?;
    cleanup?;
    Ok(())
}
