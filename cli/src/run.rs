//! Program mode: brief, one model call, execute; re-enter only on deopt.

use std::collections::HashMap;
use std::sync::Arc;
use std::time::Instant;

use anyhow::{Context, Result};
use bdu_cdp::Browser;
use bdu_core::Surface;
use bdu_model::Client;
use bdu_program::{parse, Executor, Status};
use serde::Serialize;
use serde_json::{json, Value};
use tokio::sync::Mutex;

use crate::profile::span;
use crate::surface::{ChromeSurface, ChromeTabs};

#[derive(Serialize, Default)]
pub struct RunResult {
    pub success: bool,
    pub answer: String,
    pub model_calls: u32,
    pub wall_s: f64,
    pub env_ms: u64,
    pub model_ms: u64,
    pub input_tokens: u64,
    pub output_tokens: u64,
    pub parallel_segments: u32,
    pub models: Vec<String>,
    pub programs: Vec<String>,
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
) -> Result<RunResult> {
    let start = Instant::now();
    let program = parse(src).map_err(|e| anyhow::anyhow!("{e}"))?;
    let (mut exec, tabs) = executor(browser, surface);
    let outcome = exec.run(&program, HashMap::new()).await;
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
        env_ms: outcome.env_ms,
        parallel_segments: outcome.parallel_segments,
        programs: vec![src.to_string()],
        ..Default::default()
    })
}

pub async fn run(
    browser: Arc<Browser>,
    surface: Arc<ChromeSurface>,
    goal: &str,
    max_calls: usize,
) -> Result<RunResult> {
    let start = Instant::now();
    let client = Client::from_env()?;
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
        let reply = {
            let _s = span("model call");
            let t0 = Instant::now();
            let reply = client.call(&model, &messages).await?;
            r.model_ms += t0.elapsed().as_millis() as u64;
            reply
        };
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
        let program = match parse(&src) {
            Ok(p) => p,
            Err(e) => {
                messages.push(tool_result(&tool_id, &format!("invalid program: {e}")));
                continue;
            }
        };
        r.programs.push(src.clone());
        let outcome = {
            let _s = span("execute program");
            exec.run(&program, vars.clone()).await
        };
        r.env_ms += outcome.env_ms;
        r.parallel_segments += outcome.parallel_segments;
        vars = outcome.vars.clone();
        if outcome.status == Status::Done {
            r.success = true;
            r.answer = outcome.answer;
            let prose = reply.text.trim();
            if !prose.is_empty() && r.answer.trim().len() < 40 {
                // The model answered in prose and wrote a token return; keep the prose.
                r.answer = if r.answer.trim().is_empty() {
                    prose.to_string()
                } else {
                    format!("{prose}\n{}", r.answer)
                };
            }
            break;
        }
        let ended = outcome.reason.starts_with("program ended without return");
        formatting = ended && !vars.is_empty();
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
        let failed_op = program
            .steps
            .get(outcome.step)
            .map(|s| s.op())
            .unwrap_or("end");
        // Restate the goal: a re-entry that forgets it returns "done" instead of the answer.
        let ask = if formatting {
            "All reads are done. Answer now with a one-statement program: `return` followed by the \
             final answer text written out in full for the user (no {var} placeholders)."
        } else {
            "Write a program for the remaining work."
        };
        messages.push(tool_result(
            &tool_id,
            &format!(
                "DEOPT at step {} ({failed_op}): {}\n\nValues read so far:\n{shown}\n\nBRIEF now:\n{}\n\n\
                 GOAL (unchanged): {goal}\n{ask} The text after `return` is the answer the user \
                 sees; it must answer the GOAL in full. Never return a bare \"done\".",
                outcome.step, outcome.reason, outcome.brief
            ),
        ));
    }
    tabs.close_all().await;
    r.wall_s = start.elapsed().as_secs_f64();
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
