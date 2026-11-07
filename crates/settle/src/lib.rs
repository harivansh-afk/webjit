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

// Match readiness.js. Data requests are a bounded cohort of navigation/action
// work, not a network-idle condition. Parser/deferred resources still fence
// rendering; an open data response (including one with headers) does not.
const REQUEST_WINDOW: Duration = Duration::from_millis(500);

struct Request {
    kind: String,
    started: Instant,
    admitted: bool,
}

impl Request {
    fn deadline(&self) -> Option<Instant> {
        (!matches!(self.kind.as_str(), "Document" | "Script" | "Stylesheet"))
            .then_some(self.started + REQUEST_WINDOW)
    }

    fn blocking(&self, now: Instant) -> bool {
        if BACKGROUND_TYPES.contains(&self.kind.as_str()) {
            return false;
        }
        self.deadline()
            .is_none_or(|deadline| self.admitted && now < deadline)
    }
}

#[derive(Default)]
struct NetState {
    pending: HashMap<String, Request>,
    // Request ownership is a document (frame + loader), not just a frame. A
    // frame survives navigation, while its old document's work cannot fence
    // the replacement document.
    frames: HashMap<String, (String, String)>,
    request_until: Option<Instant>,
    requests: u64,
    navigations: u64,
    lost_events: bool,
    writes: u64,
    submissions: u64,
}

impl NetState {
    fn restart(&mut self, now: Instant) {
        self.request_until = Some(now + REQUEST_WINDOW);
    }

    fn start(&mut self, id: String, kind: String, now: Instant) {
        let admitted = self.request_until.is_none_or(|until| now <= until);
        self.pending.insert(
            id,
            Request {
                kind,
                started: now,
                admitted,
            },
        );
    }

    fn detach_frame(&mut self, frame: &str) {
        // An OOPIF handoff (reason=swap) moves completion events to another
        // CDP session. Detached frame requests cannot fence the parent forever.
        self.pending
            .retain(|id, _| self.frames.get(id).is_none_or(|(f, _)| f != frame));
        self.frames.retain(|_, (f, _)| f != frame);
    }

    fn commit_document(&mut self, frame: &str, loader: &str) {
        // Chrome can abandon old-document JSONP scripts without sending a
        // loadingFinished/loadingFailed event. Only retire known old loaders;
        // preserve the incoming Document and its scripts/styles, other frames,
        // and requests whose ownership is unknown. Attribution counters survive.
        self.pending.retain(|id, _| {
            self.frames
                .get(id)
                .is_none_or(|(f, l)| f != frame || l.is_empty() || loader.is_empty() || l == loader)
        });
        self.frames.retain(|id, _| self.pending.contains_key(id));
    }

    fn quiet(&self) -> bool {
        self.ready_at(Instant::now())
    }

    fn ready_at(&self, now: Instant) -> bool {
        !self.lost_events && !self.pending.values().any(|request| request.blocking(now))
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
        let mut initial = NetState::default();
        initial.restart(Instant::now());
        let net = Arc::new(Mutex::new(initial));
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
                        let now = Instant::now();
                        if kind == "Document" {
                            s.restart(now);
                        }
                        if s.pending.len() >= 4096 {
                            s.lost_events = true;
                        } else {
                            if let Some(frame) = ev.params["frameId"].as_str() {
                                let loader = ev.params["loaderId"].as_str().unwrap_or_default();
                                s.frames
                                    .insert(id.clone(), (frame.to_owned(), loader.to_owned()));
                            }
                            s.start(id, kind, now);
                        }
                    }
                    "Page.domContentEventFired" => s.restart(Instant::now()),
                    "Page.frameDetached" => {
                        if let Some(frame) = ev.params["frameId"].as_str() {
                            s.detach_frame(frame);
                        }
                    }
                    "Network.loadingFinished" | "Network.loadingFailed" => {
                        s.frames.remove(&id);
                        s.pending.remove(&id);
                    }
                    "Page.frameRequestedNavigation" => {
                        if matches!(
                            ev.params["reason"].as_str(),
                            Some("formSubmissionGet" | "formSubmissionPost")
                        ) {
                            s.submissions += 1;
                        }
                    }
                    "Page.frameNavigated" => {
                        s.navigations += 1;
                        if let (Some(frame), Some(loader)) = (
                            ev.params["frame"]["id"].as_str(),
                            ev.params["frame"]["loaderId"].as_str(),
                        ) {
                            s.commit_document(frame, loader);
                        }
                    }
                    "Page.frameStartedNavigating" | "Page.navigatedWithinDocument" => {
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
        self.net.lock().unwrap().restart(Instant::now());
        let result = self
            .page
            .eval("window.__webjitQuiet && __webjitQuiet.restart()")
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
        self.net.lock().unwrap().restart(Instant::now());
        let function = r#"function() {
            const q = window.__webjitQuiet;
            q.restart();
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
            let delay = {
                let now = Instant::now();
                self.net
                    .lock()
                    .unwrap()
                    .pending
                    .values()
                    .filter(|request| request.blocking(now))
                    .filter_map(Request::deadline)
                    .min()
                    .map(|deadline| deadline.saturating_duration_since(now))
                    .unwrap_or_else(|| budget.saturating_sub(start.elapsed()))
            };
            if tokio::time::timeout(budget.saturating_sub(start.elapsed()), async {
                tokio::select! {
                    _ = self.changed.notified() => {},
                    _ = tokio::time::sleep(delay) => {},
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
    fn committed_document_retires_only_its_old_loader() {
        let mut state = NetState::default();
        let now = Instant::now();
        for (id, kind, frame, loader) in [
            ("suggestion", "Script", "main", "portal"),
            ("xhr", "XHR", "main", "portal"),
            ("document", "Document", "main", "article"),
            ("deferred", "Script", "main", "article"),
            ("style", "Stylesheet", "main", "article"),
            ("child", "Script", "child", "other"),
            ("unknown", "Script", "main", ""),
        ] {
            state.start(id.into(), kind.into(), now);
            state
                .frames
                .insert(id.into(), (frame.into(), loader.into()));
        }
        state.requests = 7;
        state.submissions = 1;
        state.commit_document("main", "article");
        assert!(!state.pending.contains_key("suggestion"));
        assert!(!state.pending.contains_key("xhr"));
        assert_eq!(state.pending.len(), 5);
        assert_eq!(state.frames.len(), 5);
        assert_eq!((state.requests, state.submissions), (7, 1));
        assert!(!state.ready_at(now + Duration::from_secs(5)));
        // An uncommitted navigation must not discard current resource fences.
        state.commit_document("main", "");
        assert_eq!(state.pending.len(), 5);
        state.commit_document("main", "article");
        assert_eq!(state.pending.len(), 5);
        state.pending.clear();
        assert!(state.ready_at(now));
        state.lost_events = true;
        state.commit_document("main", "next");
        assert!(!state.ready_at(now));
    }

    #[test]
    fn detached_frame_releases_only_its_requests() {
        let mut state = NetState::default();
        let now = Instant::now();
        state.start("parent".into(), "Fetch".into(), now);
        state.start("child".into(), "Document".into(), now);
        state
            .frames
            .insert("parent".into(), ("main".into(), "parent-loader".into()));
        state
            .frames
            .insert("child".into(), ("playground".into(), "child-loader".into()));
        state.detach_frame("playground");
        assert!(!state.pending.contains_key("child"));
        assert!(state.pending.contains_key("parent"));
        assert!(!state.ready_at(now));
        state.pending.clear();
        assert!(state.ready_at(now));
    }

    #[test]
    fn pixel_resources_do_not_block_text_but_scripts_and_data_do() {
        let mut state = NetState::default();
        let now = Instant::now();
        for kind in [
            "Image",
            "Font",
            "Media",
            "Ping",
            "Beacon",
            "EventSource",
            "WebSocket",
        ] {
            state.start(kind.into(), kind.into(), now);
        }
        assert!(state.ready_at(now));
        for kind in ["Document", "Stylesheet", "Script", "Fetch", "XHR"] {
            state.start("content".into(), kind.into(), now);
            assert!(
                !state.ready_at(now),
                "{kind} must retain its readiness fence"
            );
            state.pending.remove("content");
        }
        state.start("slow".into(), "Script".into(), now);
        assert!(
            !state.ready_at(now + Duration::from_secs(5)),
            "deferred scripts still fence rendering"
        );
        state.pending.remove("slow");
        assert!(state.ready_at(now));
    }

    #[test]
    fn data_cohort_expires_without_a_completion_event_or_network_silence() {
        let mut state = NetState::default();
        let now = Instant::now();
        state.restart(now);
        state.start("poll".into(), "XHR".into(), now);
        state.start("fetch".into(), "Fetch".into(), now);
        assert!(!state.ready_at(now + REQUEST_WINDOW - Duration::from_millis(1)));
        assert!(state.ready_at(now + REQUEST_WINDOW));
        let later = now + REQUEST_WINDOW + Duration::from_millis(1);
        state.start("next-poll".into(), "XHR".into(), later);
        assert!(
            state.ready_at(later),
            "background traffic cannot extend the cohort"
        );
        state.restart(later);
        assert!(
            state.ready_at(later),
            "a new action must not re-enroll old polls"
        );
        state.start("action-data".into(), "Fetch".into(), later);
        assert!(!state.ready_at(later));
        state.pending.remove("action-data");
        assert!(
            state.ready_at(later),
            "no extra network silence after completion"
        );
        state.lost_events = true;
        assert!(
            !state.ready_at(later + REQUEST_WINDOW),
            "event loss still fails closed"
        );
    }
}
