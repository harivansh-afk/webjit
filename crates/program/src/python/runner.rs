//! Python runner.
use super::*;
impl Executor {
    pub async fn run_python(&mut self, source: &str) -> Outcome {
        if self.functions.depth == 0 {
            self.host_budget.reset();
            self.fetch_budget.reset();
            self.functions.deadline = Some(Instant::now() + LIMIT);
            self.function_events.clear();
            // Retain bounded recent diagnostics across repair runs.
            let mut bytes: usize = self.sdk_events.iter().map(budget::json_size).sum();
            let mut discard = 0;
            while self.sdk_events.len() - discard > 256 || bytes > budget::REF_HISTORY_BYTES {
                bytes = bytes.saturating_sub(budget::json_size(&self.sdk_events[discard]));
                discard += 1;
            }
            self.sdk_events.drain(..discard);
            if self.sdk_warnings.len() > 256
                || self.sdk_warnings.iter().map(String::len).sum::<usize>()
                    > budget::REF_HISTORY_BYTES
            {
                self.sdk_warnings.clear();
            }
            self.fetch_records.clear();
            self.canon.clear();
            self.queried_css.clear();
            self.line_targets.clear();
            self.failure = None;
            self.dispatch_phase = DispatchPhase::BeforeDispatch;
            self.writes.reports.clear();
            self.writes.seen.clear();
            self.writes.failed = None;
            self.writes.attempted = false;
        }
        let program_source = source;
        let mut derivations = super::derivation::Derivations::default();
        let mut lines = source.lines();
        self.begin_evidence_run();
        self.sdk_responses.clear();
        let limit = LIMIT;
        let deadline = self
            .functions
            .deadline
            .unwrap_or_else(|| Instant::now() + limit);
        let limits = ResourceLimits {
            max_memory: Some(64 * 1024 * 1024),
            max_feed_duration: Some(limit),
            max_turn_duration: Some(limit),
            ..ResourceLimits::default()
        };
        let mut repl = Some(MontyRepl::new(
            "program.py",
            ResourceTracker::new(limits),
            CompileOptions::default(),
        ));
        let mut chunks = StatementChunks::default();
        let mut vars = HashMap::new();
        let mut step = 1;
        let mut host_calls = Vec::new();
        let mut bytes = 0;
        let mut completed_lines = 0;
        let mut chunk_actions = self.action_serial;
        let bounded_source = source.get(..source.len().min(MAX_SOURCE)).unwrap_or("");
        let line_offsets: Vec<_> = std::iter::once(0)
            .chain(bounded_source.match_indices('\n').map(|(i, _)| i + 1))
            .collect();
        let mut feeds = HashMap::new();
        let mut feed_index = 0;
        let result: Result<String, String> = tokio::time::timeout_at(deadline.into(), async {
            if source.len() > MAX_SOURCE {
                return Err("MemoryError: program source exceeds 1 MiB".into());
            }
            // Parse the complete module before even its first navigation/write.
            let module = parse_module(source).map_err(|e| format!("SyntaxError: {e}"))?;
            let mut imports = Imports::default();
            imports.visit_body(&module.syntax().body);
            if let Some(error) = imports.error {
                return Err(error);
            }
            let plan = super::super::validation::ValidationPlan::collect(&module.syntax().body, source);
            match repl
                .take()
                .unwrap()
                .feed_start(include_str!("../prelude.py"), vec![], PrintWriter::Disabled)
                .map_err(|e| format!("Python prelude: {}", e.error))?
            {
                ReplProgress::Complete { repl: next, .. } => repl = Some(next),
                _ => return Err("Python prelude did not complete".into()),
            }
            feed_index += 1;
            if !self.sdk_loaded {
                let url = match self.sdk_url.clone() {
                    Some(url) => url,
                    None => self.env(self.surface.clone().url()).await?,
                };
                if self.functions.library.is_none() { self.sdk = crate::sdk::Sdk::from_user_dir(&url)?; }
                self.sdk_loaded = true;
            }
            let function_source = if let Some(library) = self.functions.library.clone() {
                let url = self.sdk_url.clone().unwrap_or(self.env(self.surface.clone().url()).await?);
                Some(library.prelude(&url, &self.task)?)
            } else { self.sdk.as_ref().map(|sdk| sdk.source.clone()) };
            if let Some(prelude) = function_source {
                let inputs: Vec<_> = FUNCTIONS.iter().map(|n| (n.to_string(), Obj::function(n.to_string(), None))).collect();
                match repl.take().unwrap().feed_start(&chunks::lenient_imports(&prelude)?, inputs, PrintWriter::Disabled)
                    .map_err(|e| format!("Functions prelude: {}", e.error))? {
                    ReplProgress::Complete { repl: next, .. } => repl = Some(next),
                    _ => return Err("Functions prelude must only define methods".into()),
                }
                feed_index += 1;
            }
            loop {
                if Instant::now() >= deadline {
                    return Err("TimeoutError: program exceeded 60 s".into());
                }
                let line = lines.next();
                let end = line.is_none();
                let chunk = if let Some(line) = line {
                    bytes += line.len() + 1;
                    if bytes > MAX_SOURCE {
                        return Err("MemoryError: program source exceeds 1 MiB".into());
                    }
                    chunks.push(line)
                } else {
                    chunks.finish()
                };
                if let Some((start, source)) = chunk {
                    step = start;
                    chunk_actions = self.action_serial;
                    let parsed = parse_module(&source)
                        .map_err(|e| format!("line {start}: {e}\n{source}"))?;
                    let mut imports = Imports::default();
                    imports.visit_body(&parsed.syntax().body);
                    if let Some(e) = imports.error {
                        return Err(format!("line {start}: {e}\n{source}"));
                    }
                    let remaining = deadline.saturating_duration_since(Instant::now());
                    if remaining.is_zero() {
                        return Err("TimeoutError: program exceeded 60 s".into());
                    }
                    let mut session = repl.take().unwrap();
                    session.tracker_mut().set_max_feed_duration(remaining);
                    session.tracker_mut().set_max_turn_duration(remaining);
                    let inputs: Vec<(String, Obj)> = FUNCTIONS
                        .iter()
                        .map(|n| (n.to_string(), Obj::function(n.to_string(), None)))
                        .collect();
                    // Preserve original line numbers even in functions defined by an earlier feed.
                    let guarded = if self.writes.expected.is_some() {
                        write_contract::instrument_assertions(&source, parsed.syntax())
                    } else {
                        source.clone()
                    };
                    let guarded = chunks::lenient_imports(&guarded)?;
                    let code = "
"
                    .repeat(start - 1)
                        + &guarded;
                    feeds.insert(
                        format!("<python-input-{feed_index}>"),
                        (start - 1, line_offsets[start - 1]),
                    );
                    feed_index += 1;
                    let mut progress = session.feed_start(&code, inputs, PrintWriter::Disabled);
                    loop {
                        let state = progress.map_err(|e| {
                            if let Some(frame) = e.error.traceback().last() {
                                step = frame.start.line as usize;
                            }
                            format!("line {step}: {}\nstatement:\n{source}", e.error)
                        })?;
                        let remaining = deadline.saturating_duration_since(Instant::now());
                        if remaining.is_zero() {
                            return Err("TimeoutError: program exceeded 60 s".into());
                        }
                        let mut state = state;
                        state.tracker_mut().set_max_turn_duration(remaining);
                        match state {
                            ReplProgress::Complete { repl: next, .. } => {
                                completed_lines = start - 1 + source.lines().count();
                                chunk_actions = self.action_serial;
                                repl = Some(next);
                                break;
                            }
                            ReplProgress::FunctionCall(call) => {
                                self.call_position = feeds
                                    .get(&call.position.filename)
                                    .map(|(padding, offset)| {
                                        offset
                                            + (call.position.start as usize)
                                                .saturating_sub(*padding)
                                    })
                                    .unwrap_or(usize::MAX);
                                if self.call_position != usize::MAX {
                                    step = line_offsets
                                        .partition_point(|offset| *offset <= self.call_position);
                                }
                                let host_started = Instant::now();
                                let settle_before = self.surface.settle_time_ms();
                                let checks = plan.segment(self.call_position, &call.function_name);
                                // A stored function can contain a whole program or two HTTP tiers.
                                // Its individual browser primitives retain their 15 s limits.
                                let host_deadline = if call.function_name == "_functions_call" { deadline }
                                    else { (Instant::now() + webjit_cdp::budget::HOST_CALL).min(deadline) };
                                let validation = tokio::time::timeout_at(host_deadline.into(), self.validate_literals(checks)).await;
                                let validation = match validation {
                                    Ok(result) => result?,
                                    Err(_) => {
                                        self.record_observation(&call.function_name, "document", "", Some("budget"));
                                        return Err("incomplete completeness=incomplete reason=budget: validation exceeded the host call deadline; inspect the page and retry".into());
                                    }
                                };
                                if let Some(failure) = validation {
                                    step = failure.line;
                                    if checks.first().is_some_and(|c| c.scope == 0) {
                                        return Err(failure.reason);
                                    }
                                    progress = call.resume(
                                        ExtFunctionResult::Error(exception(failure.reason)),
                                        PrintWriter::Disabled,
                                    );
                                    continue;
                                }
                                let mut derived_values = Vec::new();
                                if call.function_name == "done" {
                                    self.used_data = super::derivation::used_data(program_source, &self.data_reads, self.call_position);
                                    self.host_budget.charge(derivations.allocation_allowance())?;
                                    match derivations.answer(program_source, &module.syntax().body, self.call_position) {
                                        Some((value, evidence)) => {
                                            // Shadow evaluation may only contribute proved leaves after
                                            // the entire reconstructed value matches the VM's actual result.
                                            let actual = arg(&call.args, 0, "answer").and_then(|v| object_json(v, 0).ok());
                                            if actual.as_ref() == Some(&value) {
                                                for leaf in &evidence { self.host_budget.json(leaf)?; }
                                                derived_values = evidence;
                                            } else {
                                                self.record_observation("provenance", "done", "reconstructed answer differs from the program result", None);
                                            }
                                        }
                                        // The answer grounds lexically; the evidence names what stopped the shadow run.
                                        None => if let Some(reason) = derivations.reason() {
                                            self.record_observation("provenance", "done", &reason, None);
                                        }
                                    }
                                }
                                let validation_ms = host_started.elapsed().as_secs_f64() * 1000.;
                                let result = tokio::time::timeout_at(
                                    host_deadline.into(),
                                    self.python_host(&call.function_name, &call.args, &mut vars, &derived_values),
                                )
                                .await
                                .unwrap_or_else(|_| {
                                    self.record_observation(&call.function_name, "document", "", Some("budget"));
                                    let message = "incomplete completeness=incomplete reason=budget: host call exceeded its deadline; inspect the page before retrying an action".to_owned();
                                    self.failure = Some(RuntimeFailure { class: FailureClass::Budget, phase: self.dispatch_phase, message: message.clone() });
                                    Err(message)
                                });
                                host_calls.push(serde_json::json!({"name":call.function_name,"step":step,
                                    "wall_ms":host_started.elapsed().as_secs_f64()*1000.,"validation_ms":validation_ms,
                                    "settle_ms":settle_before.zip(self.surface.settle_time_ms()).map(|(a,b)| (b-a).max(0.)),
                                    "success":result.is_ok()}));
                                if matches!(call.function_name.as_str(), "table" | "fetch" | "read" | "read_all" | "read_lines" | "read_re" | "find" | "state" | "parallel_read") {
                                    if let Ok(value) = &result {
                                        // A fetch body is data already charged to the fetch budget.
                                        if call.function_name != "fetch" { self.charge_object(value.as_ref())?; }
                                        let value = object_json(value.as_ref(), 0)?;
                                        if call.function_name == "fetch" { derivations.fetch(self.call_position,value,&module.syntax().body); }
                                        else { derivations.table(self.call_position,value); }
                                    }
                                }
                                if call.function_name == "done" {
                                    return result.map(|answer| {
                                        answer.as_ref().as_str().unwrap().to_string()
                                    });
                                }
                                let result = match result {
                                    Ok(v) => ExtFunctionResult::Return(v),
                                    Err(e) => {
                                        if call.function_name.starts_with("_sdk_")
                                            || call.function_name == "lift_html"
                                        {
                                            if let Some(event) = self.sdk_events.last_mut() {
                                                event["error"] = serde_json::json!(e);
                                                event["failure_class"] = serde_json::json!(
                                                    crate::sdk::failure_class(&e)
                                                );
                                            }
                                        }
                                        ExtFunctionResult::Error(exception(e))
                                    }
                                };
                                progress = call.resume(result, PrintWriter::Disabled);
                            }
                            ReplProgress::NameLookup(call) => {
                                progress =
                                    call.resume(NameLookupResult::Undefined, PrintWriter::Disabled)
                            }
                            ReplProgress::OsCall(call) => {
                                progress = call.resume(
                                    MontyException::runtime_error("OS access is disabled"),
                                    PrintWriter::Disabled,
                                )
                            }
                            ReplProgress::ResolveFutures(_) => {
                                return Err("RuntimeError: async programs are disabled".into())
                            }
                        }
                    }
                }
                if end {
                    return Err("program ended without return".into());
                }
            }
        }).await.unwrap_or_else(|_| {
            self.record_observation("program", "document", "", Some("budget"));
            let message = "incomplete completeness=incomplete reason=budget: program exceeded 60 s; inspect the page before retrying an action".to_owned();
            self.failure = Some(RuntimeFailure { class: FailureClass::Budget, phase: self.dispatch_phase, message: message.clone() });
            Err(message)
        });
        if let Err(reason) = &result {
            if let Some(event) = self
                .sdk_events
                .last_mut()
                .filter(|e| e["success"] == false && e["error"].is_null())
            {
                event["error"] = serde_json::json!(reason);
                event["failure_class"] = serde_json::json!(crate::sdk::failure_class(reason));
            }
        }
        if let Err(message) = self.host_budget.check() {
            self.failure = Some(RuntimeFailure {
                class: FailureClass::Budget,
                phase: self.dispatch_phase,
                message,
            });
        }
        let result = result.and_then(|answer| {
            self.host_budget.check()?;
            self.finish_writes()?;
            Ok(answer)
        });
        if result.is_err() {
            self.proof_summary = None;
        }
        let failure = if result.is_err() {
            self.failure.clone()
        } else {
            None
        };
        let (status, answer, reason, brief) = match result {
            Ok(answer) => (Status::Done, answer, String::new(), String::new()),
            Err(reason) => (
                Status::Deopt,
                String::new(),
                reason.chars().take(2400).collect(),
                tokio::time::timeout(
                    deadline
                        .saturating_duration_since(Instant::now())
                        .min(Duration::from_secs(2)),
                    self.deopt_brief(),
                )
                .await
                .unwrap_or_else(|_| {
                    "completeness=incomplete reason=budget; inspect the page for fresh context"
                        .into()
                }),
            ),
        };
        let completed = source
            .lines()
            .take(completed_lines)
            .collect::<Vec<_>>()
            .join("\n");
        // A completed GET link click sets attempted before its effect is known.
        // Its observed read-only effect can safely form a saved repair prefix;
        // actual/unknown writes and partly executed failed statements cannot.
        let non_replayable = self.writes.failed.is_some()
            || self.writes.expected.is_some()
            || self.writes.reports.iter().any(|r| r["effect"].is_null())
            || (self.writes.attempted
                && !crate::write_kinds(&completed, &self.action_outcomes).is_empty());
        let replay_prefix =
            (!non_replayable && status == Status::Deopt && self.action_serial == chunk_actions)
                .then_some(completed);
        Outcome {
            failure,
            replay_prefix,
            status,
            answer,
            reason,
            brief,
            step,
            vars,
            env_ms: self.env_ms,
            host_calls,
            observations: self.observations,
            parallel_segments: self.parallel_segments,
            effects: std::mem::take(&mut self.effects),
        }
    }
}
