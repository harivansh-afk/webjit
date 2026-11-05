//! Program mode: brief, one model call, execute; re-enter only on deopt.

use std::collections::HashMap;
use std::sync::Arc;
use std::time::Instant;

use anyhow::{Context, Result};
use bdu_cdp::Browser;
use bdu_core::Surface;
use bdu_model::{assistant_reply, tool_result, user_text, Client, StreamEvent};
use bdu_program::{parse, Executor, Status};
use serde::Serialize;
use serde_json::{json, Value};
use tokio::sync::Mutex;

use crate::profile::span;
use crate::surface::{ChromeSurface, ChromeTabs};

/// Non-executor phases, in milliseconds. Model/environment overlap is subtracted
/// when reconciling these with wall time; residual overhead remains explicit.
#[derive(Serialize, Default)]
pub struct Phases {
    pub connect: f64,
    pub first_navigate: f64,
    pub first_settle: f64,
    pub brief: f64,
    pub close: f64,
}

impl Phases {
    pub fn total(&self) -> f64 {
        self.connect + self.first_navigate + self.first_settle + self.brief + self.close
    }
}

#[derive(Serialize, Default)]
pub struct RunResult {
    pub warm_attempted: bool,
    pub warm_accepted: bool,
    pub warm_ms: u64,
    pub warm_candidate_ms: u64,
    pub warm_phrase_ms: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub warm_audit_dir: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub warm: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub warm_error: Option<String>,
    pub warm_decisions: Vec<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub routing: Option<bdu_verify::Routing>,
    pub sdk_invoked: usize,
    pub sdk_events: Vec<Value>,
    pub sdk_warnings: Vec<String>,
    pub requests_path: Option<String>,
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
    pub phases: Phases,
    pub unattributed_ms: f64,
    pub cache_read_input_tokens: u64,
    pub cache_creation_input_tokens: u64,
    pub call_usage: Vec<bdu_model::Usage>,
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
    /// Resolved compiled default or explicit BDU_PROMPT, so a stale binary's prompt is visible.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prompt_variant: Option<String>,
    pub trace: Vec<Value>,
    pub deopts: Vec<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub verifier: Option<Value>,
    /// Assessment of the terminal return; absent when disabled or unavailable.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub verified: Option<bool>,
    pub vision_triggered: bool,
    pub vision_steps: u32,
    pub vision_trigger_reason: Option<String>,
    pub vision_image_bytes: u64,
    pub planner_tokens: u64,
    pub vision_tokens: u64,
    pub screenshots: u32,
    pub screenshot_bytes: u64,
}

fn warm_enabled(value: Option<&str>) -> bool {
    value == Some("1")
}

fn warm_accepted(v: &Value) -> bool {
    v["accepted"] == true
        && v["p"].as_f64().unwrap_or(0.) >= 0.9
        && v["completed"] == true
        && v["model_calls"] == 1
        && v["answer"].as_str().is_some_and(|s| !s.is_empty())
        && v["best_candidate"].is_object()
}

/// A process group bounds the candidate step and cleans up any bdu descendants.
async fn jit_step(project: &str, args: &[String], seconds: u64) -> Result<Value> {
    use std::os::unix::process::CommandExt;
    let mut command = tokio::process::Command::new("uv");
    command
        .args(["run", "--project", project, "jit"])
        .args(args)
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .kill_on_drop(true);
    command.as_std_mut().process_group(0);
    let child = command.spawn()?;
    let pid = child.id();
    let output = tokio::time::timeout(
        std::time::Duration::from_secs(seconds),
        child.wait_with_output(),
    )
    .await;
    if let Some(pid) = pid {
        unsafe {
            libc::kill(-(pid as i32), libc::SIGKILL);
        }
    }
    let output = output.with_context(|| format!("warm step exceeded {seconds} seconds"))??;
    anyhow::ensure!(
        output.status.success(),
        "warm child failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    Ok(serde_json::from_slice(&output.stdout)?)
}

/// Twenty seconds for answerability, then one separate, bounded phrasing call.
async fn warm_attempt(goal: &str, url: &str, session: &str, cdp: &str) -> RunResult {
    let start = Instant::now();
    let mut r = RunResult {
        warm_attempted: true,
        ..Default::default()
    };
    let project = std::env::var("BDU_JIT_PROJECT")
        .unwrap_or_else(|_| concat!(env!("CARGO_MANIFEST_DIR"), "/../jit").into());
    let binary = std::env::current_exe()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned();
    let mut args: Vec<String> = [
        "answer",
        "--goal",
        goal,
        "--site",
        url,
        "--session",
        session,
        "--cdp",
        cdp,
        "--timeout",
        "19.5",
        "--binary",
        &binary,
    ]
    .into_iter()
    .map(str::to_owned)
    .collect();
    if let Ok(atlas) = std::env::var("BDU_ATLAS_DIR") {
        args.extend(["--atlas".into(), atlas]);
    }
    let result = jit_step(&project, &args, 20).await;
    r.warm_candidate_ms = start.elapsed().as_millis() as u64;
    let mut value = match result {
        Ok(v) => v,
        Err(e) => {
            r.warm_error = Some(e.to_string());
            r.warm_ms = r.warm_candidate_ms;
            return r;
        }
    };
    r.warm_decisions = value["decisions"].as_array().cloned().unwrap_or_default();
    r.warm_audit_dir = value["audit_dir"].as_str().map(str::to_owned);
    if value["accepted"] == true
        && value["p"].as_f64().unwrap_or(0.) >= 0.9
        && value["model_calls"] == 0
        && value["best_candidate"].is_object()
    {
        if let Some(audit) = r.warm_audit_dir.as_deref() {
            let path = std::path::Path::new(audit)
                .join("result.json")
                .to_string_lossy()
                .into_owned();
            let phrase_start = Instant::now();
            r.model_calls = 1;
            match jit_step(
                &project,
                &[
                    "phrase".into(),
                    "--input".into(),
                    path,
                    "--timeout".into(),
                    "30".into(),
                ],
                31,
            )
            .await
            {
                Ok(v) => value = v,
                Err(e) => {
                    r.warm_error = Some(format!("phrasing: {e}"));
                    value["accepted"] = json!(false);
                }
            }
            r.warm_phrase_ms = phrase_start.elapsed().as_millis() as u64;
            r.input_tokens = value["input_tokens"].as_u64().unwrap_or(0);
            r.output_tokens = value["output_tokens"].as_u64().unwrap_or(0);
            if warm_accepted(&value) {
                r.warm_accepted = true;
                r.success = true;
                let mut warm = value["best_candidate"].clone();
                warm["p"] = value["p"].clone();
                r.warm = Some(warm);
                r.answer = value["answer"].as_str().unwrap_or_default().to_owned();
                r.models = vec!["claude-sonnet-5-5".into()];
                r.sdk_events = value["calls"].as_array().cloned().unwrap_or_default();
                r.sdk_invoked = r.sdk_events.len();
                let index = value["best_program_index"].as_u64().unwrap_or(1) as usize;
                let source = value["programs"][index.saturating_sub(1)]["program"]
                    .as_str()
                    .unwrap_or_default();
                r.programs.push(source.into());
                r.languages.push("py".into());
                let rows = value["observation"]["rows"].as_str().unwrap_or_default();
                for chunk in rows.chars().collect::<Vec<_>>().chunks(3400) {
                    r.trace.push(json!({"kind":"bdu_program","program_index":1,"program":source,
                        "tool_result":format!("Values read (live SDK rows):\n{}",chunk.iter().collect::<String>()),
                        "returned_to_model":true,"program_truncated":false,"tool_result_truncated":value["observation"]["truncated"]}));
                }
            }
        }
    }
    if !r.warm_accepted && r.warm_error.is_none() {
        r.warm_error = Some(format!(
            "candidate not accepted (p={}): {}",
            value["p"], value["errors"]
        ));
    }
    r.warm_ms = start.elapsed().as_millis() as u64;
    r
}

// Trace is diagnostic only: do not truncate or otherwise change the actual model feedback.
fn record_trace(result: &mut RunResult, program: Option<&str>, feedback: &str, returned: bool) {
    const LIMIT: usize = 4000;
    result.trace.push(json!({
        "kind": "bdu_program",
        "call": result.model_calls,
        "program_index": program.map(|_| result.programs.len()),
        "program": program.map(|s| s.chars().take(LIMIT).collect::<String>()),
        "program_truncated": program.is_some_and(|s| s.chars().count() > LIMIT),
        "tool_result": feedback.chars().take(LIMIT).collect::<String>(),
        "tool_result_truncated": feedback.chars().count() > LIMIT,
        "returned_to_model": returned,
    }));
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
    let pending = crate::screenshot::Pending::default();
    let (exec, tabs) = executor(browser, surface.clone());
    let mut exec = exec.with_capture(crate::screenshot::callback(surface, pending.clone()));
    let outcome = if language == "py" {
        exec.run_python(src).await
    } else {
        let program = parse(src).map_err(|e| anyhow::anyhow!("{e}"))?;
        exec.run(&program, HashMap::new()).await
    };
    tabs.close_all().await;
    let shots = pending.lock().await;
    Ok(RunResult {
        sdk_invoked: exec.sdk_calls,
        sdk_events: exec.sdk_events.clone(),
        sdk_warnings: exec.sdk_warnings.clone(),
        screenshots: shots.len() as u32,
        screenshot_bytes: shots.iter().map(|s| s.bytes.len() as u64).sum(),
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
    session: &str,
    cdp: &str,
    audit: crate::trajectories::Audit,
) -> Result<RunResult> {
    let start = Instant::now();
    crate::trajectories::event(
        &audit,
        || json!({"kind":"start", "start_url":find_url(goal)}),
    );
    let mut phases = Phases::default();
    let registry = if std::env::var("BDU_NO_REGISTRY").is_ok() {
        None
    } else {
        Some(bdu_registry::Registry::open(
            bdu_registry::Registry::default_root(),
        ))
    };
    // Replay first: a goal seen before runs its compiled program with no model call.
    // Verification needs the live return/re-entry loop; do not bypass it via replay.
    if let Some(bound) = registry
        .as_ref()
        .filter(|_| !verify_enabled())
        .and_then(|r| r.find(goal))
    {
        let _s = span("replay");
        if let Some(url) = find_url(goal) {
            let t = Instant::now();
            surface.navigate(&url).await.context("navigate")?;
            phases.first_navigate += t.elapsed().as_secs_f64() * 1000.0;
            let t = Instant::now();
            surface.settle().await?;
            phases.first_settle += t.elapsed().as_secs_f64() * 1000.0;
        }
        let replay = if bound.capability.language == "py" {
            Ok(None)
        } else {
            parse(&bound.program).map(Some)
        };
        match replay {
            Ok(program) => {
                let (mut exec, tabs) = executor(browser.clone(), surface.clone());
                exec.audit = audit.clone();
                exec = exec
                    .with_navigation_policy(find_url(goal).as_deref())
                    .with_evidence_required(true);
                let replay_brief = surface.verified_brief(1500).await?;
                crate::trajectories::event(&audit, || {
                    json!({"kind":"initial_brief", "brief":replay_brief,
                    "start_url":replay_brief.lines().find_map(|l|l.strip_prefix("url "))})
                });
                exec.remember_brief(&replay_brief).await?;
                let outcome = if let Some(program) = program {
                    exec.run(&program, HashMap::new()).await
                } else {
                    exec.run_python(&bound.program).await
                };
                let t = Instant::now();
                tabs.close_all().await;
                phases.close += t.elapsed().as_secs_f64() * 1000.0;
                let reg = registry.as_ref().unwrap();
                let t = Instant::now();
                let replay_brief = surface.verified_brief(1500).await?;
                phases.brief += t.elapsed().as_secs_f64() * 1000.0;
                crate::trajectories::event(&audit, || {
                    json!({"kind":"replay", "program":bound.program,
                    "outcome":outcome,"proofs":exec.proof_summary(),"evidence_contract":exec.evidence_brief()})
                });
                if replay_accepted(goal, &outcome, exec.proof_summary(), &replay_brief) {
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
                        phases,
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
    if verbose {
        eprintln!(
            "[cache] immutable system+tools prefix={:016x}",
            client.prefix_fingerprint()
        );
    }
    if let Some(url) = find_url(goal) {
        let _s = span("first navigate");
        let t = Instant::now();
        surface.navigate(&url).await.context("navigate")?;
        phases.first_navigate += t.elapsed().as_secs_f64() * 1000.0;
        let t = Instant::now();
        surface.settle().await?;
        phases.first_settle += t.elapsed().as_secs_f64() * 1000.0;
    }
    let mut warm_result = RunResult::default();
    if warm_enabled(std::env::var("BDU_WARM_FIRST").ok().as_deref()) {
        let url = surface.url().await?;
        crate::trajectories::event(&audit, || json!({"kind":"start", "start_url":url}));
        if bdu_program::sdk::Sdk::from_user_dir(&url)
            .ok()
            .flatten()
            .is_some_and(|sdk| !sdk.functions().is_empty())
        {
            warm_result = warm_attempt(goal, &url, session, cdp).await;
            if warm_result.warm_accepted {
                warm_result.phases = phases;
                warm_result.wall_s = start.elapsed().as_secs_f64();
                return Ok(warm_result);
            }
        }
    }
    let brief = {
        let _s = span("brief");
        let t = Instant::now();
        let brief = surface.verified_brief(1500).await?;
        phases.brief += t.elapsed().as_secs_f64() * 1000.0;
        brief
    };
    crate::trajectories::event(
        &audit,
        || json!({"kind":"initial_brief", "start_url":brief.lines().find_map(|l|l.strip_prefix("url ")), "brief":brief}),
    );
    let sdk = if language == "py" {
        bdu_program::sdk::Sdk::from_user_dir(&surface.url().await?).map_err(anyhow::Error::msg)?
    } else {
        None
    };
    let sdk_enabled = std::env::var("BDU_BRIEF_SDK").as_deref() == Ok("1");
    let functions = sdk.as_ref().map(|s| s.functions()).unwrap_or_default();
    let routing = if sdk_enabled && !functions.is_empty() {
        match bdu_verify::Client::from_env() {
            Ok(client) => client.route(goal, &functions).await.unwrap_or_else(|e| {
                eprintln!("[routing] abstain: {e}");
                None
            }),
            Err(e) => {
                eprintln!("[routing] abstain: {e}");
                None
            }
        }
    } else {
        None
    };
    let brief = bdu_core::sdk_brief(
        &brief,
        &functions,
        routing.as_ref().map(|r| r.function.as_str()),
        sdk_enabled,
    );
    let brief = if sdk_enabled {
        let examples = sdk
            .as_ref()
            .map(|s| s.examples(routing.as_ref().map(|r| r.function.as_str())))
            .unwrap_or_default();
        let mut lines: Vec<_> = brief.lines().map(str::to_owned).collect();
        if !examples.is_empty() {
            let at = lines
                .iter()
                .position(|l| l.starts_with("sdk:"))
                .map_or(lines.len(), |i| i + 1);
            lines.insert(at, examples);
        }
        lines.join("\n")
    } else {
        brief
    };
    let routing_prompt = routing.as_ref().map(|r| r.prompt()).unwrap_or_default();
    let pending = crate::screenshot::Pending::default();
    let (exec, tabs) = executor(browser, surface.clone());
    let mut exec = exec
        .with_navigation_policy(find_url(goal).as_deref())
        .with_sdk(sdk)
        .with_evidence_required(
            (language == "dsl" && bdu_model::variant() == "whole")
                || (language == "py" && verify_enabled()),
        )
        .with_capture(crate::screenshot::callback(
            surface.clone(),
            pending.clone(),
        ));
    exec.audit = audit.clone();
    let mut failures = crate::screenshot::FailureDetector::default();
    exec.remember_brief(&brief).await?;
    if verbose {
        exec = exec.with_progress(move |step, stmt| {
            eprintln!("[{} ms] step {step}: {stmt:?}", start.elapsed().as_millis())
        });
    }
    let mut previous_env_ms = 0;
    let mut previous_segments = 0;
    let mut initial = format!("GOAL: {goal}\n\nBRIEF:\n{brief}");
    if !routing_prompt.is_empty() {
        initial.push('\n');
        initial.push_str(&routing_prompt);
    }
    let mut messages: Vec<Value> = vec![user_text(&initial)];
    let mut r = RunResult {
        warm_attempted: warm_result.warm_attempted,
        warm_ms: warm_result.warm_ms,
        warm_candidate_ms: warm_result.warm_candidate_ms,
        warm_phrase_ms: warm_result.warm_phrase_ms,
        warm_audit_dir: warm_result.warm_audit_dir,
        warm_error: warm_result.warm_error,
        warm_decisions: warm_result.warm_decisions,
        routing,
        prompt_variant: Some(bdu_model::variant().to_string()),
        phases,
        blocked: brief.starts_with("BLOCKED:"),
        blocked_text: block_header(&brief),
        ..Default::default()
    };
    let mut verification = Verification::new(VerifyMode::from_env());
    let mut previous_brief = brief;
    let mut vars: HashMap<String, String> = HashMap::new();
    let vision_enabled = std::env::var("BDU_VISION_FALLBACK").as_deref() == Ok("1");
    let mut vision_client = None;
    while (r.model_calls as usize) < max_calls {
        if vision_enabled && !r.vision_triggered {
            if let Some(reason) = vision_trigger(
                &r.deopts,
                navigation_seen(find_url(goal).is_some(), exec.navigated, &r.effects),
            ) {
                r.vision_triggered = true;
                r.vision_trigger_reason = Some(reason);
                vision_client = Some(Client::vision()?);
                exec.begin_steps(goal);
            }
        }
        if r.vision_triggered && r.vision_steps >= 10 {
            break;
        }

        let model = client.model.clone();
        let phase_start = Instant::now();
        let (reply, mut outcome, executed_language, model_ms) = if let Some(vc) = &vision_client {
            let visual_result: Result<_> = async {
            surface
                .page
                .cmd(
                    "Emulation.setDeviceMetricsOverride",
                    json!({
                        "width":1280,"height":900,"deviceScaleFactor":1,"mobile":false
                    }),
                )
                .await?;
            surface.settle().await?;
            let brief = surface.verified_brief(3000).await?;
            exec.remember_brief(&brief).await?;
            let shot = crate::screenshot::capture_vision(&surface).await?;
            let (requirements, reads, guards) = exec.verification_evidence(&vars);
            let requirements = requirements.iter().enumerate().map(|(i, label)| format!("r{}: {} [not yet proven by an accepted return]", i+1, label)).collect::<Vec<_>>().join("\n");
            let context = format!("GOAL: {goal}\nRequirements:\n{requirements}\nHost reads: {reads:?}\nPassed guards: {guards:?}\nAlready proven at last return: {:?}\nAction history: {:?}\nLast feedback: {:?}\nBRIEF now:\n{brief}", exec.proof_summary(), r.programs, r.deopts.last());
            let input = vec![json!({"role":"user","content":[
                {"type":"text","text":context}, bdu_model::image_block(&shot.data, false)]})];
            crate::trajectories::event(&audit, || json!({"kind":"planner_input", "phase":"vision",
                "call":r.model_calls+1, "model":"claude-sonnet-5-5", "messages":input}));
            r.vision_steps += 1;
            r.model_calls += 1;
            r.vision_image_bytes += shot.bytes.len() as u64;
            r.screenshots += 1;
            r.screenshot_bytes += shot.bytes.len() as u64;
            let t = Instant::now();
            let reply = vc.call_stream("claude-sonnet-5-5", &input, |_| {}).await?;
            let ms = t.elapsed().as_millis() as u64;
            let outcome = match vision_program(&reply) {
                Ok(program) => exec.run_step(&program, vars.clone()).await,
                Err(reason) => bdu_program::Outcome {
                    status: Status::Deopt,
                    answer: String::new(),
                    step: 0,
                    reason,
                    vars: vars.clone(),
                    brief,
                    env_ms: previous_env_ms,
                    observations: 0,
                    parallel_segments: previous_segments,
                    effects: r.effects.clone(),
                },
            };
            Ok((reply, outcome, "dsl".to_string(), ms))
            }.await;
            match visual_result {
                Ok(value) => value,
                Err(error) => {
                    record_vision_failure(&mut r, &error);
                    break;
                }
            }
        } else {
            let (tx, rx) = tokio::sync::mpsc::channel(64);
            let (line_tx, mut line_rx) = tokio::sync::mpsc::unbounded_channel();
            let model_client = client.clone();
            let call_model = model.clone();
            crate::trajectories::event(&audit, || {
                json!({"kind":"planner_input", "call":r.model_calls+1,
                "model":model, "messages":messages})
            });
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
            let (generated, outcome, executed_language) =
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
            (reply, outcome, executed_language, model_ms)
        };
        crate::trajectories::event(&audit, || {
            json!({"kind":"planner_output", "call":r.model_calls + u32::from(!r.vision_triggered),
            "model":reply.model, "program":reply.program.as_ref().map(|(_,src)|src),
            "content":reply.content, "usage":reply.usage, "language":executed_language,
            "outcome":outcome, "proofs":exec.proof_summary(), "evidence_contract":exec.evidence_brief()})
        });
        r.effects = outcome.effects.clone();
        let env_ms = outcome.env_ms.saturating_sub(previous_env_ms);
        previous_env_ms = outcome.env_ms;
        r.model_ms += model_ms;
        r.env_ms += env_ms;
        r.overlap_ms +=
            (model_ms + env_ms).saturating_sub(phase_start.elapsed().as_millis() as u64);
        r.parallel_segments += outcome.parallel_segments.saturating_sub(previous_segments);
        previous_segments = outcome.parallel_segments;
        if !r.vision_triggered {
            r.model_calls += 1;
        }
        r.models.push(model.clone());
        r.input_tokens += reply.usage.input_tokens
            + reply.usage.cache_read_input_tokens
            + reply.usage.cache_creation_input_tokens;
        r.output_tokens += reply.usage.output_tokens;
        let tokens = reply.usage.input_tokens
            + reply.usage.output_tokens
            + reply.usage.cache_read_input_tokens
            + reply.usage.cache_creation_input_tokens;
        if r.vision_triggered {
            r.vision_tokens += tokens;
        } else {
            r.planner_tokens += tokens;
        }

        r.cache_read_input_tokens += reply.usage.cache_read_input_tokens;
        r.cache_creation_input_tokens += reply.usage.cache_creation_input_tokens;
        if verbose {
            eprintln!("[cache] call={} cache_read_input_tokens={} cache_creation_input_tokens={} input_tokens={}",
                r.model_calls, reply.usage.cache_read_input_tokens,
                reply.usage.cache_creation_input_tokens, reply.usage.input_tokens);
        }
        r.call_usage.push(reply.usage.clone());
        messages.push(assistant_reply(&reply));
        let Some((tool_id, src)) = reply.program.clone() else {
            r.deopts
                .push(json!({"call": r.model_calls, "reason": "missing run_program"}));
            let feedback = "Continue with exactly one run_program call. Explore the next page state or return an answer supported by values read.";
            let reentry = (r.model_calls as usize) < max_calls;
            record_trace(&mut r, None, feedback, reentry);
            messages.extend(tool_result(&reply.content, None, feedback));
            failures.observe(0, "missing run_program");
            if crate::screenshot::always() && !crate::screenshot::disabled() {
                match crate::screenshot::capture(&surface).await {
                    Ok(shot) => pending.lock().await.push(shot),
                    Err(e) if verbose => eprintln!("[screenshot] {e}"),
                    Err(_) => {}
                }
            }
            attach_pending(
                &pending,
                &mut messages,
                &mut r,
                reply.content.is_object(),
                verbose,
            )
            .await;
            continue;
        };
        r.programs.push(src.clone());
        r.languages.push(executed_language.clone());
        r.sdk_invoked = exec.sdk_calls;
        r.sdk_events = exec.sdk_events.clone();
        r.sdk_warnings = exec.sdk_warnings.clone();
        vars = outcome.vars.clone();
        // Also inspect successful programs: a navigate/read/return may hit a block
        // without producing an executor deopt.
        if outcome.brief.is_empty() {
            let t = Instant::now();
            let _s = span("brief");
            let observed = surface.verified_brief(1500).await;
            r.phases.brief += t.elapsed().as_secs_f64() * 1000.0;
            let Some(brief) = after_step_observation(observed, &mut r)? else {
                break;
            };
            outcome.brief = brief;
        }
        if after_step_observation(exec.remember_brief(&outcome.brief).await, &mut r)?.is_none() {
            break;
        }
        let newly_blocked = block_header(&outcome.brief).is_some() && !r.blocked;
        if let Some(text) = block_header(&outcome.brief) {
            r.blocked = true;
            r.blocked_text = Some(text);
        }
        r.verified = None;
        let mut graded_return = false;
        if outcome.status == Status::Done && exec.proof_summary().is_some() && verify_enabled() {
            let (requirements, reads, guards) = exec.verification_evidence(&vars);
            let evidence = format!(
                "Final page brief:\n{}\nFinal answer:\n{}",
                outcome.brief, outcome.answer
            );
            let started = Instant::now();
            let verdicts = match bdu_verify::Client::from_env() {
                Ok(client) => {
                    client
                        .verify_return(goal, &requirements, &reads, &guards, &evidence)
                        .await
                }
                Err(e) => Err(e),
            };
            let (record, reason, verified) = verification.assess(
                verdicts,
                started.elapsed().as_secs_f64() * 1000.0,
                (r.model_calls as usize) < max_calls,
            );
            r.verified = verified;
            graded_return =
                verification.mode == VerifyMode::Grade && verified.is_some() && reason.is_none();
            r.trace
                .push(json!({"kind":"verifier", "call":r.model_calls, "verifier":record}));
            r.verifier = Some(record);
            if let Some(reason) = reason {
                outcome.status = Status::Deopt;
                outcome.reason = if verification.mode == VerifyMode::Grade {
                    format!(
                        "{reason}\nFailed proof context (requirement IDs, cited reads/guards):\n{}\nRequirements: {}\nReads evaluated by verifier: {}\nPassed guards: {}\nOne repair remains. Fix all failed requirements in one program and return the full answer.",
                        serde_json::to_string(exec.proof_summary().unwrap()).unwrap(),
                        serde_json::to_string(&requirements).unwrap(),
                        serde_json::to_string(&reads).unwrap(),
                        serde_json::to_string(&guards).unwrap(),
                    )
                } else {
                    reason
                };
            }
        }
        let repeated = failures.observe(outcome.step, &outcome.reason);
        if r.vision_triggered {
            pending.lock().await.clear();
        }
        let explicit_shots = !pending.lock().await.is_empty();
        if let Some(answer) =
            returned_answer(&reply, &outcome).filter(|_| graded_return || !explicit_shots)
        {
            if graded_return || (!invalid_answer(goal, &answer) && !newly_blocked) {
                // Terminal execution has no next model turn. Preserve its observations
                // separately from the model-authored answer and label that distinction.
                let mut values: Vec<_> = vars.iter().collect();
                values.sort_by_key(|(key, _)| *key);
                let observed = values
                    .iter()
                    .map(|(key, value)| format!("  {key} = {value}"))
                    .collect::<Vec<_>>()
                    .join("\n");
                let feedback = format!(
                    "Program completed.\nValues read:\n{observed}\n\nFinal page brief:\n{}",
                    outcome.brief
                );
                record_trace(&mut r, Some(&src), &feedback, false);
                r.success = true;
                r.answer = answer;
                break;
            }
            outcome.reason = if newly_blocked {
                "The site blocked access. Read the BLOCKED header and return a short explanation; do not claim the task succeeded."
            } else {
                "The return was a raw page dump, not an answer. Answer the GOAL in its requested format, supported by cited reads or guards; placeholders are optional."
            }.into();
        }
        // Only a terminal answer carries the label, never an earlier candidate.
        r.verified = None;
        if explicit_shots && outcome.status == Status::Done {
            outcome.reason =
                "Screenshot captured. Inspect the image before returning the final answer.".into();
        }
        if !r.vision_triggered
            && !crate::screenshot::disabled()
            && (repeated || crate::screenshot::always())
            && !explicit_shots
        {
            match crate::screenshot::capture(&surface).await {
                Ok(shot) => pending.lock().await.push(shot),
                Err(e) if verbose => eprintln!("[screenshot] {e}"),
                Err(_) => {}
            }
        }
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
        let ask = match (bdu_model::variant(), language) {
            ("explore", "py") => "Write a short Python program for the remaining work. End without done() to explore; call done(answer) only once the values answer the goal. Previous Python variables are not retained.",
            ("explore", _) => "Write a short program for the remaining work. End without return to explore; return only once the values answer the goal.",
            (_, "py") => "Write a Python program for the remaining work. End with done(answer), including the full answer. Variables from the previous program are not retained; use the read values above.",
            ("whole", "dsl") => "Write a program for the remaining work. Keep requirement IDs; prove every requirement with a non-empty read or a passing gN guard in this run. Continue in the same tab and state.",
            _ => "Write a program for the remaining work.",
        };
        let next_brief = brief_diff(&previous_brief, &outcome.brief);
        previous_brief = outcome.brief.clone();
        let answer_hint = if language == "dsl" {
            "The text after `return` is the answer the user sees; it must answer the GOAL in full. Never return a bare \"done\"."
        } else {
            "The argument to done() is the answer the user sees; answer the GOAL in full."
        };
        let feedback = format!(
                "DEOPT at step {} ({failed_op}): {}\n\nValues read so far:\n{shown}\n\nBRIEF now:\n{}\n\n\
                 GOAL (unchanged): {goal}\n{ask} {answer_hint}",
                outcome.step, evidence_reason(&outcome.reason, &exec.evidence_brief()), next_brief
            );
        let reentry = (r.model_calls as usize) < max_calls;
        record_trace(&mut r, Some(&src), &feedback, reentry);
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
    let t = Instant::now();
    {
        let _s = span("close");
        tabs.close_all().await;
    }
    r.phases.close += t.elapsed().as_secs_f64() * 1000.0;
    // Compile: only a single program that succeeded first time is a trustworthy capability.
    if let Some(proof) = registry_proof(&r, exec.proof_summary()) {
        if let Some(reg) = registry.as_ref() {
            let language = r.languages[0].as_str();
            let stored = if language == "py" {
                r.programs[0].clone()
            } else {
                parse(&r.programs[0])
                    .map(|p| bdu_program::unparse(&exec.canonical_program(&p)))
                    .unwrap_or_else(|_| r.programs[0].clone())
            };
            match reg.store_language(goal, &stored, language, proof) {
                Ok(path) => r.registry_path = Some(path.display().to_string()),
                Err(e) => {
                    if verbose {
                        eprintln!("[registry] not stored: {e}");
                    }
                }
            }
        }
    }
    r.model_calls += warm_result.model_calls;
    r.input_tokens += warm_result.input_tokens;
    r.output_tokens += warm_result.output_tokens;
    r.wall_s = start.elapsed().as_secs_f64();
    Ok(r)
}

// False deliberately falls through to normal model execution in `run`.
fn replay_accepted(
    goal: &str,
    outcome: &bdu_program::Outcome,
    proof: Option<&bdu_registry::ProofSummary>,
    brief: &str,
) -> bool {
    outcome.status == Status::Done
        && proof.is_some_and(|p| !p.is_empty())
        && !invalid_answer(goal, &outcome.answer)
        && block_header(brief).is_none()
}

/// Only a first-try terminal return with executor-validated evidence may be cached.
fn registry_proof<'a>(
    run: &RunResult,
    proof: Option<&'a bdu_registry::ProofSummary>,
) -> Option<&'a bdu_registry::ProofSummary> {
    (run.success
        && !run.blocked
        && run.verified != Some(false)
        && run.model_calls == 1
        && run.programs.len() == 1
        && run.languages == ["dsl"]
        && run.deopts.is_empty())
    .then_some(proof)
    .flatten()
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
        r.screenshot_bytes += shot.bytes.len() as u64;
        messages.push(bdu_model::screenshot_message(&shot.data, &shot.url, openai));
        if verbose {
            eprintln!(
                "[screenshot] re-entry: 1 image block ({} bytes)",
                shot.bytes.len()
            );
        }
    }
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

// Preserve the existing regression tests for Anthropic feedback semantics.
#[cfg(test)]
fn tool_feedback(content: &Value, executed: Option<&str>, feedback: &str) -> Value {
    bdu_model::tool_result(content, executed, feedback).remove(0)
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
fn returned_answer(reply: &bdu_model::Reply, outcome: &bdu_program::Outcome) -> Option<String> {
    (reply.program.is_some() && outcome.status == Status::Done).then(|| outcome.answer.clone())
}

#[cfg(test)]
mod tests {
    #[test]
    fn warm_is_opt_in_and_requires_a_completed_threshold_answer() {
        assert!(!super::warm_enabled(None));
        for value in ["0", "true", ""] {
            assert!(!super::warm_enabled(Some(value)));
        }
        assert!(super::warm_enabled(Some("1")));
        let mut v = serde_json::json!({"accepted":true,"p":0.9,"completed":true,"model_calls":1,"answer":"fact","best_candidate":{"function":"list","args":[]}});
        assert!(super::warm_accepted(&v));
        v["p"] = serde_json::json!(0.899);
        assert!(!super::warm_accepted(&v));
        v["p"] = serde_json::json!(1.0);
        v["completed"] = serde_json::json!(false);
        assert!(!super::warm_accepted(&v));
    }

    use super::*;

    #[test]
    fn registry_requires_proven_first_try_return() {
        let proof = bdu_registry::ProofSummary::from([("title".into(), "read".into())]);
        let mut run = RunResult {
            success: true,
            model_calls: 1,
            programs: vec!["program".into()],
            languages: vec!["dsl".into()],
            ..Default::default()
        };
        assert!(registry_proof(&run, Some(&proof)).is_some());
        assert!(registry_proof(&run, None).is_none()); // legacy or ungrounded return
        run.blocked = true;
        assert!(registry_proof(&run, Some(&proof)).is_none());
        run.blocked = false;
        run.success = false; // exhausted call cap or terminal deopt
        run.model_calls = 12;
        assert!(registry_proof(&run, Some(&proof)).is_none());
        run.success = true;
        run.model_calls = 1;
        run.deopts.push(json!({"reason": "failed guard"}));
        assert!(registry_proof(&run, Some(&proof)).is_none());
    }

    #[test]
    fn replay_unproven_requirement_falls_through_to_model() {
        let mut outcome: bdu_program::Outcome = serde_json::from_value(json!({
            "status": "done", "answer": "Observed title here", "step": 3, "reason": "",
            "vars": {}, "brief": "", "env_ms": 0, "observations": 0, "parallel_segments": 0
        }))
        .unwrap();
        let proof = bdu_registry::ProofSummary::from([("title".into(), "read".into())]);
        assert!(replay_accepted(
            "https://example.com title",
            &outcome,
            Some(&proof),
            "healthy"
        ));
        assert!(!replay_accepted(
            "https://example.com title",
            &outcome,
            None,
            "healthy"
        ));
        outcome.status = Status::Deopt;
        outcome.reason = "Unproven requirements: r1".into();
        assert!(!replay_accepted(
            "https://example.com title",
            &outcome,
            Some(&proof),
            "healthy"
        ));
        outcome.status = Status::Done;
        assert!(!replay_accepted(
            "https://example.com title",
            &outcome,
            Some(&proof),
            "BLOCKED: denied"
        ));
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
    fn trace_bounds_unicode_and_distinguishes_terminal_observations() {
        let mut result = RunResult {
            model_calls: 2,
            programs: vec!["read x = main".into()],
            ..Default::default()
        };
        let long = "é".repeat(4001);
        record_trace(&mut result, Some(&long), &long, false);
        let entry = &result.trace[0];
        assert_eq!(entry["program"].as_str().unwrap().chars().count(), 4000);
        assert_eq!(entry["tool_result"].as_str().unwrap().chars().count(), 4000);
        assert_eq!(entry["program_index"], 1);
        assert_eq!(entry["call"], 2);
        assert_eq!(entry["returned_to_model"], false);
        assert_eq!(entry["tool_result_truncated"], true);
        result.model_calls = 3;
        record_trace(&mut result, None, "missing tool feedback", true);
        assert!(result.trace[1]["program"].is_null());
        assert!(result.trace[1]["program_index"].is_null());
        assert_eq!(result.trace[1]["tool_result"], "missing tool feedback");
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

#[cfg(test)]
#[path = "navigation_tests.rs"]
mod navigation_policy_tests;

fn verify_enabled() -> bool {
    VerifyMode::from_env() != VerifyMode::Off
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum VerifyMode {
    Off,
    Gate,
    Grade,
}

impl VerifyMode {
    fn from_env() -> Self {
        match std::env::var("BDU_VERIFY").as_deref() {
            Ok("1") => Self::Gate,
            Ok("grade") => Self::Grade,
            _ => Self::Off,
        }
    }
}

struct Verification {
    mode: VerifyMode,
    attempts: u32,
}

impl Verification {
    fn new(mode: VerifyMode) -> Self {
        Self { mode, attempts: 0 }
    }

    fn assess(
        &mut self,
        result: anyhow::Result<Vec<bdu_verify::Verdict>>,
        latency_ms: f64,
        can_reenter: bool,
    ) -> (Value, Option<String>, Option<bool>) {
        self.attempts += 1;
        let (mut record, reason) = verification_result(result, latency_ms);
        // Transport/schema failures still abstain and never request a repair.
        if record == "unavailable" {
            return (record, None, None);
        }
        record["attempts"] = json!(self.attempts);
        let verified = reason.is_none();
        let repair = self.mode == VerifyMode::Gate
            || (self.mode == VerifyMode::Grade && self.attempts == 1 && can_reenter);
        (record, reason.filter(|_| repair), Some(verified))
    }
}

fn verification_result(
    result: anyhow::Result<Vec<bdu_verify::Verdict>>,
    latency_ms: f64,
) -> (Value, Option<String>) {
    match result {
        Ok(verdicts) => {
            let reason = bdu_verify::deopt(&verdicts);
            (json!({"latency_ms":latency_ms,"verdicts":verdicts}), reason)
        }
        Err(_) => (json!("unavailable"), None),
    }
}

#[cfg(test)]
mod verifier_tests {
    use super::*;
    fn verdict(probability: f64) -> anyhow::Result<Vec<bdu_verify::Verdict>> {
        Ok(vec![bdu_verify::Verdict {
            requirement_id: "r1".into(),
            probability,
        }])
    }

    #[test]
    fn grade_repairs_once_then_accepts() {
        let mut state = Verification::new(VerifyMode::Grade);
        let (_, reason, verified) = state.assess(verdict(0.2), 10.0, true);
        assert!(reason.unwrap().contains("p=0.20"));
        assert_eq!(verified, Some(false));
        let (record, reason, verified) = state.assess(verdict(0.9), 11.0, true);
        assert!(reason.is_none());
        assert_eq!(verified, Some(true));
        assert_eq!(record["attempts"], 2);
        assert_eq!(record["latency_ms"], 11.0);
    }

    #[test]
    fn grade_repairs_once_then_returns_unverified_without_prose_prefix() {
        let mut state = Verification::new(VerifyMode::Grade);
        assert!(state.assess(verdict(0.2), 10.0, true).1.is_some());
        let (record, reason, verified) = state.assess(verdict(0.3), 11.0, true);
        assert!(reason.is_none()); // No deopt: the executor's answer is returned unchanged.
        assert_eq!(verified, Some(false));
        assert_eq!(record["attempts"], 2);
        assert_eq!(record["verdicts"][0]["probability"], 0.3);
    }

    #[test]
    fn grade_at_call_cap_returns_unverified_and_gate_keeps_rejecting() {
        let mut grade = Verification::new(VerifyMode::Grade);
        let (_, reason, verified) = grade.assess(verdict(0.1), 1.0, false);
        assert!(reason.is_none());
        assert_eq!(verified, Some(false));
        let mut gate = Verification::new(VerifyMode::Gate);
        for _ in 0..3 {
            assert!(gate.assess(verdict(0.1), 1.0, true).1.is_some());
        }
    }

    #[test]
    fn both_modes_abstain_even_after_rejection() {
        for mode in [VerifyMode::Gate, VerifyMode::Grade] {
            let mut state = Verification::new(mode);
            state.assess(verdict(0.1), 1.0, true);
            let (record, reason, verified) =
                state.assess(Err(anyhow::anyhow!("timeout")), 20000.0, true);
            assert_eq!(record, "unavailable");
            assert!(reason.is_none());
            assert_eq!(verified, None);
        }
    }

    #[test]
    fn rejects_unsupported_return_and_keeps_reentry_evidence() {
        let (row, reason) = verification_result(
            Ok(vec![bdu_verify::Verdict {
                requirement_id: "r2".into(),
                probability: 0.31,
            }]),
            123.0,
        );
        assert_eq!(row["latency_ms"], 123.0);
        let feedback = evidence_reason(&reason.unwrap(), "r2: selected filter");
        assert!(feedback.contains("verifier: r2 not demonstrated"));
        assert!(feedback.contains("Continue in the same tab"));
        assert!(feedback.contains("r2: selected filter"));
    }
    #[test]
    fn unavailable_abstains_without_deopt() {
        let (row, reason) = verification_result(Err(anyhow::anyhow!("timeout")), 20000.0);
        assert_eq!(row, "unavailable");
        assert!(reason.is_none());
    }
}

fn navigation_seen(initial: bool, explicit: bool, effects: &[bdu_program::StepEffect]) -> bool {
    initial
        || explicit
        || effects
            .iter()
            .any(|e| e.effect.navigation_started || e.effect.url_changed)
}

fn record_vision_failure(run: &mut RunResult, error: impl std::fmt::Display) {
    run.deopts
        .push(json!({"call":run.model_calls,"reason":format!("vision failed: {error}")}));
    run.answer = format!("Vision fallback failed: {error}");
    run.success = false;
    run.verified = None;
}

/// Keep the ordinary planner's error behavior; a visual-step observation failure
/// must not discard the already billed calls, image bytes, or trigger metadata.
fn after_step_observation<T>(
    observed: std::result::Result<T, bdu_core::SurfaceError>,
    run: &mut RunResult,
) -> Result<Option<T>> {
    match observed {
        Ok(value) => Ok(Some(value)),
        Err(error) if run.vision_triggered => {
            record_vision_failure(run, &error);
            Ok(None)
        }
        Err(error) => Err(error.into()),
    }
}

fn vision_trigger(deopts: &[Value], navigated: bool) -> Option<String> {
    let reason = deopts.last()?["reason"].as_str()?;
    if deopts.len() >= 2 {
        Some(format!("second deopt: {reason}"))
    } else if navigated && reason == "program ended without return" {
        Some("program ended without return after navigation".into())
    } else {
        None
    }
}

fn vision_program(reply: &bdu_model::Reply) -> Result<bdu_core::Program, String> {
    use bdu_core::Stmt;
    let calls: Vec<_> = reply
        .content
        .as_array()
        .into_iter()
        .flatten()
        .filter(|b| b["type"] == "tool_use")
        .collect();
    if calls.len() != 1
        || calls[0]["name"] != "run_program"
        || calls[0]["input"]["language"] != "dsl"
    {
        return Err("vision requires exactly one DSL action tool call".into());
    }
    let src = &reply.program.as_ref().ok_or("missing vision action")?.1;
    if src.lines().filter(|l| !l.trim().is_empty()).count() != 1 {
        return Err("vision action must be one line".into());
    }
    let program = parse(src).map_err(|e| e.to_string())?;
    if program
        .steps
        .iter()
        .any(|s| matches!(s, Stmt::Require { .. }))
    {
        return Err("vision cannot change the established requirements".into());
    }
    let actions: Vec<_> = program
        .steps
        .iter()
        .filter(|s| !matches!(s, Stmt::Require { .. }))
        .collect();
    if actions.len() != 1 {
        return Err("vision requires exactly one action".into());
    }
    let valid = match actions[0] {
        Stmt::Click { target } => target.r#ref.is_some(),
        Stmt::Fill { target, submit, .. } => target.r#ref.is_some() && !submit,
        Stmt::Navigate { .. } | Stmt::Key { .. } | Stmt::Scroll { .. } | Stmt::Read { .. } => true,
        Stmt::Return { answer } => answer.contains(" proved "),
        _ => false,
    };
    if !valid {
        return Err("unsupported vision action; use a current ref and one action".into());
    }
    Ok(program)
}

#[cfg(test)]
mod vision_tests {
    use super::*;
    #[test]
    fn spa_navigation_counts_but_plain_dom_changes_do_not() {
        let mut effects = vec![bdu_program::StepEffect {
            step: 0,
            effect: bdu_core::Effect {
                dom_mutated: true,
                ..Default::default()
            },
        }];
        assert!(!navigation_seen(false, false, &effects));
        effects[0].effect.url_changed = true;
        assert!(navigation_seen(false, false, &effects));
        assert!(navigation_seen(true, false, &[]));
        assert!(navigation_seen(false, true, &[]));
    }
    #[test]
    fn measured_split_always_short_circuits_on_initial_navigation() {
        let tasks: Vec<Value> =
            serde_json::from_str(include_str!("../../bench/omw-easy.json")).unwrap();
        assert_eq!(tasks.len(), 83);
        for task in tasks {
            assert!(find_url(task["goal"].as_str().unwrap()).is_some());
        }
    }
    #[test]
    fn observation_failure_retains_vision_accounting_without_changing_planner_errors() {
        let error = || bdu_core::SurfaceError::Other(anyhow::anyhow!("CDP Accessibility timeout"));
        let mut planner = RunResult::default();
        assert!(after_step_observation::<()>(Err(error()), &mut planner).is_err());
        assert!(planner.deopts.is_empty());
        let mut run = RunResult {
            vision_triggered: true,
            vision_trigger_reason: Some("second deopt".into()),
            model_calls: 3,
            vision_steps: 2,
            input_tokens: 100,
            output_tokens: 20,
            planner_tokens: 40,
            vision_tokens: 80,
            vision_image_bytes: 999,
            ..Default::default()
        };
        assert_eq!(
            after_step_observation::<()>(Err(error()), &mut run).unwrap(),
            None
        );
        let wire = serde_json::to_value(&run).unwrap();
        assert_eq!(wire["model_calls"], 3);
        assert_eq!(wire["vision_steps"], 2);
        assert_eq!(wire["vision_triggered"], true);
        assert_eq!(wire["input_tokens"], 100);
        assert_eq!(wire["output_tokens"], 20);
        assert_eq!(wire["planner_tokens"], 40);
        assert_eq!(wire["vision_tokens"], 80);
        assert_eq!(wire["vision_image_bytes"], 999);
        assert!(!run.success);
        assert!(run.deopts[0]["reason"]
            .as_str()
            .unwrap()
            .contains("Accessibility timeout"));
        assert_eq!(
            after_step_observation(Ok("brief"), &mut run).unwrap(),
            Some("brief")
        );
    }

    #[test]
    fn trigger_is_exact_and_counts_all_reasons() {
        assert_eq!(vision_trigger(&[], true), None);
        let eof = vec![json!({"reason":"program ended without return"})];
        assert_eq!(vision_trigger(&eof, false), None);
        assert!(vision_trigger(&eof, true).is_some());
        let other = vec![json!({"reason":"missing run_program"})];
        assert_eq!(vision_trigger(&other, true), None);
        assert!(vision_trigger(&[other[0].clone(), json!({"reason":"anything"})], false).is_some());
    }
    fn reply(src: &str) -> bdu_model::Reply {
        bdu_model::Reply {
            content: json!([{"type":"tool_use","name":"run_program","input":{"language":"dsl","program":src}}]),
            program: Some(("a".into(), src.into())),
            text: String::new(),
            usage: Default::default(),
            model: "test".into(),
        }
    }
    #[test]
    fn reject_multiple_actions_and_proof_fabrication_before_execution() {
        for src in [
            "click e12",
            "fill e2 = hello",
            "key Enter",
            "scroll 700",
            "navigate https://example.com",
            "read p = heading",
            "return {p} proved r1=p",
        ] {
            assert!(vision_program(&reply(src)).is_ok(), "{src}");
        }
        for src in [
            "click e12\nclick e13",
            "fill e12 = hello submit",
            "click button",
            "require invented\nread p = heading",
            "screenshot",
            "return bare",
            "data x = 42",
            "expect text x",
        ] {
            assert!(vision_program(&reply(src)).is_err(), "{src}");
        }
        let mut r = reply("click e12");
        let duplicate = r.content[0].clone();
        r.content.as_array_mut().unwrap().push(duplicate);
        assert!(vision_program(&r).is_err());
    }
}

#[cfg(test)]
#[path = "vision_browser_tests.rs"]
mod vision_browser_tests;
