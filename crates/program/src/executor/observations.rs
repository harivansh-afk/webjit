//! Runtime observations.
use super::*;
impl Executor {
    pub(super) fn record_observation(
        &mut self,
        kind: &str,
        target: &str,
        text: &str,
        reason: Option<&str>,
    ) {
        let reason = if matches!(
            kind,
            "read" | "read_all" | "read_lines" | "read_re" | "table"
        ) && self
            .tree
            .as_ref()
            .is_some_and(|tree| tree.root.states.iter().any(|s| s == "budget"))
        {
            Some("budget")
        } else {
            reason
        };
        self.evidence_log.push(
            serde_json::json!({"sequence":self.evidence_log.len() + self.action_outcomes.len(), "kind":kind, "target":target, "text":text,
            "ready":!matches!(reason, Some("pending_render" | "budget")), "completeness":completeness(reason)}),
        );
    }

    pub(super) fn record_action(&mut self, mut report: serde_json::Value) {
        report["sequence"] =
            serde_json::json!(self.evidence_log.len() + self.action_outcomes.len());
        self.action_outcomes.push(report);
    }

    pub(super) async fn record_transition(
        &self,
        before: Option<Tree>,
        report: &mut serde_json::Value,
    ) {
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

    pub(super) async fn ready(&mut self, kind: &str, target: &str) -> Result<bool, String> {
        let surface = self.surface.clone();
        if self.env(surface.settle()).await? {
            self.tree = None;
            return Ok(true);
        }
        self.record_observation(kind, target, "", Some("budget"));
        self.tree = None;
        if matches!(
            kind,
            "navigate" | "read" | "read_all" | "read_lines" | "read_re" | "table" | "brief"
        ) {
            return Ok(false);
        }
        Err("incomplete pending_render: reason=budget; content is still loading; retry after it renders".into())
    }

    pub(super) fn rendered_tree(&mut self, kind: &str, target: &str) -> Result<(), String> {
        if matches!(
            kind,
            "read" | "read_all" | "read_lines" | "read_re" | "table" | "brief"
        ) && self
            .tree
            .as_ref()
            .is_some_and(|t| t.root.states.iter().any(|s| s == "budget"))
        {
            return Ok(());
        }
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

    pub(super) fn incomplete_tree(&mut self, kind: &str, target: &str) -> Result<(), String> {
        self.rendered_tree(kind, target)?;
        let tree = self.tree.as_ref().unwrap();
        if tree.root.states.iter().any(|s| s == "partial") {
            let text = tree.root.prose();
            self.record_observation(kind, target, &text, Some("partial_tree"));
            return Err("incomplete partial_tree: absence or a count requires complete evidence; select a subtree with find(css) and read it".into());
        }
        Ok(())
    }

    pub(super) fn resolve_read_target<'a>(
        &self,
        tree: &'a Tree,
        target: &Target,
    ) -> Result<&'a webjit_core::Node, SurfaceError> {
        if let Some((selected, backend)) = &self.read_scope {
            if selected == target && tree.root.r#ref == *backend {
                return Ok(&tree.root);
            }
        }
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
        self.host_budget.tree(&tree).map_err(SurfaceError::Action)?;
        self.remember_hrefs(brief, &tree.url);
        budget::remember_refs(
            &self.brief_refs,
            tree.root.walk().filter(|node| refs.contains(&node.r#ref)),
        );
        Ok(())
    }

    pub(super) async fn observe(&mut self) -> Result<(), String> {
        if self.tree.is_none() {
            let s = self.surface.clone();
            let tree = self.env(s.tree()).await?;
            self.host_budget.tree(&tree)?;
            self.tree = Some(tree);
            self.observations += 1;
            self.remember_hrefs("", &self.tree.as_ref().unwrap().url);
        }
        Ok(())
    }
    pub(super) async fn brief(&mut self) -> String {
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
    pub(super) async fn find_refs(&mut self, query: &str, by: &str) -> Result<Vec<u64>, String> {
        self.tree = None;
        if by == "css" {
            // Like the old overview path, wait for rendering but allow refs
            // from a budgeted page; the subsequent read certifies its scope.
            self.env(self.surface.clone().settle()).await?;
            let refs = self.env(self.surface.clone().find_css(query)).await?;
            let url = self.env(self.surface.clone().url()).await?;
            for r in &refs {
                self.queried_css.insert(*r, (url.clone(), query.into()));
            }
            return Ok(refs);
        }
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
            _ => return Err("ValueError: find by must be text or css".into()),
        };
        budget::remember_refs(
            &self.brief_refs,
            self.tree
                .as_ref()
                .unwrap()
                .root
                .walk()
                .filter(|node| refs.contains(&node.r#ref)),
        );
        Ok(refs)
    }
    pub(super) fn read(&mut self, stmt: &Stmt) -> Result<String, String> {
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
                return Ok(self.read_all_values(target)?.join("\n"));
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
}
