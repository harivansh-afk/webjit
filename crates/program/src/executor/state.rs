//! Runtime state.
use super::*;
impl Executor {
    pub fn new(surface: Arc<dyn Surface>) -> Self {
        Self {
            host_budget: Default::default(),
            fetch_budget: Default::default(),
            fetch_bodies: Vec::new(),
            dispatch_phase: Default::default(),
            failure: None,
            writes: Default::default(),
            functions: Default::default(),
            save: None,
            function_events: Vec::new(),
            data_reads: Vec::new(),
            used_data: Vec::new(),
            sdk: None,
            sdk_loaded: false,
            sdk_url: None,
            sdk_responses: HashMap::new(),
            sdk_calls: 0,
            sdk_events: Vec::new(),
            fetch_records: Vec::new(),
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
            read_scope: None,
            scroll_action: None,
            reveal_target: None,
            prepare_target: None,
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

    pub fn with_transition_observer(mut self, observer: TransitionObserver) -> Self {
        self.transition_observer = Some(observer);
        self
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

    /// Task text is also a source of user-supplied facts, never an evidence declaration.
    pub fn with_task(mut self, task: &str) -> Self {
        self.task = task.to_owned();
        if let Some(policy) = &self.navigation_policy {
            let mut policy = policy.lock().unwrap();
            for word in task.split_whitespace() {
                let raw = word.trim_matches(['"', '\'', '(', ')', ',', ';', '.']);
                if let Some(url) = address(raw, "") {
                    let _ = policy.remember(&url, &self.host_budget);
                }
            }
        }
        self
    }
    pub(super) fn begin_evidence_run(&mut self) {
        self.proof_summary = None;
        self.save = None;
        self.data_reads.clear();
        self.used_data.clear();
        self.evidence_log.clear();
        self.action_outcomes.clear();
        self.pending_action_error = None;
        self.collection_pages.clear();
        self.evidence.clear();
        self.fetch_bodies.clear();
        self.unverified.clear();
        self.first_navigation = None;
        self.guards.clear();
        self.repaired_targets.clear();
        self.failure_target = None;
    }
    /// Present only after automatic grounding against this run's observations.
    /// A successful, complete fetch can ground an answer independently of page chrome.
    pub fn fetch_grounded_answer(&self, answer: &str) -> bool {
        let bodies: Vec<_> = self
            .fetch_bodies
            .iter()
            .filter(|b| b.complete && b.status.is_some_and(|s| (200..300).contains(&s)))
            .map(|b| b.text.clone())
            .collect();
        !bodies.is_empty() && crate::grounding::unverified(answer, "", &bodies, &[]).is_empty()
    }
    /// Lexical grounding corpus: host returns plus fetch bodies from the data store.
    pub(super) fn grounding_corpus(&self) -> Vec<String> {
        self.evidence
            .iter()
            .cloned()
            .chain(self.fetch_bodies.iter().map(|b| b.text.clone()))
            .collect()
    }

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

    /// How long `expect` keeps re-checking before it fails (default ten seconds).
    pub fn with_expect_wait(mut self, wait: std::time::Duration) -> Self {
        self.expect_wait = wait;
        self
    }

    /// Configure parallel reads. A zero limit is clamped to one to avoid deadlock.
    pub fn with_tabs(mut self, tabs: Arc<dyn Tabs>, max_parallel: usize) -> Self {
        self.tabs = Some(tabs);
        self.max_parallel = max_parallel.max(1);
        self.pool.clear();
        self
    }
    pub(super) async fn env<T>(
        &mut self,
        f: impl Future<Output = Result<T, SurfaceError>>,
    ) -> Result<T, String> {
        let start = Instant::now();
        let result = f.await;
        self.env_ms += start.elapsed().as_millis() as u64;
        result.map_err(|error| self.failed_surface(error))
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
                // A ref selected a specific match, including the first. Keep
                // that choice explicit; unique label repairs remain unindexed.
                if target.index > 0 || id.is_some() {
                    value.push_str(&format!(" @{}", target.index + 1));
                }
                source.replace_range(range, &serde_json::to_string(&value).unwrap());
            }
        }
        source
    }
}
