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
                if outcome.status == Status::Done {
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
    let mut r = RunResult::default();
    let mut vars: HashMap<String, String> = HashMap::new();
    let mut formatting = false;
    let mut nudged = false;
    while (r.model_calls as usize) < max_calls {
        let model = if formatting {
            client.fast_model.clone()
        } else {
            client.model.clone()
        };
        let phase_start = Instant::now();
        let (tx, rx) = tokio::sync::mpsc::channel(64);
        let (line_tx, mut line_rx) = tokio::sync::mpsc::unbounded_channel();
        let model_client = client.clone();
        let call_model = model.clone();
        let call_messages = messages.clone();
        let generation = tokio::spawn(async move {
            let reply = if formatting {
                let reply = model_client.call(&call_model, &call_messages).await;
                if let Ok(reply) = &reply {
                    if let Some((_, src)) = &reply.program {
                        let tag = reply
                            .content
                            .as_array()
                            .into_iter()
                            .flatten()
                            .find(|b| b["type"] == "tool_use" && b["name"] == "run_program")
                            .and_then(|b| b["input"]["language"].as_str())
                            .unwrap_or(language);
                        let _ = line_tx.send(StreamEvent::Language(tag.into()));
                        for line in src.lines() {
                            let _ = line_tx.send(StreamEvent::Line(line.into()));
                        }
                    }
                }
                reply
            } else {
                model_client
                    .call_stream(&call_model, &call_messages, |event| {
                        let _ = line_tx.send(event);
                    })
                    .await
            };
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
        let (generated, outcome, executed_language) = tokio::join!(generation, execute, forward);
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
            if !nudged {
                nudged = true;
                messages
                    .push(json!({"role": "user", "content": "Respond with the run_program tool."}));
                continue;
            }
            r.answer = reply.text;
            break;
        };
        r.programs.push(src.clone());
        r.languages.push(executed_language.clone());
        vars = outcome.vars.clone();
        if let Some(answer) = returned_answer(&reply, &outcome) {
            r.success = true;
            r.answer = answer;
            break;
        }
        let ended = outcome.reason.starts_with("program ended without return");
        formatting = executed_language == "dsl" && ended && !vars.is_empty();
        r.deopts
            .push(json!({"call": r.model_calls, "step": outcome.step, "reason": outcome.reason}));
        let shown = if vars.is_empty() {
            "  (none)".to_string()
        } else {
            vars.iter()
                .map(|(k, v)| format!("  {k} = {}", truncate(v, 12_000)))
                .collect::<Vec<_>>()
                .join("\n")
        };
        let failed_op = parse(&src)
            .ok()
            .and_then(|p| p.steps.get(outcome.step).map(|s| s.op()))
            .unwrap_or("end");
        // Restate the goal: a re-entry that forgets it returns "done" instead of the answer.
        let ask = if language == "py" {
            "Write a Python program for the remaining work. End with done(answer), including the full answer. Variables from the previous program are not retained; use the read values above."
        } else if formatting {
            "All reads are done. Answer now with a one-statement program: `return` followed by the \
             final answer text written out in full for the user (no {var} placeholders)."
        } else {
            "Write a program for the remaining work."
        };
        let answer_hint = if language == "dsl" {
            "The text after `return` is the answer the user sees; it must answer the GOAL in full. Never return a bare \"done\"."
        } else {
            "The argument to done() is the answer the user sees; answer the GOAL in full."
        };
        messages.push(tool_result(
            &tool_id,
            &format!(
                "DEOPT at step {} ({failed_op}): {}\n\nValues read so far:\n{shown}\n\nBRIEF now:\n{}\n\n\
                 GOAL (unchanged): {goal}\n{ask} {answer_hint}",
                outcome.step, outcome.reason, outcome.brief
            ),
        ));
    }
    tabs.close_all().await;
    r.wall_s = start.elapsed().as_secs_f64();
    // Compile: only a single program that succeeded first time is a trustworthy capability.
    if r.success && r.programs.len() == 1 && r.deopts.is_empty() {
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

fn tool_result(id: &str, content: &str) -> Value {
    json!({"role": "user", "content": [{"type": "tool_result", "tool_use_id": id, "content": content}]})
}

fn truncate(s: &str, n: usize) -> String {
    if s.chars().count() <= n {
        s.to_string()
    } else {
        s.chars().take(n).collect::<String>() + "…"
    }
}

// Only a completed program can supply an executed answer. Assistant prose belongs
// exclusively to the no-program branch, after its nudge.
fn returned_answer(reply: &bdu_model::Reply, outcome: &bdu_program::Outcome) -> Option<String> {
    (reply.program.is_some() && outcome.status == Status::Done).then(|| outcome.answer.clone())
}

#[cfg(test)]
mod tests {
    use super::*;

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
