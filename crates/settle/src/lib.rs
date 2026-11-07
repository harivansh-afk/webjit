//! Quiescence: "the page has finished reacting to what we just did".
//!
//! Main frame decides. Quiet means: parsed document, no in-page fetch or XHR pending, no
//! DOM mutation for 50 ms, no visible loading indicator, and no
//! blocking network request younger than two seconds. Visible same-origin frames and
//! open shadow roots participate without depending on animation frames.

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

pub const QUIET_SCRIPT: &str = r#"(() => {
  if (window.__webjitQuiet) return;
  const q = window.__webjitQuiet = {pending: 0, mutations: 0, requests: 0, idle: performance.now(), listeners: new Set()};
  const touch = () => { q.idle = performance.now(); for (const f of q.listeners) f(); };
  addEventListener('scroll', touch, true);
  addEventListener('resize', touch);
  addEventListener('submit', () => { q.submissions = (q.submissions || 0) + 1; }, true);
  const observed = new WeakSet();
  q.observe = root => {
    if (observed.has(root)) return;
    observed.add(root);
    new MutationObserver(records => { q.mutations += records.length; touch(); }).observe(root, {subtree: true, childList: true, attributes: true, characterData: true});
  };
  q.observe(document);
  q.busy = (root = document) => {
    const visible = n => n.checkVisibility({opacityProperty:true,visibilityProperty:true}) &&
      !n.closest('[aria-hidden="true"],[inert]') && Array.from(n.getClientRects()).some(r => r.width > 0 && r.height > 0);
    // "placeholder" also names permanent header spacing and decorative icons.
    // Loading text, semantic busy flags, skeletons and empty collections remain guards.
    const indicators = '[aria-busy="true"],[role="progressbar"]:not([aria-valuenow]),#loading,[class*="skeleton" i],[class*="spinner" i]';
    if (Array.from(root.querySelectorAll(indicators)).some(n => visible(n) && !n.matches('input,textarea'))) return true;
    // Literal loading/redirect shells also occur without ARIA or CSS conventions.
    if (Array.from(root.querySelectorAll('p,li,div,span,button,article,[role="status"]')).some(n =>
      n.childElementCount === 0 && /^(loading|please wait|redirecting)(?:\s*[.\u2026]*)?$/i.test(n.textContent.trim()) && visible(n))) return true;
    // A positive result header paired with an empty collection is not content.
    for (const header of root.querySelectorAll('p,h1,h2,h3,h4,[role="status"],[aria-live]')) {
      if (!/\b[1-9][\d,]*\s+(?:results?|products?|items?|records?)\b/i.test(header.textContent) || !visible(header)) continue;
      const scope = header.closest('main,section,article,[role="region"]') || root;
      const lists = Array.from(scope.querySelectorAll('ul,ol,[role="list"],[role="grid"],tbody')).filter(n => n.checkVisibility({opacityProperty:true,visibilityProperty:true}) && !n.closest('[aria-hidden="true"],[inert]'));
      if (lists.length && lists.every(n => !n.querySelector('li,[role="listitem"],[role="row"],tr'))) return true;
    }
    for (const host of root.querySelectorAll('*')) {
      if (host.shadowRoot && visible(host)) { q.observe(host.shadowRoot); if(q.busy(host.shadowRoot)) return true; }
      if (host.tagName === 'IFRAME' && visible(host)) {
        try {
          const doc = host.contentDocument;
          if (doc) { q.observe(doc); if(doc.readyState === 'loading' || q.busy(doc)) return true; }
        } catch (_) { /* Cross-origin frames are marked incomplete by lift. */ }
      }
    }
    return false;
  };
  const start = () => { q.pending++; q.requests++; touch(); };
  const end = () => { q.pending--; touch(); };
  const f = window.fetch;
  window.fetch = function(...a) { start(); try { return f.apply(this, a).finally(end); } catch (e) { end(); throw e; } };
  const send = XMLHttpRequest.prototype.send;
  XMLHttpRequest.prototype.send = function(...a) {
    start(); let done = false; const fin = () => { if (!done) { done = true; end(); } };
    this.addEventListener('loadend', fin, {once: true});
    try { return send.apply(this, a); } catch (e) { fin(); throw e; }
  };
  // Retain the renderer's frame pump for the input stability checks. Readiness
  // never waits on it: background/emulated-focus targets may suspend callbacks.
  const tick = () => requestAnimationFrame(tick);
  requestAnimationFrame(tick);
})();"#;

// A renderer timer is armed for the actual quiet deadline and reset by mutations,
// requests and lifecycle events. No host readyState polling or unconditional sleep.
// AX reads flush layout without requiring a paint. Background tabs can suspend
// rAF even with emulated focus; visual stability frames belong to actionability.
const QUIET_WAIT: &str = r#"(timeout => new Promise(resolve => {
  const q = window.__webjitQuiet;
  if (!q) { resolve(false); return; }
  let timer, done = false;
  const finish = ready => {
    if (done) return;
    done = true; clearTimeout(timer); clearTimeout(cap);
    q.listeners.delete(check);
    removeEventListener('DOMContentLoaded', check); removeEventListener('load', check);
    removeEventListener('transitionend', check, true); removeEventListener('animationend', check, true);
    resolve(ready);
  };
  const check = () => {
    clearTimeout(timer);
    if (document.readyState === 'loading' || q.pending) return;
    const remaining = 50 - (performance.now() - q.idle);
    if (remaining > 0) timer = setTimeout(check, remaining + 1);
    else if (!q.busy()) finish(true);
  };
  const cap = setTimeout(() => finish(false), timeout);
  q.listeners.add(check);
  addEventListener('DOMContentLoaded', check); addEventListener('load', check);
  addEventListener('transitionend', check, true); addEventListener('animationend', check, true);
  check();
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
const STALE: Duration = Duration::from_secs(2);

#[derive(Default)]
struct NetState {
    pending: HashMap<String, (Instant, String)>,
    last_activity: Option<Instant>,
    requests: u64,
    navigations: u64,
    writes: u64,
    submissions: u64,
}

impl NetState {
    fn quiet(&self, now: Instant) -> bool {
        let blocking = self.pending.values().any(|(t, kind)| {
            !BACKGROUND_TYPES.contains(&kind.as_str()) && now.duration_since(*t) < STALE
        });
        let idle = self
            .last_activity
            .map(|t| now.duration_since(t) >= Duration::from_millis(50))
            .unwrap_or(true);
        !blocking && idle
    }
}

/// Tracks network activity for one page and answers `settle`.
pub struct Settler {
    page: Page,
    net: Arc<Mutex<NetState>>,
    changed: Arc<Notify>,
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
        let changed = Arc::new(Notify::new());
        let changed2 = changed.clone();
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
                        if ev.params["request"]["method"]
                            .as_str()
                            .is_none_or(|m| m != "GET")
                        {
                            s.writes += 1;
                        }
                        let kind = ev.params["type"].as_str().unwrap_or_default().to_string();
                        if !BACKGROUND_TYPES.contains(&kind.as_str()) {
                            s.last_activity = Some(Instant::now());
                        }
                        s.pending.insert(id, (Instant::now(), kind));
                    }
                    "Network.loadingFinished" | "Network.loadingFailed" => {
                        if let Some((_, kind)) = s.pending.remove(&id) {
                            if !BACKGROUND_TYPES.contains(&kind.as_str()) {
                                s.last_activity = Some(Instant::now());
                            }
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
                        s.last_activity = Some(Instant::now());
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
        })
    }

    /// Call right after dispatching input or a navigation: the quiet window restarts here, so
    /// settle cannot return before the page has had a quiet window to react.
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
    pub async fn mark_action(
        &self,
        object_id: Option<&str>,
    ) -> Result<(u64, u64, String, u64, u64)> {
        self.page.eval(QUIET_SCRIPT).await?;
        let function = r#"function() {
            const q = window.__webjitQuiet;
            q.action = {focus: document.activeElement, target: this === window ? document.activeElement : this,
                        url: location.href, dom: document.documentElement.outerHTML};
            const t = q.action.target;
            q.action.value = t ? JSON.stringify([t.value, t.checked, t.textContent && t.isContentEditable ? t.textContent : null]) : null;
            q.mutations = 0; q.requests = 0; q.submissions = 0;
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
        Ok((s.requests, s.navigations, url, s.writes, s.submissions))
    }

    pub async fn effect(&self, mark: (u64, u64, String, u64, u64)) -> Result<Value> {
        let mut v = self.page.eval(r#"(() => {
            const q = window.__webjitQuiet, a = q && q.action;
            const t = a && a.target;
            return {focus_moved: !a || a.focus !== document.activeElement,
                value_changed: !!a && a.value !== (t ? JSON.stringify([t.value, t.checked, t.textContent && t.isContentEditable ? t.textContent : null]) : null),
                dom_mutated: !!a && a.dom !== document.documentElement.outerHTML, request_started: !!q && q.requests > 0,
                form_submitted: !!q && q.submissions > 0,
                navigation_started: false, url_changed: !!a && a.url !== location.href};
        })()"#).await?;
        let url = self.page.eval("location.href").await?;
        v["url_changed"] = json!(url.as_str() != Some(mark.2.as_str()));
        let s = self.net.lock().unwrap();
        v["request_started"] = json!(v["request_started"] == true || s.requests > mark.0);
        v["navigation_started"] = json!(s.navigations > mark.1);
        v["non_get_request"] = json!(s.writes > mark.3);
        v["form_submitted"] = json!(v["form_submitted"] == true || s.submissions > mark.4);
        Ok(v)
    }

    fn network_quiet(&self, now: Instant) -> bool {
        self.net.lock().unwrap().quiet(now)
    }

    /// Nonblocking readiness metadata for bounded observations.
    pub async fn content_ready(&self) -> Result<bool> {
        Ok(self.page.eval("document.readyState !== 'loading' && !!window.__webjitQuiet && !__webjitQuiet.pending && performance.now()-__webjitQuiet.idle >= 50 && !__webjitQuiet.busy()").await? == true)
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
            let left = self.timeout.saturating_sub(start.elapsed());
            let expression = format!("{QUIET_WAIT}({})", left.as_millis());
            let renderer_span = profile::span("readiness.renderer");
            let ready = match tokio::time::timeout(left, self.page.eval(&expression)).await {
                Ok(Ok(v)) => v == true,
                Err(_) => return Ok(false),
                Ok(Err(_)) => {
                    // Context gone: a navigation is in flight.
                    let _ = tokio::time::timeout(left, self.changed.notified()).await;
                    let _ = self.page.eval(QUIET_SCRIPT).await;
                    continue;
                }
            };
            drop(renderer_span);
            if !ready {
                return Ok(false);
            }
            if self.network_quiet(Instant::now()) {
                return Ok(true);
            }
            let delay = {
                let s = self.net.lock().unwrap();
                let now = Instant::now();
                let idle = s
                    .last_activity
                    .map(|t| Duration::from_millis(50).saturating_sub(now.duration_since(t)))
                    .unwrap_or_default();
                s.pending
                    .values()
                    .filter(|(_, k)| !BACKGROUND_TYPES.contains(&k.as_str()))
                    .map(|(t, _)| STALE.saturating_sub(now.duration_since(*t)))
                    .filter(|d| !d.is_zero())
                    .min()
                    .unwrap_or(idle)
                    .max(idle)
            }
            .min(self.timeout.saturating_sub(start.elapsed()));
            let _network_span = profile::span("readiness.network");
            tokio::select! {
                _ = self.changed.notified() => {},
                _ = tokio::time::sleep(delay) => {},
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pixel_resources_do_not_block_text_but_scripts_and_data_do() {
        let now = Instant::now();
        let mut state = NetState::default();
        for kind in ["Image", "Font", "Media", "Ping", "Beacon"] {
            state.pending.insert(kind.into(), (now, kind.into()));
        }
        assert!(state.quiet(now));
        for kind in ["Document", "Stylesheet", "Script", "Fetch", "XHR"] {
            state.pending.insert("content".into(), (now, kind.into()));
            assert!(!state.quiet(now), "{kind} must retain its readiness fence");
            state.pending.remove("content");
        }
        state.last_activity = Some(now);
        assert!(!state.quiet(now));
        assert!(state.quiet(now + Duration::from_millis(50)));
    }
}
