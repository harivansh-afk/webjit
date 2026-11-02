//! Program mode: brief, one model call, execute; re-enter only on deopt.

use std::collections::HashMap;
use std::sync::Arc;
use std::time::Instant;

use anyhow::{Context, Result};
use bdu_cdp::Browser;
use bdu_core::Surface;
use bdu_model::{Client, StreamEvent};
use bdu_program::{parse, Executor, Status};
use serde::Serialize;
use serde_json::{json, Value};
use tokio::sync::Mutex;

use crate::profile::span;
use crate::surface::{ChromeSurface, ChromeTabs};

#[derive(Serialize, Default)]
pub struct RunResult {
    pub effects: Vec<bdu_program::StepEffect>,
    pub success: bool,
    pub blocked: bool,
    pub blocked_text: Option<String>,
    pub answer: String,
    pub model_calls: u32,
    pub wall_s: f64,
    pub env_ms: u64,
    pub model_ms: u64,
    pub overlap_ms: u64,
    /// True when the answer came from a stored program with no model call.
    pub replayed: bool,
    /// Registry file the run replayed from or compiled into.
    pub registry_path: Option<String>,
    pub input_tokens: u64,
    pub output_tokens: u64,
    pub parallel_segments: u32,
    pub models: Vec<String>,
    pub programs: Vec<String>,
    pub languages: Vec<String>,
    pub deopts: Vec<Value>,
    pub self_check: SelfCheck,
    pub screenshots: u32,
    pub stalls: u32,
}

#[derive(Serialize, Default)]
pub struct SelfCheck {
    pub passes: u32,
    pub fails: u32,
    pub last_missing: String,
    pub model_ms: u64,
    pub input_tokens: u64,
    pub output_tokens: u64,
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
    let exec = Executor::new(surface as Arc<dyn Surface>).with_tabs(tabs.clone(), 6);
    (exec, tabs)
}

/// Execute a program text with no model. The answer is the program's return.
pub async fn execute(
    browser: Arc<Browser>,
    surface: Arc<ChromeSurface>,
    src: &str,
    language: &str,
) -> Result<RunResult> {
    let start = Instant::now();
    let (mut exec, tabs) = executor(browser, surface);
    let outcome = if language == "py" {
        exec.run_python(src).await
    } else {
        let program = parse(src).map_err(|e| anyhow::anyhow!("{e}"))?;
        exec.run(&program, HashMap::new()).await
    };
    tabs.close_all().await;
    Ok(RunResult {
        success: outcome.status == Status::Done,
        answer: if outcome.status == Status::Done {
            outcome.answer
        } else {
            format!(
                "DEOPT at step {}: {}\n{}",
                outcome.step, outcome.reason, outcome.brief
            )
        },
        wall_s: start.elapsed().as_secs_f64(),
        effects: outcome.effects,
        env_ms: outcome.env_ms,
        parallel_segments: outcome.parallel_segments,
        programs: vec![src.to_string()],
        languages: vec![language.to_string()],
        ..Default::default()
    })
}

pub async fn run(
    browser: Arc<Browser>,
    surface: Arc<ChromeSurface>,
    goal: &str,
    max_calls: usize,
    verbose: bool,
) -> Result<RunResult> {
    let start = Instant::now();
    let registry = if std::env::var("BDU_NO_REGISTRY").is_ok() {
        None
    } else {
        Some(bdu_registry::Registry::open(
            bdu_registry::Registry::default_root(),
        ))
    };
    // Replay first: a goal seen before runs its compiled program with no model call.
    if let Some(bound) = registry.as_ref().and_then(|r| r.find(goal)) {
        let _s = span("replay");
        if let Some(url) = find_url(goal) {
            surface.navigate(&url).await.context("navigate")?;
            surface.settle().await?;
        }
        let replay = if bound.capability.language == "py" {
            Ok(None)
        } else {
            parse(&bound.program).map(Some)
        };
        match replay {
            Ok(program) => {
                let (mut exec, tabs) = executor(browser.clone(), surface.clone());
                let outcome = if let Some(program) = program {
                    exec.run(&program, HashMap::new()).await
                } else {
                    exec.run_python(&bound.program).await
                };
                tabs.close_all().await;
                let reg = registry.as_ref().unwrap();
                let replay_brief = surface.brief(1500).await?;
                if outcome.status == Status::Done
                    && !raw_page_dump(&outcome.answer)
                    && block_header(&replay_brief).is_none()
                {
                    reg.record(&bound.path, true);
                    if verbose {
                        eprintln!("[replay] {} with {:?}", bound.path.display(), bound.args);
                    }
                    return Ok(RunResult {
                        success: true,
                        answer: outcome.answer,
                        wall_s: start.elapsed().as_secs_f64(),
                        effects: outcome.effects,
                        env_ms: outcome.env_ms,
                        parallel_segments: outcome.parallel_segments,
                        programs: vec![bound.program.clone()],
                        languages: vec![bound.capability.language.clone()],
                        replayed: true,
                        registry_path: Some(bound.path.display().to_string()),
                        ..Default::default()
                    });
                }
                reg.record(&bound.path, false);
                if verbose {
                    eprintln!(
                        "[replay] diverged at step {}: {}",
                        outcome.step, outcome.reason
                    );
                }
            }
            Err(e) => {
                if verbose {
                    eprintln!("[replay] stored program does not parse: {e}");
                }
            }
        }
    }
    let language = bdu_model::language();
    let client = Arc::new(Client::from_env()?);
    if let Some(url) = find_url(goal) {
        let _s = span("first navigate");
        surface.navigate(&url).await.context("navigate")?;
        surface.settle().await?;
    }
    let brief = {
        let _s = span("brief");
        surface.brief(1500).await?
    };
    let (mut exec, tabs) = executor(browser, surface.clone());
    if verbose {
        exec = exec.with_progress(move |step, stmt| {
            eprintln!("[{} ms] step {step}: {stmt:?}", start.elapsed().as_millis())
        });
    }
    let mut previous_env_ms = 0;
    let mut previous_segments = 0;
    let mut messages: Vec<Value> =
        vec![json!({"role": "user", "content": format!("GOAL: {goal}\n\nBRIEF:\n{brief}")})];
    let mut r = RunResult {
        blocked: brief.starts_with("BLOCKED:"),
        blocked_text: block_header(&brief),
        ..Default::default()
    };
    let mut previous_brief = brief;
    let mut vars: HashMap<String, String> = HashMap::new();
    let mut program_calls = 0;
    let mut pending_repair = false;
    let mut stalls = StallDetector::default();
    let mut last_failure = None;
    while program_calls < max_calls || pending_repair {
        pending_repair = false;
        program_calls += 1;
        let model = client.model.clone();
        let phase_start = Instant::now();
        let (tx, rx) = tokio::sync::mpsc::channel(64);
        let (line_tx, mut line_rx) = tokio::sync::mpsc::unbounded_channel();
        let model_client = client.clone();
        let call_model = model.clone();
        let call_messages = messages.clone();
        let generation = tokio::spawn(async move {
            let reply = model_client
                .call_stream(&call_model, &call_messages, |event| {
                    let _ = line_tx.send(event);
                })
                .await;
            let model_ms = phase_start.elapsed().as_millis() as u64;
            if verbose {
                eprintln!(
                    "[{} ms] model complete ({model_ms} ms)",
                    start.elapsed().as_millis()
                );
            }
            drop(line_tx);
            (reply, model_ms)
        });
        let (lang_tx, lang_rx) = tokio::sync::oneshot::channel();
        let forward = async move {
            let mut lang_tx = Some(lang_tx);
            let mut buffered = Vec::new();
            let mut selected = language.to_string();
            while let Some(event) = line_rx.recv().await {
                match event {
                    StreamEvent::Language(tag) if lang_tx.is_some() => {
                        selected = tag;
                        let _ = lang_tx.take().unwrap().send(selected.clone());
                        for line in buffered.drain(..) {
                            let _ = tx.send(line).await;
                        }
                    }
                    StreamEvent::Line(line) => {
                        if lang_tx.is_some() {
                            buffered.push(line);
                        } else if tx.send(line).await.is_err() {
                            break;
                        }
                    }
                    _ => {}
                }
            }
            // Older tool clients omitted the tag; retain the prompt-selected default.
            if let Some(lang_tx) = lang_tx {
                let _ = lang_tx.send(selected.clone());
                for line in buffered {
                    if tx.send(line).await.is_err() {
                        break;
                    }
                }
            }
            selected
        };
        let execute = async {
            let tag = lang_rx.await.unwrap_or_else(|_| language.to_string());
            if tag == "py" {
                exec.run_python_stream(rx).await
            } else if tag == "dsl" {
                exec.run_stream(rx, vars.clone()).await
            } else {
                exec.run_python("raise ValueError('language must be dsl or py')")
                    .await
            }
        };
        let (generated, mut outcome, executed_language) =
            tokio::join!(generation, execute, forward);
        let generated = generated
            .map_err(anyhow::Error::from)
            .and_then(|(reply, ms)| reply.map(|r| (r, ms)));
        let (reply, model_ms) = match generated {
            Ok(value) => value,
            Err(e) => {
                tabs.close_all().await;
                return Err(e);
            }
        };
        r.effects = outcome.effects.clone();
        let env_ms = outcome.env_ms.saturating_sub(previous_env_ms);
        previous_env_ms = outcome.env_ms;
        r.model_ms += model_ms;
        r.env_ms += env_ms;
        r.overlap_ms +=
            (model_ms + env_ms).saturating_sub(phase_start.elapsed().as_millis() as u64);
        r.parallel_segments += outcome.parallel_segments.saturating_sub(previous_segments);
        previous_segments = outcome.parallel_segments;
        r.model_calls += 1;
        r.models.push(model.clone());
        r.input_tokens += reply.usage.input_tokens
            + reply.usage.cache_read_input_tokens
            + reply.usage.cache_creation_input_tokens;
        r.output_tokens += reply.usage.output_tokens;
        messages.push(json!({"role": "assistant", "content": reply.content}));
        let Some((tool_id, src)) = reply.program.clone() else {
            r.deopts
                .push(json!({"call": r.model_calls, "reason": "missing run_program"}));
            messages.push(tool_feedback(&reply.content, None, "Continue with exactly one run_program call. Explore the next page state or return an answer supported by values read."));
            continue;
        };
        r.programs.push(src.clone());
        r.languages.push(executed_language.clone());
        vars = outcome.vars.clone();
        // Also inspect successful programs: a navigate/read/return may hit a block
        // without producing an executor deopt.
        if outcome.brief.is_empty() {
            outcome.brief = surface.brief(1500).await?;
        }
        let newly_blocked = block_header(&outcome.brief).is_some() && !r.blocked;
        if let Some(text) = block_header(&outcome.brief) {
            r.blocked = true;
            r.blocked_text = Some(text);
        }
        let mut check_failed = false;
        let stalled = stalls.observe(&outcome.brief);
        if stalled {
            r.stalls += 1;
        }
        if let Some(answer) = returned_answer(&reply, &outcome) {
            if !raw_page_dump(&answer) && !newly_blocked {
                if std::env::var("BDU_NO_SELF_CHECK").as_deref() != Ok("1")
                    && r.self_check.passes + r.self_check.fails < 2
                {
                    let check_start = Instant::now();
                    let checked = client
                        .check(goal, &outcome.brief, &r.programs, &answer)
                        .await;
                    let ms = check_start.elapsed().as_millis() as u64;
                    r.model_ms += ms;
                    r.self_check.model_ms += ms;
                    r.model_calls += 1;
                    r.models.push(model.clone());
                    let (check, usage) = match checked {
                        Ok(value) => value,
                        Err(e) => {
                            tabs.close_all().await;
                            return Err(e);
                        }
                    };
                    let input = usage.input_tokens
                        + usage.cache_read_input_tokens
                        + usage.cache_creation_input_tokens;
                    r.input_tokens += input;
                    r.output_tokens += usage.output_tokens;
                    r.self_check.input_tokens += input;
                    r.self_check.output_tokens += usage.output_tokens;
                    if check.satisfied {
                        r.self_check.passes += 1;
                    } else {
                        r.self_check.fails += 1;
                        r.self_check.last_missing = check.missing.clone();
                        outcome.reason = format!("SELF-CHECK FAILED: {}. Continue the task; do not return until this is established.", check.missing);
                        check_failed = true;
                        pending_repair = true;
                    }
                }
                if !check_failed {
                    r.success = true;
                    r.answer = answer;
                    break;
                }
            } else {
                outcome.reason = if newly_blocked {
                    "The site blocked access. Read the BLOCKED header and return a short explanation; do not claim the task succeeded."
                } else {
                    "The return was a raw page dump, not an answer. Answer the GOAL in sentences; use read values but write the answer yourself."
                }.into();
            }
        }
        let failure = failure_key(&outcome.reason);
        let repeated_failure = failure.is_some() && failure == last_failure;
        last_failure = failure;
        let screenshot = if (check_failed || repeated_failure)
            && std::env::var("BDU_NO_SCREENSHOT").as_deref() != Ok("1")
        {
            let capture_start = Instant::now();
            let captured = viewport_screenshot(&surface).await;
            r.env_ms += capture_start.elapsed().as_millis() as u64;
            match captured {
                Ok(block) => {
                    r.screenshots += 1;
                    Some(block)
                }
                Err(e) => {
                    if verbose {
                        eprintln!("[screenshot] {e}");
                    }
                    None
                }
            }
        } else {
            None
        };
        r.deopts
            .push(json!({"call": r.model_calls, "step": outcome.step, "reason": outcome.reason}));
        let shown = if vars.is_empty() {
            "  (none)".to_string()
        } else {
            vars.iter()
                .map(|(k, v)| format!("  {k} = {}", truncate(v, 6_000)))
                .collect::<Vec<_>>()
                .join("\n")
        };
        let failed_op = parse(&src)
            .ok()
            .and_then(|p| p.steps.get(outcome.step).map(|s| s.op()))
            .unwrap_or("end");
        // Restate the goal: a re-entry that forgets it returns "done" instead of the answer.
        let ask = if language == "py" {
            "Write a short Python program for the remaining work. End without done() to explore; call done(answer) only once the values answer the goal. Previous Python variables are not retained."
        } else {
            "Write a short program for the remaining work. End without return to explore; return only once the values answer the goal."
        };
        let next_brief = brief_diff(&previous_brief, &outcome.brief);
        previous_brief = outcome.brief.clone();
        let answer_hint = if language == "dsl" {
            "The text after `return` is the answer the user sees; it must answer the GOAL in full. Never return a bare \"done\"."
        } else {
            "The argument to done() is the answer the user sees; answer the GOAL in full."
        };
        let mut feedback = tool_feedback(
            &reply.content,
            Some(&tool_id),
            &format!(
                "DEOPT at step {} ({failed_op}): {}\n\nValues read so far:\n{shown}\n\nBRIEF now:\n{}\n\n\
                 GOAL (unchanged): {goal}\n{ask} {answer_hint}",
                outcome.step, outcome.reason, next_brief
            ),
        );
        if stalled {
            append_feedback(
                &mut feedback,
                json!({"type":"text", "text":"The page has not changed for 3 programs. Try a different approach: scroll (`scroll 1200`), open a menu, use the site search, or state what blocks you and return."}),
            );
        }
        if let Some(image) = screenshot {
            append_feedback(
                &mut feedback,
                json!({"type":"text", "text":SCREENSHOT_HINT}),
            );
            append_feedback(&mut feedback, image);
        }
        messages.push(feedback);
    }
    tabs.close_all().await;
    r.wall_s = start.elapsed().as_secs_f64();
    // Compile: only a single program that succeeded first time is a trustworthy capability.
    if r.success && !r.blocked && r.programs.len() == 1 && r.deopts.is_empty() {
        if let Some(reg) = registry.as_ref() {
            let language = r.languages[0].as_str();
            let stored = if language == "py" {
                r.programs[0].clone()
            } else {
                parse(&r.programs[0])
                    .map(|p| bdu_program::unparse(&exec.canonical_program(&p)))
                    .unwrap_or_else(|_| r.programs[0].clone())
            };
            match reg.store_language(goal, &stored, language) {
                Ok(path) => r.registry_path = Some(path.display().to_string()),
                Err(e) => {
                    if verbose {
                        eprintln!("[registry] not stored: {e}");
                    }
                }
            }
        }
    }
    Ok(r)
}

const SCREENSHOT_HINT: &str = "SCREENSHOT attached: use it to find controls the brief does not name (custom dropdowns, sliders, icons); act on them with `click` by nearest named element or by ref from the brief.";

fn append_feedback(message: &mut Value, block: Value) {
    message["content"]
        .as_array_mut()
        .expect("tool feedback blocks")
        .push(block);
}

fn screenshot_block(data: &str) -> Value {
    json!({"type":"image", "source":{"type":"base64", "media_type":"image/jpeg", "data":data}})
}

fn screenshot_params(x: f64, y: f64, width: f64, height: f64, density: f64) -> Value {
    json!({"format":"jpeg", "quality":60, "captureBeyondViewport":false,
        "clip":{"x":x,"y":y,"width":width,"height":height,"scale":(1280.0 / (width * density)).min(1.0)}})
}

async fn viewport_screenshot(surface: &ChromeSurface) -> Result<Value> {
    let metrics = surface.page.cmd("Page.getLayoutMetrics", json!({})).await?;
    let viewport = &metrics["cssVisualViewport"];
    let width = viewport["clientWidth"].as_f64().context("viewport width")?;
    let height = viewport["clientHeight"]
        .as_f64()
        .context("viewport height")?;
    let density = surface
        .page
        .eval("window.devicePixelRatio")
        .await?
        .as_f64()
        .filter(|v| v.is_finite() && *v > 0.0)
        .unwrap_or(1.0);
    let image = surface
        .page
        .cmd(
            "Page.captureScreenshot",
            screenshot_params(
                viewport["pageX"].as_f64().unwrap_or(0.0),
                viewport["pageY"].as_f64().unwrap_or(0.0),
                width,
                height,
                density,
            ),
        )
        .await?;
    Ok(screenshot_block(
        image["data"].as_str().context("screenshot data")?,
    ))
}

// Compare the actual compact brief, including its URL, rather than a diff.
#[derive(Default)]
struct StallDetector {
    previous: Option<String>,
    consecutive: u32,
}
impl StallDetector {
    fn observe(&mut self, brief: &str) -> bool {
        if self.previous.as_deref() == Some(brief) {
            self.consecutive += 1;
        } else {
            self.previous = Some(brief.to_owned());
            self.consecutive = 1;
        }
        if self.consecutive == 3 {
            self.consecutive = 0;
            true
        } else {
            false
        }
    }
}

fn failure_key(reason: &str) -> Option<String> {
    // Candidate hints can change while the missing target remains the same.
    let reason = reason.split(';').next().unwrap_or(reason);
    (reason.contains("expect failed")
        || reason.contains("no element matches")
        || reason.contains("guard failed")
        || reason.starts_with("LookupError:"))
    .then(|| reason.to_owned())
}

fn block_header(brief: &str) -> Option<String> {
    brief
        .lines()
        .find_map(|line| line.strip_prefix("BLOCKED: ").map(str::to_owned))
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
    (!lines.is_empty() && roles * 2 > lines.len())
        || (answer.chars().count() > 1500 && !answer.contains(['.', '!', '?', '。', '！', '？']))
}

/// Anthropic requires a result for every tool_use, even when only the first
/// program is streamed/executed. Explicitly reject additional programs.
fn tool_feedback(content: &Value, executed: Option<&str>, feedback: &str) -> Value {
    let results: Vec<_> = content.as_array().into_iter().flatten()
        .filter(|block| block["type"] == "tool_use")
        .map(|block| {
            let id = block["id"].as_str().unwrap_or_default();
            let message = if executed.is_none() || executed == Some(id) {
                feedback
            } else {
                "This additional tool call was NOT executed. Send exactly one short run_program call per response."
            };
            json!({"type": "tool_result", "tool_use_id": id, "content": message})
        }).collect();
    if results.is_empty() {
        json!({"role": "user", "content": feedback})
    } else {
        json!({"role": "user", "content": results})
    }
}

fn truncate(s: &str, n: usize) -> String {
    if s.chars().count() <= n {
        s.to_string()
    } else {
        s.chars().take(n).collect::<String>() + "…"
    }
}

// Only a completed program can supply an executed answer.
fn returned_answer(reply: &bdu_model::Reply, outcome: &bdu_program::Outcome) -> Option<String> {
    (reply.program.is_some() && outcome.status == Status::Done).then(|| outcome.answer.clone())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn screenshot_blocks_and_viewport_scaling() {
        let block = screenshot_block("/9j/example");
        assert_eq!(block["source"]["media_type"], "image/jpeg");
        assert_eq!(block["source"]["type"], "base64");
        assert_eq!(block["source"]["data"], "/9j/example");
        let params = screenshot_params(10.0, 900.0, 2560.0, 1440.0, 1.0);
        assert_eq!(params["clip"]["scale"], 0.5);
        assert_eq!(params["clip"]["y"], 900.0);
        assert_eq!(
            screenshot_params(0.0, 0.0, 800.0, 600.0, 1.0)["clip"]["scale"],
            1.0
        );
        let mut feedback =
            tool_feedback(&json!([{"type":"tool_use","id":"a"}]), Some("a"), "brief");
        append_feedback(&mut feedback, block.clone());
        assert_eq!(feedback["content"][1], block);
        assert_eq!(feedback["content"][0]["tool_use_id"], "a");
    }

    #[test]
    fn stalls_require_three_identical_program_observations() {
        let mut detector = StallDetector::default();
        assert!(!detector.observe("url a\nbutton A"));
        assert!(!detector.observe("url a\nbutton A"));
        assert!(detector.observe("url a\nbutton A"));
        assert!(!detector.observe("url b\nbutton A"));
        assert!(!detector.observe("url b\nbutton B"));
        assert!(!detector.observe("url b\nbutton B"));
        assert!(detector.observe("url b\nbutton B"));
        assert_eq!(
            failure_key("no element matches button X; candidates: Y"),
            failure_key("no element matches button X; candidates: Z")
        );
        assert_ne!(
            failure_key("expect failed: text X absent"),
            failure_key("expect failed: text Y absent")
        );
        assert!(failure_key("program ended without return").is_none());
    }

    #[test]
    fn acknowledge_every_tool_call_without_replaying_extra_programs() {
        let content = json!([
            {"type": "tool_use", "id": "first", "name": "run_program"},
            {"type": "tool_use", "id": "second", "name": "run_program"}
        ]);
        let feedback = tool_feedback(&content, Some("first"), "Exploration ended");
        let results = feedback["content"].as_array().unwrap();
        assert_eq!(results.len(), 2);
        assert_eq!(results[0]["tool_use_id"], "first");
        assert_eq!(results[0]["content"], "Exploration ended");
        assert_eq!(results[1]["tool_use_id"], "second");
        assert!(results[1]["content"]
            .as_str()
            .unwrap()
            .contains("NOT executed"));
        assert_eq!(
            tool_feedback(&json!([]), None, "Use the tool")["content"],
            "Use the tool"
        );
        assert_eq!(
            tool_feedback(&content, None, "Invalid program")["content"][1]["tool_use_id"],
            "second"
        );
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
        let mut outcome: bdu_program::Outcome = serde_json::from_value(json!({
            "status": "done", "answer": "Option 1", "step": 0, "reason": "",
            "vars": {}, "brief": "", "env_ms": 0, "observations": 0, "parallel_segments": 0
        }))
        .unwrap();
        let mut reply = bdu_model::Reply {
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
