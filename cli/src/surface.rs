//! `Surface` over a real Chrome tab: lift for state, settle for quiescence, CDP input for
//! actions. Refs are backend DOM node ids, so a ref from an earlier CLI invocation still
//! resolves as long as the node exists.

use std::sync::Arc;

use anyhow::{anyhow, Context, Result};
use async_trait::async_trait;
use bdu_cdp::{Browser, Page};
use bdu_core::{Ref, Surface, SurfaceError, Tabs, Tree};
use bdu_settle::Settler;
use serde_json::{json, Value};
use tokio::sync::Mutex;

use crate::profile::span;

pub struct ChromeSurface {
    pub page: Page,
    settler: Settler,
    /// Tree cached between a settle and the next action, to avoid a second lift.
    cache: Mutex<Option<(Tree, std::time::Instant)>>,
    pub foreground: bool,
}

impl ChromeSurface {
    pub async fn attach(browser: &Browser, target: &str, foreground: bool) -> Result<Self> {
        let page = browser.attach(target).await?;
        let settler = Settler::attach(page.clone()).await?;
        Ok(Self {
            page,
            settler,
            cache: Mutex::new(None),
            foreground,
        })
    }

    async fn invalidate(&self) {
        *self.cache.lock().await = None;
        self.settler.mark_action();
    }

    async fn center(&self, r: Ref) -> Result<(f64, f64)> {
        let _ = self
            .page
            .cmd("DOM.scrollIntoViewIfNeeded", json!({"backendNodeId": r}))
            .await;
        let bm = self
            .page
            .cmd("DOM.getBoxModel", json!({"backendNodeId": r}))
            .await
            .map_err(|e| anyhow!("e{r} has no box (not rendered?): {e}"))?;
        let q = bm["model"]["content"].as_array().context("quad")?;
        let xs: Vec<f64> = q.iter().step_by(2).filter_map(Value::as_f64).collect();
        let ys: Vec<f64> = q
            .iter()
            .skip(1)
            .step_by(2)
            .filter_map(Value::as_f64)
            .collect();
        let cx = xs.iter().sum::<f64>() / xs.len() as f64;
        let cy = ys.iter().sum::<f64>() / ys.len() as f64;
        Ok((cx, cy))
    }

    async fn mouse(&self, kind: &str, x: f64, y: f64, extra: Value) -> Result<()> {
        let mut p = json!({"type": kind, "x": x, "y": y});
        if let Some(o) = extra.as_object() {
            for (k, v) in o {
                p[k] = v.clone();
            }
        }
        self.page
            .cmd("Input.dispatchMouseEvent", p)
            .await
            .map(|_| ())
    }

    async fn key_event(&self, key: &str, modifiers: u64) -> Result<()> {
        let (code, vk, text) = key_info(key);
        for t in ["keyDown", "keyUp"] {
            let mut p = json!({"type": t, "key": key, "code": code, "windowsVirtualKeyCode": vk, "modifiers": modifiers});
            if t == "keyDown" {
                if let Some(tx) = text {
                    p["text"] = Value::String(tx.into());
                }
            }
            self.page.cmd("Input.dispatchKeyEvent", p).await?;
        }
        Ok(())
    }
}

fn key_info(key: &str) -> (&'static str, u64, Option<&'static str>) {
    match key {
        "Enter" => ("Enter", 13, Some("\r")),
        "Tab" => ("Tab", 9, None),
        "Escape" => ("Escape", 27, None),
        "Backspace" => ("Backspace", 8, None),
        "Delete" => ("Delete", 46, None),
        "ArrowDown" => ("ArrowDown", 40, None),
        "ArrowUp" => ("ArrowUp", 38, None),
        "ArrowLeft" => ("ArrowLeft", 37, None),
        "ArrowRight" => ("ArrowRight", 39, None),
        "Home" => ("Home", 36, None),
        "End" => ("End", 35, None),
        "PageDown" => ("PageDown", 34, None),
        "PageUp" => ("PageUp", 33, None),
        "Space" | " " => ("Space", 32, Some(" ")),
        _ => ("", 0, None),
    }
}

fn err(e: anyhow::Error) -> SurfaceError {
    SurfaceError::Action(e.to_string())
}

#[async_trait]
impl Surface for ChromeSurface {
    async fn tree(&self) -> Result<Tree, SurfaceError> {
        if let Some((t, at)) = self.cache.lock().await.clone() {
            // A tree older than half a second is stale even without our own action.
            if at.elapsed() < std::time::Duration::from_millis(500) {
                return Ok(t);
            }
        }
        let _s = span("lift");
        let t = bdu_lift::snapshot(&self.page).await.map_err(err)?;
        *self.cache.lock().await = Some((t.clone(), std::time::Instant::now()));
        Ok(t)
    }

    async fn brief(&self, budget_tokens: usize) -> Result<String, SurfaceError> {
        let t = self.tree().await?;
        let _s = span("compact");
        Ok(bdu_lift::compact(&t, budget_tokens, false))
    }

    async fn navigate(&self, url: &str) -> Result<(), SurfaceError> {
        let _s = span("navigate");
        self.invalidate().await;
        let r = self
            .page
            .cmd("Page.navigate", json!({"url": url}))
            .await
            .map_err(err)?;
        if let Some(e) = r.get("errorText").and_then(Value::as_str) {
            return Err(SurfaceError::Action(format!("navigate {url}: {e}")));
        }
        Ok(())
    }

    async fn click(&self, r: Ref) -> Result<(), SurfaceError> {
        let _s = span("click");
        if self.foreground {
            let _ = self.page.bring_to_front().await;
        }
        let (x, y) = self.center(r).await.map_err(err)?;
        self.mouse("mouseMoved", x, y, json!({}))
            .await
            .map_err(err)?;
        self.mouse(
            "mousePressed",
            x,
            y,
            json!({"button": "left", "clickCount": 1}),
        )
        .await
        .map_err(err)?;
        self.mouse(
            "mouseReleased",
            x,
            y,
            json!({"button": "left", "clickCount": 1}),
        )
        .await
        .map_err(err)?;
        self.invalidate().await;
        Ok(())
    }

    async fn fill(&self, r: Ref, text: &str, submit: bool) -> Result<(), SurfaceError> {
        let _s = span("fill");
        if self.foreground {
            let _ = self.page.bring_to_front().await;
        }
        let obj = self
            .page
            .cmd("DOM.resolveNode", json!({"backendNodeId": r}))
            .await
            .map_err(err)?;
        let oid = obj["object"]["objectId"]
            .as_str()
            .ok_or_else(|| SurfaceError::Lookup(format!("e{r}")))?;
        self.page
            .cmd(
                "Runtime.callFunctionOn",
                json!({"objectId": oid, "functionDeclaration": r#"function(){
                    this.focus();
                    if ('value' in this) { this.select && this.select(); this.value = '';
                      this.dispatchEvent(new Event('input', {bubbles: true})); }
                    else if (this.isContentEditable) { this.textContent = ''; }
                }"#}),
            )
            .await
            .map_err(err)?;
        self.page
            .cmd("Input.insertText", json!({"text": text}))
            .await
            .map_err(err)?;
        if submit {
            self.key_event("Enter", 0).await.map_err(err)?;
        }
        self.invalidate().await;
        Ok(())
    }

    async fn select(&self, r: Ref, value: &str) -> Result<(), SurfaceError> {
        let _s = span("select");
        let obj = self
            .page
            .cmd("DOM.resolveNode", json!({"backendNodeId": r}))
            .await
            .map_err(err)?;
        let oid = obj["object"]["objectId"]
            .as_str()
            .ok_or_else(|| SurfaceError::Lookup(format!("e{r}")))?;
        let res = self
            .page
            .cmd(
                "Runtime.callFunctionOn",
                json!({"objectId": oid, "arguments": [{"value": value}], "returnByValue": true,
                       "functionDeclaration": r#"function(v){
                    const opts = Array.from(this.options || []);
                    const o = opts.find(o => o.value === v) || opts.find(o => o.label.trim().toLowerCase() === v.trim().toLowerCase());
                    if (!o) return false;
                    this.value = o.value;
                    this.dispatchEvent(new Event('input', {bubbles: true}));
                    this.dispatchEvent(new Event('change', {bubbles: true}));
                    return true;
                }"#}),
            )
            .await
            .map_err(err)?;
        self.invalidate().await;
        if res["result"]["value"].as_bool() != Some(true) {
            return Err(SurfaceError::Action(format!("no option {value:?} in e{r}")));
        }
        Ok(())
    }

    async fn key(&self, keys: &str) -> Result<(), SurfaceError> {
        let _s = span("key");
        let mut mods = 0;
        let mut key = keys;
        for part in keys.split('+') {
            match part {
                "Control" | "Ctrl" => mods |= 2,
                "Alt" => mods |= 1,
                "Shift" => mods |= 8,
                "Meta" | "Cmd" => mods |= 4,
                k => key = k,
            }
        }
        self.key_event(key, mods).await.map_err(err)?;
        self.invalidate().await;
        Ok(())
    }

    async fn scroll(&self, dy: i64) -> Result<(), SurfaceError> {
        let _s = span("scroll");
        let m = self
            .page
            .cmd("Page.getLayoutMetrics", json!({}))
            .await
            .map_err(err)?;
        let w = m["cssVisualViewport"]["clientWidth"]
            .as_f64()
            .unwrap_or(800.0);
        let h = m["cssVisualViewport"]["clientHeight"]
            .as_f64()
            .unwrap_or(600.0);
        self.mouse(
            "mouseWheel",
            w / 2.0,
            h / 2.0,
            json!({"deltaX": 0, "deltaY": dy}),
        )
        .await
        .map_err(err)?;
        self.invalidate().await;
        Ok(())
    }

    async fn settle(&self) -> Result<bool, SurfaceError> {
        let _s = span("settle");
        self.invalidate().await;
        self.settler.settle().await.map_err(err)
    }

    async fn url(&self) -> Result<String, SurfaceError> {
        Ok(self
            .page
            .eval("location.href")
            .await
            .map_err(err)?
            .as_str()
            .unwrap_or_default()
            .to_string())
    }
}

/// Opens background tabs for parallel program segments.
pub struct ChromeTabs {
    pub browser: Arc<Browser>,
    pub opened: Mutex<Vec<String>>,
}

#[async_trait]
impl Tabs for ChromeTabs {
    async fn open(&self) -> Result<Arc<dyn Surface>, SurfaceError> {
        let id = self
            .browser
            .new_target("about:blank", true)
            .await
            .map_err(err)?;
        self.opened.lock().await.push(id.clone());
        let s = ChromeSurface::attach(&self.browser, &id, false)
            .await
            .map_err(err)?;
        Ok(Arc::new(s))
    }
}

impl ChromeTabs {
    pub async fn close_all(&self) {
        for id in self.opened.lock().await.drain(..) {
            let _ = self.browser.close_target(&id).await;
        }
    }
}
