//! First-call alternative programs. No extra planner calls or shared executor state.
use crate::surface::{ChromeSurface, ChromeTabs};
use anyhow::{Context, Result};
use bdu_cdp::Browser;
use bdu_core::Surface;
use bdu_program::{Executor, Outcome, Status};
use serde_json::{json, Value};
use std::{collections::HashMap, sync::Arc};
use tokio::{sync::Mutex, task::JoinSet};

const DELIMITER: &str = "=== BDU ALTERNATIVE ===";
pub fn configured(value: Option<&str>) -> usize {
    match value {
        Some("2") => 2,
        Some("3") => 3,
        _ => 0,
    }
}
pub fn instruction(n: usize) -> String {
    format!("\nFIRST CALL ONLY: In ONE run_program call, write {n} alternative complete DSL programs for this same goal, separated by a line exactly `{DELIMITER}`. Each starts independently at the initial URL in a fresh tab: use semantic targets, never initial eN refs. Each must contain its own require, guards, reads, and return … proved lines. Differ in approach (observed entry page, search versus navigation, or selector strategy); keep the existing URL and evidence rules. Do not merely explore: attempt the complete goal in each. Later calls must contain only ONE continuation program for the selected tab.\n")
}
pub fn split(source: &str, n: usize) -> Vec<String> {
    let mut alternatives = vec![String::new()];
    for line in source.lines() {
        if line.trim() == DELIMITER {
            alternatives.push(String::new());
        } else {
            let current = alternatives.last_mut().unwrap();
            current.push_str(line);
            current.push('\n');
        }
    }
    alternatives
        .into_iter()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .take(n)
        .collect()
}

struct Monitor(tokio::task::AbortHandle);
impl Drop for Monitor {
    fn drop(&mut self) {
        self.0.abort();
    }
}

pub struct Selected {
    pub exec: Executor,
    pub tabs: Arc<ChromeTabs>,
    pub surface: Arc<ChromeSurface>,
    pub pending: crate::screenshot::Pending,
    pub outcome: Outcome,
    pub source: String,
    pub winner: Option<usize>,
    pub outcome_name: &'static str,
    pub records: Vec<Value>,
    pub incidents: Vec<Value>,
}

/// All allocated targets belong to the caller's cleanup scope, including setup
/// failures and cancelled futures. Abort and drain before closing losing targets.
pub async fn execute(
    browser: Arc<Browser>,
    initial: &Arc<ChromeSurface>,
    goal: &str,
    source: &str,
    n: usize,
    owned: &Arc<ChromeTabs>,
) -> Result<Selected> {
    let mut sources = split(source, n);
    if sources.is_empty() {
        sources.push(String::new());
    }
    let initial_url = initial.url().await?;
    let mut jobs = JoinSet::new();
    let mut records = Vec::new();
    let mut incidents = Vec::new();
    let mut targets = Vec::new();
    let telemetry = Arc::new(std::sync::Mutex::new(Vec::new()));
    for (index, source) in sources.into_iter().enumerate() {
        records.push(json!({"program": index + 1, "source": source, "status":"cancelled"}));
        let id = match browser.new_target("about:blank", true).await {
            Ok(id) => id,
            Err(e) => {
                records[index]["status"] = json!("setup-error");
                records[index]["reason"] = json!(e.to_string());
                incidents.push(
                    json!({"kind":"target_create", "program":index+1, "error":e.to_string()}),
                );
                continue;
            }
        };
        owned.opened.lock().await.push(id.clone());
        targets.push(id.clone());
        let browser = browser.clone();
        let goal = goal.to_string();
        let initial_url = initial_url.clone();
        let telemetry = telemetry.clone();
        jobs.spawn(async move {
            let work = async {
                let surface = Arc::new(ChromeSurface::attach(&browser, &id, false).await?);
                // Observe shared localStorage notifications without recording values.
                let (mut events, session) = surface.page.events();
                let storage_enabled = surface.page.cmd("DOMStorage.enable", json!({})).await.is_ok();
                let telemetry_log = telemetry.clone();
                let monitor = tokio::spawn(async move {
                    loop {
                        let event = match events.recv().await {
                            Ok(event) => event,
                            Err(tokio::sync::broadcast::error::RecvError::Lagged(count)) => {
                                telemetry_log.lock().unwrap().push(json!({"kind":"monitor_lag", "program":index+1,"events":count}));
                                continue;
                            }
                            Err(_) => break,
                        };
                        if event.session.as_deref() != Some(session.as_str()) { continue; }
                        let observation = if event.method.starts_with("DOMStorage.domStorage") {
                            Some(json!({"kind":"shared_storage_notification", "program":index+1,
                                "origin":event.params["storageId"]["securityOrigin"],"event":event.method}))
                        } else if event.method == "Page.frameNavigated" && event.params["frame"]["parentId"].is_null() {
                            Some(json!({"kind":"navigation_observation", "program":index+1,
                                "frame":event.params["frame"]["id"],"url":event.params["frame"]["url"]}))
                        } else { None };
                        if let Some(observation) = observation { telemetry_log.lock().unwrap().push(observation); }
                    }
                });
                let _monitor = Monitor(monitor.abort_handle());
                if !storage_enabled { telemetry.lock().unwrap().push(json!({"kind":"storage_monitor_unavailable", "program":index+1})); }
                surface.navigate(&initial_url).await?;
                surface.settle().await?;
                let brief = surface.verified_brief(1500).await?;
                let tabs = Arc::new(ChromeTabs { browser: browser.clone(), opened: Mutex::new(vec![]) });
                let pending = crate::screenshot::Pending::default();
                let mut exec = Executor::new(surface.clone() as Arc<dyn Surface>)
                    .with_tabs(tabs.clone(), 1)
                    .with_navigation_policy(crate::run::find_url(&goal).as_deref())
                    .with_evidence_required(true)
                    .with_capture(crate::screenshot::callback(surface.clone(), pending.clone()));
                exec.remember_brief(&brief).await?;
                let (tx, rx) = tokio::sync::mpsc::channel(source.lines().count().max(1));
                for line in source.lines() { tx.try_send(line.to_string()).unwrap(); }
                drop(tx);
                let outcome = exec.run_stream(rx, HashMap::new()).await;
                let rank = exec.evidence_progress();
                let won = outcome.status == Status::Done && exec.proof_summary().is_some();
                Ok::<_, anyhow::Error>((Selected { exec, tabs, surface, pending, outcome, source,
                    winner: won.then_some(index+1), outcome_name: if won { "won" } else { "all-deopt" },
                    records: vec![], incidents: vec![] }, rank))
            };
            (index, tokio::time::timeout(std::time::Duration::from_secs(60), work).await
                .context("race program exceeded 60 seconds").and_then(|x| x))
        });
    }
    let mut best: Option<(usize, (usize, usize), Selected)> = None;
    while let Some(result) = jobs.join_next().await {
        let (index, result) = result?;
        match result {
            Ok((mut candidate, rank)) => {
                let won = candidate.winner.is_some();
                records[index]["status"] = json!(if won { "done" } else { "deopt" });
                records[index]["reason"] = json!(candidate.outcome.reason);
                records[index]["requirements_proven"] = json!(rank.0);
                records[index]["reads"] = json!(rank.1);
                records[index]["step"] = json!(candidate.outcome.step);
                records[index]["env_ms"] = json!(candidate.outcome.env_ms);
                incidents.append(&mut candidate.incidents);
                if won
                    || best.as_ref().is_none_or(|(old_index, old_rank, _)| {
                        rank > *old_rank || (rank == *old_rank && index < *old_index)
                    })
                {
                    best = Some((index, rank, candidate));
                }
                if won {
                    break;
                }
            }
            Err(error) => {
                records[index]["status"] = json!("execution-error");
                records[index]["reason"] = json!(error.to_string());
                incidents.push(
                    json!({"kind":"program_error", "program":index+1, "error":error.to_string()}),
                );
            }
        }
    }
    jobs.abort_all();
    while jobs.join_next().await.is_some() {}
    let mut selected = if let Some((selected_index, _, selected)) = best {
        records[selected_index]["selected"] = json!(true);
        selected
    } else {
        // Preserve the gateway usage and re-enter from the untouched initial tab
        // even when all candidate targets fail to initialize or time out.
        let tabs = Arc::new(ChromeTabs {
            browser: browser.clone(),
            opened: Mutex::new(vec![]),
        });
        let pending = crate::screenshot::Pending::default();
        let mut exec = Executor::new(initial.clone() as Arc<dyn Surface>)
            .with_navigation_policy(crate::run::find_url(goal).as_deref())
            .with_evidence_required(true)
            .with_capture(crate::screenshot::callback(
                initial.clone(),
                pending.clone(),
            ));
        let brief = initial.verified_brief(1500).await.unwrap_or_default();
        let _ = exec.remember_brief(&brief).await;
        let (tx, rx) = tokio::sync::mpsc::channel(1);
        drop(tx);
        let mut outcome = exec.run_stream(rx, HashMap::new()).await;
        outcome.reason =
            "All race targets failed to initialize or timed out; continue from the initial tab."
                .into();
        Selected {
            exec,
            tabs,
            surface: initial.clone(),
            pending,
            outcome,
            source: String::new(),
            winner: None,
            outcome_name: "all-deopt",
            records: vec![],
            incidents: vec![],
        }
    };
    for id in targets {
        if id != selected.surface.page.target {
            if let Err(error) = browser.close_target(&id).await {
                incidents.push(json!({"kind":"close_target", "error":error.to_string()}));
            } else {
                owned.opened.lock().await.retain(|t| t != &id);
            }
        }
    }
    incidents.extend(telemetry.lock().unwrap().drain(..));
    // A main-frame identity appearing in two attached target sessions would be
    // direct evidence of navigation/session isolation breaking. Keep observations
    // separately; ordinary navigation is not a concurrency incident.
    let mut frames = HashMap::new();
    for event in &incidents {
        if event["kind"] == "navigation_observation" {
            let frame = event["frame"].as_str().unwrap_or_default();
            if let Some(other) = frames.insert(frame.to_owned(), event["program"].clone()) {
                if other != event["program"] {
                    selected.incidents.push(json!({"kind":"cross_target_frame", "program":event["program"], "other":other}));
                }
            }
        }
    }
    for event in incidents {
        if event["kind"] == "navigation_observation" {
            if let Some(index) = event["program"].as_u64() {
                let row = &mut records[index as usize - 1];
                if row["navigations"].is_null() {
                    row["navigations"] = json!([]);
                }
                row["navigations"].as_array_mut().unwrap().push(event);
            }
        } else {
            selected.incidents.push(event);
        }
    }
    selected.records = records;
    Ok(selected)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn opt_in_and_exact_delimiter() {
        for value in [None, Some("0"), Some("1"), Some("4"), Some("true")] {
            assert_eq!(configured(value), 0);
        }
        assert_eq!(configured(Some("2")), 2);
        assert_eq!(configured(Some("3")), 3);
        assert_eq!(
            split("return a\n=== BDU ALTERNATIVE ===\nreturn b", 3),
            ["return a", "return b"]
        );
        assert_eq!(
            split("return a\n=== BDU ALTERNATIVE ===\nreturn b", 1),
            ["return a"]
        );
        assert_eq!(split("read x = \"=== BDU ALTERNATIVE ===\"", 2).len(), 1);
        assert!(split("\n=== BDU ALTERNATIVE ===\n", 2).is_empty());
    }
}

#[cfg(test)]
mod live_tests {
    use super::*;
    async fn wait_count(browser: &Browser, expected: usize) -> Result<()> {
        for _ in 0..40 {
            if browser.targets().await?.len() == expected {
                return Ok(());
            }
            tokio::time::sleep(std::time::Duration::from_millis(50)).await;
        }
        anyhow::bail!("target count did not settle to {expected}")
    }
    // Local, model-free fixture on the explicitly assigned scratch browser only.
    #[tokio::test]
    #[ignore = "requires scratch Chromium on 19235"]
    async fn race_cancels_loser_and_retains_deopt_state() -> Result<()> {
        let endpoint = std::env::var("BDU_CDP")?;
        anyhow::ensure!(endpoint == "http://127.0.0.1:19235", "scratch port only");
        let browser = Arc::new(Browser::connect(&endpoint).await?);
        let before = browser.targets().await?.len();
        let owned = Arc::new(ChromeTabs {
            browser: browser.clone(),
            opened: Mutex::new(vec![]),
        });
        let id = browser.new_target("about:blank", true).await?;
        owned.opened.lock().await.push(id.clone());
        let result = async {
            let initial = Arc::new(ChromeSurface::attach(&browser, &id, false).await?);
            initial.navigate("data:text/html,<h1>Race fixture</h1><p>Local observation</p>").await?;
            let source = "require title\nexpect text \"will never appear\"\nread title = heading\nreturn {title} proved r1=title\n=== BDU ALTERNATIVE ===\nrequire title\nread title = heading\nreturn {title} proved r1=title";
            let won = execute(browser.clone(), &initial, "read the title", source, 2, &owned).await?;
            assert_eq!(won.winner, Some(2));
            assert_eq!(won.outcome.answer, "Race fixture");
            assert_eq!(won.records[0]["status"], "cancelled");
            assert_eq!(won.records[1]["status"], "done");
            wait_count(&browser, before + 2).await?; // initial and winner only
            browser.close_target(&won.surface.page.target).await?;
            owned.opened.lock().await.retain(|x| x != &won.surface.page.target);
            let source = "require title\nread title = heading\n=== BDU ALTERNATIVE ===\nrequire title\nrequire other\nread title = heading\nreturn title proved r1=title, r2=missing";
            let mut deopt = execute(browser.clone(), &initial, "read title", source, 3, &owned).await?;
            assert_eq!(deopt.winner, None);
            assert_eq!(deopt.outcome_name, "all-deopt");
            assert_eq!(deopt.records.len(), 2); // fewer than requested is permitted
            assert_eq!(deopt.records[1]["selected"], true);
            assert_eq!(deopt.exec.evidence_progress(), (1, 1));
            let continuation = bdu_program::parse("read title = heading\nreturn {title} proved r1=title, r2=title").unwrap();
            let outcome = deopt.exec.run(&continuation, deopt.outcome.vars).await;
            assert_eq!(outcome.status, Status::Done, "{}", outcome.reason);
            assert_eq!(outcome.answer, "Race fixture");
            Ok::<_, anyhow::Error>(())
        }.await;
        owned.close_all().await;
        wait_count(&browser, before).await?;
        result
    }
}

#[cfg(test)]
mod visibility_test {
    use super::*;
    #[tokio::test]
    #[ignore = "requires scratch Chromium on 19235"]
    async fn background_clicks_work_and_hidden_targets_reject_native_clicks() -> Result<()> {
        let endpoint = std::env::var("BDU_CDP")?;
        anyhow::ensure!(endpoint == "http://127.0.0.1:19235", "scratch port only");
        let browser = Arc::new(Browser::connect(&endpoint).await?);
        for hidden in [false, true] {
            let id = if hidden {
                browser.new_hidden_target("about:blank").await?
            } else {
                browser.new_target("about:blank", true).await?
            };
            let result = async {
                let surface = Arc::new(ChromeSurface::attach(&browser, &id, false).await?);
                surface.navigate("data:text/html,<h1>Before</h1><button onclick=\"document.querySelector('h1').textContent='After'\">Change</button>").await?;
                surface.settle().await?;
                let mut exec = Executor::new(surface as Arc<dyn Surface>).with_evidence_required(true);
                let program = bdu_program::parse("require changed\nclick button \"Change\"\nexpect text \"After\"\nread title = heading\nreturn {title} proved r1=title").unwrap();
                Ok::<_, anyhow::Error>(exec.run(&program, HashMap::new()).await)
            }.await;
            browser.close_target(&id).await?;
            let outcome = result?;
            if hidden {
                assert_eq!(outcome.status, Status::Deopt);
                assert!(outcome
                    .reason
                    .contains("target did not become stable and visible"));
            } else {
                assert_eq!(outcome.status, Status::Done, "{}", outcome.reason);
            }
        }
        Ok(())
    }
}
