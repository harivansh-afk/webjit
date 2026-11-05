use webjit_core::{
    normalize, resolve, Effect, Program, Stmt, Surface, SurfaceError, Tabs, Target, Tree,
};
use futures_util::future::join_all;
use regex::RegexBuilder;
use serde::{Deserialize, Serialize};
use std::{collections::HashMap, future::Future, sync::Arc, time::Instant};
use tokio::sync::{Mutex, Semaphore};

/// How long an `expect` keeps re-checking before it fails.
pub const EXPECT_WAIT: std::time::Duration = std::time::Duration::from_secs(10);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    Done,
    Deopt,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct StepEffect {
    pub step: usize,
    pub effect: Effect,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Outcome {
    #[serde(default)]
    pub effects: Vec<StepEffect>,
    pub status: Status,
    pub answer: String,
    pub step: usize,
    pub reason: String,
    pub vars: HashMap<String, String>,
    pub brief: String,
    pub env_ms: u64,
    pub observations: u32,
    pub parallel_segments: u32,
}

pub type Capture = Arc<
    dyn Fn() -> std::pin::Pin<Box<dyn Future<Output = Result<(), String>> + Send>> + Send + Sync,
>;

type Progress = Arc<dyn Fn(usize, &Stmt) + Send + Sync>;

type Group = (usize, Vec<(usize, usize)>);
fn variable_target(stmt: &Stmt) -> bool {
    match stmt {
        Stmt::Click { target } | Stmt::Fill { target, .. } | Stmt::Select { target, .. } => {
            target.variable.is_some()
        }
        Stmt::Read { target, .. } | Stmt::Expect { target, .. } => {
            target.as_ref().is_some_and(|t| t.variable.is_some())
        }
        _ => false,
    }
}

/// Find consecutive independent navigate/read/expect segments, with exclusive ends.
pub fn parallel_groups(steps: &[Stmt]) -> Vec<Group> {
    // Variable targets can depend on a previous segment's reads.
    if steps.iter().any(variable_target) {
        return Vec::new();
    }
    let mut segments = Vec::new();
    let mut i = 0;
    while i < steps.len() {
        if !matches!(steps[i], Stmt::Navigate { .. }) {
            i += 1;
            continue;
        }
        let mut j = i + 1;
        while j < steps.len() && matches!(steps[j], Stmt::Expect { .. } | Stmt::Read { .. }) {
            j += 1;
        }
        let pure =
            j == steps.len() || matches!(steps[j], Stmt::Navigate { .. } | Stmt::Return { .. });
        segments.push((i, if pure { Some(j) } else { None }));
        i = j;
    }
    let mut groups = Vec::new();
    let mut run: Vec<(usize, usize)> = Vec::new();
    for (start, end) in segments.into_iter().chain(std::iter::once((0, None))) {
        if let Some(end) = end {
            if run.last().is_none_or(|s| s.1 == start) {
                run.push((start, end));
                continue;
            }
        }
        if run.len() >= 2 {
            groups.push((run[0].0, std::mem::take(&mut run)));
        }
        run.clear();
        if let Some(end) = end {
            run.push((start, end));
        }
    }
    groups
}

fn surface_error(e: SurfaceError) -> String {
    let kind = match &e {
        SurfaceError::Lookup(_) => "LookupError",
        SurfaceError::Action(_) | SurfaceError::Other(_) => "RuntimeError",
    };
    format!("{kind}: {e}")
}
// Python-style repr for guard messages, whose examples conventionally use single quotes.
fn repr(s: &str) -> String {
    let quote = if s.contains('\'') && !s.contains('"') {
        '"'
    } else {
        '\''
    };
    let escaped = s
        .replace('\\', "\\\\")
        .replace('\n', "\\n")
        .replace('\r', "\\r")
        .replace('\t', "\\t")
        .replace(quote, &format!("\\{quote}"));
    format!("{quote}{escaped}{quote}")
}

/// Shared across model re-entry and parallel navigation segments in a single goal run.
#[derive(Default)]
struct NavigationPolicy {
    origin: Option<url::Origin>,
    seen: std::collections::HashSet<String>,
}
type SharedNavigationPolicy = Arc<std::sync::Mutex<NavigationPolicy>>;

fn address(value: &str, base: &str) -> Option<url::Url> {
    let url = url::Url::parse(value)
        .or_else(|_| url::Url::parse(base)?.join(value))
        .ok()?;
    matches!(url.scheme(), "http" | "https").then_some(url)
}

/// Stateful executor. Tree caching, environment time and counters persist across runs,
/// as in the prototype. Variables are supplied explicitly and returned in the outcome.
pub struct Executor {
    pub audit: Option<Arc<std::sync::Mutex<Vec<serde_json::Value>>>>,
    sdk: Option<crate::sdk::Sdk>,
    sdk_loaded: bool,
    sdk_responses: HashMap<String, (String, serde_json::Value)>,
    pub sdk_calls: usize,
    pub sdk_events: Vec<serde_json::Value>,
    pub sdk_warnings: Vec<String>,
    navigation_policy: Option<SharedNavigationPolicy>,
    effects: Vec<StepEffect>,
    strict_effects: bool,
    surface: Arc<dyn Surface>,
    tabs: Option<Arc<dyn Tabs>>,
    max_parallel: usize,
    pool: Vec<Arc<dyn Surface>>,
    tree: Option<Tree>,
    env_ms: u64,
    observations: u32,
    parallel_segments: u32,
    expect_wait: std::time::Duration,
    progress: Option<Progress>,
    capture: Option<Capture>,
    /// First emitted node of a structured read, paired with the value to reject stale bindings.
    line_targets: HashMap<String, (String, webjit_core::Ref)>,
    /// Ref targets that resolved, as role-and-name targets, so the program can be stored.
    canon: std::collections::HashMap<webjit_core::Ref, Target>,
    brief_refs: HashMap<webjit_core::Ref, (String, String)>,
    queried_css: HashMap<webjit_core::Ref, (String, String)>,
    proof_summary: Option<std::collections::BTreeMap<String, String>>,
    evidence_required: bool,
    best_effort: bool,
    pub unproven_requirements: Vec<String>,
    requirements: Vec<String>,
    evidence_reads: std::collections::HashSet<String>,
    guards: Vec<String>,
}
impl Executor {
    pub fn new(surface: Arc<dyn Surface>) -> Self {
        Self {
            sdk: None,
            sdk_loaded: false,
            sdk_responses: HashMap::new(),
            sdk_calls: 0,
            sdk_events: Vec::new(),
            sdk_warnings: Vec::new(),
            navigation_policy: None,
            proof_summary: None,
            evidence_required: false,
            best_effort: false,
            unproven_requirements: Vec::new(),
            requirements: Vec::new(),
            evidence_reads: Default::default(),
            guards: Vec::new(),
            audit: None,
            effects: Vec::new(),
            strict_effects: true,
            surface,
            tabs: None,
            max_parallel: 6,
            pool: Vec::new(),
            tree: None,
            env_ms: 0,
            observations: 0,
            parallel_segments: 0,
            expect_wait: EXPECT_WAIT,
            canon: Default::default(),
            brief_refs: Default::default(),
            queried_css: Default::default(),
            line_targets: Default::default(),
            progress: None,
            capture: None,
        }
    }
    pub fn with_sdk(mut self, sdk: Option<crate::sdk::Sdk>) -> Self {
        self.sdk = sdk;
        self.sdk_loaded = true;
        self
    }
    /// Enable the goal-run URL policy; standalone program execution remains unrestricted.
    pub fn with_navigation_policy(mut self, goal_url: Option<&str>) -> Self {
        if std::env::var("WEBJIT_ALLOW_URL_GUESS").as_deref() != Ok("1") {
            self.navigation_policy = Some(Arc::new(std::sync::Mutex::new(NavigationPolicy {
                origin: goal_url.and_then(|u| address(u, "")).map(|u| u.origin()),
                ..Default::default()
            })));
        }
        self
    }

    fn remember_hrefs(&self, text: &str, base: &str) {
        let Some(policy) = &self.navigation_policy else {
            return;
        };
        let mut policy = policy.lock().unwrap();
        for line in text.lines() {
            if let Some((_, href)) = line.split_once(" -> ") {
                if let Some(url) = href
                    .split_whitespace()
                    .next()
                    .and_then(|h| address(h, base))
                {
                    policy.seen.insert(url.to_string());
                }
            }
        }
    }

    fn allow_navigation(&self, value: &str, base: &str) -> Result<(), String> {
        let Some(policy) = &self.navigation_policy else {
            return Ok(());
        };
        let policy = policy.lock().unwrap();
        if let Some(url) = address(value, base) {
            if (policy.origin.as_ref() == Some(&url.origin()) && url.path() == "/")
                || policy.seen.contains(url.as_str())
            {
                return Ok(());
            }
        }
        // Stable ranking by shared URL components, then lexical order, bounded for re-entry.
        let words: std::collections::HashSet<_> = value
            .split(|c: char| !c.is_alphanumeric())
            .filter(|s| !s.is_empty())
            .collect();
        let mut seen: Vec<_> = policy.seen.iter().collect();
        seen.sort_by_key(|href| {
            (
                std::cmp::Reverse(
                    href.split(|c: char| !c.is_alphanumeric())
                        .filter(|s| words.contains(s))
                        .count(),
                ),
                *href,
            )
        });
        let seen = seen
            .into_iter()
            .take(15)
            .cloned()
            .collect::<Vec<_>>()
            .join(", ");
        Err(format!("navigate to {value} not allowed: that address was not seen on the site; use links, search boxes or menus from the current page (seen links: {seen})"))
    }

    async fn check_landing(&mut self) -> Result<(), String> {
        self.observe().await?;
        let s = self.surface.clone();
        let status = self.env(s.document_status()).await?;
        let tree = self.tree.as_ref().unwrap();
        let main = tree
            .root
            .walk()
            .find(|n| n.role == "main")
            .unwrap_or(&tree.root);
        let heading = main
            .walk()
            .find(|n| n.role == "heading")
            .map(|n| n.name.as_str())
            .unwrap_or("");
        let error = [tree.title.as_str(), heading].iter().any(|text| {
            let text = text.to_lowercase();
            ["not found", "404", "page not found", "no longer available"]
                .iter()
                .any(|s| text.contains(s))
        });
        if error || status.is_some_and(|s| (400..600).contains(&s)) {
            return Err(format!(
                "landed on an error page ({}); go back and use the site's own navigation",
                tree.title
            ));
        }
        Ok(())
    }

    /// Enforce the evidence contract for the whole DSL, including missing declarations.
    pub fn with_evidence_required(mut self, required: bool) -> Self {
        self.evidence_required = required;
        self
    }
    /// Only the host loop can permit a partial terminal answer. Normal returns
    /// still require every citation; a partial answer never supplies registry proof.
    pub fn require_best_effort(&mut self, goal: &str) {
        self.best_effort = true;
        self.evidence_required = true;
        if self.requirements.is_empty() {
            self.requirements.push(goal.to_owned());
        }
    }
    pub fn seen_hrefs(&self) -> Vec<String> {
        let mut links: Vec<_> = self
            .navigation_policy
            .as_ref()
            .map(|p| p.lock().unwrap().seen.iter().cloned().collect())
            .unwrap_or_default();
        links.sort();
        links
    }
    fn evidence_mode(&self) -> bool {
        self.evidence_required || !self.requirements.is_empty()
    }
    fn begin_evidence_run(&mut self) {
        self.proof_summary = None;
        self.unproven_requirements.clear();
        self.evidence_reads.clear();
        self.guards.clear();
    }
    /// Stable IDs survive deopts; observations used as proofs must be from this run.
    pub fn evidence_brief(&self) -> String {
        if !self.evidence_mode() {
            return String::new();
        }
        let requirements = self
            .requirements
            .iter()
            .enumerate()
            .map(|(i, label)| format!("  r{}: {label}", i + 1))
            .collect::<Vec<_>>()
            .join("\n");
        let guards = self
            .guards
            .iter()
            .enumerate()
            .map(|(i, label)| format!("  g{}: {label}", i + 1))
            .collect::<Vec<_>>()
            .join("\n");
        format!(
            "Requirements (retain these IDs):\n{requirements}\nPassed guards this run:\n{guards}"
        )
    }
    /// Host-recorded evidence from this execution only, never planner proof claims.
    pub fn verification_evidence(
        &self,
        vars: &HashMap<String, String>,
    ) -> (Vec<String>, Vec<(String, String)>, Vec<String>) {
        let mut reads: Vec<_> = self
            .evidence_reads
            .iter()
            .filter_map(|k| vars.get(k).map(|v| (k.clone(), v.clone())))
            .collect();
        reads.sort_by(|a, b| a.0.cmp(&b.0));
        (self.requirements.clone(), reads, self.guards.clone())
    }
    /// Present only after an evidence-checked, grounded return in this execution.
    pub fn proof_summary(&self) -> Option<&std::collections::BTreeMap<String, String>> {
        self.proof_summary.as_ref()
    }

    fn checked_answer(
        &mut self,
        source: &str,
        vars: &HashMap<String, String>,
    ) -> Result<String, String> {
        let mut summary = None;
        let source = if self.evidence_mode() {
            let (answer, proofs) = source.rsplit_once(" proved ").unwrap_or((source, ""));
            let mut cited = HashMap::new();
            for item in proofs.split(',').filter(|s| !s.trim().is_empty()) {
                let (id, evidence) = item
                    .trim()
                    .split_once('=')
                    .ok_or("invalid proved citation; use r1=var, r2=g1")?;
                if cited
                    .insert(id.trim(), evidence.trim().trim_matches(['{', '}']))
                    .is_some()
                {
                    return Err(format!("duplicate proof for {}", id.trim()));
                }
            }
            let valid = |value: &str| {
                (self.evidence_reads.contains(value)
                    && vars.get(value).is_some_and(|v| !v.trim().is_empty()))
                    || value
                        .strip_prefix('g')
                        .and_then(|n| n.parse::<usize>().ok())
                        .is_some_and(|n| n > 0 && n <= self.guards.len())
            };
            let unproven = self
                .requirements
                .iter()
                .enumerate()
                .filter_map(|(i, label)| {
                    let id = format!("r{}", i + 1);
                    (!cited.get(id.as_str()).is_some_and(|v| valid(v)))
                        .then(|| format!("{id}: {label}"))
                })
                .collect::<Vec<_>>();
            if self.requirements.is_empty() {
                return Err("No requirements declared. Start with require lines for every goal constraint, fact and destination.".into());
            }
            if !unproven.is_empty() && !self.best_effort {
                return Err(format!("Unproven requirements:\n{}\nContinue from this tab; apply missing filters/sorts and open required detail pages. Cite non-empty reads or passed gN guards from this run.", unproven.join("\n")));
            }
            if cited.keys().any(|id| {
                !self
                    .requirements
                    .iter()
                    .enumerate()
                    .any(|(i, _)| **id == format!("r{}", i + 1))
            }) {
                return Err("proved cites an unknown requirement".into());
            }
            // Every requirement already has a current, non-empty read or passed
            // guard citation. Citations ground freely formatted answers; copying
            // the proof value via a placeholder is optional, not a prose budget.
            let mut rest = answer;
            while let Some((_, tail)) = rest.split_once('{') {
                let (var, tail) = tail.split_once('}').ok_or("unclosed answer placeholder")?;
                if !vars.get(var).is_some_and(|v| !v.trim().is_empty()) {
                    return Err(format!("ungrounded answer placeholder {{{var}}}"));
                }
                rest = tail;
            }
            if answer.trim().is_empty() {
                return Err(
                    "Ungrounded answer: return an answer supported by the cited reads or guards."
                        .into(),
                );
            }
            self.unproven_requirements = unproven;
            if self.unproven_requirements.is_empty() {
                summary = Some(
                    self.requirements
                        .iter()
                        .enumerate()
                        .map(|(i, label)| {
                            let evidence = cited[format!("r{}", i + 1).as_str()];
                            let kind = if self.evidence_reads.contains(evidence) {
                                "read"
                            } else {
                                "guard"
                            };
                            (label.clone(), kind.to_string())
                        })
                        .collect(),
                );
            }
            answer
        } else {
            source
        };
        // Substitute once: page content containing braces is data, not another placeholder.
        let mut answer = String::new();
        let mut rest = source;
        while let Some((before, tail)) = rest.split_once('{') {
            answer.push_str(before);
            let Some((var, tail)) = tail.split_once('}') else {
                answer.push('{');
                rest = tail;
                break;
            };
            match vars.get(var) {
                Some(value) => answer.push_str(value),
                None => {
                    answer.push('{');
                    answer.push_str(var);
                    answer.push('}');
                }
            }
            rest = tail;
        }
        answer.push_str(rest);
        if self.best_effort && !self.unproven_requirements.is_empty() {
            answer = format!(
                "Best-effort answer (incomplete):\n{answer}\n\nUnproven requirements:\n{}",
                self.unproven_requirements
                    .iter()
                    .map(|r| format!("- {r}"))
                    .collect::<Vec<_>>()
                    .join("\n")
            );
        }
        self.proof_summary = summary;
        Ok(answer)
    }
    pub fn with_capture(mut self, capture: Capture) -> Self {
        self.capture = Some(capture);
        self
    }
    /// Cache identities only for refs actually shown to the model, using full names.
    pub async fn remember_brief(&mut self, brief: &str) -> Result<(), SurfaceError> {
        let refs: std::collections::HashSet<u64> = brief
            .lines()
            .filter_map(|l| l.split_whitespace().next()?.strip_prefix('e')?.parse().ok())
            .collect();
        let tree = self.surface.tree().await?;
        self.remember_hrefs(brief, &tree.url);
        self.brief_refs.extend(
            tree.root
                .walk()
                .filter(|n| refs.contains(&n.r#ref))
                .map(|n| (n.r#ref, (n.role.clone(), n.name.clone())))
                .collect::<HashMap<_, _>>(),
        );
        Ok(())
    }

    /// Reject clicks whose settled effect report contains no observable consequence.
    pub fn with_strict_effects(mut self, strict: bool) -> Self {
        self.strict_effects = strict;
        self
    }
    /// Called immediately before each statement executes (including batched actions).
    pub fn audit_event(&self, value: impl FnOnce() -> serde_json::Value) {
        if let Some(events) = &self.audit {
            events.lock().unwrap().push(value());
        }
    }

    pub fn with_progress(
        mut self,
        progress: impl Fn(usize, &Stmt) + Send + Sync + 'static,
    ) -> Self {
        self.progress = Some(Arc::new(progress));
        self
    }
    fn progress(&self, step: usize, stmt: &Stmt) {
        if let Some(progress) = &self.progress {
            progress(step, stmt);
        }
    }
    /// How long `expect` keeps re-checking before it fails (default ten seconds).
    pub fn with_expect_wait(mut self, wait: std::time::Duration) -> Self {
        self.expect_wait = wait;
        self
    }
    /// The program with every ref target that resolved during execution rewritten as a
    /// role-and-name target. Refs are per-document; this form replays on a fresh load.
    pub fn canonical_program(&self, program: &Program) -> Program {
        let fix = |t: &Target| -> Target {
            match t.r#ref.and_then(|r| self.canon.get(&r)) {
                Some(c) => c.clone(),
                None => t.clone(),
            }
        };
        Program {
            steps: program
                .steps
                .iter()
                .map(|s| match s {
                    Stmt::Click { target } => Stmt::Click {
                        target: fix(target),
                    },
                    Stmt::Fill {
                        target,
                        text,
                        submit,
                    } => Stmt::Fill {
                        target: fix(target),
                        text: text.clone(),
                        submit: *submit,
                    },
                    Stmt::Select { target, value } => Stmt::Select {
                        target: fix(target),
                        value: value.clone(),
                    },
                    Stmt::Expect {
                        url,
                        text,
                        target,
                        absent,
                    } => Stmt::Expect {
                        url: url.clone(),
                        text: text.clone(),
                        target: target.as_ref().map(fix),
                        absent: *absent,
                    },
                    Stmt::Read {
                        var,
                        target,
                        pattern,
                        all,
                        lines,
                    } => Stmt::Read {
                        var: var.clone(),
                        target: target.as_ref().map(fix),
                        pattern: pattern.clone(),
                        all: *all,
                        lines: *lines,
                    },
                    other => other.clone(),
                })
                .collect(),
        }
    }

    /// Configure parallel reads. A zero limit is clamped to one to avoid deadlock.
    pub fn with_tabs(mut self, tabs: Arc<dyn Tabs>, max_parallel: usize) -> Self {
        self.tabs = Some(tabs);
        self.max_parallel = max_parallel.max(1);
        self.pool.clear();
        self
    }
    async fn env<T>(
        &mut self,
        f: impl Future<Output = Result<T, SurfaceError>>,
    ) -> Result<T, String> {
        let start = Instant::now();
        let result = f.await;
        self.env_ms += start.elapsed().as_millis() as u64;
        result.map_err(surface_error)
    }
    /// Cookie banners and modal dialogs block the element the program wants. If one is on
    /// the page with a plain dismissal button, click it, settle, and let the caller retry once.
    async fn dismiss_dialog(&mut self) -> bool {
        const DISMISS: &[&str] = &[
            "accept all",
            "accept cookies",
            "accept",
            "allow all",
            "agree",
            "i agree",
            "ok",
            "got it",
            "close",
            "dismiss",
            "no thanks",
            "reject all",
            "reject",
            "i understand",
            "continue",
            "yes, i agree",
            "consent",
        ];
        self.tree = None;
        if self.observe().await.is_err() {
            return false;
        }
        let tree = self.tree.as_ref().unwrap();
        let mut target = None;
        for d in tree.root.walk().filter(|n| {
            matches!(n.role.as_str(), "dialog" | "alertdialog")
                || normalize(&n.name).contains("cookie")
                || normalize(&n.name).contains("consent")
        }) {
            if let Some(b) = d.walk().find(|b| {
                b.role == "button"
                    && DISMISS.iter().any(|w| {
                        let n = normalize(&b.name);
                        n == *w || n.starts_with(format!("{w} ").as_str())
                    })
            }) {
                target = Some(b.r#ref);
                break;
            }
        }
        let Some(r) = target else {
            return false;
        };
        let s = self.surface.clone();
        let ok = self
            .env(async move {
                s.click(r).await?;
                s.settle().await.map(|_| ())
            })
            .await
            .is_ok();
        self.tree = None;
        ok
    }

    async fn observe(&mut self) -> Result<(), String> {
        if self.tree.is_none() {
            let s = self.surface.clone();
            self.tree = Some(self.env(s.tree()).await?);
            self.observations += 1;
        }
        Ok(())
    }
    async fn brief(&mut self) -> String {
        let s = self.surface.clone();
        match self.env(s.verified_brief(1500)).await {
            Ok(text) => {
                self.observations += 1;
                let _ = self.remember_brief(&text).await;
                text
            }
            Err(e) => format!("(brief unavailable: {e})"),
        }
    }
    fn target_value(
        &self,
        target: &Target,
        vars: &HashMap<String, String>,
    ) -> Result<Target, String> {
        let Some(var) = &target.variable else {
            return Ok(target.clone());
        };
        let value = vars.get(var).ok_or_else(|| {
            format!("LookupError: variable {{{var}}} is unset; read {var} = <target> first")
        })?;
        if let Some((saved, r)) = self.line_targets.get(var) {
            if saved == value
                && self.tree.as_ref().is_some_and(|t| {
                    t.root.walk().any(|n| n.r#ref == *r)
                        || self
                            .queried_css
                            .get(r)
                            .is_some_and(|(url, _)| *url == t.url)
                })
            {
                return Ok(Target {
                    r#ref: Some(*r),
                    ..Default::default()
                });
            }
        }
        // Direct link reads include their href; actions still address the link's name.
        Ok(Target {
            name: value
                .split_once(" -> ")
                .map_or(value.as_str(), |(name, _)| name)
                .into(),
            ..Default::default()
        })
    }

    fn bind_targets(&self, stmt: &Stmt, vars: &HashMap<String, String>) -> Result<Stmt, String> {
        let mut stmt = stmt.clone();
        let target = match &mut stmt {
            Stmt::Click { target } | Stmt::Fill { target, .. } | Stmt::Select { target, .. } => {
                Some(target)
            }
            Stmt::Read { target, .. } | Stmt::Expect { target, .. } => target.as_mut(),
            _ => None,
        };
        if let Some(target) = target {
            *target = self.target_value(target, vars)?;
        }
        Ok(stmt)
    }

    async fn find_refs(&mut self, query: &str, by: &str) -> Result<Vec<u64>, String> {
        self.tree = None;
        self.observe().await?;
        let refs = match by {
            "text" => {
                if query.trim().is_empty() {
                    return Err("ValueError: find text cannot be empty".into());
                }
                self.tree
                    .as_ref()
                    .unwrap()
                    .root
                    .walk()
                    .filter(|n| {
                        n.r#ref > 0
                            && n.r#ref < webjit_core::SYNTHETIC_REF
                            && normalize(&n.name).contains(&normalize(query))
                    })
                    .take(100)
                    .map(|n| n.r#ref)
                    .collect::<Vec<_>>()
            }
            "css" => self.env(self.surface.clone().find_css(query)).await?,
            _ => return Err("ValueError: find by must be text or css".into()),
        };
        if by == "css" {
            let tree = self.tree.as_ref().unwrap();
            for r in &refs {
                self.queried_css
                    .insert(*r, (tree.url.clone(), query.into()));
            }
        }
        for node in self
            .tree
            .as_ref()
            .unwrap()
            .root
            .walk()
            .filter(|n| refs.contains(&n.r#ref))
        {
            self.brief_refs
                .insert(node.r#ref, (node.role.clone(), node.name.clone()));
        }
        Ok(refs)
    }

    fn resolve_action<'a>(
        &self,
        tree: &'a Tree,
        target: &Target,
    ) -> Result<&'a webjit_core::Node, SurfaceError> {
        let identity = target.r#ref.and_then(|r| self.brief_refs.get(&r));
        let direct = resolve(tree, target);
        if let Ok(node) = &direct {
            if identity.is_none_or(|(role, name)| node.role == *role && node.name == *name) {
                if !target.role.is_empty() && target.role != node.role {
                    self.audit_event(|| serde_json::json!({"kind":"role_substitution", "requested_role":target.role, "substituted_role":node.role, "label":node.name, "ref":node.r#ref}));
                }
                return direct;
            }
        }
        let Some((role, name)) = identity else {
            return direct;
        };
        if name.trim().is_empty() {
            return Err(SurfaceError::Lookup(
                "stale unnamed ref cannot be recovered".into(),
            ));
        }
        let candidates: Vec<_> = tree
            .root
            .walk()
            .filter(|n| {
                normalize(&n.name) == normalize(name) && webjit_core::compatible_role(role, &n.role)
            })
            .collect();
        // Ref recovery must not silently pick one of several same-label controls.
        if candidates.len() != 1 {
            return Err(SurfaceError::Lookup(format!(
                "stale ref {:?}: {} exact role/label replacements",
                target.r#ref,
                candidates.len()
            )));
        }
        let node = candidates[0];
        self.audit_event(|| serde_json::json!({"kind":"ref_recovered", "old_ref":target.r#ref, "ref":node.r#ref, "requested_role":role, "substituted_role":node.role, "label":name}));
        Ok(node)
    }

    async fn act(&mut self, batch: &[Stmt], start: usize) -> Result<(), String> {
        // Resolve the whole batch before issuing any action, so a missing trailing
        // target cannot leave an otherwise valid prefix partially executed.
        self.observe().await?;
        // CSS can ground a DOM node omitted by APC. Re-query that selector on
        // the same document before allowing a raw ref, rather than inventing a
        // synthetic accessibility node or accepting an arbitrary numeric ID.
        let mut raw_refs = std::collections::HashSet::new();
        for stmt in batch {
            if let Stmt::Click { target }
            | Stmt::Fill { target, .. }
            | Stmt::Select { target, .. } = stmt
            {
                if let Some(r) = target.r#ref {
                    if !self
                        .tree
                        .as_ref()
                        .unwrap()
                        .root
                        .walk()
                        .any(|n| n.r#ref == r)
                    {
                        if let Some((url, css)) = self.queried_css.get(&r).cloned() {
                            if url == self.tree.as_ref().unwrap().url
                                && self
                                    .env(self.surface.clone().find_css(&css))
                                    .await?
                                    .contains(&r)
                            {
                                raw_refs.insert(r);
                            }
                        }
                    }
                }
            }
        }
        let tree = self.tree.as_ref().unwrap();
        let previous_url = tree.url.clone();
        let refs = batch
            .iter()
            .map(|stmt| match stmt {
                Stmt::Click { target }
                | Stmt::Fill { target, .. }
                | Stmt::Select { target, .. } => {
                    if target.r#ref.is_some_and(|r| raw_refs.contains(&r)) {
                        Ok(target.r#ref)
                    } else {
                        self.resolve_action(tree, target)
                            .map(|n| Some(n.r#ref))
                            .map_err(surface_error)
                    }
                }
                _ => Ok(None),
            })
            .collect::<Result<Vec<_>, _>>()?;
        for (stmt, r) in batch.iter().zip(refs.iter()) {
            if let (
                Some(r),
                Stmt::Click { target } | Stmt::Fill { target, .. } | Stmt::Select { target, .. },
            ) = (r, stmt)
            {
                if target.r#ref.is_some() {
                    if let Some(c) = webjit_core::canonical(tree, *r) {
                        self.canon.insert(*r, c);
                    }
                }
            }
        }
        let native_clicks: Vec<_> = batch
            .iter()
            .zip(&refs)
            .map(|(stmt, r)| {
                if !matches!(stmt, Stmt::Click { .. }) {
                    return None;
                }
                let r = (*r)?;
                let node = tree.root.walk().find(|n| n.r#ref == r)?;
                let combo = tree.root.walk().find(|n| {
                    n.role == "combobox"
                        && n.walk()
                            .any(|c| c.role == "option" && (n.r#ref == r || c.r#ref == r))
                })?;
                let option = if node.role == "option" {
                    node
                } else {
                    // Opening a native select is unnecessary: keep its current selection.
                    combo
                        .walk()
                        .find(|n| n.role == "option" && n.states.iter().any(|s| s == "selected"))
                        .or_else(|| combo.walk().find(|n| n.role == "option"))?
                };
                Some((combo.r#ref, option.name.clone()))
            })
            .collect();
        let options: Vec<_> = refs
            .iter()
            .map(|r| {
                tree.root
                    .walk()
                    .any(|n| Some(n.r#ref) == *r && n.role == "option")
            })
            .collect();
        self.tree = None;
        let s = self.surface.clone();
        for (offset, (stmt, mut r)) in batch.iter().zip(refs).enumerate() {
            if let Stmt::Click { target }
            | Stmt::Fill { target, .. }
            | Stmt::Select { target, .. } = stmt
            {
                if target
                    .r#ref
                    .is_some_and(|id| self.brief_refs.contains_key(&id))
                {
                    let fresh = s.tree().await.map_err(surface_error)?;
                    r = Some(
                        self.resolve_action(&fresh, target)
                            .map_err(surface_error)?
                            .r#ref,
                    );
                }
            }
            let action_started = Instant::now();
            let settle_before = s.settle_time_ms();
            let mut effect = self
                .env(async {
                    match stmt {
                        Stmt::Click { .. } => {
                            if let Some((combo, value)) = &native_clicks[offset] {
                                s.select(*combo, value).await.map(Some)
                            } else {
                                s.click(r.unwrap()).await.map(Some).map_err(|e| {
                                    let message = e.to_string();
                                    if options[offset] && (message.contains("has no box") || message.contains("stable and visible") || message.contains("visible content quad")) {
                                        SurfaceError::Action("options of a native select are not clickable; use select <combobox> = \"<option>\"".into())
                                    } else { e }
                                })
                            }
                        },
                        Stmt::Fill { text, submit, .. } => {
                            s.fill(r.unwrap(), text, *submit).await.map(Some)
                        }
                        Stmt::Select { value, .. } => s.select(r.unwrap(), value).await.map(Some),
                        Stmt::Key { keys } => s.key(keys).await.map(Some),
                        Stmt::Scroll { dy } => {
                            s.scroll(*dy).await?;
                            Ok(None)
                        }
                        _ => unreachable!("only actions enter batches"),
                    }
                })
                .await;
            // Retry only a pre-dispatch identity failure, once. Never repeat an
            // action merely because its effect was unobserved or a timeout fired.
            if effect
                .as_ref()
                .err()
                .is_some_and(|e| e.contains("kInvalidDomNodeId") || e.contains("DOM.resolveNode"))
            {
                if let Stmt::Click { target }
                | Stmt::Fill { target, .. }
                | Stmt::Select { target, .. } = stmt
                {
                    let fresh = self.env(s.fresh_tree()).await?;
                    let recovered = self
                        .resolve_action(&fresh, target)
                        .map_err(surface_error)?
                        .r#ref;
                    self.audit_event(|| serde_json::json!({"kind":"invalid_node_retry", "old_ref":r, "ref":recovered}));
                    r = Some(recovered);
                    effect = self
                        .env(async {
                            match stmt {
                                Stmt::Click { .. } => s.click(recovered).await.map(Some),
                                Stmt::Fill { text, submit, .. } => {
                                    s.fill(recovered, text, *submit).await.map(Some)
                                }
                                Stmt::Select { value, .. } => {
                                    s.select(recovered, value).await.map(Some)
                                }
                                _ => unreachable!(),
                            }
                        })
                        .await;
                }
            }
            self.audit_event(|| serde_json::json!({"kind":"statement", "language":"dsl", "step":start+offset,
                "statement":crate::unparse(&Program {steps:vec![stmt.clone()]}), "target":r,
                "elapsed_ms":action_started.elapsed().as_secs_f64()*1000.,
                "settle_ms":s.settle_time_ms().zip(settle_before).map(|(end,start)|end-start),
                "status":if effect.is_ok() {"ok"} else {"error"}, "result":effect.as_ref().ok(), "deopt_reason":effect.as_ref().err()}));
            let effect = effect?;
            if let Some(effect) = effect {
                self.effects.push(StepEffect {
                    step: start + offset,
                    effect,
                });
                if (self.strict_effects || effect.obscured_bypassed) && !effect.any() {
                    if let Stmt::Click { target } = stmt {
                        return Err(format!(
                            "click had no effect on {}",
                            if let Some(r) = target.r#ref {
                                format!("e{r}")
                            } else {
                                format!("{} {}", target.role, webjit_core::quote(&target.name))
                            }
                        ));
                    }
                }
            }
        }
        let settle_started = Instant::now();
        let settled = self
            .env(async {
                s.settle().await?;
                Ok(())
            })
            .await;
        self.audit_event(|| {
            serde_json::json!({"kind":"batch_settle", "start_step":start,
            "statements":batch.len(), "settle_ms":settle_started.elapsed().as_secs_f64()*1000.,
            "deopt_reason":settled.as_ref().err()})
        });
        settled?;
        if batch.iter().any(|stmt| matches!(stmt, Stmt::Click { .. }))
            && self.env(s.url()).await? != previous_url
        {
            self.check_landing().await?;
        }
        Ok(())
    }

    async fn check(&mut self, stmt: &Stmt) -> Result<(), String> {
        let Stmt::Expect {
            url,
            text,
            target,
            absent,
        } = stmt
        else {
            unreachable!()
        };
        if let Some(pattern) = url {
            let s = self.surface.clone();
            let url = self.env(s.url()).await?;
            // Python ignores absent for URL guards.
            if !crate::glob::matches(pattern, &url) {
                return Err(format!(
                    "AssertionError: expect failed: url {} does not match {}",
                    repr(&url),
                    repr(pattern)
                ));
            }
        }
        let tree = self.tree.as_ref().unwrap();
        if let Some(text) = text {
            let present = normalize(&tree.root.text()).contains(&normalize(text));
            if present == *absent {
                return Err(format!(
                    "AssertionError: expect failed: text {} {}",
                    repr(text),
                    if present { "present" } else { "absent" }
                ));
            }
        }
        if let Some(target) = target {
            let resolved = self.resolve_action(tree, target);
            let present = resolved.is_ok();
            if present == *absent {
                return Err(format!(
                    "AssertionError: expect failed: target {} {} {}{}",
                    target.role,
                    repr(&target.name),
                    if present { "present" } else { "absent" },
                    resolved.err().map(|e| format!("; {e}")).unwrap_or_default()
                ));
            }
        }
        Ok(())
    }
    fn read(&self, stmt: &Stmt) -> Result<String, String> {
        let Stmt::Read {
            target,
            pattern,
            all,
            lines,
            ..
        } = stmt
        else {
            unreachable!()
        };
        let tree = self.tree.as_ref().unwrap();
        if let Some(target) = target {
            if *all {
                let mut out = Vec::new();
                for index in 0..500 {
                    let mut t = target.clone();
                    t.index = index;
                    match self.resolve_action(tree, &t) {
                        Ok(n) => out.push(n.text()),
                        Err(_) => break,
                    }
                }
                return Ok(out.join("\n"));
            }
            let node = match self.resolve_action(tree, target) {
                Ok(n) => n,
                // Pages without a landmark: reading `main`/`article` means the whole page.
                Err(_)
                    if target.name.is_empty()
                        && target.r#ref.is_none()
                        && matches!(target.role.as_str(), "main" | "article" | "document") =>
                {
                    &tree.root
                }
                Err(e) => return Err(surface_error(e)),
            };
            return Ok(if *lines { node.lines() } else { node.prose() });
        }
        if let Some(pattern) = pattern {
            let re = RegexBuilder::new(pattern)
                .case_insensitive(true)
                .dot_matches_new_line(true)
                .build()
                .map_err(|e| format!("RegexError: {e}"))?;
            // Prose has one block per line, so `^`/`$` and `[^\n]` behave as the model expects.
            let text = tree.root.prose();
            let m = re.captures(&text).ok_or_else(|| {
                format!(
                    "LookupError: pattern {} not found in page text",
                    repr(pattern)
                )
            })?;
            return m
                .get(if re.captures_len() > 1 { 1 } else { 0 })
                .map(|m| m.as_str().to_owned())
                .ok_or_else(|| "LookupError: first capture group did not participate".into());
        }
        Ok(tree.render())
    }
    async fn parallel(
        &mut self,
        steps: &[Stmt],
        group: &[(usize, usize)],
        vars: &mut HashMap<String, String>,
    ) -> Result<(), String> {
        let tabs = self.tabs.as_ref().unwrap();
        while self.pool.len() < group.len().min(self.max_parallel) {
            self.pool.push(tabs.open().await.map_err(surface_error)?);
        }
        let sem = Semaphore::new(self.pool.len());
        let free = Mutex::new(self.pool.clone());
        let start = Instant::now();
        let wait = self.expect_wait;
        let strict = self.strict_effects;
        let policy = self.navigation_policy.clone();
        let audit = self.audit.clone();
        let results = join_all(group.iter().map(|&(a, b)| {
            let sem = &sem;
            let free = &free;
            let policy = policy.clone();
            let audit = audit.clone();
            async move {
                let _permit = sem.acquire().await.expect("semaphore remains open");
                let surface = free.lock().await.pop().unwrap();
                let mut sub = Executor::new(surface.clone())
                    .with_expect_wait(wait)
                    .with_strict_effects(strict);
                sub.audit = audit;
                sub.navigation_policy = policy.clone();
                let mut program = Program {
                    steps: steps[a..b].to_vec(),
                };
                program.steps.push(Stmt::Return {
                    answer: String::new(),
                });
                // Box breaks the run -> parallel -> run recursive future type.
                let outcome = Box::pin(sub.run(&program, HashMap::new())).await;
                free.lock().await.push(surface);
                (a, outcome)
            }
        }))
        .await;
        self.env_ms += start.elapsed().as_millis() as u64;
        self.parallel_segments += group.len() as u32;
        self.observations += results.iter().map(|(_, o)| o.observations).sum::<u32>();
        for (a, o) in &results {
            self.effects.extend(o.effects.iter().cloned().map(|mut e| {
                e.step += a;
                e
            }));
            if o.status != Status::Done {
                return Err(format!(
                    "RuntimeError: parallel segment at step {} failed: {}",
                    a + o.step,
                    o.reason
                ));
            }
        }
        for (_, o) in results {
            vars.extend(o.vars);
        }
        Ok(())
    }
    pub async fn run(&mut self, program: &Program, vars: HashMap<String, String>) -> Outcome {
        self.begin_evidence_run();
        self.run_impl(program, vars, true).await
    }
    async fn run_impl(
        &mut self,
        program: &Program,
        mut vars: HashMap<String, String>,
        failure_brief: bool,
    ) -> Outcome {
        let groups: HashMap<_, _> = if self.tabs.is_some()
            && !self.evidence_mode()
            && !program
                .steps
                .iter()
                .any(|s| matches!(s, Stmt::Require { .. }))
        {
            parallel_groups(&program.steps).into_iter().collect()
        } else {
            HashMap::new()
        };
        let mut i = 0;
        let result: Result<String, String> = async {
            while i < program.steps.len() {
                if let Some(group) = groups.get(&i) {
                    self.parallel(&program.steps, group, &mut vars).await?;
                    i = group.last().unwrap().1;
                    continue;
                }
                if !program.steps[i].is_action() {
                    self.progress(i, &program.steps[i]);
                }
                let audit_step = i;
                let audit_start = Instant::now();
                let settle_before = self.surface.settle_time_ms();
                let step_result: Result<Option<String>, String> = async {
                match &program.steps[i] {
                    Stmt::Require { label } => {
                        if !self.requirements.contains(label) {
                            self.requirements.push(label.clone());
                        }
                    }
                    Stmt::Navigate { url } => {
                        let s = self.surface.clone();
                        let base = self.env(s.url()).await?;
                        self.allow_navigation(url, &base)?;
                        self.line_targets.clear();
                        self.tree = None;
                        let s = self.surface.clone();
                        self.env(async {
                            s.navigate(url).await?;
                            s.settle().await?;
                            Ok(())
                        })
                        .await?;
                        self.check_landing().await?;
                    }
                    stmt if stmt.is_action() => {
                        let mut j = i;
                        while j < program.steps.len() && program.steps[j].is_action() {
                            j += 1;
                            if matches!(
                                program.steps[j - 1],
                                Stmt::Click { .. } | Stmt::Fill { submit: true, .. }
                            ) {
                                break;
                            }
                        }
                        for (offset, stmt) in program.steps[i..j].iter().enumerate() {
                            self.progress(i + offset, stmt);
                        }
                        self.observe().await?;
                        let batch = program.steps[i..j]
                            .iter()
                            .map(|s| self.bind_targets(s, &vars))
                            .collect::<Result<Vec<_>, _>>()?;
                        if let Err(e) = self.act(&batch, i).await {
                            if e.starts_with("click had no effect")
                                || e.starts_with("ref e")
                                || e.starts_with("landed on an error page (")
                            {
                                if let Some(last) = self.effects.last() {
                                    i = last.step;
                                }
                                return Err(e);
                            }
                            if self.dismiss_dialog().await {
                                self.act(&batch, i).await?;
                            } else {
                                return Err(e);
                            }
                        }
                        i = j;
                        return Ok(None);
                    }
                    stmt @ Stmt::Expect { .. } => {
                        self.observe().await?;
                        let bound = self.bind_targets(stmt, &vars)?;
                        let stmt = &bound;
                        // A guard waits: dynamic content that arrives on a timer, with no
                        // network or mutation to settle on, gets up to ten seconds.
                        let deadline = std::time::Instant::now() + self.expect_wait;
                        loop {
                            self.observe().await?;
                            match self.check(stmt).await {
                                Ok(()) => break,
                                Err(e) if std::time::Instant::now() < deadline => {
                                    let _ = e;
                                    tokio::time::sleep(std::time::Duration::from_millis(250)).await;
                                    // Settle invalidates the surface's cached tree, so the
                                    // next observe sees content that arrived on a timer.
                                    let s = self.surface.clone();
                                    let _ = self.env(s.settle()).await;
                                    self.tree = None;
                                }
                                Err(e) => {
                                    if self.dismiss_dialog().await {
                                        self.observe().await?;
                                        self.check(stmt).await?;
                                        break;
                                    }
                                    return Err(e);
                                }
                            }
                        }
                        self.guards.push(crate::unparse(&Program {
                            steps: vec![stmt.clone()],
                        }));
                    }
                    stmt @ Stmt::Read { var, .. } => {
                        self.observe().await?;
                        let bound = self.bind_targets(stmt, &vars)?;
                        let stmt = &bound;
                        let value = match self.read(stmt) {
                            Ok(v) => v,
                            Err(e) => {
                                if self.dismiss_dialog().await {
                                    self.observe().await?;
                                    self.read(stmt)?
                                } else {
                                    return Err(e);
                                }
                            }
                        };
                        self.remember_hrefs(&value, &self.tree.as_ref().unwrap().url);
                        self.line_targets.remove(var);
                        if let Stmt::Read {
                            target: Some(target),
                            lines: true,
                            ..
                        } = stmt
                        {
                            if let Ok(node) = resolve(self.tree.as_ref().unwrap(), target) {
                                if let Some(first) = node.walk().find(|n| {
                                    !n.name.is_empty() || n.value.is_some() || n.href.is_some()
                                }) {
                                    self.line_targets
                                        .insert(var.clone(), (value.clone(), first.r#ref));
                                }
                            }
                        }
                        self.evidence_reads.insert(var.clone());
                        vars.insert(var.clone(), value);
                    }
                    Stmt::Data {
                        operation,
                        var,
                        expr,
                    } => {
                        if operation == "find" {
                            let (by, query) = expr.split_once(' ').ok_or("find needs text or css and a quoted query")?;
                            let query = crate::parser::unquote(query.trim());
                            let refs = self.find_refs(&query, by).await?;
                            let tree = self.tree.as_ref().unwrap();
                            let value = refs.iter().map(|r| tree.root.walk().find(|n| n.r#ref == *r).map(|n| n.line()).unwrap_or_else(|| format!("e{r}"))).collect::<Vec<_>>().join("\n");
                            if let Some(r) = refs.first() { self.line_targets.insert(var.clone(), (value.clone(), *r)); }
                            // Finding a control is not evidence for the goal's factual requirements.
                            vars.insert(var.clone(), value);
                            return Ok(None);
                        }
                        let s = self.surface.clone();
                        let value = match operation.as_str() {
                            "requests" => {
                                self.env(s.requests((!expr.is_empty()).then_some(expr.as_str())))
                                    .await?
                            }
                            "fetch" => {
                                self.env(s.fetch(
                                    expr,
                                    "GET",
                                    serde_json::Value::Null,
                                    serde_json::Value::Null,
                                    false,
                                ))
                                .await?
                            }
                            "js" => {
                                self.tree = None;
                                self.env(s.js(expr)).await?
                            }
                            _ => return Err("unknown data operation".into()),
                        };
                        self.evidence_reads.insert(var.clone());
                        vars.insert(var.clone(), value.to_string());
                    }
                    Stmt::Screenshot => {
                        let capture = self
                            .capture
                            .as_ref()
                            .ok_or("screenshot capture unavailable")?;
                        capture().await?;
                    }
                    Stmt::Return { answer } => {
                        return if failure_brief {
                            self.checked_answer(answer, &vars).map(Some)
                        } else {
                            Ok(Some(String::new()))
                        };
                    }
                    _ => unreachable!("all statement variants handled"),
                }
                Ok(None)
                }.await;
                if !program.steps[audit_step].is_action() || step_result.is_err() {
                    self.audit_event(|| serde_json::json!({"kind":"statement", "language":"dsl",
                        "step":audit_step, "synthetic": !failure_brief && matches!(program.steps[audit_step], Stmt::Return {..}), "statement":crate::unparse(&Program { steps:vec![program.steps[audit_step].clone()] }),
                        "elapsed_ms":audit_start.elapsed().as_secs_f64()*1000.,
                        "settle_ms":self.surface.settle_time_ms().zip(settle_before).map(|(end,start)|end-start),
                        "reads":vars, "status":if step_result.is_ok() {"ok"} else {"error"}, "result":step_result.as_ref().ok(), "deopt_reason":step_result.as_ref().err(),
                        "proofs":self.proof_summary(), "evidence_required":self.evidence_mode(), "evidence_contract_verdict":
                            if matches!(program.steps[audit_step], Stmt::Return {..}) {
                                Some(if step_result.is_ok() {"accepted"} else {"rejected"})
                            } else {None}}));
                }
                if let Some(answer) = step_result? { return Ok(answer); }
                if i == audit_step { i += 1; }
            }
            Err("program ended without return".into())
        }
        .await;
        let (status, answer, reason, brief) = match result {
            Ok(answer) => (Status::Done, answer, String::new(), String::new()),
            Err(reason) => (
                Status::Deopt,
                String::new(),
                reason,
                if failure_brief {
                    self.brief().await
                } else {
                    String::new()
                },
            ),
        };
        Outcome {
            effects: self.effects.clone(),
            status,
            answer,
            step: i,
            reason,
            vars,
            brief,
            env_ms: self.env_ms,
            observations: self.observations,
            parallel_segments: self.parallel_segments,
        }
    }
}

struct RunningSegment {
    start: usize,
    task: tokio::task::JoinHandle<(Outcome, Instant, Instant)>,
}

impl Executor {
    async fn stream_chunk(
        &mut self,
        steps: &[Stmt],
        start: usize,
        vars: &mut HashMap<String, String>,
    ) -> Result<(), (usize, String)> {
        let count = steps.len();
        let progress = self.progress.take();
        if let Some(p) = progress.clone() {
            self.progress = Some(Arc::new(move |i, s| {
                if i < count {
                    p(start + i, s);
                }
            }));
        }
        let mut program = Program {
            steps: steps.to_vec(),
        };
        program.steps.push(Stmt::Return {
            answer: String::new(),
        });
        let effect_start = self.effects.len();
        let outcome = self.run_impl(&program, vars.clone(), false).await;
        for entry in &mut self.effects[effect_start..] {
            entry.step += start;
        }
        self.progress = progress;
        *vars = outcome.vars;
        if outcome.status == Status::Done {
            Ok(())
        } else {
            Err((start + outcome.step, outcome.reason))
        }
    }

    async fn finish_segments(
        &mut self,
        running: &mut Vec<RunningSegment>,
        vars: &mut HashMap<String, String>,
    ) -> Result<(), (usize, String)> {
        let mut results = Vec::new();
        let mut failure = None;
        let mut intervals = Vec::new();
        for segment in running.drain(..) {
            match segment.task.await {
                Ok((o, a, b)) => {
                    intervals.push((a, b));
                    self.effects.extend(o.effects.iter().cloned().map(|mut e| {
                        e.step += segment.start;
                        e
                    }));
                    self.observations += o.observations;
                    self.parallel_segments += 1;
                    if o.status != Status::Done && failure.is_none() {
                        let step = segment.start + o.step;
                        failure = Some((
                            step,
                            format!(
                                "RuntimeError: parallel segment at step {step} failed: {}",
                                o.reason
                            ),
                        ));
                    }
                    results.push(o);
                }
                Err(e) if failure.is_none() => {
                    failure = Some((segment.start, format!("RuntimeError: {e}")))
                }
                Err(_) => {}
            }
        }
        // Count concurrent helper work once, excluding time waiting for model lines.
        intervals.sort_by_key(|(a, _)| *a);
        let mut end = None;
        for (a, b) in intervals {
            let a = end.map_or(a, |e: Instant| a.max(e));
            if b > a {
                self.env_ms += (b - a).as_millis() as u64;
            }
            end = Some(end.map_or(b, |e: Instant| e.max(b)));
        }
        if let Some(e) = failure {
            return Err(e);
        }
        for o in results {
            vars.extend(o.vars);
        }
        Ok(())
    }

    /// Execute complete lines as they arrive. Only action batches and candidate
    /// independent navigate/read segments need lookahead.
    pub async fn run_stream(
        &mut self,
        mut lines: tokio::sync::mpsc::Receiver<String>,
        mut vars: HashMap<String, String>,
    ) -> Outcome {
        self.begin_evidence_run();
        let sem = Arc::new(Semaphore::new(self.max_parallel));
        let free = Arc::new(Mutex::new(std::mem::take(&mut self.pool)));
        let mut running = Vec::new();
        let mut pending: Vec<Stmt> = Vec::new();
        let mut pending_start = 0;
        let mut step = 0;
        let result: Result<String, (usize, String)> = async {
            while let Some(line) = lines.recv().await {
                if line.trim().is_empty() || line.trim().starts_with('#') {
                    continue;
                }
                let stmt = crate::parse(&line)
                    .map_err(|e| (step, format!("ParseError: {e}")))?
                    .steps
                    .remove(0);
                if step >= 60 {
                    return Err((step, "ParseError: program exceeds 60 statements".into()));
                }
                if variable_target(&stmt) {
                    self.finish_segments(&mut running, &mut vars).await?;
                    if !pending.is_empty() {
                        self.stream_chunk(&pending, pending_start, &mut vars)
                            .await?;
                        pending.clear();
                    }
                }
                let pure = pending
                    .first()
                    .is_some_and(|s| matches!(s, Stmt::Navigate { .. }));
                if pure
                    && matches!(stmt, Stmt::Navigate { .. })
                    && self.tabs.is_some()
                    && !self.evidence_mode()
                {
                    let steps = std::mem::take(&mut pending);
                    let tabs = self.tabs.clone().unwrap();
                    let sem = sem.clone();
                    let free = free.clone();
                    let wait = self.expect_wait;
                    let strict = self.strict_effects;
                    let start = pending_start;
                    let progress = self.progress.clone();
                    let audit = self.audit.clone();
                    let policy = self.navigation_policy.clone();
                    let task = tokio::spawn(async move {
                        let _permit = sem.acquire().await.expect("stream semaphore open");
                        let began = Instant::now();
                        let cached = free.lock().await.pop();
                        let surface = match cached {
                            Some(s) => Ok(s),
                            None => tabs.open().await,
                        };
                        let mut sub = Executor::new(match surface {
                            Ok(s) => s,
                            Err(e) => {
                                // An open error has no helper surface for a brief.
                                return (
                                    Outcome {
                                        effects: Vec::new(),
                                        status: Status::Deopt,
                                        answer: String::new(),
                                        step: 0,
                                        reason: surface_error(e),
                                        vars: HashMap::new(),
                                        brief: String::new(),
                                        env_ms: 0,
                                        observations: 0,
                                        parallel_segments: 0,
                                    },
                                    began,
                                    Instant::now(),
                                );
                            }
                        })
                        .with_expect_wait(wait)
                        .with_strict_effects(strict);
                        sub.audit = audit;
                        sub.navigation_policy = policy;
                        let count = steps.len();
                        if let Some(p) = progress {
                            sub.progress = Some(Arc::new(move |i, s| {
                                if i < count {
                                    p(start + i, s);
                                }
                            }));
                        }
                        let mut program = Program { steps };
                        program.steps.push(Stmt::Return {
                            answer: String::new(),
                        });
                        let o = sub.run_impl(&program, HashMap::new(), false).await;
                        free.lock().await.push(sub.surface.clone());
                        (o, began, Instant::now())
                    });
                    running.push(RunningSegment { start, task });
                } else if pure && matches!(stmt, Stmt::Expect { .. } | Stmt::Read { .. }) {
                    pending.push(stmt);
                    step += 1;
                    continue;
                } else if !pure && stmt.is_action() {
                    // Keep consecutive actions in one atomic batch.
                } else if !pending.is_empty() {
                    self.finish_segments(&mut running, &mut vars).await?;
                    self.stream_chunk(&pending, pending_start, &mut vars)
                        .await?;
                    pending.clear();
                }
                // Read-only candidates remain buffered until their boundary is known.
                if matches!(stmt, Stmt::Navigate { .. })
                    && self.tabs.is_some()
                    && !self.evidence_mode()
                {
                    pending_start = step;
                    pending.push(stmt);
                } else if stmt.is_action() {
                    if pending.is_empty() {
                        pending_start = step;
                    }
                    let flush =
                        matches!(stmt, Stmt::Click { .. } | Stmt::Fill { submit: true, .. });
                    pending.push(stmt);
                    if flush {
                        self.finish_segments(&mut running, &mut vars).await?;
                        self.stream_chunk(&pending, pending_start, &mut vars)
                            .await?;
                        pending.clear();
                    }
                } else {
                    self.finish_segments(&mut running, &mut vars).await?;
                    if let Stmt::Return { mut answer } = stmt {
                        self.progress(
                            step,
                            &Stmt::Return {
                                answer: answer.clone(),
                            },
                        );
                        while let Some(line) = lines.recv().await {
                            answer.push('\n');
                            answer.push_str(&line);
                        }
                        answer = answer.trim().into();
                        let checked = self.checked_answer(&answer, &vars);
                        self.audit_event(|| serde_json::json!({"kind":"statement", "language":"dsl", "step":step,
                            "statement":format!("return {answer}"), "result":checked.as_ref().ok(),
                            "deopt_reason":checked.as_ref().err(), "proofs":self.proof_summary(), "evidence_required":self.evidence_mode(),
                            "evidence_contract_verdict":if checked.is_ok() {"accepted"} else {"rejected"},
                            "settle_ms":0}));
                        return checked.map_err(|e| (step, e));
                    }
                    self.stream_chunk(&[stmt], step, &mut vars).await?;
                }
                step += 1;
            }
            self.finish_segments(&mut running, &mut vars).await?;
            if !pending.is_empty() {
                self.stream_chunk(&pending, pending_start, &mut vars)
                    .await?;
            }
            Err((step, "program ended without return".into()))
        }
        .await;
        // Never leave helper tasks running after deopt, including malformed input.
        let cleanup = self.finish_segments(&mut running, &mut vars).await;
        self.pool = std::mem::take(&mut *free.lock().await);
        let result = match (result, cleanup) {
            (Ok(_), Err(e)) => Err(e),
            (Err(a), Err(b)) => Err(if a.0 <= b.0 { a } else { b }),
            (r, _) => r,
        };
        let (status, answer, reason, brief) = match result {
            Ok(a) => (Status::Done, a, String::new(), String::new()),
            Err((i, reason)) => {
                step = i;
                (Status::Deopt, String::new(), reason, self.brief().await)
            }
        };
        Outcome {
            effects: self.effects.clone(),
            status,
            answer,
            step,
            reason,
            vars,
            brief,
            env_ms: self.env_ms,
            observations: self.observations,
            parallel_segments: self.parallel_segments,
        }
    }
}

#[path = "python.rs"]
mod python;
pub use python::StatementChunks;
