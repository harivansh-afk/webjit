//! Manual CDP profile on an already navigated disposable tab. Never daily Chrome.
use anyhow::{Context, Result};
use serde_json::{json, Value};
use std::time::Instant;
use webjit_cdp::Browser;

#[tokio::main]
async fn main() -> Result<()> {
    let endpoint = std::env::var("WEBJIT_CDP")?;
    anyhow::ensure!(!endpoint.contains(":19222"), "refusing daily browser");
    let url = std::env::args().nth(1).context("URL argument")?;
    let browser = Browser::connect(&endpoint).await?;
    let fresh = std::env::args().any(|a| a == "--navigate");
    let target = if fresh {
        browser.new_target(&url, true).await?
    } else {
        browser
            .targets()
            .await?
            .into_iter()
            .find(|t| t.url == url)
            .context("navigate the isolated tab first")?
            .id
    };
    let page = browser.attach(&target).await?;
    page.cmd("Page.bringToFront", json!({})).await?;
    if fresh {
        let deadline = Instant::now() + std::time::Duration::from_secs(30);
        while page
            .eval("document.readyState === 'complete' && location.href !== 'about:blank'")
            .await?
            != true
            && Instant::now() < deadline
        {
            tokio::time::sleep(std::time::Duration::from_millis(100)).await;
        }
    }
    // As in the runtime: focus emulation keeps rendering lifecycle updates
    // alive in a background tab, which queryAXTree needs to complete.
    page.cmd(
        "Emulation.setFocusEmulationEnabled",
        json!({"enabled": true}),
    )
    .await?;
    let mut rows = vec![];
    let custom = std::env::var("READ_PROFILE_SELECTOR").ok();
    let selector = if let Some(custom) = custom.as_deref() {
        custom
    } else if url.contains("wikipedia") {
        "#mw-content-text section[data-mw-section-id='0'] > p:not(.mw-empty-elt)"
    } else if url.contains("github") {
        "main h2"
    } else {
        "h1"
    };
    let document = page.cmd("DOM.getDocument", json!({"depth":0})).await?;
    let selected = page
        .cmd(
            "DOM.querySelector",
            json!({"nodeId":document["root"]["nodeId"],"selector":selector}),
        )
        .await?;
    let backend = page
        .cmd("DOM.describeNode", json!({"nodeId":selected["nodeId"]}))
        .await?["node"]["backendNodeId"]
        .as_u64()
        .context("selected backend")?;
    let start = Instant::now();
    let scoped = webjit_lift::snapshot_subtree(&page, backend).await;
    rows.push(json!({"method":"scoped lift", "wall_ms":start.elapsed().as_secs_f64()*1000.,
        "nodes":scoped.as_ref().map(|t|t.root.walk().count()).ok(), "error":scoped.err().map(|e|e.to_string())}));
    let start = Instant::now();
    let overview = webjit_lift::snapshot(&page).await;
    rows.push(json!({"method":"bounded overview (whole lift)", "wall_ms":start.elapsed().as_secs_f64()*1000.,
        "nodes":overview.as_ref().map(|t|t.root.walk().count()).ok(), "error":overview.err().map(|e|e.to_string())}));
    let start = Instant::now();
    let resolved = webjit_lift::resolve_target(
        &page,
        &webjit_core::Target {
            role: "paragraph".into(),
            index: 2,
            ..Default::default()
        },
    )
    .await;
    rows.push(json!({"method":"resolve 'paragraph @3' (role query)", "wall_ms":start.elapsed().as_secs_f64()*1000.,
        "backend":resolved.as_ref().ok().copied().flatten(), "error":resolved.err().map(|e|e.to_string())}));
    // queryAXTree completes on the next clean accessibility update, so its
    // cost depends on whether the renderer is producing frames. Compare the
    // idle tab with a tab whose frames are driven by requestAnimationFrame.
    for (condition, setup, method, params) in [
        (
            "idle",
            "document.visibilityState",
            "Accessibility.queryAXTree",
            json!({"backendNodeId":backend}),
        ),
        (
            "rAF pump",
            "(window.__pump || requestAnimationFrame(function pump(){ window.__pump = requestAnimationFrame(pump); }), document.visibilityState)",
            "Accessibility.queryAXTree",
            json!({"backendNodeId":backend}),
        ),
        (
            "no match",
            "document.visibilityState",
            "Accessibility.queryAXTree",
            json!({"backendNodeId":backend,"role":"zzz"}),
        ),
        (
            "one node",
            "document.visibilityState",
            "Accessibility.getPartialAXTree",
            json!({"backendNodeId":backend,"fetchRelatives":false}),
        ),
        (
            "ancestors",
            "document.visibilityState",
            "Accessibility.getAXNodeAndAncestors",
            json!({"backendNodeId":backend}),
        ),
    ] {
        let state = page.eval(setup).await?;
        let mut samples = vec![];
        for _ in 0..3 {
            let start = Instant::now();
            let result = page.cmd(method, params.clone()).await;
            samples.push(json!({"wall_ms":start.elapsed().as_secs_f64()*1000., "error":result.err().map(|e|e.to_string())}));
        }
        rows.push(json!({"method":format!("{method} x3 ({condition})"), "visibility":state, "samples":samples}));
    }
    for (method, params) in [
        (
            "Accessibility.queryAXTree",
            json!({"backendNodeId":backend}),
        ),
        ("DOM.getDocument", json!({"depth":0})),
        (
            "Runtime.evaluate",
            json!({"expression":"({url:location.href,title:document.title,elements:document.querySelectorAll('*').length})", "returnByValue":true}),
        ),
        ("Accessibility.enable", json!({})),
        ("Accessibility.getFullAXTree", json!({})),
    ] {
        let start = Instant::now();
        let result = page.cmd(method, params).await;
        let wall_ms = start.elapsed().as_secs_f64() * 1000.;
        let mut row = json!({"method":method,"wall_ms":wall_ms});
        match result {
            Ok(value) => {
                let raw = serde_json::to_vec(&value)?;
                let start = Instant::now();
                let decoded: Value = serde_json::from_slice(&raw)?;
                row["json_reparse_ms"] = json!(start.elapsed().as_secs_f64() * 1000.);
                row["bytes"] = json!(raw.len());
                if method == "Accessibility.getFullAXTree" {
                    row["nodes"] = json!(decoded["nodes"].as_array().map_or(0, Vec::len));
                    let raw = json!({"url":url,"title":"profile", "ax":decoded});
                    let start = Instant::now();
                    let tree = webjit_lift::tree_from_raw(&raw)?;
                    row["rust_build_ms"] = json!(start.elapsed().as_secs_f64() * 1000.);
                    let start = Instant::now();
                    let target = webjit_core::Target {
                        role: "paragraph".into(),
                        ..Default::default()
                    };
                    let _ = webjit_core::resolve(&tree, &target);
                    row["rust_match_ms"] = json!(start.elapsed().as_secs_f64() * 1000.);
                    // Calibration, not an attribution: same-size string response
                    // measures encoding + loopback transfer + JSON decode without AX.
                    let bytes = raw["ax"].to_string().len().min(8 * 1024 * 1024);
                    let start = Instant::now();
                    let _ = page.eval(&format!("'x'.repeat({bytes})")).await?;
                    row["transfer_calibration_bytes"] = json!(bytes);
                    row["transfer_calibration_ms"] = json!(start.elapsed().as_secs_f64() * 1000.);
                } else if method == "Runtime.evaluate" {
                    row["meta"] = decoded["result"]["value"].clone();
                }
            }
            Err(e) => {
                row["error"] = json!(e.to_string());
            }
        }
        rows.push(row);
    }
    println!("{}", serde_json::to_string_pretty(&rows)?);
    if fresh {
        browser.close_target(&target).await?;
    }
    Ok(())
}
