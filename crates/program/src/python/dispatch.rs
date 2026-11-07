//! Python dispatch.
use super::*;
pub(super) fn arguments(name: &str) -> Option<&'static [&'static str]> {
    Some(match name {
        "find" => &["query", "by"],
        "wait" => &["text", "url", "timeout", "ms"],
        "_functions_call" => &["id", "args"],
        "_functions_search" => &["query", "k"],
        "_sdk_start" => &["id", "values"],
        "_sdk_fetch" => &["id", "url", "method", "body"],
        "_sdk_result" => &["id", "rows"],
        "lift_html" => &["html", "url"],
        "requests" => &["filter"],
        "fetch" => &["url", "method", "body", "headers", "allow_write", "again"],
        "js" => &["expr"],
        "navigate" => &["url"],
        "click" | "read" | "read_all" | "read_lines" | "table" | "exists" | "state" => &["target"],
        "fill" => &["target", "text", "submit"],
        "select" => &["target", "value"],
        "key" | "press" => &["name"],
        "parallel_read" => &["urls", "target"],
        "scroll" => &["dy"],
        "expect_url" => &["glob"],
        "expect_text" => &["s", "present"],
        "expect" => &["target", "present"],
        "read_re" => &["pattern"],
        "done" => &["answer", "proved", "save"],
        "require" => &["requirement"],
        "brief" | "screenshot" => &[],
        _ => return None,
    })
}
impl Executor {
    pub(super) async fn python_host(
        &mut self,
        name: &str,
        args: &CallArgs,
        vars: &mut HashMap<String, String>,
        derived_values: &[serde_json::Value],
    ) -> Result<Obj, String> {
        self.host_budget.charge(4096)?;
        for value in args.args() {
            self.charge_object(value)?;
        }
        for (key, value) in args.kwargs() {
            self.charge_object(key)?;
            self.charge_object(value)?;
        }
        if matches!(
            name,
            "navigate"
                | "click"
                | "fill"
                | "select"
                | "press"
                | "key"
                | "scroll"
                | "fetch"
                | "_sdk_fetch"
                | "js"
        ) {
            self.action_serial += 1;
        }
        // Runtime dispatch sees the original host name even through Python aliases.
        // JavaScript is classified by its observed page effect in raw_host.
        if name != "js" && !FUNCTIONS.contains(&name) {
            self.record_action(serde_json::json!({"kind":"unknown","outcome":"rejected"}));
            self.writes.failed =
                Some("unknown host effects; inspect the program before replay".into());
            return Err(format!("NameError: unknown host function {name}"));
        }
        let mut dom_write = matches!(name, "click" | "fill" | "select" | "key" | "press");
        if (dom_write || matches!(name, "scroll" | "expect" | "expect_text" | "expect_url"))
            && self.read_scope.take().is_some()
        {
            self.tree = None;
        }
        let dom_contract = if dom_write {
            let tree = self
                .surface
                .tree()
                .await
                .map_err(|e| self.failed_surface(e))?;
            self.host_budget.tree(&tree)?;
            let document = write_contract::node_digest(&tree.root);
            let raw = arg(args, 0, "target")
                .and_then(|v| v.as_str().map(str::to_owned))
                .unwrap_or_default();
            if matches!(name, "click" | "fill" | "select") {
                self.strict_target(&tree, &raw).map_err(surface_error)?;
            }
            let resolved = crate::parse_target(&raw)
                .ok()
                .and_then(|t| self.resolve_write(&tree, &t).ok().map(|(n, _)| n.r#ref));
            let resolved = if matches!(name, "key" | "press") {
                tree.root
                    .walk()
                    // AX may mark the document and its active control focused.
                    // Prefer the descendant that receives the key.
                    .filter(|n| n.states.iter().any(|s| s == "focused"))
                    .last()
                    .map(|n| n.r#ref)
            } else {
                resolved
            };
            let resolved = if name == "fill" {
                match resolved {
                    Some(r) => Some(self.env(self.surface.clone().fill_control(r)).await?),
                    None => None,
                }
            } else {
                resolved
            };
            // A resolved HTTP(S) link is navigation. Inputs and clickable controls
            // retain contracts; unresolved targets still fail closed on replay.
            if name == "click"
                && resolved
                    .and_then(|r| tree.root.walk().find(|n| n.r#ref == r))
                    .is_some_and(|n| {
                        n.role == "link"
                            && n.href.as_deref().is_some_and(|href| {
                                url::Url::parse(&tree.url)
                                    .and_then(|u| u.join(href))
                                    .is_ok_and(|u| matches!(u.scheme(), "http" | "https"))
                            })
                    })
            {
                dom_write = false;
            }
            let target = resolved.and_then(|r| webjit_core::canonical(&tree, r));
            if !dom_write {
                None
            } else if target.is_none() && !matches!(name, "key" | "press") {
                if self.writes.expected.is_some() {
                    let reason = "write target cannot be resolved on the live page; inspect the brief and repair the program".to_owned();
                    self.writes.failed = Some(reason.clone());
                    return Err(reason);
                }
                None
            } else {
                let form = match resolved {
                    Some(r) => self.env(self.surface.clone().form_identity(r)).await?,
                    None => serde_json::Value::Null,
                };
                let identity = serde_json::json!([
                    name,
                    tree.url,
                    form,
                    target.as_ref().map(target_text).unwrap_or(raw),
                    args.args()
                        .skip(usize::from(!matches!(name, "key" | "press")))
                        .map(|v| object_json(v, 0).unwrap_or_default())
                        .collect::<Vec<_>>(),
                    args.kwargs()
                        .filter(|(k, _)| k.as_str() != Some("target"))
                        .map(|(k, v)| (k.to_string(), object_json(v, 0).unwrap_or_default()))
                        .collect::<std::collections::BTreeMap<_, _>>()
                ]);
                let before = target
                    .as_ref()
                    .and_then(|t| webjit_core::resolve(&tree, t).ok())
                    .map(write_contract::node_value);
                Some((
                    self.before_write(identity, false)?,
                    tree.url,
                    target,
                    before,
                    document,
                    form,
                    self.env(self.surface.clone().submission_requests()).await?,
                ))
            }
        } else {
            None
        };
        let action_kind = if name == "press" { "key" } else { name };
        let action_count = self.action_outcomes.len();
        let observation_count = self.evidence_log.len();
        let value = match self
            .python_host_inner(name, args, vars, derived_values)
            .await
        {
            Ok(value) => {
                if matches!(
                    name,
                    "navigate" | "click" | "fill" | "select" | "key" | "press" | "scroll"
                ) {
                    self.pending_action_error = None;
                }
                value
            }
            Err(error)
                if matches!(
                    name,
                    "click" | "fill" | "select" | "key" | "press" | "scroll"
                ) && self.action_outcomes.len() > action_count
                    && self.action_outcomes.last().is_some_and(|o| {
                        o["kind"] == action_kind && o["outcome"] == "no_effect"
                    }) =>
            {
                self.pending_action_error = Some(error);
                json_object(self.action_outcomes.last().unwrap())
            }
            Err(error) => {
                if (error.contains("pending_render") || error.contains("reason=budget"))
                    && self.evidence_log.len() == observation_count
                {
                    let target = arg(args, 0, "target")
                        .and_then(|v| v.as_str())
                        .unwrap_or("document");
                    self.record_observation(
                        name,
                        target,
                        "",
                        Some(if error.contains("reason=budget") {
                            "budget"
                        } else {
                            "pending_render"
                        }),
                    );
                }
                if self.writes.expected.is_some()
                    && (name.starts_with("expect") || name == "require" || dom_write)
                {
                    self.writes.failed = Some(error.clone());
                }
                return Err(error);
            }
        };
        if matches!(name, "click" | "fill" | "select" | "key" | "press") {
            if let Some(report) = self
                .action_outcomes
                .iter_mut()
                .skip(action_count)
                .find(|r| r["kind"] == action_kind)
            {
                report["write"] = serde_json::json!(dom_write);
            }
        }
        if dom_write && dom_contract.is_none() {
            // An off-tree target may be usable through CSS, but lacks a stable contract.
            self.writes.attempted = true;
            self.writes.reports.push(serde_json::json!({"effect":null}));
        }
        if let Some((key, url, target, before, document, form, requests_before)) = dom_contract {
            let tree = self
                .surface
                .tree()
                .await
                .map_err(|e| self.failed_surface(e))?;
            self.host_budget.tree(&tree)?;
            let document_after = write_contract::node_digest(&tree.root);
            let after = target
                .as_ref()
                .and_then(|t| webjit_core::resolve(&tree, t).ok())
                .map(write_contract::node_value);
            if let Some(report) = self
                .action_outcomes
                .iter_mut()
                .skip(action_count)
                .find(|r| r["kind"] == action_kind)
            {
                report["control_changed"] = serde_json::json!(after != before);
            }
            let mut effect = if tree.url != url {
                serde_json::json!({"url":tree.url})
            } else if after != before {
                serde_json::json!({"target":target.map(|t| target_text(&t)),"value":after})
            } else if document_after != document {
                serde_json::json!({"document_hash":document_after})
            } else {
                serde_json::Value::Null
            };
            let requests_after = self.env(self.surface.clone().submission_requests()).await?;
            if let Some(report) = self
                .action_outcomes
                .iter_mut()
                .skip(action_count)
                .find(|r| r["kind"] == action_kind)
            {
                report["form"] = form.clone();
                report["page_url"] = serde_json::json!(url);
                report["submission_read_only"] = serde_json::json!(
                    write_contract::submission_read_only(&url, &requests_before, &requests_after)
                );
            }
            if let Some(site) = write_contract::search_submission(
                &form,
                &url,
                &tree.url,
                &requests_before,
                &requests_after,
            ) {
                // Keep the identity/effect contract even though this is navigation.
                // A changed form method fails before dispatch; a changed actual
                // request fails the effect check and cannot fall through to retry.
                effect["search"] = serde_json::json!(site);
                // Separate fill/select calls in this same form are local edits of
                // the now-certified GET search. Their original effect contracts
                // remain in the ledger and are still checked on replay.
                for report in self.action_outcomes[..action_count].iter_mut().rev() {
                    if report["kind"] == "navigate"
                        || report["effect"]["navigation_started"] == true
                    {
                        break;
                    }
                    if matches!(report["kind"].as_str(), Some("fill" | "select"))
                        && report["page_url"] == url
                        && report["submission_read_only"] == true
                        && write_contract::same_form(&report["form"], &form)
                    {
                        report["write"] = serde_json::json!(false);
                        report["search"] = serde_json::json!(site);
                    }
                }
                if let Some(report) = self
                    .action_outcomes
                    .iter_mut()
                    .skip(action_count)
                    .find(|r| r["kind"] == action_kind)
                {
                    report["write"] = serde_json::json!(false);
                    report["search"] = serde_json::json!(site);
                    report["submission_method"] = serde_json::json!("GET");
                }
            }
            self.after_write(key, effect)?;
        }
        if matches!(
            name,
            "read"
                | "read_all"
                | "read_lines"
                | "table"
                | "read_re"
                | "exists"
                | "state"
                | "fetch"
                | "brief"
                | "parallel_read"
        ) {
            if name == "fetch" {
                // The body stays in the data store; evidence records the request and an excerpt.
                let body = self
                    .fetch_bodies
                    .last()
                    .ok_or("fetch left no response data")?;
                let (target, excerpt, complete) =
                    (body.url.clone(), body.excerpt().to_owned(), body.complete);
                let detail = serde_json::json!({"method":body.method, "status":body.status, "bytes":body.bytes,
                    "excerpt_bytes":excerpt.len(), "excerpt_truncated":excerpt.len() < body.text.len()});
                self.host_budget.json(&detail)?;
                self.host_budget.charge(excerpt.len().saturating_mul(8))?;
                self.record_observation(name, &target, &excerpt, (!complete).then_some("budget"));
                let record = self.evidence_log.last_mut().unwrap();
                for (key, value) in detail.as_object().unwrap() {
                    record[key] = value.clone();
                }
                return Ok(value);
            }
            self.charge_object(value.as_ref())?;
            let json = object_json(value.as_ref(), 0)?;
            let target = arg(args, 0, "target")
                .and_then(|v| v.as_str().map(str::to_owned))
                .unwrap_or_else(|| "document".into());
            let text = if name == "exists" {
                self.tree
                    .as_ref()
                    .map(|t| t.root.prose())
                    .unwrap_or_default()
            } else {
                crate::grounding::text(&json)
            };
            let reason = if json["completeness"]["complete"] == false {
                Some("budget")
            } else if name == "brief"
                && (text.contains("completeness=partial")
                    || text.contains("completeness=incomplete"))
            {
                Some(if text.contains("reason=partial_tree") {
                    "partial_tree"
                } else if text.contains("reason=pending_render") {
                    "pending_render"
                } else {
                    "budget"
                })
            } else {
                None
            };
            if matches!(name, "read" | "read_all" | "read_lines" | "table")
                && text.trim().is_empty()
            {
                let key = crate::parse_target(&target)
                    .map(|t| t.text())
                    .unwrap_or_else(|_| target.clone());
                if let Some((recorded, excerpt)) = self
                    .recorded_reads
                    .get(&key)
                    .filter(|(_, excerpt)| !excerpt.trim().is_empty())
                    .cloned()
                {
                    self.record_observation(name, &target, "", Some("target_drift"));
                    return Err(format!(
                        "target drifted: {recorded} recorded {}, live ''",
                        repr(&excerpt)
                    ));
                }
            }
            self.record_observation(name, &target, &text, reason);
        }
        if matches!(
            name,
            "read"
                | "read_all"
                | "read_lines"
                | "table"
                | "read_re"
                | "parallel_read"
                | "state"
                | "exists"
                | "requests"
                | "js"
                | "brief"
                | "_sdk_result"
                | "_functions_call"
        ) {
            self.charge_object(value.as_ref())?;
            if let Ok(json) = object_json(value.as_ref(), 0) {
                self.evidence.push(crate::grounding::text(&json));
            }
        }
        Ok(value)
    }

    pub(super) async fn python_host_inner(
        &mut self,
        name: &str,
        args: &CallArgs,
        vars: &mut HashMap<String, String>,
        derived_values: &[serde_json::Value],
    ) -> Result<Obj, String> {
        if name == "_write_guard" {
            let passed = boolean(args, 0, "passed", false)?;
            if !passed {
                self.writes.failed = Some(
                    "a preceding live assertion failed; inspect the brief and repair the program"
                        .into(),
                );
            }
            return Ok(json_object(&serde_json::json!(passed)));
        }

        let names =
            arguments(name).ok_or_else(|| format!("NameError: unknown host function {name}"))?;
        if args.args().len() > names.len() {
            return Err(format!("TypeError: too many arguments for {name}"));
        }
        for (key, _) in args.kwargs() {
            let key = key.as_str().unwrap_or("");
            if !names.contains(&key)
                || names
                    .iter()
                    .position(|n| *n == key)
                    .is_some_and(|i| args.arg(i).is_some())
            {
                return Err(format!("TypeError: unexpected or duplicate argument {key}"));
            }
        }
        if name == "_functions_call" || name == "_functions_search" {
            return Box::pin(self.function_host(name, args)).await;
        }
        let s = |i| string(args, i, names[i]);
        let target = || crate::parse_target(&s(0)?).map_err(|e| e.to_string());
        if matches!(
            name,
            "click"
                | "fill"
                | "select"
                | "read"
                | "read_all"
                | "read_lines"
                | "table"
                | "state"
                | "expect"
        ) {
            self.failure_target = target().ok().map(|target| {
                target
                    .r#ref
                    .and_then(|id| self.brief_refs.lock().unwrap().get(&id).cloned())
                    .map(|(role, name)| Target {
                        role: role.clone(),
                        name: name.clone(),
                        ..Default::default()
                    })
                    .unwrap_or(target)
            });
        } else if name == "read_re" {
            self.failure_target = Some(Target {
                name: s(0)?,
                ..Default::default()
            });
        }
        if name == "parallel_read" {
            let urls: Vec<String> = serde_json::from_value(object_json(
                arg(args, 0, "urls").ok_or("urls required")?,
                0,
            )?)
            .map_err(|_| "urls must be a list of strings")?;
            let target = crate::parse_target(&s(1)?).map_err(|e| e.to_string())?;
            let values = self.parallel_read(&urls, &target).await?;
            let key = format!(
                "read{}",
                vars.keys().filter(|k| k.starts_with("read")).count() + 1
            );
            vars.insert(key, serde_json::to_string(&values).unwrap());
            return Ok(Obj::list(values.into_iter().map(Obj::string)));
        }
        if name == "find" {
            let query = s(0)?;
            let by = arg(args, 1, "by")
                .map(|_| s(1))
                .transpose()?
                .unwrap_or_else(|| "text".into());
            let refs = self.find_refs(&query, &by).await?;
            return Ok(json_object(&serde_json::json!(refs
                .iter()
                .map(|r| format!("e{r}"))
                .collect::<Vec<_>>())));
        }
        if name == "wait" {
            return self.wait_host(args).await;
        }
        if name == "require" {
            // Legacy declarations are context, never proof of a fact.
            let _ = s(0)?;
            return Ok(Obj::none());
        }
        if name == "done" {
            let _profile = webjit_settle::profile::span("grounding");
            if let Some(error) = &self.pending_action_error {
                return Err(error.clone());
            }
            let value = arg(args, 0, "answer")
                .map(|v| object_json(v, 0))
                .transpose()?
                .unwrap_or_default();
            if value.is_null() {
                return Err(
                    "done requires a non-empty answer; provide the result from live reads".into(),
                );
            }
            let answer = value
                .as_str()
                .map(str::to_owned)
                .unwrap_or_else(|| value.to_string());
            if answer.trim().is_empty() {
                return Err(
                    "done requires a non-empty answer; provide the result from live reads".into(),
                );
            }
            if let Some(save) = args.kwarg("save") {
                let name = save
                    .as_str()
                    .ok_or("save must be a semantic snake_case name")?;
                if name.is_empty()
                    || name.len() > 80
                    || !name.starts_with(|c: char| c.is_ascii_lowercase())
                    || !name
                        .bytes()
                        .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'_')
                {
                    return Err("save must be a semantic snake_case name, at most 80 bytes; choose a name like read_book_price".into());
                }
                if self.functions.depth == 0 {
                    self.save = Some(name.to_string());
                }
            }
            self.count_evidence(&answer)?;
            self.unverified = crate::grounding::unverified_value(
                &value,
                &self.task,
                &self.grounding_corpus(),
                &self.guards,
                derived_values,
            );
            if self.unverified.is_empty() {
                self.proof_summary = Some(std::collections::BTreeMap::from([(
                    "automatic grounding".into(),
                    "read".into(),
                )]));
            }
            return Ok(Obj::string(answer));
        }
        if name.starts_with("_sdk_") || name == "lift_html" {
            return self.sdk_host(name, args, vars).await;
        }
        if matches!(name, "requests" | "fetch" | "js") {
            return self.raw_host(name, args, vars).await;
        }
        self.dom_host(name, args, vars).await
    }
}
