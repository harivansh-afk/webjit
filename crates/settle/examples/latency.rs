//! Time real-page click/settle, keeping navigation and attachment outside wire timing.
use std::time::{Duration, Instant};

use anyhow::{ensure, Context, Result};
use bdu_cdp::{Browser, Page};
use bdu_settle::{NavigationBarrier, Settler};
use serde_json::{json, Value};

async fn load(page: &Page, url: &str, selector: &str) -> Result<()> {
    let navigation = page.cmd("Page.navigate", json!({"url": url})).await?;
    ensure!(
        navigation.get("errorText").is_none(),
        "navigation: {navigation}"
    );
    let start = Instant::now();
    loop {
        ensure!(
            start.elapsed() < Duration::from_secs(30),
            "page load deadline: {url}"
        );
        let tree = page.cmd("Page.getFrameTree", json!({})).await?;
        let committed = navigation.get("loaderId").is_none()
            || tree["frameTree"]["frame"]["loaderId"] == navigation["loaderId"];
        let ready = format!(
            "document.readyState === 'complete' && !!document.querySelector({})",
            json!(selector)
        );
        if committed && page.eval(&ready).await?.as_bool() == Some(true) {
            break;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    // Same unmeasured initial-load delay for both engines.
    tokio::time::sleep(Duration::from_millis(500)).await;
    Ok(())
}

fn median(samples: &[f64]) -> f64 {
    let mut sorted = samples.to_vec();
    sorted.sort_by(f64::total_cmp);
    (sorted[(sorted.len() - 1) / 2] + sorted[sorted.len() / 2]) / 2.0
}

#[tokio::main]
async fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().collect();
    let url = args.get(1).map(String::as_str).unwrap_or("data:text/html,<button onclick='this.dataset.n=Number(this.dataset.n||0)+1'>click</button>");
    let selector = args.get(2).map(String::as_str).unwrap_or("button");
    let samples: usize = args.get(3).map(|s| s.parse()).transpose()?.unwrap_or(20);
    ensure!(samples > 0, "samples must be positive");
    let agent = std::env::var("BDU_ENGINE").as_deref() == Ok("agent");
    let combined = agent && std::env::var("BDU_AGENT_NAVIGATION_BARRIER").as_deref() == Ok("1");
    let endpoint = std::env::var("BDU_CDP").unwrap_or_else(|_| "http://127.0.0.1:19232".into());
    let browser = Browser::connect(&endpoint).await?;
    let target = browser.new_target("about:blank", false).await?;
    let outcome = async {
        let page = browser.attach(&target).await?;
        page.bring_to_front().await?;
        let settler = if agent { None } else { Some(Settler::attach(page.clone()).await?) };
        let navigation = if combined { Some(NavigationBarrier::attach(page.clone()).await?) } else { None };
        let mut quiet = Vec::new();
        let mut after_click = Vec::new();
        let mut quiet_wire = Vec::new();
        let mut after_click_wire = Vec::new();
        let mut observations = Vec::<Value>::new();
        let mut action_times = Vec::new();
        let mut action_and_settle = Vec::new();
        for sample in 0..samples {
            for click in [false, true] {
                if let Some(navigation) = &navigation { navigation.mark_action().await; }
                load(&page, url, selector).await?;
                if let Some(settler) = &settler { ensure!(settler.settle().await?, "initial settle timed out"); }
                else if let Some(navigation) = &navigation { let _ = navigation.settle(10000).await?; }
                else { ensure!(page.agent_wait_stable(10000).await? == "monitorCompleted"); }
                if let Some(navigation) = &navigation { navigation.mark_action().await; }
                let mut action_ms = 0.0;
                if click {
                    let root = page.cmd("DOM.getDocument", json!({})).await?;
                    let node = page.cmd("DOM.querySelector", json!({"nodeId": root["root"]["nodeId"], "selector": selector})).await?;
                    let node = page.cmd("DOM.describeNode", json!({"nodeId": node["nodeId"]})).await?;
                    let node = node["node"]["backendNodeId"].as_u64().context("backendNodeId")?;
                    let action_start = Instant::now();
                    if agent {
                        page.agent_invoke(node, json!({"click": {"button": "left", "count": 1}})).await?;
                    } else {
                        page.cmd("DOM.scrollIntoViewIfNeeded", json!({"backendNodeId": node})).await?;
                        let box_model = page.cmd("DOM.getBoxModel", json!({"backendNodeId": node})).await?;
                        let quad = box_model["model"]["content"].as_array().context("content quad")?;
                        let x = (quad[0].as_f64().unwrap() + quad[4].as_f64().unwrap()) / 2.0;
                        let y = (quad[1].as_f64().unwrap() + quad[5].as_f64().unwrap()) / 2.0;
                        for kind in ["mouseMoved", "mousePressed", "mouseReleased"] {
                            page.cmd("Input.dispatchMouseEvent", json!({"type": kind, "x": x, "y": y, "button": "left", "clickCount": 1})).await?;
                        }
                    }
                    action_ms = action_start.elapsed().as_secs_f64() * 1000.0;
                    action_times.push(action_ms);
                }
                let total_start = Instant::now();
                let mut barrier_report = Value::Null;
                let (reason, wire_ms) = if let Some(navigation) = &navigation {
                    let result = navigation.settle(10000).await?;
                    barrier_report = result.report;
                    (if result.stable { "monitorCompleted" } else { "barrierCap" }.into(), total_start.elapsed().as_secs_f64() * 1000.0)
                } else if agent {
                    // Build 2 needs a fresh handler. Record both the one-command wire
                    // latency and the real attach + wait + detach compatibility cost.
                    let attached = page.conn.send("Target.attachToTarget", json!({"targetId": target, "flatten": true}), None).await?;
                    let session = attached["sessionId"].as_str().context("sessionId")?;
                    let start = Instant::now();
                    let reply = page.conn.send("Agent.waitStable", json!({"timeoutMs":10000}), Some(session)).await;
                    let wire_ms = start.elapsed().as_secs_f64() * 1000.0;
                    let cleanup = page.conn.send("Target.detachFromTarget", json!({"sessionId":session}), None).await;
                    let reply = reply?; cleanup?;
                    (reply["reason"].as_str().context("reason")?.to_owned(), wire_ms)
                } else {
                    let settler = settler.as_ref().unwrap();
                    settler.mark_action();
                    let stable = settler.settle().await?;
                    (if stable { "stable" } else { "timeout" }.into(), total_start.elapsed().as_secs_f64() * 1000.0)
                };
                let elapsed_ms = total_start.elapsed().as_secs_f64() * 1000.0;
                let observed = page.eval("({url:location.href,ready:document.readyState,bannerExpanded:document.querySelector('[aria-controls=\"gov-banner\"]')?.getAttribute('aria-expanded')})").await?;
                observations.push(json!({"sample":sample,"after_click":click,"reason":reason,"observed":observed,"barrier":barrier_report,"sessionWorkaround":page.agent_uses_fresh_sessions(),"actionMs":action_ms,"settleMs":elapsed_ms}));
                ensure!(reason == "monitorCompleted" || reason == "stable" || reason == "barrierCap", "settle {reason}");
                if click { action_and_settle.push(action_ms + elapsed_ms); after_click.push(elapsed_ms); after_click_wire.push(wire_ms); }
                else { quiet.push(elapsed_ms); quiet_wire.push(wire_ms); }
            }
        }
        println!("{}", json!({"engine":if agent {"agent"} else {"stock"},"endpoint":endpoint,
            "url":url,"selector":selector,"samples":samples,"combinedNavigationBarrier":combined,"quiet_ms":quiet,"after_click_ms":after_click,
            "quiet_wire_ms":quiet_wire,"after_click_wire_ms":after_click_wire,
            "quiet_median_ms":median(&quiet),"after_click_median_ms":median(&after_click),
            "quiet_wire_median_ms":median(&quiet_wire),"after_click_wire_median_ms":median(&after_click_wire),
            "action_ms":action_times,"action_and_settle_ms":action_and_settle,"action_median_ms":median(&action_times),"action_and_settle_median_ms":median(&action_and_settle),"observations":observations}));
        Ok(())
    }.await;
    browser.close_target(&target).await?;
    outcome
}
