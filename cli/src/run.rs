//! Brief, streamed guarded program, and bounded re-entry on failure.
use crate::surface::{ChromeSurface, ChromeTabs};
use anyhow::Result;
use serde::Serialize;
use serde_json::Value;
use std::{collections::HashMap, sync::Arc, time::Instant};
use tokio::sync::Mutex;
use webjit_cdp::Browser;
use webjit_core::Surface;
use webjit_model::{assistant_reply, tool_result, user_text, Client, StreamEvent};
use webjit_program::{parse, Executor, Status};

#[derive(Serialize, Default)]
pub struct RunResult {
    pub success: bool,
    pub answer: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    pub url: String,
    pub model_calls: u32,
    pub wall_s: f64,
    pub replayed: bool,
    pub warm_attempted: bool,
    pub warm_accepted: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub warm_reason: Option<String>,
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
fn executor(browser: Arc<Browser>, surface: Arc<ChromeSurface>) -> (Executor, Arc<ChromeTabs>) {
    let tabs = Arc::new(ChromeTabs {
        browser,
        opened: Mutex::new(vec![]),
    });
    (
        Executor::new(surface as Arc<dyn Surface>).with_tabs(tabs.clone(), 6),
        tabs,
    )
}

/// Execute caller-authored DSL. Cache only returns with checked evidence.
pub async fn execute(
    browser: Arc<Browser>,
    surface: Arc<ChromeSurface>,
    src: &str,
    goal: Option<&str>,
    python: bool,
) -> Result<RunResult> {
    let start = Instant::now();
    let registry = webjit_registry::Registry::open(webjit_registry::Registry::default_root());
    let key = goal.map(|goal| {
        if find_url(goal).is_some() {
            goal.to_string()
        } else if let Some(url) = find_url(src) {
            format!("{url} {goal}")
        } else {
            goal.to_string()
        }
    });
    let key = match key {
        Some(key) if find_url(&key).is_none() => Some(format!("{} {key}", surface.url().await?)),
        key => key,
    };
    let goal = key.as_deref();
    if let Some(goal) = goal {
        if let Some(mut result) = replay(&registry, browser.clone(), surface.clone(), goal).await? {
            result.url = surface.url().await?;
            return Ok(result);
        }
    }
    let program = if python { None } else { Some(parse(src)?) };
    let pending = crate::screenshot::Pending::default();
    let (exec, tabs) = executor(browser, surface.clone());
    let mut exec =
        exec.with_evidence_required(goal.is_some())
            .with_capture(crate::screenshot::callback(
                surface.clone(),
                pending.clone(),
            ));
    let outcome = if let Some(program) = program {
        exec.run(&program, HashMap::new()).await
    } else {
        exec.run_python(src).await
    };
    tabs.close_all().await;
    let success = outcome.status == Status::Done;
    if success && !python {
        if let (Some(goal), Some(proof)) = (goal, exec.proof_summary()) {
            let _ = registry.store(goal, src, proof);
        }
    }
    let error = (!success).then(|| {
        format!(
            "DEOPT at step {}: {}\n{}",
            outcome.step, outcome.reason, outcome.brief
        )
    });
    let screenshots = pending.lock().await.len() as u32;
    Ok(RunResult {
        success,
        answer: outcome.answer,
        error,
        url: surface.url().await?,
        wall_s: start.elapsed().as_secs_f64(),
        programs: vec![src.into()],
        deopts: u32::from(!success),
        screenshots,
        sdk_events: exec.sdk_events.clone(),
        ..Default::default()
    })
}

async fn replay(
    registry: &webjit_registry::Registry,
    browser: Arc<Browser>,
    surface: Arc<ChromeSurface>,
    goal: &str,
) -> Result<Option<RunResult>> {
    let Some(bound) = registry.find(goal) else {
        return Ok(None);
    };
    let Ok(program) = parse(&bound.program) else {
        return Ok(None);
    };
    let start = Instant::now();
    if let Some(url) = find_url(goal) {
        surface.navigate(&url).await?;
        surface.settle().await?;
    }
    let (exec, tabs) = executor(browser, surface.clone());
    let mut exec = exec
        .with_navigation_policy(find_url(goal).as_deref())
        .with_evidence_required(true);
    exec.remember_brief(&surface.verified_brief(1500).await?)
        .await?;
    let outcome = exec.run(&program, HashMap::new()).await;
    tabs.close_all().await;
    let accepted = outcome.status == Status::Done
        && exec.proof_summary().is_some_and(|p| !p.is_empty())
        && blocked(&surface.verified_brief(1500).await?).is_none();
    registry.record(&bound.path, accepted);
    Ok(accepted.then(|| RunResult {
        success: true,
        answer: outcome.answer,
        replayed: true,
        programs: vec![bound.program],
        wall_s: start.elapsed().as_secs_f64(),
        ..Default::default()
    }))
}

#[allow(clippy::too_many_arguments)]
pub async fn run(
    browser: Arc<Browser>,
    surface: Arc<ChromeSurface>,
    goal: &str,
    max_calls: usize,
    verbose: bool,
    no_registry: bool,
    session: &str,
    cdp: &str,
) -> Result<RunResult> {
    let start = Instant::now();
    let registry = (!no_registry)
        .then(|| webjit_registry::Registry::open(webjit_registry::Registry::default_root()));
    if let Some(registry) = &registry {
        if let Some(mut result) = replay(registry, browser.clone(), surface.clone(), goal).await? {
            result.url = surface.url().await?;
            return Ok(result);
        }
    }
    let mut warm = warm_attempt(goal, session, cdp).await;
    if warm.success {
        warm.url = surface.url().await?;
        return Ok(warm);
    }
    let client = Arc::new(Client::from_env()?);
    if let Some(url) = find_url(goal) {
        surface.navigate(&url).await?;
        surface.settle().await?;
    }
    let mut brief = surface.verified_brief(1500).await?;
    if let Ok(Some(sdk)) = webjit_program::sdk::Sdk::from_user_dir(&surface.url().await?) {
        let functions = sdk.functions();
        let route = match webjit_verify::Client::from_env() {
            Ok(client) => client.route(goal, &functions).await.ok().flatten(),
            Err(_) => None,
        };
        brief = webjit_core::sdk_brief(
            &brief,
            &functions,
            route.as_ref().map(|r| r.function.as_str()),
            true,
        );
    }
    let pending = crate::screenshot::Pending::default();
    let (exec, tabs) = executor(browser, surface.clone());
    let mut exec = exec
        .with_navigation_policy(find_url(goal).as_deref())
        .with_evidence_required(true)
        .with_capture(crate::screenshot::callback(
            surface.clone(),
            pending.clone(),
        ));
    exec.remember_brief(&brief).await?;
    if verbose {
        exec = exec.with_progress(move |step, stmt| {
            eprintln!("[{} ms] step {step}: {stmt:?}", start.elapsed().as_millis())
        });
    }
    let mut messages = vec![user_text(&format!("GOAL: {goal}\n\nBRIEF:\n{brief}"))];
    let mut previous_brief = brief;
    let mut vars = HashMap::new();
    let mut failures = crate::screenshot::FailureDetector::default();
    let mut r = std::mem::take(&mut warm);
    while (r.model_calls as usize) < max_calls {
        if let Some(reason) = blocked(&previous_brief) {
            r.error = Some(format!("Access blocked: {reason}. Ask the user to sign in with `webjit browser start --headed` or resolve the challenge, then retry."));
            break;
        }
        let (tx, rx) = tokio::sync::mpsc::channel(64);
        let (line_tx, mut line_rx) = tokio::sync::mpsc::unbounded_channel();
        let call_client = client.clone();
        let call_messages = messages.clone();
        let generation = async move {
            call_client
                .call_stream(&call_client.model, &call_messages, |event| {
                    if let StreamEvent::Line(line) = event {
                        let _ = line_tx.send(line);
                    }
                })
                .await
        };
        let forward = async move {
            while let Some(line) = line_rx.recv().await {
                if tx.send(line).await.is_err() {
                    break;
                }
            }
        };
        let (reply, mut outcome, ()) =
            tokio::join!(generation, exec.run_stream(rx, vars.clone()), forward);
        r.model_calls += 1;
        let reply = match reply {
            Ok(reply) => reply,
            Err(e) => {
                r.error = Some(format!("Provider request failed: {}. Check provider settings or use program to continue without a provider.", e.root_cause()));
                break;
            }
        };
        messages.push(assistant_reply(&reply));
        let Some((tool_id, src)) = reply.program.clone() else {
            r.deopts += 1;
            messages.extend(tool_result(
                &reply.content,
                None,
                "Use exactly one run_program tool call with a guarded DSL program.",
            ));
            continue;
        };
        r.programs.push(src.clone());
        vars = outcome.vars.clone();
        if outcome.brief.is_empty() {
            outcome.brief = surface.verified_brief(1500).await?;
        }
        exec.remember_brief(&outcome.brief).await?;
        if let Some(reason) = blocked(&outcome.brief) {
            r.error = Some(format!("Access blocked: {reason}. Ask the user to resolve the login or challenge, then retry."));
            break;
        }
        let repeated = failures.observe(outcome.step, &outcome.reason);
        let explicit_shots = !pending.lock().await.is_empty();
        if let Some(answer) = returned_answer(&reply, &outcome).filter(|_| !explicit_shots) {
            if !invalid_answer(goal, &answer) {
                r.success = true;
                r.answer = answer;
                break;
            }
            outcome.reason = "Return an answer to the goal supported by reads or guards, rather than a raw page dump.".into();
        }
        if explicit_shots && outcome.status == Status::Done {
            outcome.reason = "Inspect the captured screenshot before returning an answer.".into();
        }
        if repeated && !explicit_shots && !crate::screenshot::disabled() {
            if let Ok(shot) = crate::screenshot::capture(&surface).await {
                pending.lock().await.push(shot);
            }
        }
        r.deopts += 1;
        let shown = vars
            .iter()
            .map(|(k, v)| format!("{k} = {}", truncate(v, 6000)))
            .collect::<Vec<_>>()
            .join("\n");
        let feedback = format!("DEOPT at step {}: {}\nValues read:\n{shown}\nBRIEF:\n{}\nGOAL: {goal}\nWrite a program for the remaining work. Keep requirement IDs and prove them with fresh reads or passing guards. Continue in the same tab.", outcome.step, evidence_reason(&outcome.reason, &exec.evidence_brief()), brief_diff(&previous_brief, &outcome.brief));
        previous_brief = outcome.brief;
        messages.extend(tool_result(&reply.content, Some(&tool_id), &feedback));
        attach_pending(
            &pending,
            &mut messages,
            &mut r,
            reply.content.is_object(),
            verbose,
        )
        .await;
    }
    tabs.close_all().await;
    if !r.success && r.error.is_none() {
        r.error = Some("Model call limit reached. Inspect a snapshot and continue with program, or increase --max-calls.".into());
    }
    if r.success && r.model_calls == 1 && r.deopts == 0 {
        if let (Some(registry), Some(proof)) = (registry, exec.proof_summary()) {
            let _ = registry.store(goal, &r.programs[0], proof);
        }
    }
    r.url = surface.url().await?;
    r.wall_s = start.elapsed().as_secs_f64();
    Ok(r)
}
async fn attach_pending(
    pending: &crate::screenshot::Pending,
    messages: &mut Vec<Value>,
    r: &mut RunResult,
    openai: bool,
    verbose: bool,
) {
    let mut shots = pending.lock().await;
    if crate::screenshot::disabled() {
        shots.clear();
    }
    for shot in shots.drain(..) {
        r.screenshots += 1;
        messages.push(webjit_model::screenshot_message(
            &shot.data, &shot.url, openai,
        ));
        if verbose {
            eprintln!(
                "[screenshot] re-entry: 1 image block ({} bytes)",
                shot.bytes.len()
            );
        }
    }
}

/// Keep small briefs intact; larger re-entries retain metadata and changed lines.
fn brief_diff(previous: &str, current: &str) -> String {
    if current.chars().count() <= 3000 {
        return current.to_string();
    }
    let old: std::collections::HashSet<_> = previous.lines().collect();
    let changed: Vec<_> = current
        .lines()
        .filter(|line| {
            line.starts_with("url ")
                || line.starts_with("title ")
                || line.starts_with("BLOCKED:")
                || line.starts_with("structure:")
                || !old.contains(line)
        })
        .collect();
    let now: std::collections::HashSet<_> = current.lines().collect();
    let removed = previous
        .lines()
        .filter(|line| !now.contains(line))
        .map(|line| format!("- {line}"))
        .collect::<Vec<_>>()
        .join("\n");
    let diff = format!(
        "(brief diff: unchanged lines omitted; - lines no longer apply)\n{removed}\n{}",
        changed.join("\n")
    );
    if diff.len() < current.len() {
        diff
    } else {
        current.to_string()
    }
}

fn invalid_answer(goal: &str, answer: &str) -> bool {
    let words = answer.split_whitespace().count();
    let goal = goal.to_lowercase();
    raw_page_dump(answer)
        || words <= 1
        || (words < 4
            && !answer.chars().any(|c| c.is_ascii_digit())
            && [
                "list", "price", "count", "result", "find", "cheapest", "how many", "show",
            ]
            .iter()
            .any(|w| goal.contains(w)))
}

fn raw_page_dump(answer: &str) -> bool {
    let lines: Vec<_> = answer
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .collect();
    let roles = lines
        .iter()
        .filter(|line| {
            let mut line = **line;
            if let Some((prefix, rest)) = line.split_once(' ') {
                if prefix
                    .strip_prefix('e')
                    .is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
                {
                    line = rest.trim_start();
                }
            }
            let Some((role, rest)) = line.split_once(' ') else {
                return false;
            };
            role.bytes().all(|b| b.is_ascii_lowercase())
                && (rest.starts_with('"') || rest.starts_with(':'))
        })
        .count();
    let controls: usize = ["checkbox ", "button ", "textbox ", "radio "]
        .iter()
        .map(|role| answer.matches(&format!("{role}\"")).count())
        .sum();
    (!lines.is_empty() && (roles * 2 > lines.len() || controls >= 3))
        || (answer.chars().count() > 1500 && !answer.contains(['.', '!', '?', '。', '！', '？']))
}

fn truncate(s: &str, n: usize) -> String {
    if s.chars().count() <= n {
        s.to_string()
    } else {
        s.chars().take(n).collect::<String>() + "…"
    }
}

fn evidence_reason(reason: &str, evidence: &str) -> String {
    if evidence.is_empty() {
        reason.to_string()
    } else {
        format!("{reason}\n{evidence}\nContinue in the same tab and state. Read values above remain available; proof citations need reads or passing guards in this run.")
    }
}

// Only a completed program can supply an executed answer.
fn returned_answer(
    reply: &webjit_model::Reply,
    outcome: &webjit_program::Outcome,
) -> Option<String> {
    (reply.program.is_some() && outcome.status == Status::Done).then(|| outcome.answer.clone())
}

pub fn blocked(brief: &str) -> Option<String> {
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
    use serde_json::json;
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

    #[test]
    fn evidence_deopt_message_retains_unproven_requirements() {
        let text = evidence_reason("Unproven requirements:\nr2: California", "Requirements (retain these IDs):\n  r1: title\n  r2: California\nPassed guards this run:\n  g1: expect text title");
        assert!(text.contains("Unproven requirements:\nr2: California"));
        assert!(text.contains("r1: title"));
        assert!(text.contains("same tab and state"));
        assert!(text.contains("proof citations need reads or passing guards in this run"));
        assert_eq!(evidence_reason("ordinary failure", ""), "ordinary failure");
    }

    #[test]
    fn rejects_labels_and_filter_dumps() {
        assert!(invalid_answer(
            "List blue polyester evening bags under $100",
            "Handbag Style"
        ));
        assert!(invalid_answer(
            "Find the cheapest used 8-cylinder BMW",
            "BMW"
        ));
        assert!(!invalid_answer("Count results", "14 items"));
        assert!(!invalid_answer(
            "Find the cheapest BMW",
            "The cheapest is a 2012 BMW 650i at $27,900."
        ));
        assert!(raw_page_dump("Skip to Listings 75 results Clear all filters\nbutton \"New/Used\" checkbox \"Used\" checkbox \"BMW\"\nCarson can help you find your car."));
        assert!(raw_page_dump(
            "button \"Price\"\nbutton \"Mileage\"\ncheckbox \"8 cylinders\""
        ));
    }

    #[test]
    fn reject_judged_page_dumps() {
        let examples: Vec<Value> =
            serde_json::from_str(include_str!("dump_examples.json")).unwrap();
        for example in examples {
            assert!(
                raw_page_dump(example["answer"].as_str().unwrap()),
                "{}",
                example["task"]
            );
        }
        assert!(raw_page_dump("e12 button \"Submit\"\ne13 link \"Docs\""));
        assert!(raw_page_dump(&"unpunctuated page text ".repeat(100)));
        assert!(!raw_page_dump(
            "The Help page is under Community. Open the Community Guidelines link."
        ));
        assert!(!raw_page_dump(
            "Found two products:\n- Shoe A ($90)\n- Shoe B ($100)"
        ));
    }

    #[test]
    fn compact_briefs_and_diffs() {
        assert_eq!(brief_diff("old", "title new"), "title new");
        let common = "e12 link \"Unchanged\"\n".repeat(200);
        let diff = brief_diff(
            &common,
            &format!("BLOCKED: forbidden\n{common}e13 button \"New\""),
        );
        assert!(diff.contains("BLOCKED: forbidden"));
        assert!(diff.contains("e13 button"));
        assert!(!diff.contains("e12 link"));
        let diff = brief_diff(&format!("{common}e14 button \"Old\""), &common);
        assert!(diff.contains("- e14 button \"Old\""));
    }

    #[test]
    fn program_return_excludes_assistant_prose() {
        // Exercise the selection used by the run loop, including empty returns.
        let mut outcome: webjit_program::Outcome = serde_json::from_value(json!({
            "status": "done", "answer": "Option 1", "step": 0, "reason": "",
            "vars": {}, "brief": "", "env_ms": 0, "observations": 0, "parallel_segments": 0
        }))
        .unwrap();
        let mut reply = webjit_model::Reply {
            content: json!([]),
            text: "I'll help you select an option.".into(),
            program: Some(("tool".into(), "return Option 1".into())),
            usage: Default::default(),
            model: "test".into(),
        };
        for answer in [
            "Option 1",
            "",
            "A long return that must also remain exactly as the program wrote it.",
        ] {
            outcome.answer = answer.into();
            assert_eq!(returned_answer(&reply, &outcome).as_deref(), Some(answer));
        }
        outcome.status = Status::Deopt;
        assert_eq!(returned_answer(&reply, &outcome), None);
        outcome.status = Status::Done;
        reply.program = None;
        assert_eq!(returned_answer(&reply, &outcome), None);
    }
}

async fn warm_attempt(goal: &str, session: &str, cdp: &str) -> RunResult {
    let mut r = RunResult::default();
    if !webjit_core::jit_enabled() {
        r.warm_reason = Some("disabled by WEBJIT_JIT=0".into());
        return r;
    }
    if let Some(reason) = crate::jit::unavailable() {
        r.warm_reason = Some(reason);
        return r;
    }
    let Some(url) = find_url(goal) else {
        r.warm_reason = Some("goal has no site URL".into());
        return r;
    };
    if webjit_program::sdk::Sdk::from_user_dir(&url)
        .ok()
        .flatten()
        .is_none()
    {
        r.warm_reason = Some("no compiled site API in atlas".into());
        return r;
    }
    r.warm_attempted = true;
    let result = async {
        let audit = crate::jit::run_dir()?.join("warm");
        let args = vec![
            "answer".into(),
            "--goal".into(),
            goal.into(),
            "--site".into(),
            url,
            "--session".into(),
            session.into(),
            "--cdp".into(),
            cdp.into(),
            "--timeout".into(),
            "19.5".into(),
            "--binary".into(),
            std::env::current_exe()?.to_string_lossy().into_owned(),
            "--atlas".into(),
            webjit_core::atlas_dir().to_string_lossy().into_owned(),
            "--audit".into(),
            audit.to_string_lossy().into_owned(),
        ];
        let value = crate::jit::step(&args, 30).await?;
        anyhow::ensure!(
            value["accepted"] == true
                && value["p"].as_f64().unwrap_or(0.) >= 0.9
                && value["best_candidate"].is_object(),
            "candidate abstained: {}",
            value["error"].as_str().unwrap_or("insufficient live rows")
        );
        r.model_calls += 1;
        let value = crate::jit::step(
            &[
                "phrase".into(),
                "--input".into(),
                audit.join("result.json").to_string_lossy().into_owned(),
                "--timeout".into(),
                "30".into(),
            ],
            35,
        )
        .await?;
        anyhow::ensure!(
            value["accepted"] == true && value["answer"].as_str().is_some_and(|s| !s.is_empty()),
            "phrasing did not complete"
        );
        r.answer = value["answer"].as_str().unwrap().into();
        r.sdk_events = value["calls"].as_array().cloned().unwrap_or_default();
        r.success = true;
        r.warm_accepted = true;
        Ok::<_, anyhow::Error>(())
    }
    .await;
    if let Err(e) = result {
        r.warm_reason = Some(e.to_string());
    }
    r
}
