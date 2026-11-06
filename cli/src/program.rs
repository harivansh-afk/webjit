//! Caller-authored Python execution and evidence-checked registry replay.
use crate::surface::{ChromeSurface, ChromeTabs};
use anyhow::Result;
use serde::Serialize;
use serde_json::Value;
use std::{sync::Arc, time::Instant};
use tokio::sync::Mutex;
use webjit_cdp::Browser;
use webjit_core::Surface;
use webjit_program::{Executor, Status};

#[derive(Serialize, Default)]
pub struct ProgramResult {
    pub success: bool,
    pub answer: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    pub url: String,
    pub wall_s: f64,
    pub replayed: bool,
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

/// Execute caller-authored Python. Cache only returns with checked evidence.
pub async fn execute(
    browser: Arc<Browser>,
    surface: Arc<ChromeSurface>,
    src: &str,
    goal: Option<&str>,
) -> Result<ProgramResult> {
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
    let captures = crate::screenshot::Captures::default();
    let (exec, tabs) = executor(browser, surface.clone());
    let mut exec =
        exec.with_evidence_required(goal.is_some())
            .with_capture(crate::screenshot::callback(
                surface.clone(),
                captures.clone(),
            ));
    let outcome = exec.run_python(src).await;
    tabs.close_all().await;
    let success = outcome.status == Status::Done;
    if success {
        if let (Some(goal), Some(proof)) = (goal, exec.proof_summary()) {
            let _ = registry.store(goal, &exec.canonical_python(src), proof);
        }
    }
    let error = (!success).then(|| {
        format!(
            "DEOPT at step {}: {}\n{}",
            outcome.step, outcome.reason, outcome.brief
        )
    });
    let screenshots = captures.load(std::sync::atomic::Ordering::Relaxed);
    Ok(ProgramResult {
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
) -> Result<Option<ProgramResult>> {
    let Some(bound) = registry.find(goal) else {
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
    let outcome = exec.run_python(&bound.program).await;
    tabs.close_all().await;
    let accepted = outcome.status == Status::Done
        && exec.proof_summary().is_some_and(|p| !p.is_empty())
        && blocked(&surface.verified_brief(1500).await?).is_none();
    registry.record(&bound.path, accepted);
    Ok(accepted.then(|| ProgramResult {
        success: true,
        answer: outcome.answer,
        replayed: true,
        programs: vec![bound.program],
        wall_s: start.elapsed().as_secs_f64(),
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
