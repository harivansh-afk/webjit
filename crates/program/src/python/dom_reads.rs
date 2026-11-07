//! Python dom_reads handlers.
use super::dispatch::arguments;
use super::*;
impl Executor {
    pub(super) async fn dom_host(
        &mut self,
        name: &str,
        args: &CallArgs,
        vars: &mut HashMap<String, String>,
    ) -> Result<Obj, String> {
        let names =
            arguments(name).ok_or_else(|| format!("NameError: unknown host function {name}"))?;
        let s = |i| string(args, i, names[i]);
        let target = || crate::parse_target(&s(0)?).map_err(|e| e.to_string());
        // Reads are snapshots of live state, including changes made by page scripts.
        if matches!(
            name,
            "exists" | "state" | "read" | "read_all" | "read_lines" | "table" | "read_re"
        ) {
            self.tree = None;
            self.read_scope = None;
        }
        if matches!(name, "exists" | "state") {
            let t = target()?;
            self.ready(name, &s(0)?).await?;
            self.observe().await?;
            self.rendered_tree(name, &s(0)?)?;
            if let Some(id) = t.r#ref {
                if let Some(canonical) = webjit_core::canonical(self.tree.as_ref().unwrap(), id) {
                    self.canon.insert(id, canonical);
                }
            }
            if name == "exists"
                && self
                    .resolve_action(self.tree.as_ref().unwrap(), &t)
                    .is_err()
            {
                self.incomplete_tree(name, &s(0)?)?;
                self.count_evidence("No matches")?;
            }
            let locale = self.env(self.surface.clone().locale()).await?;
            let resolved = self.resolve_action(self.tree.as_ref().unwrap(), &t);
            return if name == "exists" {
                Ok(Obj::bool(resolved.is_ok()))
            } else {
                resolved
                    .map(|n| node_dict(n, &locale))
                    .map_err(surface_error)
            };
        }
        if matches!(
            name,
            "read" | "read_all" | "read_lines" | "table" | "read_re"
        ) {
            if let Some(read_tree) = self.read_tree.clone() {
                let selected = if matches!(name, "read" | "read_lines" | "table")
                    || (name == "read_all" && target()?.r#ref.is_some())
                {
                    Some(target()?)
                } else {
                    None
                };
                // Retry transient generation changes. An exhausted readiness
                // budget falls back to a marked snapshot rather than an exception.
                let deadline = Instant::now() + webjit_cdp::budget::scaled(self.expect_wait);
                let mut snapshot = self.env(read_tree(selected.clone())).await;
                // A live remembered ref needs only its subtree. Consult a full
                // overview for the established unique-label repair only when
                // that identity detached or changed, never on every read.
                if let Some(t) = selected.as_ref().filter(|t| {
                    t.r#ref
                        .is_some_and(|r| self.brief_refs.lock().unwrap().contains_key(&r))
                }) {
                    if snapshot
                        .as_ref()
                        .map_or(true, |tree| self.resolve_action(tree, t).is_err())
                    {
                        let tree = self.env(self.surface.clone().tree()).await?;
                        let node = self.resolve_action(&tree, t).map_err(surface_error)?;
                        snapshot = self
                            .env(read_tree(Some(Target {
                                r#ref: Some(node.r#ref),
                                ..t.clone()
                            })))
                            .await;
                    }
                }
                while snapshot
                    .as_ref()
                    .err()
                    .is_some_and(|e| e.contains("pending_render") && !e.contains("budget"))
                    && Instant::now() < deadline
                {
                    let surface = self.surface.clone();
                    let retry =
                        async {
                            self.env(surface.wait_for_change(
                                deadline.saturating_duration_since(Instant::now()),
                            ))
                            .await?;
                            self.env(read_tree(selected.clone())).await
                        };
                    snapshot = match tokio::time::timeout_at(deadline.into(), retry).await {
                        Ok(result) => result,
                        Err(_) => Err("incomplete pending_render: read exhausted the readiness budget; retry after content renders".into()),
                    };
                }
                match snapshot {
                    Ok(tree) => {
                        self.host_budget.tree(&tree)?;
                        if let Some(id) = selected
                            .as_ref()
                            .and_then(|t| t.r#ref)
                            .filter(|id| self.queried_css.contains_key(id))
                        {
                            budget::remember_refs(
                                &self.brief_refs,
                                tree.root.walk().filter(|n| n.r#ref == id),
                            );
                        }
                        // Scoped materialization has already applied @index.
                        // Full-tree adapters keep the ordinary resolver path.
                        if let Some(t) = selected.as_ref() {
                            let first = Target {
                                index: 0,
                                ..t.clone()
                            };
                            if self
                                .resolve_action(&tree, &first)
                                .is_ok_and(|n| n.r#ref == tree.root.r#ref)
                            {
                                self.read_scope = Some((t.clone(), tree.root.r#ref));
                            }
                        }
                        self.tree = Some(tree);
                    }
                    Err(error)
                        if (error.contains("pending_render") && error.contains("budget"))
                            || error.contains("reason=budget") =>
                    {
                        let mut tree = self.env(self.surface.clone().tree()).await?;
                        tree.root
                            .states
                            .extend(["pending_render".into(), "budget".into()]);
                        self.host_budget.tree(&tree)?;
                        self.tree = Some(tree);
                    }
                    Err(error) => {
                        let reason = if error.contains("pending_render") {
                            "pending_render"
                        } else {
                            "partial_tree"
                        };
                        self.record_observation(name, &s(0)?, "", Some(reason));
                        return Err(error);
                    }
                }
            } else {
                let ready = self.ready(name, &s(0)?).await?;
                self.observe().await?;
                if !ready {
                    self.tree
                        .as_mut()
                        .unwrap()
                        .root
                        .states
                        .extend(["pending_render".into(), "budget".into()]);
                }
                // find(css) expands a complete physical subtree even when the
                // surrounding overview remains partial. Certify that scope only.
                if matches!(name, "read" | "read_lines" | "table")
                    && self
                        .tree
                        .as_ref()
                        .unwrap()
                        .root
                        .states
                        .iter()
                        .any(|s| s == "partial")
                {
                    let target = target()?;
                    if let Ok(node) = resolve_read(self.tree.as_ref().unwrap(), &target) {
                        if self.queried_css.contains_key(&node.r#ref)
                            && !node.walk().any(|n| n.states.iter().any(|s| s == "partial"))
                        {
                            let node = node.clone();
                            self.tree.as_mut().unwrap().root = node;
                        }
                    }
                }
                self.incomplete_tree(name, &s(0)?)?;
            }
            self.incomplete_tree(name, &s(0)?)?;
            let tree = self.tree.as_ref().unwrap();
            let page = regex::Regex::new(r"(?i)page\s+(\d+)\s+of\s+\d+").unwrap();
            if let Some(c) = page.captures(&tree.root.prose()) {
                self.collection_pages.insert(format!(
                    "{}#{}",
                    tree.url.split('?').next().unwrap_or(&tree.url),
                    &c[1]
                ));
            }
        }
        let mut read = false;
        let stmt = match name {
            "screenshot" => Stmt::Screenshot,
            "navigate" => Stmt::Navigate { url: s(0)? },
            "click" => Stmt::Click { target: target()? },
            "fill" => Stmt::Fill {
                target: target()?,
                text: s(1)?,
                submit: boolean(args, 2, "submit", false)?,
            },
            "select" => Stmt::Select {
                target: target()?,
                value: s(1)?,
            },
            "key" | "press" => Stmt::Key {
                keys: normalize_keys(&s(0)?),
            },
            "scroll" => Stmt::Scroll {
                dy: scroll_delta(arg(args, 0, "dy"))?,
            },
            "expect_url" | "expect_text" | "expect" => Stmt::Expect {
                url: if name == "expect_url" {
                    Some(s(0)?)
                } else {
                    None
                },
                text: if name == "expect_text" {
                    Some(s(0)?)
                } else {
                    None
                },
                target: if name == "expect" {
                    Some(target()?)
                } else {
                    None
                },
                absent: !boolean(args, 1, "present", true)?,
            },
            "read" | "read_all" | "read_lines" | "table" | "read_re" => {
                read = true;
                Stmt::Read {
                    var: "value".into(),
                    target: if name != "read_re" {
                        Some(target()?)
                    } else {
                        None
                    },
                    pattern: if name == "read_re" { Some(s(0)?) } else { None },
                    all: name == "read_all",
                    lines: false,
                }
            }
            "brief" => return Ok(Obj::string(self.brief().await)),
            "done" => return Ok(Obj::string(s(0)?)),
            _ => unreachable!(),
        };
        if name == "read_re" {
            let pattern = s(0)?;
            let re = regex::RegexBuilder::new(&pattern)
                .case_insensitive(true)
                .dot_matches_new_line(true)
                .build()
                .map_err(|e| format!("RegexError: {e}"))?;
            let prose = self.tree.as_ref().unwrap().root.prose();
            if re
                .captures(&prose)
                .and_then(|m| m.get(if re.captures_len() > 1 { 1 } else { 0 }))
                .is_none()
            {
                self.record_observation(name, &pattern, "", None);
                self.sdk_warnings
                    .push(format!("read_re {pattern:?}: no match; returned None"));
                return Ok(Obj::none());
            }
        }
        if name == "read_all" {
            let target = target()?;
            let values = match self.read_all_values(&target) {
                Ok(values) => values,
                Err(error) => {
                    if self.dismiss_dialog().await {
                        self.observe().await?;
                        self.read_all_values(&target)?
                    } else {
                        // A missing match on an intermediate collection page cannot
                        // establish absence. Preserve ordinary lookup errors otherwise.
                        self.count_evidence("No matches")?;
                        return Err(error);
                    }
                }
            };
            if let Some(old) = target.r#ref {
                let tree = self.tree.as_ref().unwrap();
                let node = self
                    .resolve_read_target(tree, &target)
                    .map_err(surface_error)?;
                if old != node.r#ref {
                    if let Some(canonical) = webjit_core::canonical(tree, node.r#ref) {
                        self.repaired_targets.insert(self.call_position, canonical);
                    }
                    self.action_outcomes.push(
                        serde_json::json!({"kind":name,"target":target_text(&target),
                        "outcome":"observed","repaired":format!("e{old} -> e{}", node.r#ref)}),
                    );
                }
            }

            let key = format!(
                "read{}",
                vars.keys().filter(|k| k.starts_with("read")).count() + 1
            );
            let text = values.join("\n");
            self.remember_hrefs(&text, &self.tree.as_ref().unwrap().url);
            vars.insert(key, text);
            if let Some(id) = target.r#ref {
                if let Some(canonical) = webjit_core::canonical(self.tree.as_ref().unwrap(), id) {
                    self.canon.insert(id, canonical);
                }
            }
            return Ok(Obj::list(values.into_iter().map(Obj::string)));
        }
        let value = self.primitive(&stmt).await?.unwrap_or_default();
        if matches!(name, "read" | "read_all" | "read_lines" | "table") {
            let t = target()?;
            let tree = self.tree.as_ref().unwrap();
            let node = self.resolve_read_target(tree, &t).map_err(surface_error)?;
            if t.r#ref.is_some_and(|r| r != node.r#ref) {
                let id = node.r#ref;
                if let Some(c) = webjit_core::canonical(tree, id) {
                    self.repaired_targets.insert(self.call_position, c);
                }
                self.action_outcomes
                    .push(serde_json::json!({"kind":name,"target":target_text(&t),
                    "outcome":"observed","repaired":format!("{} -> e{id}", target_text(&t))}));
            }
        }
        if read {
            if let Stmt::Read {
                target: Some(t), ..
            } = &stmt
            {
                if let Some(id) = t.r#ref {
                    if let Some(canonical) = webjit_core::canonical(self.tree.as_ref().unwrap(), id)
                    {
                        self.canon.insert(id, canonical);
                    }
                }
            }
        }
        if !read {
            if stmt.is_action() || matches!(stmt, Stmt::Navigate { .. }) {
                return Ok(self
                    .action_outcomes
                    .last()
                    .map(json_object)
                    .unwrap_or_else(Obj::none));
            }
            return Ok(Obj::none());
        }
        let key = format!(
            "read{}",
            vars.keys().filter(|k| k.starts_with("read")).count() + 1
        );
        vars.insert(key.clone(), value.clone());
        if name == "table" {
            let t = target()?;
            let tree = self.tree.as_ref().unwrap();
            let node = self.resolve_read_target(tree, &t).map_err(surface_error)?;
            let rows = self.env(self.surface.clone().table(node.r#ref)).await?;
            vars.insert(key, rows.to_string());
            return self.host_json(&rows);
        }
        if name == "read_lines" {
            let locale = self.env(self.surface.clone().locale()).await?;
            let t = target()?;
            let tree = self.tree.as_ref().unwrap();
            let node = self.resolve_read_target(tree, &t).map_err(surface_error)?;
            for n in node.walk() {
                if let Some(href) = &n.href {
                    self.remember_hrefs(&format!("link -> {href}"), &tree.url);
                }
            }
            let rows = Obj::list(
                node.walk()
                    .filter(|n| {
                        !n.name.is_empty()
                            || n.value.is_some()
                            || n.href.is_some()
                            || n.is_control()
                            || !n.states.is_empty()
                    })
                    .map(|n| node_dict(n, &locale)),
            );
            vars.insert(key, object_json(rows.as_ref(), 0)?.to_string());
            return Ok(rows);
        }
        Ok(Obj::string(value))
    }
}
