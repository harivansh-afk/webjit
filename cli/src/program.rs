//! Explicit Python execution, named functions and grounded candidates.
use crate::surface::{ChromeSurface, ChromeTabs};
use anyhow::Result;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{sync::Arc, time::Instant};
use tokio::sync::Mutex;
use webjit_cdp::Browser;
use webjit_core::Surface;
use webjit_program::{Executor, Status};

#[derive(Clone, Serialize, Deserialize)]
pub struct Continuation {
    pub task: String,
    pub source: String,
    pub url: String,
    pub cacheable: bool,
    #[serde(default)]
    pub navigation_urls: Vec<String>,
    #[serde(default)]
    pub effect_reports: Vec<Value>,
}

#[derive(Serialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum ReplayMode {
    Http,
    #[default]
    Browser,
}
impl ReplayMode {
    fn as_str(&self) -> &'static str {
        match self {
            Self::Http => "http",
            Self::Browser => "browser",
        }
    }
}

#[derive(Serialize, Default)]
pub struct ProgramResult {
    #[serde(skip)]
    pub continuation: Option<Continuation>,
    #[serde(skip)]
    pub navigation_urls: Vec<String>,
    pub success: bool,
    pub answer: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub failure: Option<webjit_program::RuntimeFailure>,
    pub url: String,
    pub wall_s: f64,
    pub host_calls: Vec<Value>,
    pub replayed: bool,
    pub replay_mode: ReplayMode,
    /// Set when the task came from session memory instead of the call.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub task_source: Option<&'static str>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub writes: Vec<webjit_program::WriteKind>,
    pub saved: Option<String>,
    pub function_events: Vec<Value>,
    pub diagnostics: Vec<String>,
    pub unverified: Vec<String>,
    pub unverified_tokens: Vec<String>,
    pub observations: Vec<Value>,
    pub action_outcomes: Vec<Value>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub sdk_events: Vec<Value>,
    pub programs: Vec<String>,
    pub deopts: u32,
    #[serde(skip_serializing_if = "is_zero")]
    pub screenshots: u32,
}
fn is_zero(n: &u32) -> bool {
    *n == 0
}
fn find_url(goal: &str) -> Option<String> {
    goal.split_whitespace()
        .find(|w| w.starts_with("http://") || w.starts_with("https://"))
        .map(|w| {
            w.trim_end_matches([')', ',', '.', ';', '"', '\''])
                .to_string()
        })
}
pub fn task_key(task: Option<&str>, src: &str, current_url: &str) -> Option<String> {
    let task = task?;
    if find_url(task).is_some() {
        return Some(task.to_owned());
    }
    let url = webjit_functions::first_navigation_url(src)
        .or_else(|| webjit_program::http_replay::first_fetch_url(src))
        .unwrap_or_else(|| current_url.to_owned());
    let url = reqwest::Url::parse(&url)
        .map(|u| u.to_string())
        .unwrap_or(url);
    Some(format!("{url} {task}"))
}

impl ProgramResult {
    fn evidence_trailer(&self) -> String {
        fn compact(text: &str, limit: usize) -> String {
            let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
            if text.chars().count() > limit {
                format!("{}…", text.chars().take(limit - 1).collect::<String>())
            } else {
                text
            }
        }
        let mut entries = Vec::new();
        for action in &self.action_outcomes {
            // Fetches render once, from their observation, with request and status.
            if matches!(
                action["kind"].as_str(),
                Some("write_contract" | "read" | "fetch")
            ) {
                continue;
            }
            let effect = &action["effect"];
            let kinds = [
                ("navigation_started", "navigation"),
                ("url_changed", "navigation"),
                ("dom_mutated", "dom"),
                ("value_changed", "value"),
                ("focus_moved", "focus"),
            ];
            let mut flags = Vec::new();
            for (key, label) in kinds {
                if effect[key] == true && !flags.contains(&label) {
                    flags.push(label);
                }
            }
            // Control state is reported only when it was observed; an action
            // without a control has nothing to verify and says nothing about it.
            let state = &action["state"];
            let state = if state.is_object() {
                let current = format!("states={} value={}", state["states"], state["value"]);
                let current = if action["before"].is_object() {
                    format!("before={} after={current}", action["before"])
                } else {
                    current
                };
                format!(" {}", compact(&current, 180))
            } else {
                String::new()
            };
            let target = compact(
                action["resolved_target"]
                    .as_str()
                    .or_else(|| action["target"].as_str())
                    .unwrap_or(""),
                100,
            );
            entries.push((
                action["sequence"].as_u64().unwrap_or(0),
                format!(
                    "{}{}{} kind={}{state}",
                    action["kind"].as_str().unwrap_or("action"),
                    if target.is_empty() { "" } else { " " },
                    target,
                    if flags.is_empty() {
                        "none".into()
                    } else {
                        flags.join("+")
                    },
                ),
            ));
        }
        for read in &self.observations {
            let sequence = read["sequence"].as_u64().unwrap_or(0);
            let target = read["target"].as_str().unwrap_or("");
            if read["kind"] == "provenance" {
                entries.push((
                    sequence,
                    format!("provenance: {}", read["text"].as_str().unwrap_or("")),
                ));
                continue;
            }
            let complete = if read["completeness"]["complete"] == true {
                "complete"
            } else {
                "partial"
            };
            if read["kind"] == "fetch" {
                let request = self
                    .action_outcomes
                    .iter()
                    .find(|a| a["kind"] == "fetch" && a["url"] == read["target"]);
                let bytes = request
                    .and_then(|a| a["bytes"].as_u64())
                    .unwrap_or(read["text"].as_str().unwrap_or("").len() as u64);
                entries.push((
                    sequence,
                    format!(
                        "fetch {} {} {}, {} KB, {complete}",
                        request.and_then(|a| a["method"].as_str()).unwrap_or("GET"),
                        compact(target, 100),
                        read["status"]
                            .as_u64()
                            .map(|s| s.to_string())
                            .unwrap_or_else(|| "no status".into()),
                        bytes.div_ceil(1024),
                    ),
                ));
                continue;
            }
            entries.push((
                sequence,
                format!(
                    "read {} completeness={complete} reason={} excerpt_truncated={} excerpt={}",
                    compact(target, 100),
                    read["completeness"]["reason"].as_str().unwrap_or("none"),
                    read["text"].as_str().unwrap_or("").chars().count() > 120,
                    compact(read["text"].as_str().unwrap_or(""), 120)
                ),
            ));
        }
        entries.sort_by_key(|(sequence, _)| std::cmp::Reverse(*sequence));
        let mut trailer = String::from("\nevidence:");
        for (_, entry) in entries {
            if trailer.chars().count() + entry.chars().count() + 1 > 1174 {
                trailer.push_str("\n… older evidence omitted");
                break;
            }
            trailer.push('\n');
            trailer.push_str(&entry);
        }
        trailer
    }

    pub fn text(&self) -> String {
        let text = self.full_text();
        // Stay below common host tool-output limits, with a marker BEFORE the
        // excerpt so a further downstream cut cannot erase its incompleteness.
        const LIMIT: usize = 12_000;
        if text.chars().count() <= LIMIT {
            return text;
        }
        format!("completeness=incomplete reason=budget: output excerpt truncated; only the shown values were delivered. Narrow the program's returned fields or read the remaining range before claiming full coverage.\n{}\n[output truncated; retrieve remaining evidence]", text.chars().take(LIMIT - 300).collect::<String>())
    }

    fn full_text(&self) -> String {
        let _profile = crate::profile::span("trailer");
        let mut text = String::new();
        if self.replayed && self.success {
            text.push_str(&format!(
                "replayed live now ({:.1} s, {}): answer complete, evidence {}\n",
                self.wall_s,
                self.replay_mode.as_str(),
                if self.unverified.is_empty() {
                    "grounded"
                } else {
                    "partly grounded"
                }
            ));
        }
        if let Some(source) = self.task_source {
            text.push_str(&format!("task: ({source})\n"));
        }
        let prefix = std::mem::take(&mut text);
        let mut text = self.error.clone().unwrap_or_default();
        let searches = self
            .action_outcomes
            .iter()
            .filter_map(|r| r["search"].as_str())
            .collect::<std::collections::BTreeSet<_>>();
        let write_marker = if !searches.is_empty() {
            format!(
                "\n[writes: {}; search: {}]",
                if self.writes.is_empty() {
                    "none".into()
                } else {
                    self.writes
                        .iter()
                        .map(|w| w.as_str())
                        .collect::<Vec<_>>()
                        .join(", ")
                },
                searches.into_iter().collect::<Vec<_>>().join(", ")
            )
        } else if self.writes.is_empty() {
            String::new()
        } else {
            format!(
                "\n[writes: {}]",
                self.writes
                    .iter()
                    .map(|kind| kind.as_str())
                    .collect::<Vec<_>>()
                    .join(", ")
            )
        };
        if !text.is_empty() {
            text.push_str(&write_marker);
            text.push_str(&self.evidence_trailer());
            return prefix + &text;
        }
        text.push_str(&self.answer);
        if let Some(name) = &self.saved {
            text.push_str(&format!("\nsaved: {name}"));
        }
        for diagnostic in &self.diagnostics {
            text.push_str(&format!("\n{diagnostic}"));
        }
        text.push_str(&write_marker);
        for action in &self.action_outcomes {
            if action["kind"] == "write_contract" {
                text.push_str(&format!(
                    "\n{} contract: {}",
                    if action["report"]["effect"]["search"].is_string() {
                        "search"
                    } else {
                        "write"
                    },
                    if action["checked"] == true {
                        "checked"
                    } else {
                        "recorded"
                    }
                ));
                continue;
            }
            let effects = [
                ("dom_mutated", "DOM changed"),
                ("navigation_started", "navigation"),
                ("value_changed", "value changed"),
                ("focus_moved", "focus moved"),
                ("scroll_changed", "scrolled"),
            ];
            let flags = effects
                .iter()
                .filter(|(key, _)| action["effect"][*key] == true)
                .map(|(_, label)| *label)
                .collect::<Vec<_>>()
                .join(", ");
            let kind = action["kind"].as_str().unwrap_or("action");
            if kind == "fetch" {
                // A request has a status, not a page effect to verify.
                text.push_str(&format!(
                    "\naction: fetch {} {}: {}",
                    action["method"].as_str().unwrap_or("GET"),
                    action["url"]
                        .as_str()
                        .or_else(|| action["target"].as_str())
                        .unwrap_or(""),
                    action["status"]
                        .as_u64()
                        .map(|s| s.to_string())
                        .unwrap_or_else(|| "completed".into())
                ));
                continue;
            }
            let target = action["target"].as_str().unwrap_or("");
            text.push_str(&format!(
                "\naction: {kind}{}{target}: {}",
                if target.is_empty() { "" } else { " " },
                if action["outcome"] == "no_effect" {
                    action["reason"].as_str().unwrap_or("no_effect")
                } else if flags.is_empty() {
                    action["outcome"].as_str().unwrap_or("completed")
                } else {
                    &flags
                }
            ));
            if let Some(repaired) = action["repaired"].as_str() {
                text.push_str(&format!("; repaired: {repaired}"));
            }
        }
        text.push_str(&format!("\nurl: {}", self.url));
        if !self.unverified.is_empty() {
            text.push_str(&format!("\nunverified: {}", self.unverified.join(", ")));
        }
        text.push_str(&self.evidence_trailer());
        prefix + &text
    }
}

fn executor(browser: Arc<Browser>, surface: Arc<ChromeSurface>) -> (Executor, Arc<ChromeTabs>) {
    let graph_surface = surface.clone();
    let graph_store = graph::Store::open(webjit_core::atlas_dir());
    let graph_observer: webjit_program::TransitionObserver =
        Arc::new(move |before, report, after| {
            let surface = graph_surface.clone();
            let store = graph_store.clone();
            Box::pin(async move {
                surface.page.conn.flush_recording().await;
                let records = surface
                    .page
                    .conn
                    .recording
                    .lock()
                    .unwrap()
                    .rows
                    .iter()
                    .filter(|row| {
                        row["session"] == surface.page.session
                            || row["page_url"] == before.url
                            || row["page_url"] == after.url
                    })
                    .cloned()
                    .collect::<Vec<_>>();
                store
                    .record_report(&before, &report, &after, &records)
                    .and_then(|_| tag_graph_page(&surface, &after, &store, &records))
                    .map_err(|e| {
                        format!("graph recording failed: {e}; check the atlas file and permissions")
                    })
            })
        });
    let tabs = Arc::new(ChromeTabs {
        browser,
        opened: Mutex::new(vec![]),
    });
    let read_surface = surface.clone();
    let read_tree: webjit_program::ReadTree = Arc::new(move |target| {
        let surface = read_surface.clone();
        Box::pin(async move { surface.read_tree(target).await })
    });
    let scroll_surface = surface.clone();
    let scroll: webjit_program::ScrollAction = Arc::new(move |dy| {
        let surface = scroll_surface.clone();
        Box::pin(async move { surface.scroll_report(dy).await })
    });
    let prepare_surface = surface.clone();
    let prepare: webjit_program::PrepareTarget = Arc::new(move |id, editable| {
        let surface = prepare_surface.clone();
        Box::pin(async move { surface.prepare_target(id, editable).await })
    });
    (
        Executor::new(surface.clone() as Arc<dyn Surface>)
            .with_transition_observer(graph_observer)
            .with_ref_memory(surface.ref_memory.clone())
            .with_functions(crate::functions::library())
            .with_tabs(tabs.clone(), 6)
            .with_read_tree(read_tree)
            .with_scroll_action(scroll)
            .with_prepare_target(prepare),
        tabs,
    )
}

fn tag_graph_page(
    surface: &ChromeSurface,
    tree: &webjit_core::Tree,
    store: &graph::Store,
    records: &[Value],
) -> Result<()> {
    let platform = store.platform(&tree.url, records)?;
    let id = graph::page_type(tree, platform.as_deref()).id;
    let mut recording = surface.page.conn.recording.lock().unwrap();
    for row in recording
        .rows
        .iter_mut()
        .filter(|r| r["page_url"] == tree.url)
    {
        row["graph_page_type"] = serde_json::json!(id);
    }
    Ok(())
}

async fn finish_graph(surface: &ChromeSurface) {
    let result = tokio::time::timeout(std::time::Duration::from_secs(2), async {
        let tree = surface.tree().await?;
        if !tree.url.starts_with("http://") && !tree.url.starts_with("https://") {
            return Ok(());
        }
        surface.page.conn.flush_recording().await;
        let records = surface
            .page
            .conn
            .recording
            .lock()
            .unwrap()
            .rows
            .iter()
            .filter(|row| row["session"] == surface.page.session)
            .cloned()
            .collect::<Vec<_>>();
        let store = graph::Store::open(webjit_core::atlas_dir());
        let platform = store.platform(&tree.url, &records)?;
        store.observe(&tree, platform.as_deref(), &records)?;
        tag_graph_page(surface, &tree, &store, &records)
    })
    .await
    .unwrap_or_else(|_| {
        Err(anyhow::anyhow!(
            "incomplete reason=budget: optional graph observation exceeded 2 s"
        ))
    });
    if let Err(error) = result {
        eprintln!("graph observation skipped: {error}");
    }
}

/// Execute caller-authored Python, then publish only grounded results.
pub async fn execute(
    browser: Arc<Browser>,
    surface: Arc<ChromeSurface>,
    src: &str,
    task: Option<&str>,
    prior: Option<&Continuation>,
    navigation_urls: &[String],
) -> Result<ProgramResult> {
    let start = Instant::now();
    let initial_url = surface.url().await?;
    let remembered = prior
        .filter(|p| task == Some(p.task.as_str()))
        .map(|p| p.navigation_urls.as_slice())
        .unwrap_or_default();
    let prior = prior.filter(|p| {
        // An explicit restart at the task's first URL supersedes a repair history.
        let restart = task
            .and_then(find_url)
            .zip(webjit_functions::first_navigation_url(src))
            .is_some_and(|(a, b)| reqwest::Url::parse(&a).ok() == reqwest::Url::parse(&b).ok());
        !restart && task == Some(p.task.as_str())
    });
    let key = task_key(task, src, &initial_url);
    let goal = key.as_deref();
    let http = webjit_program::http_replay::plan(src);
    let captures = crate::screenshot::Captures::default();
    let (exec, tabs) = executor(browser, surface.clone());
    // A literal data-only request on a fresh tab supplies its own HTTP origin.
    // It cannot use the blank document as the transport's same-origin context.
    let exec =
        if initial_url == "about:blank" && webjit_functions::first_navigation_url(src).is_none() {
            if let Some(plan) = &http {
                Executor::new(Arc::new(webjit_program::http_replay::HttpSurface {
                    session: surface.page.clone(),
                    anonymous: true,
                    url: plan.url.clone(),
                }))
                .with_sdk(None)
            } else {
                exec
            }
        } else {
            exec
        };
    let sdk_url = webjit_functions::first_navigation_url(src).or_else(|| task.and_then(find_url));
    let policy_url = task
        .and_then(find_url)
        .unwrap_or_else(|| initial_url.clone());
    let mut exec = exec.with_sdk_url(sdk_url.as_deref());
    if task.is_some() {
        exec = exec.with_navigation_policy(Some(&policy_url));
    }
    exec.remember_navigation_urls(remembered);
    exec.remember_navigation_urls(navigation_urls);
    exec = exec
        .with_task(goal.unwrap_or_default())
        .with_capture(crate::screenshot::callback(
            surface.clone(),
            captures.clone(),
        ));
    if initial_url != "about:blank" {
        // Ref memory is already attached. This optional URL/identity refresh
        // must not consume a program's budget before its first host call.
        let _ = tokio::time::timeout(std::time::Duration::from_secs(2), async {
            exec.remember_brief(&surface.verified_brief(1500).await?)
                .await
        })
        .await;
    }
    let outcome = {
        let _profile = crate::profile::span("program");
        exec.run_python(src).await
    };
    finish_graph(&surface).await;
    tabs.close_all().await;
    let success = outcome.status == Status::Done;
    // Endpoint evidence is independent of answer acceptance. The caller hands
    // this recording to background ingest after every do, including deopts.
    remember_fetch_records(&surface, &exec.fetch_records);
    let canonical = exec.canonical_python(src);
    // A self-contained GET program supersedes a failed attempt; retaining its
    // prefix would replay the original failure (or an unnecessary navigation).
    let prior = if http.is_some()
        && prior
            .is_none_or(|p| p.cacheable && webjit_program::write_kinds(&p.source, &[]).is_empty())
    {
        None
    } else {
        prior
    };
    let source = prior
        .map(|p| format!("{}\n{canonical}", p.source))
        .unwrap_or(canonical);
    let bootstrap = prior.map(|p| p.url.as_str()).unwrap_or(&initial_url);
    let cacheable = prior.is_none_or(|p| p.cacheable);
    let effect_reports = prior
        .into_iter()
        .flat_map(|p| p.effect_reports.iter())
        .chain(exec.action_outcomes.iter())
        .cloned()
        .collect::<Vec<_>>();
    let mut saved = None;
    let mut diagnostics = Vec::new();
    if success && cacheable {
        let tree = surface.tree().await.ok();
        let records = crate::brief::records(&surface);
        let platform = tree.as_ref().and_then(|tree| {
            graph::Store::open(webjit_core::atlas_dir())
                .platform(&tree.url, &records)
                .ok()
                .flatten()
        });
        let page_types = tree
            .as_ref()
            .map(|tree| {
                std::collections::BTreeSet::from([graph::page_type(tree, platform.as_deref()).id])
            })
            .unwrap_or_default();
        let site_url = webjit_functions::first_navigation_url(&source)
            .or_else(|| exec.first_navigation.clone())
            .or_else(|| http.as_ref().map(|p| p.url.clone()))
            .unwrap_or_else(|| bootstrap.to_owned());
        let storage_key = task_key(task, "", &site_url).map(|key| {
            if http.is_some() {
                origin_key(&key).unwrap_or(key)
            } else {
                key
            }
        });
        if let (Some(task), Some(proof)) = (storage_key.as_deref(), exec.proof_summary()) {
            let stored = if webjit_functions::first_navigation_url(&source).is_none()
                && exec.first_navigation.is_none()
                && http.is_none()
            {
                format!(
                    "navigate({0})\nexpect_url({0})\n{source}",
                    serde_json::to_string(bootstrap)?
                )
            } else {
                source
            };
            let persist = || -> Result<(Option<String>, Option<String>)> {
                let store = crate::functions::store()?;
                let mut combined_proof = proof.clone();
                combined_proof.retain(|key, _| !key.starts_with("__webjit_write_contracts:"));
                let contracts = effect_reports
                    .iter()
                    .filter(|r| r["kind"] == "write_contract")
                    .map(|r| r["report"].clone())
                    .collect::<Vec<_>>();
                if !contracts.is_empty() {
                    combined_proof.insert(
                        format!(
                            "__webjit_write_contracts:{}",
                            serde_json::to_string(&contracts)?
                        ),
                        "guard".into(),
                    );
                }
                let evidence = webjit_functions::ProgramEvidence {
                    url: site_url.clone(),
                    platform: platform.clone(),
                    proof: combined_proof,
                    result: Some(
                        serde_json::from_str(&outcome.answer)
                            .unwrap_or_else(|_| serde_json::json!(outcome.answer)),
                    ),
                    page_types: page_types.clone(),
                };
                let called = exec
                    .function_events
                    .iter()
                    .filter(|event| event["success"] == true)
                    .filter_map(|event| event["id"].as_str().map(str::to_owned))
                    .collect();
                let stored = store.catalog(&site_url)?.bind_calls(&stored, &called)?;
                let slots = webjit_functions::goal_slots(task, &stored)?;
                let mut function = webjit_functions::from_program(
                    task,
                    &stored,
                    slots,
                    &webjit_program::write_kinds(src, &effect_reports),
                    &evidence,
                    &effect_reports,
                )?;
                if let webjit_functions::Origin::Program { evidence, .. } = &mut function.origin {
                    evidence["summary"] = serde_json::json!({"grounded":true, "observations":exec.evidence_log.iter().take(16).map(|o| serde_json::json!({"kind":o["kind"], "target":o["target"], "ready":o["ready"], "completeness":o["completeness"], "excerpt":o["text"].as_str().unwrap_or_default().chars().take(240).collect::<String>()})).collect::<Vec<_>>(), "observation_count":exec.evidence_log.len(), "navigation_urls":exec.navigation_urls(), "reads":exec.recorded_reads()});
                }
                // A ref with no structural selector would address an arbitrary
                // node on the next document: keep the program, never replay it.
                function.replay_blocked = exec.replay_block(&stored);
                if let Some(name) = &exec.save {
                    anyhow::ensure!(function.contract.proven, "save lacks a proven effect contract; use explicit browser reads/actions and save again");
                    function.name = name.clone();
                    function.named = true;
                    function.id = crate::functions::named_id(&function, name);
                }
                let blocked = function.replay_blocked.clone();
                store.upsert(function)?;
                Ok((exec.save.clone(), blocked))
            };
            match persist() {
                Ok((name, blocked)) => {
                    saved = name;
                    if let Some(reason) = blocked {
                        diagnostics.push(format!("not replayable: {reason}"));
                    }
                }
                Err(error) => diagnostics.push(format!(
                    "function not saved: {error}; the completed action was not repeated"
                )),
            }
        } else if exec.save.is_some() {
            diagnostics.push("function not saved: answer lacks grounded evidence; read the requested fields live before saving".into());
        }
        surface.page.conn.flush_recording().await;
        if let Err(error) =
            crate::functions::ingest(&site_url, &crate::brief::records(&surface), &exec.used_data)
        {
            diagnostics.push(format!("recording candidates not saved: {error}"));
        }
    } else if success && exec.save.is_some() {
        diagnostics.push("function not saved: an earlier failed action has no replayable prefix; inspect completed writes, then save a fresh read program".into());
    }
    let continuation = (!success).then(|| {
        let prefix = outcome
            .replay_prefix
            .as_ref()
            .map(|s| exec.canonical_python(s));
        Continuation {
            task: task.unwrap_or_default().to_owned(),
            source: prior
                .map(|p| format!("{}\n{}", p.source, prefix.as_deref().unwrap_or_default()))
                .unwrap_or_else(|| prefix.clone().unwrap_or_default()),
            url: bootstrap.to_owned(),
            cacheable: cacheable && prefix.is_some(),
            navigation_urls: exec.navigation_urls(),
            effect_reports,
        }
    });
    let error = (!success).then(|| {
        format!(
            "DEOPT at step {}: {}\n{}",
            outcome.step, outcome.reason, outcome.brief
        )
    });
    let screenshots = captures.load(std::sync::atomic::Ordering::Relaxed);
    Ok(ProgramResult {
        replayed: !exec.function_events.is_empty(),
        replay_mode: if exec.function_events.iter().any(|e| e["tier"] == "http") {
            ReplayMode::Http
        } else {
            ReplayMode::Browser
        },
        task_source: None,
        saved,
        function_events: exec.function_events.clone(),
        diagnostics,
        host_calls: outcome.host_calls,
        writes: webjit_program::write_kinds(src, &exec.action_outcomes),
        continuation,
        navigation_urls: exec.navigation_urls(),
        success,
        failure: outcome.failure,
        answer: outcome.answer,
        unverified: exec.unverified.clone(),
        unverified_tokens: exec.unverified.clone(),
        observations: exec.evidence_log.clone(),
        action_outcomes: exec.action_outcomes.clone(),
        error,
        url: surface.url().await?,
        wall_s: start.elapsed().as_secs_f64(),
        programs: vec![src.into()],
        deopts: u32::from(!success),
        screenshots,
        sdk_events: exec.sdk_events.clone(),
    })
}

pub async fn replay(
    registry: &webjit_functions::Store,
    browser: Arc<Browser>,
    surface: Arc<ChromeSurface>,
    goal: &str,
) -> Result<Option<ProgramResult>> {
    let Some(bound) = registry.find_program(goal)?.or_else(|| {
        registry
            .find_program(&origin_key(goal)?)
            .ok()
            .flatten()
            .filter(|b| b.http_plan().is_some())
    }) else {
        return Ok(None);
    };
    if (!bound.function.contract.write_kinds.is_empty() && http_plan(&bound).is_none())
        || !webjit_program::runtime_replay_eligible(&bound.proof)
    {
        return Ok(None);
    }
    replay_bound(registry, browser, surface, goal, bound, None).await
}

fn remember_fetch_records(surface: &ChromeSurface, records: &[Value]) {
    let mut recording = surface.page.conn.recording.lock().unwrap();
    for record in records {
        let existing = recording.rows.iter().rposition(|r| {
            r["session"] == surface.page.session
                && r["request"]["transport"] == "process"
                && r["request"]["url"] == record["request"]["url"]
        });
        let index = if let Some(index) = existing {
            index
        } else {
            let index = recording.rows.len();
            recording.host_response(
                &surface.page.session,
                record["request"]["url"].as_str().unwrap_or_default(),
                record["request"]["url"].as_str().unwrap_or_default(),
                "GET",
                &Value::Null,
                record["response"]["status"].as_u64().unwrap_or(0) as u16,
                "application/json",
                record["response"]["body"].as_str().unwrap_or_default(),
            );
            if recording.rows.len() == index {
                continue;
            }
            index
        };
        recording.rows[index]["origin"] = record["origin"].clone();
        recording.rows[index]["request"]["cookies"] = record["request"]["cookies"].clone();
        recording.rows[index]["program_fetch"] = Value::Bool(true);
        recording.rows[index]["task"] = record["task"].clone();
    }
}

fn origin_key(goal: &str) -> Option<String> {
    webjit_functions::origin_key(goal)
}

fn http_plan(bound: &webjit_functions::BoundProgram) -> Option<webjit_program::http_replay::Plan> {
    bound.http_plan()
}

pub async fn replay_bound(
    registry: &webjit_functions::Store,
    browser: Arc<Browser>,
    surface: Arc<ChromeSurface>,
    goal: &str,
    bound: webjit_functions::BoundProgram,
    variant: Option<&str>,
) -> Result<Option<ProgramResult>> {
    if !webjit_program::runtime_replay_eligible(&bound.proof) {
        return Ok(Some(ProgramResult {
            error: Some("stored program predates runtime write classification; inspect the page and run a new program".into()),
            deopts: 1,
            url: surface.url().await?,
            ..Default::default()
        }));
    }
    let start = Instant::now();
    let http = http_plan(&bound);
    let (exec, tabs) = executor(browser, surface.clone());
    let exec = if let Some(plan) = &http {
        Executor::new(Arc::new(webjit_program::http_replay::HttpSurface {
            session: surface.page.clone(),
            anonymous: false,
            url: plan.url.clone(),
        }))
        .with_sdk(None)
    } else {
        exec
    };
    let landing = webjit_functions::first_navigation_url(&bound.program).or_else(|| find_url(goal));
    let recorded_reads: Vec<(String, String, String)> = match &bound.function.origin {
        webjit_functions::Origin::Program { evidence, .. } => {
            serde_json::from_value(evidence["summary"]["reads"].clone()).unwrap_or_default()
        }
        _ => Vec::new(),
    };
    let mut exec = exec
        .with_recorded_reads(&recorded_reads)
        .with_write_contracts(&bound.proof)
        .with_navigation_policy(landing.as_deref())
        .with_sdk_url(landing.as_deref())
        .with_task(goal);
    let outcome = exec
        .run_python(
            http.as_ref()
                .map_or(bound.program.as_str(), |p| p.source.as_str()),
        )
        .await;
    if http.is_none() {
        finish_graph(&surface).await;
    }
    tabs.close_all().await;
    // Page chrome is not evidence for a fetch-only answer. In particular, forum
    // topics about access walls must not invalidate a complete successful API read.
    let page_block = if http.is_some()
        || outcome.status != Status::Done
        || exec.proof_summary().is_none()
        || exec.data_grounded()
        || exec.fetch_grounded_answer(&outcome.answer)
    {
        None
    } else {
        blocked(&surface.verified_brief(1500).await?)
    };
    let accepted = outcome.status == Status::Done
        && exec.proof_summary().is_some_and(|p| !p.is_empty())
        && page_block.is_none();
    registry.record(
        &bound.function.scope,
        &bound.function.id,
        accepted,
        crate::functions::now(),
    )?;
    if accepted {
        registry.remember_tier(
            &bound.function.scope,
            &bound.function.id,
            if http.is_some() { "http" } else { "program" },
        )?;
    }
    let url = if let Some(plan) = &http {
        plan.url.clone()
    } else {
        surface.url().await?
    };
    if !accepted
        && (http.is_some()
            || variant.is_some()
            || exec.write_attempted()
            || exec.write_contract_failed()
            || !outcome.effects.is_empty())
    {
        let brief = if outcome.brief.is_empty() {
            // A program can reach done and still fail replay grounding. It has
            // no executor deopt yet, so materialize the same bounded context.
            exec.deopt_brief().await
        } else {
            outcome.brief
        };
        return Ok(Some(ProgramResult {
            wall_s: start.elapsed().as_secs_f64(),
            host_calls: outcome.host_calls,
            failure: outcome.failure,
            replay_mode: if http.is_some() {
                ReplayMode::Http
            } else {
                ReplayMode::Browser
            },
            writes: bound.function.contract.write_kinds.clone(),
            navigation_urls: exec.navigation_urls(),
            error: Some(format!(
                "DEOPT at step {}: replay stopped: {}\n{}",
                outcome.step,
                if outcome.reason.is_empty() {
                    page_block.map(|reason| format!("page blocked: {reason}; inspect the page before replaying"))
                        .unwrap_or_else(|| if exec.unverified.is_empty() {
                            "grounding proof missing; inspect the live reads and repair the program".into()
                        } else { format!("unverified: {}", exec.unverified.join(", ")) })
                } else {
                    outcome.reason
                },
                brief
            )),
            unverified: exec.unverified.clone(),
            unverified_tokens: exec.unverified.clone(),
            observations: exec.evidence_log.clone(),
            action_outcomes: exec.action_outcomes.clone(),
            url,
            deopts: 1,
            ..Default::default()
        }));
    }
    Ok(accepted.then(|| ProgramResult {
        host_calls: outcome.host_calls,
        writes: if http.is_some() {
            vec![]
        } else {
            bound.function.contract.write_kinds
        },
        navigation_urls: exec.navigation_urls(),
        success: true,
        failure: outcome.failure,
        answer: outcome.answer,
        replayed: true,
        replay_mode: if http.is_some() {
            ReplayMode::Http
        } else {
            ReplayMode::Browser
        },
        unverified: exec.unverified.clone(),
        unverified_tokens: exec.unverified.clone(),
        observations: exec.evidence_log.clone(),
        action_outcomes: exec.action_outcomes.clone(),
        programs: vec![bound.program],
        wall_s: start.elapsed().as_secs_f64(),
        url,
        ..Default::default()
    }))
}

fn blocked(brief: &str) -> Option<String> {
    if let Some(reason) = brief.lines().find_map(|l| l.strip_prefix("BLOCKED: ")) {
        return Some(reason.to_owned());
    }
    for line in brief.lines().filter(|l| !l.starts_with("url ")) {
        let lower = line.to_lowercase();
        for marker in [
            "performing security verification",
            "unusual traffic from your computer network",
            "verify you are human",
            "checking your browser before accessing",
            "sign in to continue",
            "log in to continue",
            "login required",
            "authentication required",
        ] {
            if lower.contains(marker) && !lower.contains(" -> ") {
                return Some(marker.into());
            }
        }
        if lower.starts_with("title ")
            && [
                "\"just a moment...\"",
                "\"sign in\"",
                "\"log in\"",
                "\"login\"",
            ]
            .contains(&lower.trim_start_matches("title ").trim())
        {
            return Some(format!("access wall: {line}"));
        }
    }
    None
}

#[cfg(test)]
#[path = "navigation_tests.rs"]
mod navigation_policy_tests;

#[cfg(test)]
mod tests {
    use super::*;
    fn store_program(store: &webjit_functions::Store, goal: &str, source: &str, reports: &[Value]) {
        let f = webjit_functions::from_program(
            goal,
            source,
            webjit_functions::goal_slots(goal, source).unwrap(),
            &[],
            &webjit_functions::ProgramEvidence {
                url: find_url(goal).unwrap(),
                platform: None,
                proof: std::collections::BTreeMap::from([
                    ("automatic grounding".into(), "read".into()),
                    ("__webjit_runtime_contract:4".into(), "guard".into()),
                ]),
                result: None,
                page_types: Default::default(),
            },
            reports,
        )
        .unwrap();
        store.upsert(f).unwrap();
    }

    #[test]
    fn http_plan_discards_only_navigation_effects() {
        let root = tempfile::tempdir().unwrap();
        let registry = webjit_functions::Store::open(root.path());
        let goal = "https://example.test/ newest topics";
        let source =
            "navigate('https://example.test/')\ndata = fetch('/latest.json')\ndone(data['body'])";
        store_program(
            &registry,
            goal,
            source,
            &[serde_json::json!({"kind":"navigate","effect":{"non_get_request":true}})],
        );
        let mut bound = registry.find_program(goal).unwrap().unwrap();
        assert!(bound.function.contract.write_kinds.is_empty());
        assert!(http_plan(&bound).is_some());
        // Current recording classifies navigation separately from writes;
        // persisted capabilities from before that split remain replayable.
        bound.function.contract.write_kinds = vec![webjit_program::WriteKind::Navigate];
        assert!(http_plan(&bound).is_some());
        for kind in [
            webjit_program::WriteKind::Fetch,
            webjit_program::WriteKind::Unknown,
            webjit_program::WriteKind::Submit,
        ] {
            bound.function.contract.write_kinds = vec![kind];
            assert!(http_plan(&bound).is_none());
        }
    }
    #[test]
    fn fetch_only_program_is_stored_by_origin_with_no_write_capability() {
        let root = tempfile::tempdir().unwrap();
        let registry = webjit_functions::Store::open(root.path());
        let source = include_str!("../../crates/program/tests/fixtures/fetch_topics.py");
        let task = "what are the 5 newest topics on meta.discourse.org right now and which have zero replies";
        let key = task_key(Some(task), source, "about:blank").unwrap();
        let key = origin_key(&key).unwrap();
        store_program(
            &registry,
            &key,
            source,
            &[serde_json::json!({"kind":"fetch","write":false})],
        );
        let look = task_key(
            Some(task),
            "",
            "https://meta.discourse.org/latest?order=created",
        )
        .unwrap();
        let bound = registry
            .find_program(&origin_key(&look).unwrap())
            .unwrap()
            .unwrap();
        assert!(bound.function.contract.write_kinds.is_empty());
        assert_eq!(bound.program, source);
        assert!(http_plan(&bound).is_some());
    }
    #[test]
    fn oversized_answers_expose_incompleteness_before_the_excerpt() {
        let result = ProgramResult {
            answer: "é".repeat(30_000),
            ..Default::default()
        };
        let text = result.text();
        assert!(text.starts_with("completeness=incomplete reason=budget"));
        assert!(text.contains("output excerpt truncated"));
        assert!(text.chars().count() <= 12_000);
    }
    #[test]
    fn evidence_is_ordered_bounded_and_present_on_deopt() {
        let mut result = ProgramResult {
            answer: "Answer first".into(),
            action_outcomes: vec![
                serde_json::json!({"sequence":0,"kind":"click","target":"button 5D","effect":{"dom_mutated":true},"state":{"states":["pressed"],"value":null}}),
            ],
            observations: vec![
                serde_json::json!({"sequence":1,"target":"main","text":"é".repeat(200),"completeness":{"complete":false}}),
            ],
            ..Default::default()
        };
        let text = result.text();
        assert!(text.starts_with("Answer first"));
        let trailer = text.split_once("evidence:").unwrap().1;
        assert!(trailer.find("read main").unwrap() < trailer.find("click button 5D").unwrap());
        assert!(trailer.contains("kind=dom states=[\"pressed\"]"));
        assert!(trailer.contains("completeness=partial"));
        assert!(!trailer.contains(&"é".repeat(121)));
        for i in 2..50 {
            result.observations.push(serde_json::json!({"sequence":i,"target":"main","text":"x".repeat(200),"completeness":{"complete":true}}));
        }
        assert!(result.evidence_trailer().chars().count() <= 1200);
        assert!(result
            .evidence_trailer()
            .ends_with("older evidence omitted"));
        result.error = Some("DEOPT at step 4: failed".into());
        assert!(result.text().starts_with("DEOPT at step 4"));
        assert!(result.text().contains("evidence:"));
    }

    #[test]
    fn replayed_results_lead_with_the_live_answer_header_and_name_requests() {
        let mut result = ProgramResult {
            success: true,
            replayed: true,
            replay_mode: ReplayMode::Http,
            wall_s: 0.42,
            answer: "[{\"title\":\"Newest\"}]".into(),
            url: "https://meta.discourse.org/latest?order=created".into(),
            action_outcomes: vec![
                serde_json::json!({"sequence":0,"kind":"navigate","target":"https://meta.discourse.org/latest?order=created","effect":{"navigation_started":true}}),
                serde_json::json!({"sequence":1,"kind":"fetch","write":false,"method":"GET","url":"https://meta.discourse.org/latest.json?order=created","status":200,"bytes":31_000,"complete":true}),
            ],
            observations: vec![
                serde_json::json!({"sequence":2,"kind":"fetch","target":"https://meta.discourse.org/latest.json?order=created","status":200,"text":"topic_list: ...","completeness":{"complete":true}}),
            ],
            ..Default::default()
        };
        let text = result.text();
        assert!(
            text.starts_with("replayed live now (0.4 s, http): answer complete, evidence grounded\n[{\"title\":\"Newest\"}]"),
            "{text}"
        );
        assert!(
            text.contains(
                "action: fetch GET https://meta.discourse.org/latest.json?order=created: 200"
            ),
            "{text}"
        );
        assert!(
            text.contains("fetch GET https://meta.discourse.org/latest.json?order=created 200, 31 KB, complete"),
            "{text}"
        );
        assert!(
            text.contains(
                "navigate https://meta.discourse.org/latest?order=created kind=navigation\n"
            ) || text.ends_with("kind=navigation"),
            "{text}"
        );
        assert!(
            !text.contains("unverified") && !text.contains("unavailable"),
            "{text}"
        );
        result.task_source = Some("from session");
        let text = result.text();
        assert!(
            text.lines().nth(1) == Some("task: (from session)"),
            "{text}"
        );
        result.replayed = false;
        result.unverified = vec!["999".into()];
        result.observations.push(serde_json::json!({"sequence":9,"kind":"provenance","target":"done",
            "text":"unsupported construct 'while' at line 7","ready":true,"completeness":{"complete":true}}));
        let text = result.text();
        assert!(
            !text.starts_with("replayed") && text.contains("unverified: 999"),
            "{text}"
        );
        assert!(
            text.contains("\nprovenance: unsupported construct 'while' at line 7\n"),
            "{text}"
        );
    }
    #[test]
    fn inferred_site_keys_use_chromes_url_normalization() {
        let source = "navigate('https://example.test')\ndone(read('main'))";
        assert_eq!(
            task_key(Some("Read title"), source, "about:blank"),
            task_key(Some("Read title"), "", "https://example.test/")
        );
        assert_eq!(
            task_key(Some("Read https://example.test"), source, "about:blank").as_deref(),
            Some("Read https://example.test")
        );
    }
    #[test]
    fn visible_walls_stop_but_sign_in_links_do_not() {
        for brief in [
            "title \"Just a moment...\"",
            "e1 heading \"Sign in to continue\"",
            "BLOCKED: forbidden",
        ] {
            assert!(blocked(brief).is_some(), "{brief}");
        }
        assert!(blocked("url https://example.com/login\ne1 link \"Sign in to continue\" -> https://example.com/login").is_none());
    }
}
