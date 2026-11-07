//! Resolve and prepare targets before any surface action is invoked.
use super::*;
pub(super) struct PreparedAction {
    pub reference: Option<u64>,
    pub repaired: bool,
    pub native_click: Option<(u64, String)>,
    pub option: bool,
    pub identity: Option<(String, String)>,
    pub before: Option<serde_json::Value>,
}
impl Executor {
    pub(super) fn strict_target(&self, tree: &Tree, raw: &str) -> Result<(), SurfaceError> {
        let Ok(target) = crate::parse_target(raw) else {
            return Ok(());
        };
        if target.r#ref.is_some() || !target.path.is_empty() || crate::target::has_index(raw) {
            return Ok(());
        }
        let role = target.role.trim().to_lowercase();
        let mut exact = tree.root.walk().filter(|n| {
            (role.is_empty() || n.role.to_lowercase() == role)
                && (target.name.is_empty() || n.name == target.name)
        });
        let first = exact.next();
        let second = exact.next();
        if let (Some(a), Some(b)) = (first, second) {
            let candidates = [a, b]
                .into_iter()
                .map(|n| {
                    format!(
                        "{} {} (e{})",
                        n.role,
                        webjit_core::quote(&n.name.chars().take(90).collect::<String>()),
                        n.r#ref
                    )
                })
                .collect::<Vec<_>>()
                .join(", ");
            return Err(SurfaceError::Lookup(format!("ambiguous target {raw:?}; choose a distinct ref or explicit @index; closest: {candidates}")));
        }
        Ok(())
    }

    pub(super) fn resolve_write<'a>(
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

    pub(super) fn resolve_action<'a>(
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

    pub(super) async fn prepare_actions(
        &mut self,
        batch: &[Stmt],
    ) -> Result<(String, Vec<PreparedAction>), String> {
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
        let mut stabilize = Vec::new();
        for (stmt, (r, repaired)) in batch.iter().zip(refs.iter().zip(&repaired)) {
            if let (
                Some(r),
                Stmt::Click { target } | Stmt::Fill { target, .. } | Stmt::Select { target, .. },
            ) = (r, stmt)
            {
                if let Some(id) = target.r#ref {
                    stabilize.push(id);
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
        let prepared = refs
            .into_iter()
            .enumerate()
            .map(|(i, reference)| PreparedAction {
                reference,
                repaired: repaired[i],
                native_click: native_clicks[i].clone(),
                option: options[i],
                identity: identities[i].clone(),
                before: before_states[i].clone(),
            })
            .collect();
        for id in stabilize {
            self.stabilize(id, None).await;
        }
        Ok((previous_url, prepared))
    }

    /// Remember how ref `id` is addressed on a fresh document. An action target's
    /// name is its label; a read passes its text so a name that is the value
    /// read is replaced by a landmark path. Computed once per ref per run.
    pub(crate) async fn stabilize(&mut self, id: webjit_core::Ref, read_text: Option<&str>) {
        if self.canon.contains_key(&id) {
            return;
        }
        // A scoped read lifts only the target subtree; the path needs the document.
        let local = self
            .tree
            .as_ref()
            .filter(|t| t.root.r#ref != id && t.root.walk().any(|n| n.r#ref == id))
            .map(|t| webjit_core::stable_target(t, id, read_text));
        let stable = match local {
            Some(stable) => stable,
            None => match self.surface.clone().tree().await {
                Ok(tree) => webjit_core::stable_target(&tree, id, read_text),
                Err(error) => Err(format!(
                    "ref e{id}: page overview unavailable ({error}); read it again once the page settles"
                )),
            },
        };
        self.canon.insert(id, stable);
    }
}
