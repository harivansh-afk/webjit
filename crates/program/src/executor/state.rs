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
            recorded_reads: Default::default(),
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
    /// The answer was grounded from complete fetch data alone, lexically or by
    /// provenance, with no DOM read involved: page chrome cannot contradict it.
    pub fn data_grounded(&self) -> bool {
        self.evidence.is_empty()
            && self.proof_summary.is_some()
            && self.unverified.is_empty()
            && self
                .fetch_bodies
                .iter()
                .any(|b| b.complete && b.status.is_some_and(|s| (200..300).contains(&s)))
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
    /// Rewrite observed ref literals as structural selectors for cross-document
    /// replay: host target arguments, and the `eNN` literals a program keeps in
    /// lists or variables before passing them to a host call.
    pub fn canonical_python(&self, source: &str) -> String {
        let mut source = source.to_owned();
        for literal in target_literals(&source).into_iter().rev() {
            let observed = || self.canon.get(&literal.id?).and_then(|c| c.clone().ok());
            let stable = match literal.position {
                Some(position) => self
                    .repaired_targets
                    .get(&position)
                    .cloned()
                    .or_else(observed),
                None => observed(),
            };
            let Some(target) = stable else {
                continue;
            };
            let mut value = target.text();
            // A ref selected a specific match, including the first. Keep that
            // choice explicit; unique label repairs and paths are already exact.
            if literal.id.is_some() && target.index == 0 && target.path.is_empty() {
                value.push_str(" @1");
            }
            source.replace_range(literal.range, &serde_json::to_string(&value).unwrap());
        }
        source
    }

    /// Why the stored form of `source` cannot replay: a ref that no structural
    /// selector describes, or a target literal this run never resolved.
    pub fn replay_block(&self, source: &str) -> Option<String> {
        for literal in target_literals(source) {
            if literal
                .position
                .is_some_and(|p| self.repaired_targets.contains_key(&p))
            {
                continue;
            }
            let Some(id) = literal.id else {
                continue;
            };
            match (self.canon.get(&id), literal.position) {
                (Some(Err(reason)), _) => return Some(reason.clone()),
                (None, Some(_)) => {
                    return Some(format!(
                        "ref e{id} was never resolved in this run; replay would address an arbitrary node"
                    ))
                }
                _ => {}
            }
        }
        None
    }

    /// The stored selector for a target as written in this run (`e12` becomes
    /// its structural form); other targets are returned normalized.
    pub fn stable_target_text(&self, raw: &str) -> Option<String> {
        let target = crate::parse_target(raw).ok()?;
        match target.r#ref {
            Some(id) => self.canon.get(&id)?.as_ref().ok().map(Target::text),
            None => Some(target.text()),
        }
    }

    /// Non-empty read excerpts of this run keyed by stored target, for the
    /// drift check when the stored program replays.
    pub fn recorded_reads(&self) -> Vec<(String, String, String)> {
        let mut reads: Vec<(String, String, String)> = Vec::new();
        for observation in &self.evidence_log {
            if !matches!(
                observation["kind"].as_str(),
                Some("read" | "read_all" | "read_lines" | "table")
            ) {
                continue;
            }
            let (Some(target), Some(text)) =
                (observation["target"].as_str(), observation["text"].as_str())
            else {
                continue;
            };
            if text.trim().is_empty() || reads.len() >= 64 {
                continue;
            }
            let Some(key) = self.stable_target_text(target) else {
                continue;
            };
            if reads.iter().any(|(k, _, _)| *k == key) {
                continue;
            }
            reads.push((key, target.to_owned(), text.chars().take(240).collect()));
        }
        reads
    }

    /// Stored read excerpts from the recording this program replays.
    pub fn with_recorded_reads(mut self, reads: &[(String, String, String)]) -> Self {
        self.recorded_reads = reads
            .iter()
            .map(|(key, recorded, excerpt)| {
                let key = crate::parse_target(key)
                    .map(|t| t.text())
                    .unwrap_or_else(|_| key.clone());
                (key, (recorded.clone(), excerpt.clone()))
            })
            .collect();
        self
    }
}

struct TargetLiteral {
    range: std::ops::Range<usize>,
    /// Start of the host call whose target argument this is; `None` for a
    /// literal held in a list, tuple or variable.
    position: Option<usize>,
    /// The ref an `eNN` literal names; `None` for a role/name target argument.
    id: Option<u64>,
}

/// Every string literal a program passes as a host target, plus the `eNN`
/// literals it keeps in lists, tuples or variables first.
fn target_literals(source: &str) -> Vec<TargetLiteral> {
    use ruff_python_ast::{
        self as ast,
        visitor::{walk_expr, walk_stmt, Visitor},
    };
    use ruff_text_size::Ranged;
    fn literal(expr: &ast::Expr) -> Option<(std::ops::Range<usize>, Option<u64>)> {
        let ast::Expr::StringLiteral(value) = expr else {
            return None;
        };
        let text = value.value.to_str();
        let id = text
            .strip_prefix('e')
            .filter(|d| !d.is_empty() && d.bytes().all(|b| b.is_ascii_digit()))
            .and_then(|d| d.parse().ok());
        Some((value.range().into(), id))
    }
    fn ref_id(expr: &ast::Expr) -> Option<(std::ops::Range<usize>, u64)> {
        let (range, id) = literal(expr)?;
        Some((range, id?))
    }
    struct Targets(Vec<TargetLiteral>);
    impl<'a> Visitor<'a> for Targets {
        fn visit_stmt(&mut self, stmt: &'a ast::Stmt) {
            if let ast::Stmt::Assign(assign) = stmt {
                if let Some((range, id)) = ref_id(&assign.value) {
                    self.0.push(TargetLiteral {
                        range,
                        position: None,
                        id: Some(id),
                    });
                }
            }
            walk_stmt(self, stmt);
        }
        fn visit_expr(&mut self, expr: &'a ast::Expr) {
            match expr {
                ast::Expr::Call(call) => {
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
                            if let Some((range, id)) = target.and_then(literal) {
                                self.0.push(TargetLiteral {
                                    range,
                                    position: Some(call.range().start().to_usize()),
                                    id,
                                });
                            }
                        }
                    }
                }
                ast::Expr::List(ast::ExprList { elts, .. })
                | ast::Expr::Tuple(ast::ExprTuple { elts, .. }) => {
                    for (range, id) in elts.iter().filter_map(ref_id) {
                        self.0.push(TargetLiteral {
                            range,
                            position: None,
                            id: Some(id),
                        });
                    }
                }
                _ => {}
            }
            walk_expr(self, expr);
        }
    }
    let Ok(parsed) = ruff_python_parser::parse_module(source) else {
        return Vec::new();
    };
    let mut targets = Targets(Vec::new());
    targets.visit_body(&parsed.syntax().body);
    targets.0.sort_by_key(|t| t.range.start);
    targets.0.dedup_by_key(|t| t.range.start);
    targets.0
}
