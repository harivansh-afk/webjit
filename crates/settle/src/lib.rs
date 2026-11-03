//! Quiescence for real pages, with bounded waits independent of foreground frame delivery.
//! Default: stable main content for 300 ms with a 1.5 s action cap. Readiness
//! is checked separately at reads. `BDU_SETTLE_FAST=0` restores conservative
//! global/network quiet with a 5 s in-page cap. New documents
//! use commit + DOMContentLoaded and 300 ms content stability, capped at 2 s.
//! Strict mode retains the load-event barrier (`BDU_NAVIGATE_MAX_MS`, 30 s).

pub mod profile;

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use anyhow::Result;
use bdu_cdp::Page;
use serde_json::{json, Value};

pub const QUIET_SCRIPT: &str = r#"(() => {
  if (window.__bduQuiet) return;
  const q = window.__bduQuiet = {pending: 0, frames: 0, mutations: 0, requests: 0, idle: performance.now(), treeIdle: performance.now()};
  const touch = () => { q.frames = 0; q.idle = performance.now(); };
  addEventListener('scroll', touch, true);
  addEventListener('resize', touch);
  const candidates = 'main, [role="main"], article, form';
  const ignored = 'head, iframe, [aria-live], [role="marquee"], [data-ad], [data-ad-slot], [id^="google_ads"], .ad, .ads, .advertisement';
  const relevant = record => {
    const e = record.target.nodeType === 1 ? record.target : record.target.parentElement;
    if (!e || e.closest(ignored)) return false;
    if (e.closest(candidates)) return true;
    // Newly inserted/removed main content must reset quiet even when its parent is body.
    if ([...record.addedNodes, ...record.removedNodes].some(n => n.nodeType === 1 &&
        !n.matches(ignored) && (n.matches(candidates) || n.querySelector(candidates)))) return true;
    return !document.querySelector(candidates) && !!e.closest('body');
  };
  new MutationObserver(records => {
    q.mutations += records.length;
    touch();
    if (records.some(relevant)) q.treeIdle = performance.now();
  }).observe(document, {subtree: true, childList: true, attributes: true, characterData: true});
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
  const q = window.__bduQuiet;
  if (!q) return {installed: false};
  const framed = q.frames >= 2 || document.hidden === true;
  return {installed: true, complete: document.readyState === 'complete', interactive: document.readyState !== 'loading',
          dom_ready: document.readyState === 'complete' || (performance.getEntriesByType('navigation')[0]?.domContentLoadedEventStart || 0) > 0, framed,
          pending: q.pending, tree_idle_ms: performance.now() - q.treeIdle, idle_ms: performance.now() - q.idle};
})()"#;

const BACKGROUND_TYPES: &[&str] = &["Media", "Ping", "Beacon", "EventSource", "WebSocket"];

fn background_request(kind: &str) -> bool {
    BACKGROUND_TYPES
        .iter()
        .any(|t| t.eq_ignore_ascii_case(kind))
}

#[derive(Clone, Copy)]
struct Policy {
    fast: bool,
    strict: bool,
}

impl Policy {
    fn new(fast: bool, strict: bool) -> Self {
        Self {
            fast: fast && !strict,
            strict,
        }
    }

    fn default_timeout_ms(self) -> u64 {
        if self.fast {
            1500
        } else {
            5000
        }
    }

    fn quiet(self, v: &Value, network_quiet: bool) -> bool {
        if self.fast {
            v["tree_idle_ms"].as_f64().unwrap_or(0.0) >= 300.0
        } else {
            (!self.strict || v["framed"] == true)
                && v["pending"] == 0
                && v["idle_ms"].as_f64().unwrap_or(0.0) >= 200.0
                && network_quiet
        }
    }
}

#[derive(Default)]
struct NetState {
    pending: HashMap<String, (Instant, String)>,
    last_activity: Option<Instant>,
    requests: u64,
    navigations: u64,
    main_frame: String,
    awaiting_commit: bool,
    loading: bool,
    navigating: bool,
    load_seen: bool,
    dom_ready: bool,
    response_since: Option<Instant>,
    action_since: Option<Instant>,
}

/// Tracks network activity for one page and answers `settle`.
pub struct Settler {
    page: Page,
    net: Arc<Mutex<NetState>>,
    pub timeout: Duration,
    navigation_timeout: Duration,
    policy: Policy,
}

impl Settler {
    /// Installs the in-page instrumentation for current and future documents and starts
    /// following network events.
    pub async fn attach(page: Page) -> Result<Self> {
        // Subscribe before reading readyState so a load firing during attach is not lost.
        let (mut rx, session) = page.events();
        page.cmd(
            "Page.addScriptToEvaluateOnNewDocument",
            json!({"source": QUIET_SCRIPT}),
        )
        .await?;
        let _ = page
            .cmd("Runtime.evaluate", json!({"expression": QUIET_SCRIPT}))
            .await;
        let policy = Policy::new(
            std::env::var("BDU_SETTLE_FAST").as_deref() != Ok("0"),
            std::env::var("BDU_SETTLE_STRICT").as_deref() == Ok("1"),
        );
        let frame = page.cmd("Page.getFrameTree", json!({})).await?;
        let state = page.eval("document.readyState").await?;
        let loaded = state == "complete";
        let dom_ready = loaded || page.eval("(performance.getEntriesByType('navigation')[0]?.domContentLoadedEventStart || 0) > 0").await? == true;
        let net = Arc::new(Mutex::new(NetState {
            navigating: !loaded,
            load_seen: loaded,
            dom_ready,
            response_since: Some(Instant::now()),
            main_frame: frame["frameTree"]["frame"]["id"]
                .as_str()
                .unwrap_or_default()
                .into(),
            ..Default::default()
        }));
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
                        if background_request(&kind) {
                            continue;
                        }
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
                    "Page.frameStartedNavigating" | "Page.frameRequestedNavigation"
                        if ev.params["frameId"].as_str() == Some(s.main_frame.as_str()) =>
                    {
                        s.navigations += 1;
                        s.navigating = true;
                        s.load_seen = false;
                        s.dom_ready = false;
                        s.awaiting_commit = true;
                        s.last_activity = Some(Instant::now());
                    }
                    "Page.frameStartedLoading"
                        if ev.params["frameId"].as_str() == Some(s.main_frame.as_str()) =>
                    {
                        s.loading = true;
                        s.navigating = true;
                        s.load_seen = false;
                        s.dom_ready = false;
                    }
                    "Page.frameNavigated" if ev.params["frame"]["parentId"].is_null() => {
                        s.navigating = true;
                        s.load_seen = false;
                        s.dom_ready = false;
                        s.main_frame = ev.params["frame"]["id"].as_str().unwrap_or_default().into();
                        s.navigations += 1;
                        s.awaiting_commit = false;
                        s.last_activity = Some(Instant::now());
                    }
                    "Page.navigatedWithinDocument"
                        if ev.params["frameId"].as_str() == Some(s.main_frame.as_str()) =>
                    {
                        s.navigations += 1;
                        // SPA routing has no new DOMContentLoaded/load event. It still
                        // needs the bounded content handoff, rather than a 5 s network drain.
                        s.navigating = !policy.strict;
                        s.load_seen = true;
                        s.dom_ready = true;
                        s.awaiting_commit = false;
                        s.loading = false;
                        s.last_activity = Some(Instant::now());
                    }
                    "Page.frameStoppedLoading"
                        if ev.params["frameId"].as_str() == Some(s.main_frame.as_str()) =>
                    {
                        // An aborted provisional navigation never receives a new load.
                        if s.awaiting_commit {
                            s.navigating = false;
                            s.load_seen = true;
                        }
                        s.awaiting_commit = false;
                        s.loading = false;
                    }
                    "Page.domContentEventFired" => {
                        s.dom_ready = true;
                    }
                    "Page.loadEventFired" => {
                        s.load_seen = true;
                        s.loading = false;
                    }
                    _ => {}
                }
            }
        });
        Ok(Self {
            page,
            net,
            timeout: Duration::from_millis(
                std::env::var("BDU_SETTLE_MAX_MS")
                    .ok()
                    .and_then(|v| v.parse::<u64>().ok())
                    .filter(|v| *v > 0)
                    .unwrap_or(policy.default_timeout_ms()),
            ),
            navigation_timeout: Duration::from_millis(
                std::env::var("BDU_NAVIGATE_MAX_MS")
                    .ok()
                    .and_then(|v| v.parse::<u64>().ok())
                    .filter(|v| *v > 0)
                    .unwrap_or(30_000),
            ),
            policy,
        })
    }

    /// Call right after dispatching input or a navigation: the quiet window restarts here, so
    /// settle cannot return before the page has had 200 ms to react.
    pub fn restart_quiet_window(&self) {
        let mut net = self.net.lock().unwrap();
        net.last_activity = Some(Instant::now());
        net.response_since = Some(Instant::now());
    }

    /// Explicit open may attach after commit/load; still use its navigation handoff.
    pub fn document_handoff(&self) {
        self.net.lock().unwrap().navigating = true;
    }

    /// Arm the barrier before Page.navigate can replace the current document.
    pub fn begin_action(&self) {
        self.net.lock().unwrap().action_since = Some(Instant::now());
    }

    /// Identity for read readiness; survives document replacement and changes on input.
    pub fn read_epoch(&self) -> Option<Instant> {
        self.net.lock().unwrap().action_since
    }

    /// Fetch/XHR started in this action epoch must drain before exposing a read.
    pub fn read_data_pending(&self) -> bool {
        let net = self.net.lock().unwrap();
        net.pending.values().any(|(at, kind)| {
            net.action_since.is_none_or(|since| *at >= since)
                && (kind.eq_ignore_ascii_case("Fetch") || kind.eq_ignore_ascii_case("XHR"))
        })
    }

    pub fn expect_navigation(&self) {
        self.begin_action();
        let mut net = self.net.lock().unwrap();
        net.navigating = true;
        net.load_seen = false;
        net.dom_ready = false;
        net.awaiting_commit = true;
    }

    fn navigation_pending(&self) -> bool {
        let net = self.net.lock().unwrap();
        net.awaiting_commit || net.loading || (net.navigating && !net.load_seen)
    }

    /// Reset in-page counters and retain the actual focus/target nodes across the action.
    /// CDP counters survive document replacement, unlike the injected script.
    pub async fn mark_action(&self, object_id: Option<&str>) -> Result<(u64, u64, String)> {
        self.begin_action();
        self.page.eval(QUIET_SCRIPT).await?;
        let function = r#"function() {
            const q = window.__bduQuiet;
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
            const q = window.__bduQuiet, a = q && q.action;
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
        let blocking = !s.pending.is_empty();
        let idle = s
            .last_activity
            .map(|t| now.duration_since(t) >= Duration::from_millis(200))
            .unwrap_or(true);
        !blocking && idle
    }

    /// Returns true when quiet, false on timeout. Elapsed is reported by the caller's span.
    pub async fn settle(&self) -> Result<bool> {
        let mut start = Instant::now();
        loop {
            let now = Instant::now();
            let navigation = self.net.lock().unwrap().navigating;
            let budget = if navigation {
                if self.policy.strict {
                    self.navigation_timeout
                } else {
                    self.navigation_timeout.min(Duration::from_secs(2))
                }
            } else {
                self.timeout
            };
            if now.duration_since(start) > budget {
                tracing::debug!(
                    "settle timeout: {:?}",
                    self.net.lock().unwrap().pending.keys().count()
                );
                if navigation && !self.policy.strict {
                    // A bounded handoff is not a navigation-success assertion. Surface
                    // quiet=false and let the next lift/URL guard inspect current state.
                    self.net.lock().unwrap().navigating = false;
                    return Ok(false);
                }
                if navigation || self.net.lock().unwrap().awaiting_commit {
                    anyhow::bail!("navigation did not finish loading and become content-stable before settle deadline");
                }
                return Ok(false);
            }
            let document_span = profile::span("document");
            let checked = if navigation && !self.policy.strict {
                match tokio::time::timeout(
                    budget.saturating_sub(start.elapsed()),
                    self.page.eval(QUIET_CHECK),
                )
                .await
                {
                    Ok(result) => result,
                    Err(_) => continue,
                }
            } else {
                self.page.eval(QUIET_CHECK).await
            };
            let v: Value = match checked {
                Ok(v) => v,
                Err(_) => {
                    // Context gone: a navigation is in flight.
                    tokio::time::sleep(Duration::from_millis(25)).await;
                    continue;
                }
            };
            drop(document_span);
            // Navigation handoff is bounded and independent of load/analytics. The
            // event is tracked, with readyState as a fallback for late attachment.
            if navigation && !self.policy.strict {
                {
                    let mut net = self.net.lock().unwrap();
                    if !net.awaiting_commit && (net.dom_ready || v["dom_ready"] == true) {
                        net.dom_ready = true;
                        let responded = net
                            .response_since
                            .is_none_or(|at| at.elapsed() >= Duration::from_millis(300));
                        // A stable shell is not finished content while route data is in
                        // flight. Ignore slow images, but give Fetch/XHR the remaining
                        // bounded handoff budget before exposing a Loading container.
                        let data_pending = net.pending.values().any(|(_, kind)| {
                            kind.eq_ignore_ascii_case("Fetch") || kind.eq_ignore_ascii_case("XHR")
                        });
                        if responded
                            && !data_pending
                            && v["tree_idle_ms"].as_f64().unwrap_or(0.0) >= 300.0
                        {
                            net.navigating = false;
                            return Ok(true);
                        }
                    }
                }
                let wait = if v["dom_ready"] != true {
                    "document"
                } else if self.net.lock().unwrap().pending.values().any(|(_, kind)| {
                    kind.eq_ignore_ascii_case("Fetch") || kind.eq_ignore_ascii_case("XHR")
                }) {
                    "network"
                } else {
                    "mutation"
                };
                let _wait = profile::span(wait);
                tokio::time::sleep(
                    Duration::from_millis(25).min(budget.saturating_sub(start.elapsed())),
                )
                .await;
                continue;
            }
            if v["installed"].as_bool() != Some(true) {
                let _ = self
                    .page
                    .cmd("Runtime.evaluate", json!({"expression": QUIET_SCRIPT}))
                    .await;
            } else if (self.policy.fast && v["interactive"] == true)
                || (v["complete"] == true && !self.navigation_pending())
            {
                // The navigation barrier is independent of the in-page quiet budget.
                // Once load is observed, allow at most the usual in-page cap for
                // remaining network/global-mutation (or opt-in content) activity.
                if navigation {
                    self.net.lock().unwrap().navigating = false;
                    start = Instant::now();
                }
                // A minimum response window lets queued navigation events arrive before
                // accepting the old document's already-stable tree.
                let responded = self.net.lock().unwrap().response_since.is_none_or(|at| {
                    at.elapsed() >= Duration::from_millis(if self.policy.fast { 300 } else { 200 })
                });
                if responded && self.policy.quiet(&v, self.network_quiet(now)) {
                    self.net.lock().unwrap().navigating = false;
                    return Ok(true);
                }
            }
            let wait = if v["complete"] != true || self.navigation_pending() {
                "document"
            } else if (self.policy.fast && v["tree_idle_ms"].as_f64().unwrap_or(0.0) < 300.0)
                || (!self.policy.fast && v["idle_ms"].as_f64().unwrap_or(0.0) < 200.0)
            {
                "mutation"
            } else if !self.policy.fast && (v["pending"] != 0 || !self.network_quiet(now)) {
                "network"
            } else {
                if self.policy.strict && v["framed"] != true {
                    "frames"
                } else {
                    "mutation"
                }
            };
            let _wait = profile::span(wait);
            tokio::time::sleep(Duration::from_millis(25)).await;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ignores_only_background_types_never_hosts() {
        for kind in ["Beacon", "Ping", "WebSocket", "EventSource", "Media"] {
            assert!(background_request(kind));
        }
        // Even analytics/ad hosts block when their type is Fetch/XHR/Script.
        for kind in [
            "Fetch",
            "XHR",
            "Script",
            "Document",
            "Preflight",
            "CSPViolationReport",
        ] {
            assert!(!background_request(kind));
        }
    }

    #[test]
    fn conservative_default_requires_global_quiet_and_network() {
        let default = Policy::new(false, false);
        let fast = Policy::new(true, false);
        let strict = Policy::new(true, true);
        assert_eq!(default.default_timeout_ms(), 5000);
        assert_eq!(fast.default_timeout_ms(), 1500);
        assert_eq!(strict.default_timeout_ms(), 5000);
        let mut v = json!({"tree_idle_ms": 400, "idle_ms": 0, "pending": 1, "framed": false});
        assert!(fast.quiet(&v, false));
        assert!(!default.quiet(&v, false));
        v["idle_ms"] = json!(250);
        v["pending"] = json!(0);
        assert!(!default.quiet(&v, false));
        assert!(default.quiet(&v, true));
        assert!(!strict.quiet(&v, true));
        v["idle_ms"] = json!(0);
        assert!(!default.quiet(&v, true));
    }
}
