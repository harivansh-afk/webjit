use futures_util::future::join_all;
use regex::RegexBuilder;
use serde::{Deserialize, Serialize};
use std::{collections::HashMap, future::Future, sync::Arc, time::Instant};
use tokio::sync::{Mutex, Semaphore};
use webjit_core::{normalize, resolve, Effect, Stmt, Surface, SurfaceError, Tabs, Target, Tree};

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
    if let Some(r) = target.r#ref {
        return format!("e{r}");
    }
    if target.name.is_empty() {
        return target.role.clone();
    }
    format!("{} {}", target.role, webjit_core::quote(&target.name))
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
mod write_contract;

pub struct Executor {
    transition_observer: Option<TransitionObserver>,
    writes: write_contract::Writes,
    reuse: reuse::ReuseState,
    sdk: Option<crate::sdk::Sdk>,
    sdk_loaded: bool,
    sdk_url: Option<String>,
    sdk_responses: HashMap<String, (String, serde_json::Value)>,
    pub sdk_calls: usize,
    pub sdk_events: Vec<serde_json::Value>,
    pub sdk_warnings: Vec<String>,

    navigation_policy: Option<SharedNavigationPolicy>,
    effects: Vec<StepEffect>,
    surface: Arc<dyn Surface>,
    read_tree: Option<ReadTree>,
    scroll_action: Option<ScrollAction>,
    reveal_target: Option<RevealTarget>,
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
    /// Ref targets that resolved, as role-and-name targets, so the program can be stored.
    canon: std::collections::HashMap<webjit_core::Ref, Target>,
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
impl Executor {
    pub fn new(surface: Arc<dyn Surface>) -> Self {
        Self {
            writes: Default::default(),
            reuse: Default::default(),
            sdk: None,
            sdk_loaded: false,
            sdk_url: None,
            sdk_responses: HashMap::new(),
            sdk_calls: 0,
            sdk_events: Vec::new(),
            sdk_warnings: Vec::new(),
            navigation_policy: None,
            transition_observer: None,
            proof_summary: None,
            task: String::new(),
            evidence: Vec::new(),
            unverified: Vec::new(),
            first_navigation: None,
            action_serial: 0,
            guards: Vec::new(),
            effects: Vec::new(),
            surface,
            read_tree: None,
            scroll_action: None,
            reveal_target: None,
            evidence_log: Vec::new(),
            action_outcomes: Vec::new(),
            pending_action_error: None,
            collection_pages: Default::default(),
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
            capture: None,
            call_position: 0,
            repaired_targets: Default::default(),
            failure_target: None,
        }
    }

    pub fn with_read_tree(mut self, read: ReadTree) -> Self {
        self.read_tree = Some(read);
        self
    }

    pub fn with_scroll_action(mut self, action: ScrollAction) -> Self {
        self.scroll_action = Some(action);
        self
    }

    pub fn with_reveal_target(mut self, reveal: RevealTarget) -> Self {
        self.reveal_target = Some(reveal);
        self
    }

    fn record_observation(&mut self, kind: &str, target: &str, text: &str, reason: Option<&str>) {
        self.evidence_log.push(
            serde_json::json!({"sequence":self.evidence_log.len() + self.action_outcomes.len(), "kind":kind, "target":target, "text":text,
            "ready":!matches!(reason, Some("pending_render" | "budget")), "completeness":completeness(reason)}),
        );
    }

    fn record_action(&mut self, mut report: serde_json::Value) {
        report["sequence"] =
            serde_json::json!(self.evidence_log.len() + self.action_outcomes.len());
        self.action_outcomes.push(report);
    }

    pub fn with_transition_observer(mut self, observer: TransitionObserver) -> Self {
        self.transition_observer = Some(observer);
        self
    }

    async fn record_transition(&self, before: Option<Tree>, report: &mut serde_json::Value) {
        if report["outcome"] != "effect" {
            return;
        }
        let (Some(observer), Some(before)) = (&self.transition_observer, before) else {
            return;
        };
        let result = async {
            if !self.surface.settle().await.map_err(surface_error)? {
                return Err("graph not recorded: page is still rendering; retry observation after it settles".into());
            }
            let after = self.surface.fresh_tree().await.map_err(surface_error)?;
            observer(before, report.clone(), after).await
        }.await;
        if let Err(error) = result {
            report["graph_error"] = serde_json::json!(error);
        }
    }

    async fn ready(&mut self, kind: &str, target: &str) -> Result<(), String> {
        let surface = self.surface.clone();
        if self.env(surface.settle()).await? {
            self.tree = None;
            return Ok(());
        }
        self.record_observation(kind, target, "", Some("pending_render"));
        Err("incomplete pending_render: content is still loading; retry after it renders".into())
    }

    fn rendered_tree(&mut self, kind: &str, target: &str) -> Result<(), String> {
        if self
            .tree
            .as_ref()
            .is_some_and(|t| t.root.states.iter().any(|s| s == "pending_render"))
        {
            self.record_observation(kind, target, "", Some("pending_render"));
            return Err("incomplete pending_render: content changed during observation; retry after it settles".into());
        }
        Ok(())
    }

    fn incomplete_tree(&mut self, kind: &str, target: &str) -> Result<(), String> {
        self.rendered_tree(kind, target)?;
        let tree = self.tree.as_ref().unwrap();
        if tree.root.states.iter().any(|s| s == "partial") {
            let text = tree.root.prose();
            self.record_observation(kind, target, &text, Some("partial_tree"));
            return Err("incomplete partial_tree: absence or a count requires complete evidence; select a subtree with find(css) and read it".into());
        }
        Ok(())
    }

    fn count_evidence(&mut self, answer: &str) -> Result<(), String> {
        let count = regex::Regex::new(
            r"(?i)^(?:\d+)$|\b(?:no|none|zero)\b|\b\d+\s+(?:results?|products?|items?|records?|programs?|dates?)\b",
        )
        .unwrap();
        let range = regex::Regex::new(r"(?i)\b(?:through|until|between|all|every|entire|complete)\b|\bfrom\b.+\bto\b|\d\s*[-–]\s*\d").unwrap().is_match(answer);
        if !count.is_match(answer) && !range {
            return Ok(());
        }
        // A later read supersedes only the same scope. An unrelated heading
        // cannot turn a truncated availability response into a complete range.
        for (i, observation) in self.evidence_log.iter().enumerate() {
            if observation["completeness"]["complete"] != false || observation["kind"] == "brief" {
                continue;
            }
            let superseded = self.evidence_log[i + 1..].iter().any(|later| {
                later["completeness"]["complete"] == true
                    && later["target"] == observation["target"]
                    && later["kind"] == observation["kind"]
            });
            if !superseded {
                return Err(format!("incomplete {}: absence, counts and ranges require complete evidence for {}; retrieve the remainder or narrow the claim to observed content", observation["completeness"]["reason"].as_str().unwrap_or("evidence"), observation["target"]));
            }
        }
        if let Some(observation) = self
            .evidence_log
            .iter()
            .rev()
            .find(|o| o["kind"] == "brief" && o["completeness"]["complete"] == false)
        {
            // A subsequent complete read supersedes the brief's limited scope.
            let last = self.evidence_log.iter().rposition(|o| {
                matches!(
                    o["kind"].as_str(),
                    Some("read" | "read_all" | "read_lines" | "table" | "read_re")
                )
            });
            let brief = self
                .evidence_log
                .iter()
                .rposition(|o| o == observation)
                .unwrap();
            if last.is_none_or(|last| last < brief) {
                return Err("incomplete brief: a bounded overview cannot prove absence, a count or a range; use read/read_all".into());
            }
        }
        if self.tree.is_some() {
            self.incomplete_tree("count", "document")?;
        }
        let Some(tree) = &self.tree else {
            return Ok(());
        };
        let text = tree.root.prose();
        let more_items = tree.root.walk().find(|n| {
            matches!(n.role.as_str(), "button" | "link")
                && !n.states.iter().any(|s| s == "disabled")
                && normalize(&n.name).contains("load more")
        });
        let pages = regex::Regex::new(r"(?i)page\s+(\d+)\s+of\s+(\d+)").unwrap();
        let missing_page = pages.captures(&text).and_then(|c| {
            let total = c[2].parse::<usize>().unwrap_or(0);
            (1..=total).find(|page| {
                !self.collection_pages.contains(&format!(
                    "{}#{page}",
                    tree.url.split('?').next().unwrap_or(&tree.url)
                ))
            })
        });
        let unnumbered_next = pages
            .captures(&text)
            .is_none()
            .then(|| {
                tree.root.walk().find(|n| {
                    matches!(n.role.as_str(), "button" | "link")
                        && matches!(normalize(&n.name).as_str(), "next" | "next page")
                        && !n.states.iter().any(|s| s == "disabled")
                })
            })
            .flatten();
        let next = more_items.or(unnumbered_next).or_else(|| {
            missing_page.and_then(|page| {
                tree.root.walk().find(|n| {
                    matches!(n.role.as_str(), "button" | "link")
                        && (normalize(&n.name) == format!("page {page}")
                            || matches!(normalize(&n.name).as_str(), "next" | "next page"))
                        && !n.states.iter().any(|s| s == "disabled")
                })
            })
        });
        let continuation = next.map(|n| serde_json::json!({"command":["click",format!("{} {}", n.role, webjit_core::quote(&n.name))]}));
        let reason = if more_items.is_some() {
            Some("more_items")
        } else if missing_page.is_some() || unnumbered_next.is_some() {
            Some("more_pages")
        } else {
            None
        };
        if let Some(reason) = reason {
            self.record_observation("count", "document", &text, Some(reason));
            if let Some(continuation) = continuation {
                self.evidence_log.last_mut().unwrap()["completeness"]["continuation"] =
                    continuation;
            }
            return Err(format!(
                "incomplete {reason}: retrieve the remaining records before claiming a total"
            ));
        }
        Ok(())
    }

    /// Load a known destination's SDK before a program navigates there from a blank tab.
    pub fn with_sdk_url(mut self, url: Option<&str>) -> Self {
        self.sdk_url = url.map(str::to_owned);
        self
    }
    pub fn with_sdk(mut self, sdk: Option<crate::sdk::Sdk>) -> Self {
        self.sdk = sdk;
        self.sdk_loaded = true;
        self
    }
    /// Enable the goal-run URL policy; standalone program execution remains unrestricted.
    pub fn with_navigation_policy(mut self, goal_url: Option<&str>) -> Self {
        {
            self.navigation_policy = Some(Arc::new(std::sync::Mutex::new(NavigationPolicy {
                hosts: goal_url
                    .and_then(|u| address(u, ""))
                    .and_then(|u| u.host_str().map(str::to_owned))
                    .into_iter()
                    .collect(),
                seen: goal_url
                    .and_then(|u| address(u, ""))
                    .map(|u| std::collections::HashSet::from([u.to_string()]))
                    .unwrap_or_default(),
            })));
        }
        self
    }

    /// Observed addresses for the host's continuation of this task.
    pub fn navigation_urls(&self) -> Vec<String> {
        let Some(policy) = &self.navigation_policy else {
            return vec![];
        };
        let policy = policy.lock().unwrap();
        let mut urls: Vec<_> = policy.seen.iter().cloned().collect();
        urls.extend(policy.hosts.iter().map(|host| format!("https://{host}/")));
        urls.sort();
        urls.dedup();
        urls
    }

    pub fn remember_navigation_urls(&self, urls: &[String]) {
        for url in urls {
            self.remember_hrefs(&format!("link -> {url}"), "");
        }
    }

    fn remember_hrefs(&self, text: &str, base: &str) {
        let Some(policy) = &self.navigation_policy else {
            return;
        };
        let mut policy = policy.lock().unwrap();
        if let Some(url) = address(base, "") {
            if let Some(host) = url.host_str() {
                policy.hosts.insert(host.to_owned());
            }
        }
        // Plain page prose and JSON reads can expose addresses without a link arrow.
        static URLS: std::sync::LazyLock<regex::Regex> =
            std::sync::LazyLock::new(|| regex::Regex::new(r#"https?://[^\s<>"']+"#).unwrap());
        for found in URLS.find_iter(text) {
            if let Some(url) = address(found.as_str().trim_end_matches([')', ',', ';', '.']), base)
            {
                if let Some(host) = url.host_str() {
                    policy.hosts.insert(host.to_owned());
                }
                policy.seen.insert(url.to_string());
            }
        }
        for line in text.lines() {
            if let Some((_, href)) = line.split_once(" -> ") {
                if let Some(url) = href
                    .split_whitespace()
                    .next()
                    .and_then(|h| address(h, base))
                {
                    if let Some(host) = url.host_str() {
                        policy.hosts.insert(host.to_owned());
                    }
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
        let domain = |host: &str| {
            if host.parse::<std::net::IpAddr>().is_ok() {
                host.to_owned()
            } else {
                psl::domain_str(host).unwrap_or(host).to_owned()
            }
        };
        let url = address(value, base);
        if let Some(url) = &url {
            if policy.seen.contains(url.as_str())
                || url.host_str().is_some_and(|host| {
                    policy
                        .hosts
                        .iter()
                        .any(|allowed| domain(host) == domain(allowed))
                })
                || address(base, "").is_some_and(|base| base == *url)
            {
                return Ok(());
            }
        }
        let rule = if url.is_none() {
            "only valid HTTP(S) URLs are allowed"
        } else {
            "cross-site URL was not observed in a read/brief and its registrable domain is not allowed; never guess cross-site URLs"
        };
        Err(format!(
            "navigate to {value} not allowed: {rule}; allowed hosts: {}",
            policy.hosts.iter().cloned().collect::<Vec<_>>().join(", ")
        ))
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

    /// Task text is also a source of user-supplied facts, never an evidence declaration.
    pub fn with_task(mut self, task: &str) -> Self {
        self.task = task.to_owned();
        if let Some(policy) = &self.navigation_policy {
            let mut policy = policy.lock().unwrap();
            for word in task.split_whitespace() {
                let raw = word.trim_matches(['"', '\'', '(', ')', ',', ';', '.']);
                if let Some(url) = address(raw, "") {
                    if let Some(host) = url.host_str() {
                        policy.hosts.insert(host.to_owned());
                    }
                    policy.seen.insert(url.to_string());
                }
            }
        }
        self
    }
    fn begin_evidence_run(&mut self) {
        self.proof_summary = None;
        self.evidence_log.clear();
        self.action_outcomes.clear();
        self.pending_action_error = None;
        self.collection_pages.clear();
        self.evidence.clear();
        self.unverified.clear();
        self.first_navigation = None;
        self.guards.clear();
        self.repaired_targets.clear();
        self.failure_target = None;
    }
    /// Present only after automatic grounding against this run's observations.
    pub fn proof_summary(&self) -> Option<&std::collections::BTreeMap<String, String>> {
        self.proof_summary.as_ref()
    }

    pub fn with_capture(mut self, capture: Capture) -> Self {
        self.capture = Some(capture);
        self
    }
    pub fn with_ref_memory(mut self, memory: RefMemory) -> Self {
        self.brief_refs = memory;
        self
    }

    fn resolve_read_target<'a>(
        &self,
        tree: &'a Tree,
        target: &Target,
    ) -> Result<&'a webjit_core::Node, SurfaceError> {
        if target.r#ref.is_some() {
            self.resolve_action(tree, target)
        } else {
            resolve_read(tree, target).or_else(|error| {
                let key = |s: &str| {
                    s.chars()
                        .filter(|c| c.is_alphanumeric())
                        .flat_map(char::to_lowercase)
                        .collect::<String>()
                };
                webjit_core::resolve_write(tree, target)
                    .ok()
                    .filter(|(n, _)| !target.name.is_empty() && key(&n.name) == key(&target.name))
                    .map(|(n, _)| n)
                    .ok_or(error)
            })
        }
    }

    /// Cache identities only for refs actually shown to the model, using full names.
    pub async fn remember_brief(&mut self, brief: &str) -> Result<(), SurfaceError> {
        let refs: std::collections::HashSet<u64> = brief
            .lines()
            .filter_map(|l| l.split_whitespace().next()?.strip_prefix('e')?.parse().ok())
            .collect();
        let tree = self.surface.tree().await?;
        self.remember_hrefs(brief, &tree.url);
        self.brief_refs.lock().unwrap().extend(
            tree.root
                .walk()
                .filter(|n| refs.contains(&n.r#ref))
                .map(|n| (n.r#ref, (n.role.clone(), n.name.clone())))
                .collect::<HashMap<_, _>>(),
        );
        Ok(())
    }

    /// How long `expect` keeps re-checking before it fails (default ten seconds).
    pub fn with_expect_wait(mut self, wait: std::time::Duration) -> Self {
        self.expect_wait = wait;
        self
    }
    /// Rewrite observed ref literals in host target arguments for cross-document replay.
    pub fn canonical_python(&self, source: &str) -> String {
        use ruff_python_ast::{
            self as ast,
            visitor::{walk_expr, Visitor},
        };
        use ruff_text_size::Ranged;
        struct Targets(Vec<(std::ops::Range<usize>, usize, Option<u64>)>);
        impl<'a> Visitor<'a> for Targets {
            fn visit_expr(&mut self, expr: &'a ast::Expr) {
                if let ast::Expr::Call(call) = expr {
                    if let ast::Expr::Name(name) = call.func.as_ref() {
                        if matches!(
                            name.id.as_str(),
                            "click"
                                | "fill"
                                | "select"
                                | "expect"
                                | "read"
                                | "read_all"
                                | "read_lines"
                                | "table"
                                | "exists"
                                | "state"
                        ) {
                            let target = call.arguments.args.first().or_else(|| {
                                call.arguments
                                    .keywords
                                    .iter()
                                    .find(|k| {
                                        k.arg.as_ref().is_some_and(|a| a.as_str() == "target")
                                    })
                                    .map(|k| &k.value)
                            });
                            if let Some(ast::Expr::StringLiteral(value)) = target {
                                let id = value
                                    .value
                                    .to_str()
                                    .strip_prefix('e')
                                    .and_then(|v| v.parse::<u64>().ok());
                                self.0.push((
                                    value.range().into(),
                                    call.range().start().to_usize(),
                                    id,
                                ));
                            }
                        }
                    }
                }
                walk_expr(self, expr);
            }
        }
        let Ok(parsed) = ruff_python_parser::parse_module(source) else {
            return source.into();
        };
        let mut targets = Targets(Vec::new());
        targets.visit_body(&parsed.syntax().body);
        targets.0.sort_by_key(|(r, _, _)| r.start);
        let mut source = source.to_owned();
        for (range, position, id) in targets.0.into_iter().rev() {
            if let Some(target) = self
                .repaired_targets
                .get(&position)
                .or_else(|| id.and_then(|id| self.canon.get(&id)))
            {
                let mut value = format!("{} {}", target.role, webjit_core::quote(&target.name));
                if target.index > 0 {
                    value.push_str(&format!(" @{}", target.index + 1));
                }
                source.replace_range(range, &serde_json::to_string(&value).unwrap());
            }
        }
        source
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
            self.remember_hrefs("", &self.tree.as_ref().unwrap().url);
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

    /// A failure gets local context, never another full-page overview.
    pub async fn deopt_brief(&mut self) -> String {
        self.tree = None;
        if let Err(error) = self.observe().await {
            return format!("(tree unavailable: {error})");
        }
        let tree = self.tree.as_ref().unwrap();
        let mut text = format!(
            "url {}\ntitle {}",
            tree.url,
            webjit_core::quote(&tree.title)
        );
        for repair in self
            .action_outcomes
            .iter()
            .filter_map(|o| o["repaired"].as_str())
            .rev()
            .take(3)
        {
            text.push_str(&format!(
                "\nrepaired: {}",
                repair.chars().take(180).collect::<String>()
            ));
        }
        let candidates = self
            .failure_target
            .as_ref()
            .map(|target| webjit_core::target_suggestions(tree, target, 3))
            .unwrap_or_else(|| {
                tree.root
                    .walk()
                    .filter(|n| n.is_control() || n.role == "heading")
                    .take(5)
                    .collect()
            });
        for node in &candidates {
            self.brief_refs
                .lock()
                .unwrap()
                .insert(node.r#ref, (node.role.clone(), node.name.clone()));
            text.push_str(&format!(
                "\ncandidate: {}",
                node.line().chars().take(220).collect::<String>()
            ));
        }
        let refs: std::collections::HashSet<_> = candidates.iter().map(|n| n.r#ref).collect();
        // Show each candidate with its parent and immediate neighbors. A huge
        // container must not expand the payload back into the entire document.
        for parent in tree.root.walk() {
            for (i, node) in parent.children.iter().enumerate() {
                if refs.contains(&node.r#ref) {
                    text.push_str(&format!(
                        "\n{}",
                        parent.line().chars().take(150).collect::<String>()
                    ));
                    for neighbor in
                        &parent.children[i.saturating_sub(1)..(i + 2).min(parent.children.len())]
                    {
                        let line: String = neighbor.line().chars().take(220).collect();
                        text.push_str(&format!("\n  {line}"));
                    }
                }
            }
            if text.chars().count() >= 2000 {
                break;
            }
        }
        text.chars().take(2400).collect()
    }

    fn resolve_write<'a>(
        &self,
        tree: &'a Tree,
        target: &Target,
    ) -> Result<(&'a webjit_core::Node, bool), SurfaceError> {
        if let Some(id) = target.r#ref {
            return self
                .resolve_action(tree, target)
                .map(|node| (node, node.r#ref != id));
        }
        webjit_core::resolve_write(tree, target)
    }

    async fn wait_pending_target(&mut self, target: &Target) -> Result<(), String> {
        self.observe().await?;
        let deadline = Instant::now() + webjit_cdp::budget::scaled(self.expect_wait);
        while self
            .resolve_write(self.tree.as_ref().unwrap(), target)
            .is_err()
            && self
                .tree
                .as_ref()
                .unwrap()
                .root
                .states
                .iter()
                .any(|s| matches!(s.as_str(), "pending_render" | "busy"))
            && Instant::now() < deadline
        {
            let surface = self.surface.clone();
            let _ = tokio::time::timeout_at(deadline.into(), surface.settle()).await;
            self.tree = Some(self.env(self.surface.clone().fresh_tree()).await?);
            if self
                .resolve_write(self.tree.as_ref().unwrap(), target)
                .is_ok()
            {
                break;
            }
            let left = deadline.saturating_duration_since(Instant::now());
            self.env(self.surface.clone().wait_for_change(left)).await?;
        }
        Ok(())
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
                .lock()
                .unwrap()
                .insert(node.r#ref, (node.role.clone(), node.name.clone()));
        }
        Ok(refs)
    }

    fn resolve_action<'a>(
        &self,
        tree: &'a Tree,
        target: &Target,
    ) -> Result<&'a webjit_core::Node, SurfaceError> {
        let identity = target
            .r#ref
            .and_then(|r| self.brief_refs.lock().unwrap().get(&r).cloned());
        let direct = resolve(tree, target);
        if let Ok(node) = &direct {
            if identity
                .as_ref()
                .is_none_or(|(role, name)| node.role == *role && node.name == *name)
            {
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
                normalize(&n.name) == normalize(&name)
                    && webjit_core::compatible_role(&role, &n.role)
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

        Ok(node)
    }

    async fn act(&mut self, batch: &[Stmt], start: usize) -> Result<(), String> {
        // Resolve the whole batch before issuing any action, so a missing trailing
        // target cannot leave an otherwise valid prefix partially executed.
        self.observe().await?;
        for stmt in batch {
            if let Stmt::Click { target }
            | Stmt::Fill { target, .. }
            | Stmt::Select { target, .. } = stmt
            {
                self.failure_target = Some(target.clone());
                self.wait_pending_target(target).await?;
            }
        }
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
                        Ok((target.r#ref, false))
                    } else {
                        self.resolve_write(tree, target)
                            .map(|(n, repaired)| (Some(n.r#ref), repaired))
                            .map_err(surface_error)
                    }
                }
                Stmt::Key { .. } => Ok((
                    tree.root
                        .walk()
                        .find(|n| n.has_state("focused"))
                        .map(|n| n.r#ref),
                    false,
                )),
                _ => Ok((None, false)),
            })
            .collect::<Result<Vec<_>, _>>()?;
        let (mut refs, mut repaired): (Vec<_>, Vec<_>) = refs.into_iter().unzip();
        for ((stmt, r), repaired) in batch.iter().zip(&mut refs).zip(&mut repaired) {
            if matches!(stmt, Stmt::Fill { .. }) {
                let id = r.unwrap();
                let control = self.env(self.surface.clone().fill_control(id)).await?;
                *r = Some(control);
                *repaired |= control != id;
            }
        }
        let tree = self.tree.as_ref().unwrap();
        for (stmt, (r, repaired)) in batch.iter().zip(refs.iter().zip(&repaired)) {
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
                if *repaired {
                    if let Some(c) = webjit_core::canonical(tree, *r) {
                        self.repaired_targets.insert(self.call_position, c);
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
        let identities: Vec<_> = refs
            .iter()
            .map(|r| {
                tree.root
                    .walk()
                    .find(|n| Some(n.r#ref) == *r)
                    .map(|n| (n.role.clone(), n.name.clone()))
            })
            .collect();
        let before_states: Vec<_> = refs
            .iter()
            .map(|r| {
                tree.root
                    .walk()
                    .find(|n| Some(n.r#ref) == *r)
                    .map(|n| serde_json::json!({"states":n.states,"value":n.value}))
            })
            .collect();
        self.tree = None;
        let s = self.surface.clone();
        for (offset, (stmt, mut r)) in batch.iter().zip(refs).enumerate() {
            let graph_before = if self.transition_observer.is_some() {
                s.fresh_tree().await.ok()
            } else {
                None
            };
            let mut was_repaired = repaired[offset];
            let mut before = before_states[offset].clone();
            if let Stmt::Click { target }
            | Stmt::Fill { target, .. }
            | Stmt::Select { target, .. } = stmt
            {
                if target
                    .r#ref
                    .is_some_and(|id| self.brief_refs.lock().unwrap().contains_key(&id))
                {
                    let fresh = s.tree().await.map_err(surface_error)?;
                    let (node, repaired) =
                        self.resolve_write(&fresh, target).map_err(surface_error)?;
                    before = Some(serde_json::json!({"states":node.states,"value":node.value}));
                    let id = node.r#ref;
                    let id = if matches!(stmt, Stmt::Fill { .. }) {
                        self.env(s.fill_control(id)).await?
                    } else {
                        id
                    };
                    was_repaired |= repaired || r != Some(id);
                    r = Some(id);
                }
            }
            if let (Stmt::Scroll { dy }, Some(scroll)) = (stmt, self.scroll_action.clone()) {
                let report = self.env(scroll(*dy)).await?;
                let reason = report["reason"].as_str().map(str::to_owned);
                self.record_action(report);
                if let Some(reason) = reason {
                    return Err(reason);
                }
                continue;
            }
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
                        .resolve_write(&fresh, target)
                        .map_err(surface_error)?
                        .0
                        .r#ref;
                    r = Some(recovered);
                    was_repaired = true;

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

            // Only errors known to precede dispatch may be retried. Scrolling is
            // safe; a timeout or an unobserved write never authorizes a repeat.
            if effect.as_ref().err().is_some_and(|e| {
                e.contains("offscreen")
                    || e.contains("outside viewport")
                    || (e.contains("DOM.getNodeForLocation")
                        && e.contains("No node found at given location"))
            }) {
                if let (Some(reveal), Some(id)) = (self.reveal_target.clone(), r) {
                    self.env(reveal(id)).await?;
                    effect = self
                        .env(async {
                            match stmt {
                                Stmt::Click { .. } => s.click(id).await.map(Some),
                                Stmt::Fill { text, submit, .. } => {
                                    s.fill(id, text, *submit).await.map(Some)
                                }
                                Stmt::Select { value, .. } => s.select(id, value).await.map(Some),
                                _ => unreachable!(),
                            }
                        })
                        .await;
                    was_repaired = true;
                }
            }

            let (kind, target) = match stmt {
                Stmt::Click { target } => ("click", target_text(target)),
                Stmt::Fill { target, .. } => ("fill", target_text(target)),
                Stmt::Select { target, .. } => ("select", target_text(target)),
                Stmt::Key { keys } => ("key", keys.clone()),
                Stmt::Scroll { dy } => ("scroll", dy.to_string()),
                _ => unreachable!(),
            };
            let effect = match effect {
                Ok(effect) => effect,
                Err(reason) => {
                    self.record_action(serde_json::json!({"kind":kind,"target":target,"outcome":"no_effect","reason":reason,"effect":Effect::default(),"before":before,"after":"unavailable","state":"unavailable"}));
                    return Err(reason);
                }
            };
            if let Some(effect) = effect {
                let repaired =
                    was_repaired.then(|| format!("{} -> e{}", repr(&target), r.unwrap()));
                self.effects.push(StepEffect {
                    step: start + offset,
                    effect,
                    repaired: repaired.clone(),
                });
                let mut report = effect_report(kind, &target, effect);
                if let Some((role, name)) = &identities[offset] {
                    let index = match stmt {
                        Stmt::Click { target }
                        | Stmt::Fill { target, .. }
                        | Stmt::Select { target, .. } => target.index,
                        _ => 0,
                    };
                    report["graph_target"] =
                        serde_json::json!({"role":role,"name":name,"index":index});
                }
                if let Stmt::Fill { submit, .. } = stmt {
                    report["submit"] = serde_json::json!(submit);
                }
                if let Stmt::Key { keys } = stmt {
                    report["keys"] = serde_json::json!(keys);
                }
                if let (Some((role, name)), Some(id)) = (&identities[offset], r) {
                    report["resolved_target"] =
                        serde_json::json!(format!("{role} {} (e{id})", webjit_core::quote(name)));
                }
                // Capture the actual post-action node, never infer state from requested input.
                report["state"] = serde_json::json!("unavailable");
                if !effect.navigation_started && !effect.url_changed {
                    if let Ok(fresh) = s.fresh_tree().await {
                        let node = fresh.root.walk().find(|n| Some(n.r#ref) == r).or_else(|| {
                            let (role, name) = identities[offset].as_ref()?;
                            let mut matches = fresh
                                .root
                                .walk()
                                .filter(|n| &n.role == role && &n.name == name);
                            let first = matches.next()?;
                            matches.next().is_none().then_some(first)
                        });
                        if let Some(node) = node {
                            report["state"] =
                                serde_json::json!({"states":node.states,"value":node.value});
                        }
                    }
                }
                report["before"] = before.unwrap_or(serde_json::json!("unavailable"));
                report["after"] = report["state"].clone();
                if let Some(repaired) = repaired {
                    report["repaired"] = serde_json::json!(repaired);
                }
                let reason = report["reason"].as_str().map(str::to_owned);
                self.record_transition(graph_before, &mut report).await;
                self.record_action(report);
                if let Some(reason) = reason {
                    return Err(reason);
                }
            } else {
                self.record_action(serde_json::json!({"kind":kind,"target":target,"outcome":"effect","reason":null}));
            }
        }
        let settled = self
            .env(async {
                s.settle().await?;
                Ok(())
            })
            .await;

        settled?;
        if batch.iter().any(|stmt| matches!(stmt, Stmt::Click { .. }))
            && self.env(s.url()).await? != previous_url
        {
            self.check_landing().await?;
        }
        Ok(())
    }

    async fn check(&mut self, stmt: &Stmt) -> Result<(), String> {
        self.rendered_tree("expect", &format!("{stmt:?}"))?;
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
    fn read(&mut self, stmt: &Stmt) -> Result<String, String> {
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
                for index in 0..tree.root.walk().count() {
                    if index > 0 && target.r#ref.is_some() {
                        break;
                    }
                    let mut t = target.clone();
                    t.index = index;
                    match self.resolve_read_target(tree, &t) {
                        Ok(n) => out.push(n.text()),
                        Err(_) => break,
                    }
                }
                if out.is_empty() {
                    self.resolve_read_target(tree, target)
                        .map_err(surface_error)?;
                }
                return Ok(out.join("\n"));
            }
            let node = self
                .resolve_read_target(tree, target)
                .map_err(surface_error)?;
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
    /// Execute one typed browser primitive. Python owns control flow and values.
    async fn primitive(&mut self, stmt: &Stmt) -> Result<Option<String>, String> {
        match stmt {
            Stmt::Navigate { url } => {
                let surface = self.surface.clone();
                let graph_before = if self.transition_observer.is_some() {
                    surface.tree().await.ok()
                } else {
                    None
                };
                let base = self.env(surface.url()).await?;
                self.allow_navigation(url, &base)?;
                let requests_before = surface
                    .requests(None)
                    .await
                    .ok()
                    .and_then(|v| v.as_array().map(Vec::len))
                    .unwrap_or(0);
                if self.first_navigation.is_none() {
                    self.first_navigation = Some(url.clone());
                }
                self.line_targets.clear();
                self.tree = None;
                self.env(async {
                    surface.navigate(url).await?;
                    Ok(())
                })
                .await?;
                let mut report = serde_json::json!({"kind":"navigate","target":url,"outcome":"effect","reason":null,"effect":{"navigation_started":true}});
                self.record_action(report.clone());
                self.ready("navigate", url).await?;
                let requests = surface.requests(None).await.unwrap_or_default();
                report["effect"]["non_get_request"] = serde_json::json!(requests
                    .as_array()
                    .into_iter()
                    .flatten()
                    .skip(requests_before)
                    .any(|r| r["method"].as_str().is_none_or(|m| m != "GET")));
                self.check_landing().await?;
                self.record_transition(graph_before, &mut report).await;
                if let Some(recorded) = self.action_outcomes.last_mut() {
                    report["sequence"] = recorded["sequence"].clone();
                    *recorded = report;
                }
            }
            stmt if stmt.is_action() => {
                self.observe().await?;
                let step = self.effects.len();
                self.act(std::slice::from_ref(stmt), step).await?;
            }
            Stmt::Expect { absent, .. } => {
                self.ready("expect", &format!("{stmt:?}")).await?;
                self.tree = None;
                if *absent {
                    self.observe().await?;
                    self.incomplete_tree("expect", &format!("{stmt:?}"))?;
                    self.count_evidence("No matches")?;
                }
                let deadline = Instant::now() + webjit_cdp::budget::scaled(self.expect_wait);
                loop {
                    self.observe().await?;
                    match self.check(stmt).await {
                        Ok(()) => break,
                        Err(_) if Instant::now() < deadline => {
                            let left = deadline.saturating_duration_since(Instant::now());
                            self.env(self.surface.clone().wait_for_change(left)).await?;
                            let surface = self.surface.clone();
                            let _ = self.env(surface.settle()).await;
                            self.tree = None;
                        }
                        Err(error) => {
                            if self.dismiss_dialog().await {
                                self.observe().await?;
                                self.check(stmt).await?;
                                break;
                            }
                            return Err(error);
                        }
                    }
                }
                self.guards.push(format!("{stmt:?}"));
                let text = self.tree.as_ref().unwrap().root.prose();
                self.record_observation("expect", &format!("{stmt:?}"), &text, None);
            }
            Stmt::Read { .. } => {
                self.observe().await?;
                let value = match self.read(stmt) {
                    Ok(value) => value,
                    Err(error) => {
                        if self.dismiss_dialog().await {
                            self.observe().await?;
                            self.read(stmt)?
                        } else {
                            return Err(error);
                        }
                    }
                };
                self.remember_hrefs(&value, &self.tree.as_ref().unwrap().url);
                return Ok(Some(value));
            }
            Stmt::Screenshot => {
                self.capture
                    .as_ref()
                    .ok_or("screenshot capture unavailable")?()
                .await?
            }
            _ => unreachable!("action handled above"),
        }
        Ok(None)
    }

    /// Independent reads use bounded owned tabs and the same navigation policy.
    async fn parallel_read(
        &mut self,
        urls: &[String],
        target: &Target,
    ) -> Result<Vec<String>, String> {
        if urls.is_empty() || urls.len() > 64 {
            return Err("parallel_read needs 1 to 64 URLs".into());
        }
        let tabs = self
            .tabs
            .as_ref()
            .ok_or("parallel_read requires a browser tab factory")?;
        while self.pool.len() < urls.len().min(self.max_parallel) {
            self.pool.push(tabs.open().await.map_err(surface_error)?);
        }
        let sem = Semaphore::new(self.pool.len());
        let free = Mutex::new(self.pool.clone());
        let policy = self.navigation_policy.clone();
        let transition_observer = self.transition_observer.clone();
        let wait = self.expect_wait;
        let start = Instant::now();
        let results = join_all(urls.iter().map(|url| {
            let sem = &sem;
            let free = &free;
            let policy = policy.clone();
            let transition_observer = transition_observer.clone();
            async move {
                let _permit = sem.acquire().await.unwrap();
                let surface = free.lock().await.pop().unwrap();
                let mut sub = Executor::new(surface.clone()).with_expect_wait(wait);
                sub.navigation_policy = policy;
                sub.transition_observer = transition_observer;
                let result = async {
                    sub.primitive(&Stmt::Navigate { url: url.clone() }).await?;
                    sub.primitive(&Stmt::Read {
                        var: String::new(),
                        target: Some(target.clone()),
                        pattern: None,
                        all: false,
                        lines: false,
                    })
                    .await
                    .map(|v| v.unwrap_or_default())
                }
                .await;
                free.lock().await.push(surface);
                result
            }
        }))
        .await;
        self.env_ms += start.elapsed().as_millis() as u64;
        self.parallel_segments += urls.len() as u32;
        results.into_iter().collect()
    }
}

#[path = "python.rs"]
mod python;

#[path = "validation.rs"]
mod validation;

#[path = "reuse.rs"]
pub(crate) mod reuse;
