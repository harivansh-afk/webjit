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
    let url = webjit_functions::first_navigation_url(src).unwrap_or_else(|| current_url.to_owned());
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
            if matches!(action["kind"].as_str(), Some("write_contract" | "read")) {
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
            let state = &action["state"];
            let state = if state.is_object() {
                let current = format!("states={} value={}", state["states"], state["value"]);
                if action["before"].is_object() {
                    format!("before={} after={current}", action["before"])
                } else {
                    current
                }
            } else {
                "state=unavailable".into()
            };
            entries.push((
                action["sequence"].as_u64().unwrap_or(0),
                format!(
                    "{} {} kind={} {}",
                    action["kind"].as_str().unwrap_or("action"),
                    compact(
                        action["resolved_target"]
                            .as_str()
                            .or_else(|| action["target"].as_str())
                            .unwrap_or(""),
                        100
                    ),
                    if flags.is_empty() {
                        "none".into()
                    } else {
                        flags.join("+")
                    },
                    compact(&state, 180)
                ),
            ));
        }
        for read in &self.observations {
            entries.push((
                read["sequence"].as_u64().unwrap_or(0),
                format!(
                    "read {} completeness={} reason={} excerpt_truncated={} excerpt={}",
                    compact(read["target"].as_str().unwrap_or(""), 100),
                    if read["completeness"]["complete"] == true {
                        "complete"
                    } else {
                        "partial"
                    },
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
        let mut text = self.error.clone().unwrap_or_default();
        let write_marker = if self.writes.is_empty() {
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
            return text;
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
                    "\nwrite contract: {}",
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
            text.push_str(&format!(
                "\naction: {} {}: {}",
                action["kind"].as_str().unwrap_or("action"),
                action["target"].as_str().unwrap_or(""),
                if action["outcome"] == "no_effect" {
                    action["reason"].as_str().unwrap_or("no_effect")
                } else if flags.is_empty() {
                    action["outcome"].as_str().unwrap_or("unverified")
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
        text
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
    let reveal_surface = surface.clone();
    let reveal: webjit_program::RevealTarget = Arc::new(move |id| {
        let surface = reveal_surface.clone();
        Box::pin(async move {
            surface
                .page
                .cmd(
                    "DOM.scrollIntoViewIfNeeded",
                    serde_json::json!({"backendNodeId":id}),
                )
                .await
                .map(|_| ())
                .map_err(webjit_core::SurfaceError::Other)
        })
    });
    (
        Executor::new(surface.clone() as Arc<dyn Surface>)
            .with_transition_observer(graph_observer)
            .with_ref_memory(surface.ref_memory.clone())
            .with_functions(crate::functions::library())
            .with_tabs(tabs.clone(), 6)
            .with_read_tree(read_tree)
            .with_scroll_action(scroll)
            .with_reveal_target(reveal),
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
    let captures = crate::screenshot::Captures::default();
    let (exec, tabs) = executor(browser, surface.clone());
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
    let canonical = exec.canonical_python(src);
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
            .unwrap_or_else(|| bootstrap.to_owned());
        if let (Some(task), Some(proof)) = (task, exec.proof_summary()) {
            let stored = if webjit_functions::first_navigation_url(&source).is_none() {
                format!("navigate({})\n{source}", serde_json::to_string(bootstrap)?)
            } else {
                source
            };
            let persist = || -> Result<Option<String>> {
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
                    evidence["summary"] = serde_json::json!({"grounded":true, "observations":exec.evidence_log.iter().take(16).map(|o| serde_json::json!({"kind":o["kind"], "target":o["target"], "ready":o["ready"], "completeness":o["completeness"], "excerpt":o["text"].as_str().unwrap_or_default().chars().take(240).collect::<String>()})).collect::<Vec<_>>(), "observation_count":exec.evidence_log.len(), "navigation_urls":exec.navigation_urls()});
                }
                if let Some(name) = &exec.save {
                    anyhow::ensure!(function.contract.proven, "save lacks a proven effect contract; use explicit browser reads/actions and save again");
                    function.name = name.clone();
                    function.named = true;
                    function.id = crate::functions::named_id(&function, name);
                }
                store.upsert(function)?;
                Ok(exec.save.clone())
            };
            match persist() {
                Ok(name) => saved = name,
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
        saved,
        function_events: exec.function_events.clone(),
        diagnostics,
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

#[cfg(test)]
#[path = "navigation_tests.rs"]
mod navigation_policy_tests;

#[cfg(test)]
mod tests {
    use super::*;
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
}
