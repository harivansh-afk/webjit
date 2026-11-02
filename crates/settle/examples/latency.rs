//! Measure the actual bdu Settler and Agent helper on a disposable fixture tab.
use std::time::Instant;

use anyhow::{ensure, Result};
use bdu_cdp::Browser;
use bdu_settle::Settler;
use serde_json::json;

#[tokio::main]
async fn main() -> Result<()> {
    let agent = std::env::var("BDU_ENGINE").as_deref() == Ok("agent");
    let endpoint = std::env::var("BDU_CDP").unwrap_or_else(|_| "http://127.0.0.1:19222".into());
    let browser = Browser::connect(&endpoint).await?;
    let target = browser.new_target("about:blank", false).await?;
    let outcome = async {
        let page = browser.attach(&target).await?;
        page.bring_to_front().await?;
        page.cmd("Page.navigate", json!({"url": "data:text/html,<button onclick='this.dataset.n=Number(this.dataset.n||0)+1'>click</button>"})).await?;
        loop {
            if page.eval("document.readyState === 'complete' && !!document.querySelector('button')").await?.as_bool() == Some(true) {
                break;
            }
            tokio::time::sleep(std::time::Duration::from_millis(20)).await;
        }
        let settler = if agent { None } else { Some(Settler::attach(page.clone()).await?) };
        let root = page.cmd("DOM.getDocument", json!({})).await?;
        let node = page.cmd("DOM.querySelector", json!({"nodeId": root["root"]["nodeId"], "selector": "button"})).await?;
        let node = page.cmd("DOM.describeNode", json!({"nodeId": node["nodeId"]})).await?;
        let node = node["node"]["backendNodeId"].as_u64().unwrap();
        let mut quiet = Vec::new();
        let mut after_click = Vec::new();
        for _ in 0..20 {
            for (samples, click) in [(&mut quiet, false), (&mut after_click, true)] {
                if click {
                    if agent {
                        page.agent_invoke(node, json!({"click": {"button": "left", "count": 1}})).await?;
                    } else {
                        let box_model = page.cmd("DOM.getBoxModel", json!({"backendNodeId": node})).await?;
                        let quad = box_model["model"]["content"].as_array().unwrap();
                        let x = (quad[0].as_f64().unwrap() + quad[4].as_f64().unwrap()) / 2.0;
                        let y = (quad[1].as_f64().unwrap() + quad[5].as_f64().unwrap()) / 2.0;
                        for kind in ["mouseMoved", "mousePressed", "mouseReleased"] {
                            page.cmd("Input.dispatchMouseEvent", json!({"type": kind, "x": x, "y": y, "button": "left", "clickCount": 1})).await?;
                        }
                    }
                }
                // ChromeSurface::settle invalidates/marks action even on a quiet page.
                if let Some(settler) = &settler { settler.mark_action(); }
                let start = Instant::now();
                if agent {
                    ensure!(page.agent_wait_stable(10000).await? == "monitorCompleted");
                } else {
                    ensure!(settler.as_ref().unwrap().settle().await?);
                }
                samples.push(start.elapsed().as_secs_f64() * 1000.0);
            }
        }
        let median = |samples: &[f64]| {
            let mut sorted = samples.to_vec();
            sorted.sort_by(f64::total_cmp);
            (sorted[9] + sorted[10]) / 2.0
        };
        println!("{}", json!({"engine": if agent { "agent" } else { "stock" },
            "endpoint": endpoint, "samples": 20, "quiet_ms": quiet,
            "after_click_ms": after_click, "quiet_median_ms": median(&quiet),
            "after_click_median_ms": median(&after_click)}));
        Ok(())
    }.await;
    browser.close_target(&target).await?;
    outcome
}
