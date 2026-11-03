//! Browser navigation fence for the renderer's void stability notification.
use std::{
    collections::HashSet,
    time::{Duration, Instant},
};

use anyhow::{Context, Result};
use bdu_cdp::{Event, Page};
use serde_json::{json, Value};
use tokio::sync::{broadcast, Mutex};

const CAP: Duration = Duration::from_secs(2);
const QUIET: Duration = Duration::from_millis(300);

struct State {
    events: broadcast::Receiver<Event>,
    frame: String,
    navigated: bool,
    loaded: bool,
    same_document: bool,
    dcl: bool,
    activity: Instant,
    pending: HashSet<String>,
    lost_events: bool,
}

impl State {
    fn consume(&mut self, event: &Event, now: Instant) {
        let id = event.params["requestId"].as_str().unwrap_or_default();
        match event.method.as_str() {
            "Network.requestWillBeSent" => {
                self.pending.remove(id); // redirects can change resource type
                if matches!(event.params["type"].as_str(), Some("Fetch" | "XHR")) {
                    self.pending.insert(id.to_owned());
                }
            }
            "Network.loadingFinished" | "Network.loadingFailed" => {
                self.pending.remove(id);
            }
            _ => {}
        }
        let frame = event.params["frameId"].as_str() == Some(self.frame.as_str());
        match event.method.as_str() {
            "Page.frameStartedNavigating" | "Page.frameStartedLoading" if frame => {
                self.navigated = true;
                self.loaded = false;
                self.same_document = false;
                self.dcl = false;
                self.activity = now;
            }
            "Page.frameRequestedNavigation"
                if frame && event.params["disposition"] == "currentTab" =>
            {
                self.navigated = true;
                self.activity = now;
            }
            "Network.requestWillBeSent" if frame && event.params["type"] == "Document" => {
                self.navigated = true;
                self.loaded = false;
                self.activity = now;
            }
            "Page.navigatedWithinDocument" if frame => {
                self.navigated = true;
                self.same_document = true;
            }
            "Page.domContentEventFired" if self.navigated => {
                self.dcl = true;
                self.activity = now;
            }
            "Page.loadEventFired" if self.navigated => self.loaded = true,
            "Network.requestWillBeSent" | "Network.loadingFinished" | "Network.loadingFailed"
                if self.navigated =>
            {
                self.activity = now
            }
            _ => {}
        }
    }

    fn drain(&mut self, session: &str) {
        loop {
            match self.events.try_recv() {
                Ok(event) if event.session.as_deref() == Some(session) => {
                    self.consume(&event, Instant::now())
                }
                Ok(_) => {}
                Err(broadcast::error::TryRecvError::Lagged(_)) => {
                    // Missing a load event cannot turn an active navigation into success.
                    self.lost_events = true;
                    self.navigated = true;
                    self.loaded = false;
                    self.activity = Instant::now();
                }
                Err(_) => break,
            }
        }
    }
}

fn native_ready(first: &str, last: &str, navigated: bool, capped: bool) -> bool {
    let first_ok = first == "monitorCompleted" || (navigated && first == "frameGone");
    first_ok && last == "monitorCompleted" && !capped
}

pub struct NavigationBarrier {
    page: Page,
    state: Mutex<State>,
}

pub struct NativeSettleResult {
    pub stable: bool,
    pub report: Value,
}

impl NavigationBarrier {
    pub async fn attach(page: Page) -> Result<Self> {
        let (events, _) = page.events();
        let tree = page.cmd("Page.getFrameTree", json!({})).await?;
        let frame = tree["frameTree"]["frame"]["id"]
            .as_str()
            .context("main frame id")?
            .to_owned();
        let loading = page
            .eval("document.readyState !== 'complete'")
            .await?
            .as_bool()
            .unwrap_or(true);
        Ok(Self {
            page,
            state: Mutex::new(State {
                events,
                frame,
                navigated: loading,
                loaded: false,
                same_document: false,
                dcl: false,
                activity: Instant::now(),
                pending: HashSet::new(),
                lost_events: false,
            }),
        })
    }

    /// Call before dispatch, so events caused by the action are retained.
    pub async fn mark_action(&self) {
        let mut state = self.state.lock().await;
        state.drain(&self.page.session);
        state.pending.clear();
        state.lost_events = false;
        state.navigated = false;
        state.loaded = false;
        state.same_document = false;
        state.dcl = false;
        state.activity = Instant::now();
    }

    pub async fn settle(&self, timeout_ms: u64) -> Result<NativeSettleResult> {
        let first = self.page.agent_wait_stable(timeout_ms).await?;
        let start = Instant::now();
        let mut state = self.state.lock().await;
        let (observed, reason, capped) = loop {
            state.drain(&self.page.session);
            if !state.navigated {
                break (false, "notNeeded", false);
            }
            if state.same_document {
                break (true, "sameDocument", false);
            }
            if state.loaded {
                break (true, "load", false);
            }
            if state.dcl && state.activity.elapsed() >= QUIET {
                break (true, "domContentLoadedQuiet", false);
            }
            if start.elapsed() >= CAP {
                break (true, "cap", true);
            }
            let cap_left = CAP.saturating_sub(start.elapsed());
            let delay = if state.dcl {
                cap_left.min(QUIET.saturating_sub(state.activity.elapsed()))
            } else {
                cap_left
            };
            match tokio::time::timeout(delay, state.events.recv()).await {
                Ok(Ok(event)) if event.session.as_deref() == Some(self.page.session.as_str()) => {
                    state.consume(&event, Instant::now())
                }
                Ok(Err(broadcast::error::RecvError::Closed)) => {
                    anyhow::bail!("navigation event stream closed")
                }
                Ok(Err(broadcast::error::RecvError::Lagged(_))) => {
                    state.lost_events = true;
                    state.loaded = false;
                    state.activity = Instant::now();
                }
                _ => {}
            }
        };
        drop(state);
        let barrier_ms = start.elapsed().as_secs_f64() * 1000.0;
        // Renderer stability can complete while a document is streaming. A failed
        // context evaluation is also unready, never evidence of completion.
        let complete_start = Instant::now();
        let complete = loop {
            if self
                .page
                .eval("document.readyState === 'complete'")
                .await
                .ok()
                == Some(json!(true))
            {
                break true;
            }
            if complete_start.elapsed() >= CAP {
                break false;
            }
            tokio::time::sleep(Duration::from_millis(25)).await;
        };
        let fetch_start = Instant::now();
        let drained = loop {
            let mut state = self.state.lock().await;
            state.drain(&self.page.session);
            if state.pending.is_empty() {
                break true;
            }
            drop(state);
            if fetch_start.elapsed() >= Duration::from_millis(1500) {
                break false;
            }
            tokio::time::sleep(Duration::from_millis(25)).await;
        };
        // Always recheck: fetching can change layout even without navigation.
        let last = self.page.agent_wait_stable(500).await?;
        // A navigation or request can race the final renderer wait. Never turn
        // that newer activity (or a lost event) into a positive quiet result.
        let final_complete = self
            .page
            .eval("document.readyState === 'complete'")
            .await
            .ok()
            == Some(json!(true));
        let mut state = self.state.lock().await;
        state.drain(&self.page.session);
        let final_ready = final_complete && state.pending.is_empty() && !state.lost_events;
        let stable =
            native_ready(&first, &last, observed, capped) && complete && drained && final_ready;
        Ok(NativeSettleResult {
            stable,
            report: json!({
                "firstReason":first,"finalReason":last,"navigationObserved":observed,
                "barrierReason":reason,"barrierMs":barrier_ms,"capped":capped || !complete || !drained,
                "finalReady":final_ready,
                "documentComplete":complete,"fetchDrained":drained,
            }),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn state() -> State {
        let (_, events) = broadcast::channel(32);
        State {
            events,
            frame: "main".into(),
            navigated: false,
            loaded: false,
            same_document: false,
            dcl: false,
            activity: Instant::now(),
            pending: HashSet::new(),
            lost_events: false,
        }
    }
    fn event(method: &str, params: Value) -> Event {
        Event {
            method: method.into(),
            params,
            session: Some("session".into()),
        }
    }
    #[test]
    fn navigation_requires_main_frame_completion() {
        let mut state = state();
        let now = Instant::now();
        state.consume(
            &event("Page.frameStartedLoading", json!({"frameId":"child"})),
            now,
        );
        assert!(!state.navigated);
        state.consume(
            &event("Page.frameStartedLoading", json!({"frameId":"main"})),
            now,
        );
        assert!(state.navigated && !state.loaded);
        state.consume(&event("Page.domContentEventFired", json!({})), now);
        assert!(state.dcl && !state.loaded);
        state.consume(
            &event("Network.loadingFinished", json!({})),
            now + Duration::from_millis(200),
        );
        assert_eq!(state.activity, now + Duration::from_millis(200));
        state.consume(
            &event("Page.loadEventFired", json!({})),
            now + Duration::from_millis(250),
        );
        assert!(state.loaded);
    }
    #[test]
    fn fetches_survive_cache_notifications_and_end_only_on_completion() {
        let mut state = state();
        for kind in ["Fetch", "XHR", "Image"] {
            state.consume(
                &event(
                    "Network.requestWillBeSent",
                    json!({"requestId":kind,"type":kind}),
                ),
                Instant::now(),
            );
        }
        assert_eq!(state.pending.len(), 2);
        state.consume(
            &event(
                "Network.requestServedFromCache",
                json!({"requestId":"Fetch"}),
            ),
            Instant::now(),
        );
        assert_eq!(state.pending.len(), 2);
        state.consume(
            &event("Network.loadingFinished", json!({"requestId":"Fetch"})),
            Instant::now(),
        );
        state.consume(
            &event("Network.loadingFailed", json!({"requestId":"XHR"})),
            Instant::now(),
        );
        assert!(state.pending.is_empty());
    }

    #[test]
    fn expected_frame_replacement_requires_a_completed_navigation_and_final_native_wait() {
        assert!(native_ready("frameGone", "monitorCompleted", true, false));
        assert!(!native_ready("frameGone", "monitorCompleted", false, false));
        assert!(!native_ready("frameGone", "monitorCompleted", true, true));
        assert!(!native_ready("monitorCompleted", "timeout", true, false));
    }
}
