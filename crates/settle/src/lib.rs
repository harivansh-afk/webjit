//! Quiescence: "the page has finished reacting to what we just did".
//!
//! Readiness follows pending browser/framework work and renderer idle checkpoints.
//! Budget exhaustion is incomplete evidence, never proof of readiness.

mod navigation;
pub mod profile;
pub use navigation::NavigationBarrier;

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use anyhow::Result;
use serde_json::{json, Value};
use tokio::sync::Notify;
use webjit_cdp::Page;

pub const QUIET_SCRIPT: &str = include_str!("readiness.js");

const QUIET_WAIT: &str = r#"(timeout => new Promise(resolve => {
  const q = window.__webjitQuiet;
  if (!q) { resolve(false); return; }
  let done = false;
  const finish = ready => {
    if (done) return;
    done = true; q.cancelTimer(cap); q.listeners.delete(check);
    resolve(ready);
  };
  const check = () => {
    if (q.ready()) finish(true);
    else q.checkpoint();
  };
  // Work cannot extend its own deadline. Rust enforces the same wall even
  // when the renderer is too busy to service this timer.
  const cap = q.timer(() => finish(false), timeout);
  q.listeners.add(check); check();
}))"#;

const BACKGROUND_TYPES: &[&str] = &[
    "Ping",
    "Beacon",
    "EventSource",
    "WebSocket",
    "CSPViolationReport",
    "Preflight",
    // These affect pixels/layout, not rendered text readiness. Input has its own
    // geometry stability check; late images must not restart every read's fence.
    "Image",
    "Media",
    "Font",
];

#[derive(Default)]
struct NetState {
    pending: HashMap<String, String>,
    frames: HashMap<String, String>,
    last_activity: Option<Instant>,
    requests: u64,
    navigations: u64,
    lost_events: bool,
    writes: u64,
    submissions: u64,
}

impl NetState {
    fn detach_frame(&mut self, frame: &str) {
        // An OOPIF handoff (reason=swap) moves completion events to another
        // CDP session. Detached frame requests cannot fence the parent forever.
        self.pending
            .retain(|id, _| self.frames.get(id).is_none_or(|f| f != frame));
        self.frames.retain(|_, f| f != frame);
        self.last_activity = Some(Instant::now());
    }

    fn quiet(&self) -> bool {
        let blocking = self
            .pending
            .values()
            .any(|kind| !BACKGROUND_TYPES.contains(&kind.as_str()));
        !blocking
            && !self.lost_events
            && self
                .last_activity
                .is_none_or(|at| at.elapsed() >= Duration::from_millis(150))
    }
}

/// Tracks network activity for one page and answers `settle`.
pub struct Settler {
    page: Page,
    net: Arc<Mutex<NetState>>,
    changed: Arc<Notify>,
    pub timeout: Duration,
    event_task: tokio::task::JoinHandle<()>,
}

impl Settler {
    /// Installs the in-page instrumentation for current and future documents and starts
    /// following network events.
    pub async fn attach(page: Page) -> Result<Self> {
        page.cmd(
            "Page.addScriptToEvaluateOnNewDocument",
            json!({"source": QUIET_SCRIPT}),
        )
        .await?;
        let _ = page
            .cmd("Runtime.evaluate", json!({"expression": QUIET_SCRIPT}))
            .await;
        let net: Arc<Mutex<NetState>> = Default::default();
        let changed = Arc::new(Notify::new());
        let changed2 = changed.clone();
        let (mut rx, session) = page.events();
        let net2 = net.clone();
        let event_task = tokio::spawn(async move {
            loop {
                let ev = match rx.recv().await {
                    Ok(e) => e,
                    Err(tokio::sync::broadcast::error::RecvError::Lagged(_)) => {
                        net2.lock().unwrap().lost_events = true;
                        changed2.notify_one();
                        continue;
                    }
                    Err(_) => {
                        net2.lock().unwrap().lost_events = true;
                        changed2.notify_one();
                        break;
                    }
                };
                if ev.session.as_deref() != Some(session.as_str()) {
                    continue;
                }
                let mut s = net2.lock().unwrap();
                let id = ev.params["requestId"]
                    .as_str()
                    .unwrap_or_default()
                    .to_string();
                match ev.method.as_str() {
                    "Network.requestWillBeSent" => {
                        s.requests += 1;
                        if ev.params["request"]["method"]
                            .as_str()
                            .is_none_or(|m| m != "GET")
                        {
                            s.writes += 1;
                        }
                        let kind = ev.params["type"].as_str().unwrap_or_default().to_string();
                        if s.pending.len() >= 4096 {
                            s.lost_events = true;
                        } else {
                            if !BACKGROUND_TYPES.contains(&kind.as_str()) {
                                s.last_activity = Some(Instant::now());
                            }
                            if let Some(frame) = ev.params["frameId"].as_str() {
                                s.frames.insert(id.clone(), frame.to_owned());
                            }
                            s.pending.insert(id, kind);
                        }
                    }
                    "Page.frameDetached" => {
                        if let Some(frame) = ev.params["frameId"].as_str() {
                            s.detach_frame(frame);
                        }
                    }
                    "Network.loadingFinished" | "Network.loadingFailed" => {
                        s.frames.remove(&id);
                        if s.pending
                            .remove(&id)
                            .is_some_and(|kind| !BACKGROUND_TYPES.contains(&kind.as_str()))
                        {
                            s.last_activity = Some(Instant::now());
                        }
                    }
                    "Page.frameRequestedNavigation" => {
                        if matches!(
                            ev.params["reason"].as_str(),
                            Some("formSubmissionGet" | "formSubmissionPost")
                        ) {
                            s.submissions += 1;
                        }
                    }
                    "Page.frameStartedNavigating"
                    | "Page.frameNavigated"
                    | "Page.navigatedWithinDocument" => {
                        s.navigations += 1;
                    }
                    _ => {}
                }
                changed2.notify_one();
            }
        });
        Ok(Self {
            page,
            net,
            changed,
            timeout: Duration::from_secs(5),
            event_task,
        })
    }

    /// Invalidate the idle certificate at the input boundary.
    pub async fn restart_quiet_window(&self) -> Result<()> {
        let result = self
            .page
            .eval("window.__webjitQuiet && __webjitQuiet.touch()")
            .await;
        match result {
            Ok(_) => Ok(()),
            // Input may have committed navigation before this invalidation
            // reaches the old context. The new document starts uncertified;
            // settle must observe its load/idle signals, never repeat the input.
            Err(error)
                if [
                    "navigated or closed",
                    "Execution context was destroyed",
                    "Cannot find context",
                ]
                .iter()
                .any(|text| error.to_string().contains(text)) =>
            {
                Ok(())
            }
            Err(error) => Err(error),
        }
    }

    /// Recorder attribution uses the same action boundary on both browser engines.
    pub fn record_action(&self, kind: &str, target: &str) -> Value {
        self.page
            .conn
            .recording
            .lock()
            .unwrap()
            .mark(&self.page.session, kind, target)
    }
    /// Reset in-page counters and retain the actual focus/target nodes across the action.
    /// CDP counters survive document replacement, unlike the injected script.
    pub async fn mark_action(
        &self,
        object_id: Option<&str>,
    ) -> Result<(u64, u64, String, u64, u64)> {
        let function = r#"function() {
            const q = window.__webjitQuiet;
            q.action = {focus: document.activeElement, target: this === window ? document.activeElement : this,
                        url: location.href, dom: q.domDigest()};
            const t = q.action.target;
            q.action.value = q.controlState(t);
            q.mutations = 0; q.requests = 0; q.submissions = 0;
            return location.href;
        }"#;
        let url = if let Some(oid) = object_id {
            let result = self
                .page
                .cmd(
                    "Runtime.callFunctionOn",
                    json!({"objectId":oid,"functionDeclaration":function,"returnByValue":true}),
                )
                .await?;
            anyhow::ensure!(
                result.get("exceptionDetails").is_none(),
                "Cannot mark action: {}; inspect a smaller target before retrying",
                result["exceptionDetails"]
            );
            result["result"]["value"]
                .as_str()
                .unwrap_or_default()
                .to_owned()
        } else {
            self.page
                .eval(&format!("({function}).call(window)"))
                .await?
                .as_str()
                .unwrap_or_default()
                .to_owned()
        };
        let s = self.net.lock().unwrap();
        Ok((s.requests, s.navigations, url, s.writes, s.submissions))
    }

    pub async fn effect(&self, mark: (u64, u64, String, u64, u64)) -> Result<Value> {
        let mut v = self.page.eval(r#"(() => {
            const q = window.__webjitQuiet, a = q && q.action;
            const t = a && a.target;
            return {focus_moved: !a || a.focus !== document.activeElement,
                value_changed: !!a && a.value !== (q.controlState(t)),
                dom_mutated: !!a && a.dom !== q.domDigest(), request_started: !!q && q.requests > 0,
                form_submitted: !!q && q.submissions > 0,
                navigation_started: false, url: location.href, stamp: q ? q.stamp() : null, url_changed: !!a && a.url !== location.href};
        })()"#).await?;
        v["url_changed"] = json!(v["url"].as_str() != Some(mark.2.as_str()));
        v.as_object_mut().unwrap().remove("url");
        let s = self.net.lock().unwrap();
        if !s.quiet() {
            v["stamp"] = Value::Null;
        }
        v["request_started"] = json!(v["request_started"] == true || s.requests > mark.0);
        v["navigation_started"] = json!(s.navigations > mark.1);
        v["non_get_request"] = json!(s.writes > mark.3);
        v["form_submitted"] = json!(v["form_submitted"] == true || s.submissions > mark.4);
        Ok(v)
    }

    fn network_quiet(&self) -> bool {
        self.net.lock().unwrap().quiet()
    }

    /// A mutation/navigation certificate brackets each read and cached tree.
    pub async fn content_stamp(&self) -> Result<Value> {
        if !self.network_quiet() {
            return Ok(Value::Null);
        }
        self.page
            .eval(
                "window.__webjitQuiet ? (__webjitQuiet.checkpoint(), __webjitQuiet.stamp()) : null",
            )
            .await
    }

    pub fn budget(&self) -> Duration {
        // Leave room inside the 15 s host-call wall to lift partial evidence.
        webjit_cdp::budget::scaled(self.timeout).min(Duration::from_secs(10))
    }

    /// Wait for an actual rendering frame; no timer can impersonate one.
    pub async fn stable_frame(&self) -> Result<()> {
        self.page
            .eval("new Promise(resolve => __webjitQuiet.frame(() => resolve(true)))")
            .await?;
        Ok(())
    }

    /// Returns true when quiet, false on timeout. Elapsed is reported by the caller's span.
    pub async fn settle(&self) -> Result<bool> {
        let start = Instant::now();
        let budget = self.budget();
        loop {
            let now = Instant::now();
            if now.duration_since(start) > budget {
                tracing::debug!(
                    "settle timeout: {:?}",
                    self.net.lock().unwrap().pending.keys().count()
                );
                return Ok(false);
            }
            let left = budget.saturating_sub(start.elapsed());
            let expression = format!("{QUIET_WAIT}({})", left.as_millis());
            let renderer_span = profile::span("readiness.renderer");
            let ready = match tokio::time::timeout(left, self.page.eval(&expression)).await {
                Ok(Ok(v)) => v == true,
                Err(_) => return Ok(false),
                Ok(Err(_)) => {
                    // Context gone: a navigation is in flight.
                    let _ = tokio::time::timeout(left, self.changed.notified()).await;
                    let _ = tokio::time::timeout(
                        budget.saturating_sub(start.elapsed()),
                        self.page.eval(QUIET_SCRIPT),
                    )
                    .await;
                    continue;
                }
            };
            drop(renderer_span);
            if !ready {
                return Ok(false);
            }
            if self.network_quiet() {
                return Ok(true);
            }
            let _network_span = profile::span("readiness.network");
            if tokio::time::timeout(budget.saturating_sub(start.elapsed()), async {
                tokio::select! {
                    _ = self.changed.notified() => {},
                    _ = tokio::time::sleep(Duration::from_millis(150)) => {},
                }
            })
            .await
            .is_err()
            {
                return Ok(false);
            }
        }
    }
}

impl Drop for Settler {
    fn drop(&mut self) {
        self.event_task.abort();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detached_frame_releases_only_its_requests() {
        let mut state = NetState::default();
        state.pending.insert("parent".into(), "Fetch".into());
        state.pending.insert("child".into(), "Document".into());
        state.frames.insert("parent".into(), "main".into());
        state.frames.insert("child".into(), "playground".into());
        state.detach_frame("playground");
        assert!(!state.pending.contains_key("child"));
        assert!(state.pending.contains_key("parent"));
        assert!(!state.quiet());
        state.pending.clear();
        assert!(!state.quiet(), "handoff still needs network quiescence");
        state.last_activity = Some(Instant::now() - Duration::from_millis(151));
        assert!(state.quiet());
    }

    #[test]
    fn pixel_resources_do_not_block_text_but_scripts_and_data_do() {
        let mut state = NetState::default();
        for kind in ["Image", "Font", "Media", "Ping", "Beacon"] {
            state.pending.insert(kind.into(), kind.into());
        }
        assert!(state.quiet());
        for kind in ["Document", "Stylesheet", "Script", "Fetch", "XHR"] {
            state.pending.insert("content".into(), kind.into());
            assert!(!state.quiet(), "{kind} must retain its readiness fence");
            state.pending.remove("content");
        }
        state.pending.insert("slow".into(), "Script".into());
        assert!(!state.quiet(), "age never completes a blocking request");
        state.pending.remove("slow");
        assert!(state.quiet());
    }
}
