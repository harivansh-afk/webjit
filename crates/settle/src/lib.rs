//! Quiescence: "the page has finished reacting to what we just did".
//!
//! Main frame decides. Quiet means: document complete, no in-page fetch or XHR pending, no
//! DOM mutation for 200 ms, two animation frames (waived when the document is hidden), and no
//! blocking network request younger than two seconds. Child frames are not consulted: hidden
//! and offscreen iframes never get animation frames and long polls never end, and on
//! canvas.its.virginia.edu that made every step wait the full timeout.

mod navigation;
pub mod profile;
pub use navigation::NavigationBarrier;

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use anyhow::Result;
use serde_json::{json, Value};
use webjit_cdp::Page;

pub const QUIET_SCRIPT: &str = r#"(() => {
  if (window.__webjitQuiet) return;
  const q = window.__webjitQuiet = {pending: 0, frames: 0, mutations: 0, requests: 0, idle: performance.now()};
  const touch = () => { q.frames = 0; q.idle = performance.now(); };
  addEventListener('scroll', touch, true);
  addEventListener('resize', touch);
  new MutationObserver(records => { q.mutations += records.length; touch(); }).observe(document, {subtree: true, childList: true, attributes: true, characterData: true});
  const start = () => { q.pending++; q.requests++; q.idle = performance.now(); };
  const end = () => { q.pending--; q.idle = performance.now(); };
  const f = window.fetch;
  window.fetch = function(...a) { start(); try { return f.apply(this, a).finally(end); } catch (e) { end(); throw e; } };
  const send = XMLHttpRequest.prototype.send;
  XMLHttpRequest.prototype.send = function(...a) {
    start(); let done = false; const fin = () => { if (!done) { done = true; end(); } };
    this.addEventListener('loadend', fin, {once: true});
    try { return send.apply(this, a); } catch (e) { fin(); throw e; }
  };
  const tick = () => { q.frames++; requestAnimationFrame(tick); };
  requestAnimationFrame(tick);
})();"#;

const QUIET_CHECK: &str = r#"(() => {
  const q = window.__webjitQuiet;
  if (!q) return {installed: false};
  const framed = q.frames >= 2 || document.hidden === true;
  return {installed: true, complete: document.readyState === 'complete', framed,
          pending: q.pending, idle_ms: performance.now() - q.idle};
})()"#;

const BACKGROUND_TYPES: &[&str] = &[
    "Ping",
    "Beacon",
    "EventSource",
    "WebSocket",
    "CSPViolationReport",
    "Preflight",
];
const STALE: Duration = Duration::from_secs(2);

#[derive(Default)]
struct NetState {
    pending: HashMap<String, (Instant, String)>,
    last_activity: Option<Instant>,
    requests: u64,
    navigations: u64,
}

/// Tracks network activity for one page and answers `settle`.
pub struct Settler {
    page: Page,
    net: Arc<Mutex<NetState>>,
    pub timeout: Duration,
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
        let (mut rx, session) = page.events();
        let net2 = net.clone();
        tokio::spawn(async move {
            loop {
                let ev = match rx.recv().await {
                    Ok(e) => e,
                    Err(tokio::sync::broadcast::error::RecvError::Lagged(_)) => continue,
                    Err(_) => break,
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
                        let kind = ev.params["type"].as_str().unwrap_or_default().to_string();
                        s.pending.insert(id, (Instant::now(), kind));
                        s.last_activity = Some(Instant::now());
                    }
                    "Network.loadingFinished"
                    | "Network.loadingFailed"
                    | "Network.requestServedFromCache" => {
                        if s.pending.remove(&id).is_some() {
                            s.last_activity = Some(Instant::now());
                        }
                    }
                    "Page.frameStartedNavigating"
                    | "Page.frameNavigated"
                    | "Page.navigatedWithinDocument" => {
                        s.navigations += 1;
                        s.last_activity = Some(Instant::now());
                    }
                    _ => {}
                }
            }
        });
        Ok(Self {
            page,
            net,
            timeout: Duration::from_secs(5),
        })
    }

    /// Call right after dispatching input or a navigation: the quiet window restarts here, so
    /// settle cannot return before the page has had 200 ms to react.
    pub fn restart_quiet_window(&self) {
        self.net.lock().unwrap().last_activity = Some(Instant::now());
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
    pub fn action_mark(&self) -> Value {
        self.page
            .conn
            .recording
            .lock()
            .unwrap()
            .action(&self.page.session)
    }

    /// Reset in-page counters and retain the actual focus/target nodes across the action.
    /// CDP counters survive document replacement, unlike the injected script.
    pub async fn mark_action(&self, object_id: Option<&str>) -> Result<(u64, u64, String)> {
        self.page.eval(QUIET_SCRIPT).await?;
        let function = r#"function() {
            const q = window.__webjitQuiet;
            q.action = {focus: document.activeElement, target: this === window ? document.activeElement : this,
                        url: location.href};
            const t = q.action.target;
            q.action.value = t ? JSON.stringify([t.value, t.checked, t.textContent && t.isContentEditable ? t.textContent : null]) : null;
            q.mutations = 0; q.requests = 0;
        }"#;
        if let Some(oid) = object_id {
            self.page
                .cmd(
                    "Runtime.callFunctionOn",
                    json!({"objectId": oid, "functionDeclaration": function}),
                )
                .await?;
        } else {
            self.page
                .eval(&format!("({function}).call(window)"))
                .await?;
        }
        let url = self
            .page
            .eval("location.href")
            .await?
            .as_str()
            .unwrap_or_default()
            .to_string();
        let s = self.net.lock().unwrap();
        Ok((s.requests, s.navigations, url))
    }

    pub async fn effect(&self, mark: (u64, u64, String)) -> Result<Value> {
        let mut v = self.page.eval(r#"(() => {
            const q = window.__webjitQuiet, a = q && q.action;
            const t = a && a.target;
            return {focus_moved: !a || a.focus !== document.activeElement,
                value_changed: !!a && a.value !== (t ? JSON.stringify([t.value, t.checked, t.textContent && t.isContentEditable ? t.textContent : null]) : null),
                dom_mutated: !!q && q.mutations > 0, request_started: !!q && q.requests > 0,
                navigation_started: false, url_changed: !!a && a.url !== location.href};
        })()"#).await?;
        let url = self.page.eval("location.href").await?;
        v["url_changed"] = json!(url.as_str() != Some(mark.2.as_str()));
        let s = self.net.lock().unwrap();
        v["request_started"] = json!(v["request_started"] == true || s.requests > mark.0);
        v["navigation_started"] = json!(s.navigations > mark.1);
        Ok(v)
    }

    fn network_quiet(&self, now: Instant) -> bool {
        let s = self.net.lock().unwrap();
        let blocking = s.pending.values().any(|(t, kind)| {
            !BACKGROUND_TYPES.contains(&kind.as_str()) && now.duration_since(*t) < STALE
        });
        let idle = s
            .last_activity
            .map(|t| now.duration_since(t) >= Duration::from_millis(200))
            .unwrap_or(true);
        !blocking && idle
    }

    /// Returns true when quiet, false on timeout. Elapsed is reported by the caller's span.
    pub async fn settle(&self) -> Result<bool> {
        let start = Instant::now();
        loop {
            let now = Instant::now();
            if now.duration_since(start) > self.timeout {
                tracing::debug!(
                    "settle timeout: {:?}",
                    self.net.lock().unwrap().pending.keys().count()
                );
                return Ok(false);
            }
            let v: Value = match self.page.eval(QUIET_CHECK).await {
                Ok(v) => v,
                Err(_) => {
                    // Context gone: a navigation is in flight.
                    tokio::time::sleep(Duration::from_millis(25)).await;
                    continue;
                }
            };
            if v["installed"].as_bool() != Some(true) {
                let _ = self
                    .page
                    .cmd("Runtime.evaluate", json!({"expression": QUIET_SCRIPT}))
                    .await;
            } else if v["complete"].as_bool() == Some(true)
                && v["framed"].as_bool() == Some(true)
                && v["pending"].as_i64() == Some(0)
                && v["idle_ms"].as_f64().unwrap_or(0.0) >= 200.0
                && self.network_quiet(now)
            {
                return Ok(true);
            }
            tokio::time::sleep(Duration::from_millis(25)).await;
        }
    }
}
