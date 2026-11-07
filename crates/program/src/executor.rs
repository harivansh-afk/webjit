use futures_util::future::join_all;
use regex::RegexBuilder;
use serde::{Deserialize, Serialize};
use std::{collections::HashMap, future::Future, sync::Arc, time::Instant};
use tokio::sync::{Mutex, Semaphore};
use webjit_core::{
    normalize, resolve, Effect, Ref, Stmt, Surface, SurfaceError, Tabs, Target, Tree,
};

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
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub repaired: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Outcome {
    #[serde(default)]
    pub effects: Vec<StepEffect>,
    pub replay_prefix: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub failure: Option<RuntimeFailure>,
    pub status: Status,
    pub answer: String,
    pub step: usize,
    pub reason: String,
    pub vars: HashMap<String, String>,
    pub brief: String,
    pub env_ms: u64,
    #[serde(default)]
    pub host_calls: Vec<serde_json::Value>,
    pub observations: u32,
    pub parallel_segments: u32,
}

pub type RefMemory = Arc<std::sync::Mutex<HashMap<webjit_core::Ref, (String, String)>>>;

/// Optional recorder at the settled action boundary. The observer never executes
/// actions; a storage failure is reported without retrying the browser action.
pub type TransitionObserver = Arc<
    dyn Fn(
            Tree,
            serde_json::Value,
            Tree,
        ) -> std::pin::Pin<Box<dyn Future<Output = Result<(), String>> + Send>>
        + Send
        + Sync,
>;

pub type Capture = Arc<
    dyn Fn() -> std::pin::Pin<Box<dyn Future<Output = Result<(), String>> + Send>> + Send + Sync,
>;

/// Optional browser-specific materialization; test surfaces already supply full trees.
pub type ReadTree = Arc<
    dyn Fn(
            Option<Target>,
        ) -> std::pin::Pin<Box<dyn Future<Output = Result<Tree, SurfaceError>> + Send>>
        + Send
        + Sync,
>;

/// Scroll position is renderer evidence unavailable in an accessibility tree.
pub type ScrollAction = Arc<
    dyn Fn(
            i64,
        ) -> std::pin::Pin<
            Box<dyn Future<Output = Result<serde_json::Value, SurfaceError>> + Send>,
        > + Send
        + Sync,
>;

pub type RevealTarget = Arc<
    dyn Fn(
            webjit_core::Ref,
        ) -> std::pin::Pin<Box<dyn Future<Output = Result<(), SurfaceError>> + Send>>
        + Send
        + Sync,
>;

pub fn effect_report(kind: &str, target: &str, effect: Effect) -> serde_json::Value {
    let changed = visible_effect(&effect) || (kind == "key" && effect.focus_moved);
    serde_json::json!({"kind":kind,"target":target,"outcome":if changed {"effect"} else {"no_effect"},
        "effect":effect,"reason":(!changed).then(|| format!("{kind} had no effect on {target}; inspect the target and choose another action"))})
}

fn completeness(reason: Option<&str>) -> serde_json::Value {
    serde_json::json!({"complete": reason.is_none(), "reason":reason,
        "continuation":reason.map(|_| serde_json::json!({"command":["get","text"]}))})
}
fn target_text(target: &Target) -> String {
    target.text()
}
fn visible_effect(effect: &Effect) -> bool {
    effect.dom_mutated || effect.value_changed || effect.url_changed || effect.navigation_started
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

/// Shared across parallel navigation segments in a single program.
#[derive(Default)]
struct NavigationPolicy {
    bytes: usize,
    hosts: std::collections::BTreeSet<String>,
    seen: std::collections::HashSet<String>,
}
type SharedNavigationPolicy = Arc<std::sync::Mutex<NavigationPolicy>>;

fn address(value: &str, base: &str) -> Option<url::Url> {
    let url = url::Url::parse(value)
        .or_else(|_| url::Url::parse(base)?.join(value))
        .ok()?;
    matches!(url.scheme(), "http" | "https").then_some(url)
}

/// Missing landmarks mean the document for reads; actions still resolve strictly.
fn resolve_read<'a>(
    tree: &'a Tree,
    target: &Target,
) -> Result<&'a webjit_core::Node, SurfaceError> {
    resolve(tree, target).or_else(|e| {
        if target.name.is_empty()
            && target.r#ref.is_none()
            && target.index == 0
            && matches!(
                target.role.as_str(),
                "main"
                    | "form"
                    | "article"
                    | "document"
                    | "banner"
                    | "navigation"
                    | "complementary"
                    | "contentinfo"
                    | "search"
                    | "region"
            )
        {
            Ok(&tree.root)
        } else {
            Err(e)
        }
    })
}

/// Stateful executor. Tree caching, environment time and counters persist across runs,
/// as in the prototype. Variables are supplied explicitly and returned in the outcome.
#[path = "write_contract.rs"]
pub(crate) mod write_contract;

mod budget;
mod failure;
mod read_matches;
use budget::{FetchBody, FetchBudget, HostBudget};
pub use budget::{FETCH_DATA_LIMIT, FETCH_EXCERPT, HOST_EVIDENCE_LIMIT};
pub use failure::{DispatchPhase, FailureClass, RuntimeFailure};

pub struct Executor {
    host_budget: HostBudget,
    fetch_budget: FetchBudget,
    /// Fetch bodies of this run, charged to the fetch budget rather than host evidence.
    fetch_bodies: Vec<FetchBody>,
    dispatch_phase: DispatchPhase,
    failure: Option<RuntimeFailure>,
    transition_observer: Option<TransitionObserver>,
    writes: write_contract::Writes,
    functions: functions::FunctionState,
    pub save: Option<String>,
    pub function_events: Vec<serde_json::Value>,
    pub data_reads: Vec<(usize, String, bool)>,
    pub used_data: Vec<String>,
    sdk: Option<crate::sdk::Sdk>,
    sdk_loaded: bool,
    sdk_url: Option<String>,
    sdk_responses: HashMap<String, (String, serde_json::Value)>,
    pub sdk_calls: usize,
    pub fetch_records: Vec<serde_json::Value>,
    pub sdk_events: Vec<serde_json::Value>,
    pub sdk_warnings: Vec<String>,

    navigation_policy: Option<SharedNavigationPolicy>,
    effects: Vec<StepEffect>,
    surface: Arc<dyn Surface>,
    read_tree: Option<ReadTree>,
    /// The browser callback has already applied the selector's document index.
    read_scope: Option<(Target, Ref)>,
    scroll_action: Option<ScrollAction>,
    reveal_target: Option<RevealTarget>,
    prepare_target: Option<PrepareTarget>,
    pub evidence_log: Vec<serde_json::Value>,
    pub action_outcomes: Vec<serde_json::Value>,
    pending_action_error: Option<String>,
    collection_pages: std::collections::HashSet<String>,
    tabs: Option<Arc<dyn Tabs>>,
    max_parallel: usize,
    pool: Vec<Arc<dyn Surface>>,
    tree: Option<Tree>,
    env_ms: u64,
    observations: u32,
    parallel_segments: u32,
    expect_wait: std::time::Duration,
    capture: Option<Capture>,
    /// First emitted node of a structured read, paired with the value to reject stale bindings.
    line_targets: HashMap<String, (String, webjit_core::Ref)>,
    /// Ref targets that resolved, as structural selectors so the program can be
    /// stored, or the reason the ref cannot be rewritten.
    canon: std::collections::HashMap<webjit_core::Ref, Result<Target, String>>,
    /// Replay only: stored target text to (target as recorded, recorded excerpt).
    /// A live empty read where the recording was not is target drift.
    recorded_reads: HashMap<String, (String, String)>,
    brief_refs: RefMemory,
    queried_css: HashMap<webjit_core::Ref, (String, String)>,
    proof_summary: Option<std::collections::BTreeMap<String, String>>,
    task: String,
    evidence: Vec<String>,
    pub unverified: Vec<String>,
    pub first_navigation: Option<String>,
    action_serial: u64,
    guards: Vec<String>,
    call_position: usize,
    repaired_targets: HashMap<usize, Target>,
    failure_target: Option<Target>,
}

mod action_targets;
#[path = "executor/actionability.rs"]
mod actionability;
pub use actionability::{PreparationError, PrepareTarget};
mod actions;
mod guards;
mod navigation;
mod observations;
mod parallel;
mod state;

#[path = "python.rs"]
mod python;

#[path = "validation.rs"]
mod validation;

#[path = "functions.rs"]
pub(crate) mod functions;
