//! `Surface` over a real Chrome tab: lift for state, settle for quiescence, CDP input for
//! actions. Refs are backend DOM node ids, so a ref from an earlier CLI invocation still
//! resolves as long as the node exists.

use std::sync::Arc;

use anyhow::{anyhow, Context, Result};
use async_trait::async_trait;
use bdu_cdp::{Browser, Page};
use bdu_core::{resolve, Effect, Ref, Surface, SurfaceError, Tabs, Target, Tree};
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
    /// The immediate caller asks to settle again after an action. Reuse that action's
    /// result once, including a timeout, rather than doubling its bounded wait.
    settled: Mutex<Option<bool>>,
    /// A deopt brief immediately after a capped read rechecks once, instead of
    /// starting another full wait. A different action epoch always gets a full wait.
    read_failure: Mutex<Option<(std::time::Instant, Option<std::time::Instant>)>>,
}

impl ChromeSurface {
    pub async fn attach(browser: &Browser, target: &str, foreground: bool) -> Result<Self> {
        let page = browser.attach(target).await?;
        page.cmd(
            "Emulation.setFocusEmulationEnabled",
            json!({"enabled": true}),
        )
        .await?;
        let settler = Settler::attach(page.clone()).await?;
        Ok(Self {
            page,
            settler,
            cache: Mutex::new(None),
            foreground,
            settled: Mutex::new(None),
            read_failure: Mutex::new(None),
        })
    }

    async fn invalidate(&self) {
        *self.cache.lock().await = None;
        *self.settled.lock().await = None;
    }

    async fn object(&self, r: Ref) -> Result<String> {
        let v = self
            .page
            .cmd(
                "DOM.resolveNode",
                json!({"backendNodeId": r, "objectGroup": "bdu-write"}),
            )
            .await?;
        Ok(v["object"]["objectId"]
            .as_str()
            .context("target is detached")?
            .into())
    }

    async fn call(&self, oid: &str, function: &str) -> Result<Value> {
        let v = self
            .page
            .cmd(
                "Runtime.callFunctionOn",
                json!({"objectId": oid,
            "functionDeclaration": function, "returnByValue": true}),
            )
            .await?;
        if v.get("exceptionDetails").is_some() {
            return Err(anyhow!(
                "target script failed: {}",
                v["exceptionDetails"]["text"]
            ));
        }
        Ok(v["result"]["value"].clone())
    }

    async fn wait_read_ready(
        &self,
        target: Option<&Target>,
        all: bool,
        recheck_only: bool,
    ) -> Result<bool, SurfaceError> {
        if std::env::var("BDU_READ_SETTLE").as_deref() == Ok("0") {
            return Ok(false);
        }
        let _s = span("read settle");
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
        let mut reason = "document unavailable".to_string();
        let mut object = None;
        loop {
            let remaining = deadline.saturating_duration_since(std::time::Instant::now());
            if remaining.is_zero() {
                let epoch = self.settler.read_epoch();
                *self.read_failure.lock().await = Some((std::time::Instant::now(), epoch));
                self.invalidate().await;
                return Err(SurfaceError::Action(format!(
                    "read readiness guard failed after 5000 ms: {reason}; retry after content is ready"
                )));
            }
            let probe = async {
                if object.is_none() {
                    if let Some(target) = target {
                        // The executor just observed this tree. Reuse it to resolve the
                        // scope; refresh after readiness or a detached-node probe.
                        let tree = self.tree().await?;
                        let mut matches = Vec::new();
                        if all {
                            for index in 0..500 {
                                let mut t = target.clone();
                                t.index = index;
                                match resolve(&tree, &t) {
                                    Ok(node) => matches.push(node.r#ref),
                                    Err(_) => break,
                                }
                            }
                        } else if let Ok(node) = resolve(&tree, target) {
                            matches.push(node.r#ref);
                        }
                        if let Some(first) = matches.first() {
                            let oid = self.object(*first).await.map_err(err)?;
                            let mut others = Vec::new();
                            for r in matches.iter().skip(1) {
                                others
                                    .push(json!({"objectId": self.object(*r).await.map_err(err)?}));
                            }
                            if others.is_empty() {
                                object = Some(oid);
                            } else {
                                let root = self.page.cmd("Runtime.callFunctionOn", json!({
                                    "objectId":oid, "arguments":others,
                                    "objectGroup":"bdu-write", "returnByValue":false,
                                    "functionDeclaration":"function(...nodes){let root=this.nodeType===1?this:this.parentElement;while(root && !nodes.every(n=>root.contains(n)))root=root.parentElement;return root || document.body;}"
                                })).await.map_err(err)?;
                                object = root["result"]["objectId"].as_str().map(str::to_string);
                            }
                        }
                    }
                }
                let function = include_str!("read_ready.js");
                let value = match &object {
                    Some(oid) => self.call(oid, function).await,
                    None => self.page.eval(&format!("({function}).call(window)")).await,
                }
                .map_err(err)?;
                Ok::<_, SurfaceError>(value)
            };
            match tokio::time::timeout(remaining, probe).await {
                Ok(Ok(v)) => {
                    reason = v["reason"]
                        .as_str()
                        .unwrap_or("document unavailable")
                        .to_string();
                    if reason == "target detached" {
                        object = None;
                        self.invalidate().await;
                    }
                    if reason.is_empty() && self.settler.read_data_pending() {
                        reason = "pending Fetch/XHR started since last action".into();
                    }
                    if reason.is_empty() {
                        *self.read_failure.lock().await = None;
                        self.invalidate().await;
                        return Ok(true);
                    }
                }
                Ok(Err(e)) => {
                    reason = e.to_string();
                    object = None;
                    self.invalidate().await;
                }
                Err(_) => reason = "readiness probe did not respond".into(),
            }
            if recheck_only {
                self.invalidate().await;
                return Err(SurfaceError::Action(format!(
                    "read readiness guard still failed on immediate recheck after timeout: {reason}; retry after content is ready"
                )));
            }
            tokio::time::sleep(
                std::time::Duration::from_millis(50)
                    .min(deadline.saturating_duration_since(std::time::Instant::now())),
            )
            .await;
        }
    }

    pub fn document_handoff(&self) {
        self.settler.document_handoff();
    }

    async fn front(&self) {
        let _s = span("front");
        if !self.foreground {
            return;
        }
        // `attached` means a debugger is attached, not that the tab is active. Pair
        // it with visibility; focus emulation makes document.hasFocus() unsuitable.
        let target = self
            .page
            .cmd(
                "Target.getTargetInfo",
                json!({"targetId": self.page.target}),
            )
            .await;
        let visible = self
            .page
            .eval("document.visibilityState === 'visible'")
            .await;
        if target.is_ok_and(|v| v["targetInfo"]["attached"] == true)
            && visible.is_ok_and(|v| v == true)
        {
            return;
        }
        let _ = self.page.bring_to_front().await;
    }

    async fn actionable(&self, r: Ref) -> Result<(f64, f64, String)> {
        // One bounded deadline covers scrolling, quad stability, hit testing and retries.
        let mut reason = "target did not become stable and visible".to_string();
        let result = tokio::time::timeout(std::time::Duration::from_millis(400), async {
            let tree = self.tree().await.map_err(|e| anyhow!("{e}"))?;
            if tree.index().get(&r).is_some_and(|n| n.states.iter().any(|s| s == "disabled")) {
                return Err(anyhow!("target is disabled"));
            }
            let oid = self.object(r).await?;
            if self.call(&oid, "function(){return this.matches(':disabled') || this.closest('[aria-disabled=true]') !== null}").await? == true {
                return Err(anyhow!("target is disabled"));
            }
            {
                let _s = span("scroll");
                self.settler.begin_action();
                self.page.cmd("DOM.scrollIntoViewIfNeeded", json!({"backendNodeId": r})).await?;
            }
            let mut previous = Value::Null;
            loop {
                let stable_span = span("stable");
                if !previous.is_null() {
                    tokio::time::sleep(std::time::Duration::from_millis(40)).await;
                }
                let quads = self.page.cmd("DOM.getContentQuads", json!({"backendNodeId": r})).await?;
                if previous != quads || quads["quads"].as_array().is_none_or(|q| q.is_empty()) {
                    previous = quads;
                    continue;
                }
                drop(stable_span);
                let hit_span = span("hit");
                let q = quads["quads"].as_array().and_then(|qs| qs.iter().find(|q| {
                    let Some(q) = q.as_array() else { return false };
                    if q.len() != 8 { return false; }
                    let area: f64 = (0..4).map(|i| {
                        let j = (i + 1) % 4;
                        q[2*i].as_f64().unwrap_or(0.0) * q[2*j+1].as_f64().unwrap_or(0.0)
                          - q[2*j].as_f64().unwrap_or(0.0) * q[2*i+1].as_f64().unwrap_or(0.0)
                    }).sum();
                    area.abs() > 2.0
                })).and_then(Value::as_array).context("target has no visible content quad")?;
                let x = (0..4).map(|i| q[2*i].as_f64().unwrap_or(0.0)).sum::<f64>() / 4.0;
                let y = (0..4).map(|i| q[2*i+1].as_f64().unwrap_or(0.0)).sum::<f64>() / 4.0;
                // Content quads and Input coordinates are viewport-relative. Chrome 149
                // resolves getNodeForLocation in document CSS coordinates after scrolling.
                let metrics = self.page.cmd("Page.getLayoutMetrics", json!({})).await?;
                let viewport = &metrics["cssVisualViewport"];
                let page_x = viewport["pageX"].as_f64().context("missing visual viewport pageX")?;
                let page_y = viewport["pageY"].as_f64().context("missing visual viewport pageY")?;
                let hit = self.page.cmd("DOM.getNodeForLocation", json!({"x": (x + page_x).round() as i64,
                    "y": (y + page_y).round() as i64, "includeUserAgentShadowDOM": true})).await?;
                let hit = hit["backendNodeId"].as_u64().context("no hit target")?;
                if hit == r { return Ok((x.round(), y.round(), oid)); }
                let hit_oid = self.object(hit).await?;
                let check = self.page.cmd("Runtime.callFunctionOn", json!({"objectId": hit_oid,
                    "arguments": [{"objectId": oid}], "returnByValue": true,
                    "functionDeclaration": "function(target){ for(let n=this; n; n=n.assignedSlot || n.parentNode || n.host) {if(n===target) return true;} return false; }"})).await?;
                if check["result"]["value"] == true { return Ok((x.round(), y.round(), oid)); }
                let description = if let Some(n) = tree.index().get(&hit) {
                    format!("{} {}", n.role, bdu_core::quote(&n.name))
                } else {
                    let n = self.page.cmd("DOM.describeNode", json!({"backendNodeId": hit})).await?;
                    n["node"]["localName"].as_str().unwrap_or("unknown").to_string()
                };
                drop(hit_span);
                reason = format!("click intercepted by {description}");
                tokio::time::sleep(std::time::Duration::from_millis(60)).await;
                previous = Value::Null;
            }
        }).await;
        result.unwrap_or_else(|_| Err(anyhow!("{reason}")))
    }

    async fn finish(&self, mark: (u64, u64, String)) -> Result<Effect, SurfaceError> {
        self.invalidate().await;
        self.settler.restart_quiet_window();
        let quiet = {
            let _s = span("settle");
            self.settler.settle().await.map_err(err)?
        };
        let _s = span("effect");
        let effect = self.settler.effect(mark).await.map_err(err)?;
        let _ = self
            .page
            .cmd(
                "Runtime.releaseObjectGroup",
                json!({"objectGroup": "bdu-write"}),
            )
            .await;
        *self.settled.lock().await = Some(quiet);
        serde_json::from_value(effect).map_err(|e| err(e.into()))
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
    SurfaceError::Action(format!("{e:#}"))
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

    async fn read_ready(&self, target: Option<&Target>) -> Result<bool, SurfaceError> {
        self.wait_read_ready(target, false, false).await
    }

    async fn read_ready_all(&self, target: Option<&Target>) -> Result<bool, SurfaceError> {
        self.wait_read_ready(target, true, false).await
    }

    async fn brief(&self, budget_tokens: usize) -> Result<String, SurfaceError> {
        let epoch = self.settler.read_epoch();
        let recheck_only =
            self.read_failure
                .lock()
                .await
                .as_ref()
                .is_some_and(|(at, failed_epoch)| {
                    at.elapsed() < std::time::Duration::from_secs(1) && *failed_epoch == epoch
                });
        if let Err(reason) = self.wait_read_ready(None, false, recheck_only).await {
            // A deopt must still reach the model, without exposing the busy shell as evidence.
            return Ok(format!("READ NOT READY: {reason}"));
        }

        let t = self.tree().await?;
        let _s = span("compact");
        let brief = bdu_lift::compact(&t, budget_tokens, false);
        Ok(
            match bdu_core::blocked_text(&format!("{}\n{}", t.title, t.root.text())) {
                Some(text) => format!("BLOCKED: {text}\n{brief}"),
                None => brief,
            },
        )
    }

    async fn navigate(&self, url: &str) -> Result<(), SurfaceError> {
        let _s = span("navigate");
        self.invalidate().await;
        self.settler.restart_quiet_window();
        self.settler.expect_navigation();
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

    async fn click(&self, r: Ref) -> Result<Effect, SurfaceError> {
        let _s = span("click");
        self.front().await;
        let (x, y, oid) = self.actionable(r).await.map_err(err)?;
        let dispatch_span = span("dispatch");
        let mark = self.settler.mark_action(Some(&oid)).await.map_err(err)?;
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
        drop(dispatch_span);
        self.finish(mark).await
    }

    async fn fill(&self, r: Ref, text: &str, submit: bool) -> Result<Effect, SurfaceError> {
        let _s = span("fill");
        self.front().await;
        let (_, _, oid) = self.actionable(r).await.map_err(err)?;
        let dispatch_span = span("dispatch");
        let mark = self.settler.mark_action(Some(&oid)).await.map_err(err)?;
        self.page
            .cmd(
                "Runtime.callFunctionOn",
                json!({"objectId": &oid, "functionDeclaration": "function(){this.focus(); this.select && this.select(); if(this.isContentEditable){ const s=getSelection(), r=document.createRange(); r.selectNodeContents(this); s.removeAllRanges(); s.addRange(r); }}"}),
            )
            .await
            .map_err(err)?;
        self.key_event("Backspace", 0).await.map_err(err)?;
        self.page
            .cmd("Input.insertText", json!({"text": text}))
            .await
            .map_err(err)?;
        let read = "function(){return 'value' in this ? this.value : this.textContent}";
        if self.call(&oid, read).await.map_err(err)?.as_str() != Some(text) {
            self.call(&oid, "function(){this.focus(); this.select && this.select(); if(this.isContentEditable){const s=getSelection(),r=document.createRange();r.selectNodeContents(this);s.removeAllRanges();s.addRange(r);}}").await.map_err(err)?;
            self.key_event("Backspace", 0).await.map_err(err)?;
            for c in text.chars() {
                let text = c.to_string();
                for kind in ["keyDown", "keyUp"] {
                    let mut params = json!({"type": kind, "key": text});
                    if kind == "keyDown" {
                        params["text"] = json!(text);
                    }
                    self.page
                        .cmd("Input.dispatchKeyEvent", params)
                        .await
                        .map_err(err)?;
                }
            }
            if self.call(&oid, read).await.map_err(err)?.as_str() != Some(text) {
                return Err(SurfaceError::Action(format!(
                    "fill value did not equal requested text for e{r}"
                )));
            }
        }
        if submit {
            self.key_event("Enter", 0).await.map_err(err)?;
        }
        drop(dispatch_span);
        self.finish(mark).await
    }

    async fn select(&self, r: Ref, value: &str) -> Result<Effect, SurfaceError> {
        let _s = span("select");
        self.front().await;
        let (_, _, oid) = self.actionable(r).await.map_err(err)?;
        let dispatch_span = span("dispatch");
        let mark = self.settler.mark_action(Some(&oid)).await.map_err(err)?;
        let res = self
            .page
            .cmd(
                "Runtime.callFunctionOn",
                json!({"objectId": oid, "arguments": [{"value": value}], "returnByValue": true,
                       "functionDeclaration": r#"function(v){
                    const opts = Array.from(this.options || []);
                    const o = opts.find(o => o.value === v) || opts.find(o => o.label.trim().toLowerCase() === v.trim().toLowerCase());
                    if (!o || o.disabled || o.parentElement?.disabled) return false;
                    this.value = o.value;
                    this.dispatchEvent(new Event('input', {bubbles: true}));
                    this.dispatchEvent(new Event('change', {bubbles: true}));
                    return true;
                }"#}),
            )
            .await
            .map_err(err)?;
        if res["result"]["value"].as_bool() != Some(true) {
            return Err(SurfaceError::Action(format!("no option {value:?} in e{r}")));
        }
        drop(dispatch_span);
        self.finish(mark).await
    }

    async fn key(&self, keys: &str) -> Result<Effect, SurfaceError> {
        let _s = span("key");
        let mark = self.settler.mark_action(None).await.map_err(err)?;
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
        self.finish(mark).await
    }

    async fn scroll(&self, dy: i64) -> Result<(), SurfaceError> {
        let _s = span("scroll");
        self.settler.begin_action();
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
        self.settler.restart_quiet_window();
        Ok(())
    }

    async fn settle(&self) -> Result<bool, SurfaceError> {
        if let Some(quiet) = self.settled.lock().await.take() {
            return Ok(quiet);
        }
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
