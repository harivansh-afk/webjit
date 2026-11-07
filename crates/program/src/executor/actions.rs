//! Runtime actions.
use super::*;
impl Executor {
    /// Cookie banners and modal dialogs block the element the program wants. If one is on
    /// the page with a plain dismissal button, click it, settle, and let the caller retry once.
    pub(super) async fn dismiss_dialog(&mut self) -> bool {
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
        if self.writes.expected.is_some() {
            self.writes.failed = Some(
                "dialog dismissal has no stored write contract; inspect the page before continuing"
                    .into(),
            );
            return false;
        }
        self.record_action(serde_json::json!({"kind":"unknown","outcome":"unknown","target":format!("e{r}"),"reason":"dialog dismissal"}));
        self.dispatched();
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

    pub(super) async fn act(&mut self, batch: &[Stmt], start: usize) -> Result<(), String> {
        let (previous_url, prepared) = self.prepare_actions(batch).await?;
        self.tree = None;
        let s = self.surface.clone();
        for (offset, (stmt, mut prepared)) in batch.iter().zip(prepared).enumerate() {
            let mut r = prepared.reference;
            let graph_before = if self.transition_observer.is_some() {
                s.fresh_tree().await.ok()
            } else {
                None
            };
            let mut was_repaired = prepared.repaired;
            let mut before = prepared.before.clone();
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
            // All retries stay before the one surface action invocation.
            prepared.reference = r;
            let ready = self.prepare_dispatch(stmt, &mut prepared).await;
            r = prepared.reference;
            was_repaired |= prepared.repaired;
            if was_repaired {
                before = prepared.before.clone();
            }
            let effect = match ready {
                Ok(()) => {
                    self.dispatch_once(stmt, r, prepared.native_click.as_ref(), prepared.option)
                        .await
                }
                Err(reason) => Err(reason),
            };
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
                    self.record_action(serde_json::json!({"kind":kind,"target":target,"outcome":"no_effect","reason":reason,"failure":self.failure,"effect":Effect::default(),"before":before,"after":"unavailable","state":"unavailable"}));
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
                if let Some((role, name)) = &prepared.identity {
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
                if let (Some((role, name)), Some(id)) = (&prepared.identity, r) {
                    report["resolved_target"] =
                        serde_json::json!(format!("{role} {} (e{id})", webjit_core::quote(name)));
                }
                // Capture the actual post-action node, never infer state from requested input.
                report["state"] = serde_json::json!("unavailable");
                if !effect.navigation_started && !effect.url_changed {
                    if let Ok(fresh) = s.fresh_tree().await {
                        let node = fresh.root.walk().find(|n| Some(n.r#ref) == r).or_else(|| {
                            let (role, name) = prepared.identity.as_ref()?;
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
    /// Execute one typed browser primitive. Python owns control flow and values.
    pub(super) async fn primitive(&mut self, stmt: &Stmt) -> Result<Option<String>, String> {
        match stmt {
            Stmt::Navigate { url } => {
                let surface = self.surface.clone();
                let graph_before = if self.transition_observer.is_some() {
                    // Optional graph context cannot spend a navigation's budget
                    // waiting for the page we are about to leave.
                    tokio::time::timeout(std::time::Duration::from_millis(250), surface.tree())
                        .await
                        .ok()
                        .and_then(Result::ok)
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
    async fn dispatch_once(
        &mut self,
        stmt: &Stmt,
        r: Option<u64>,
        native_click: Option<&(u64, String)>,
        option: bool,
    ) -> Result<Option<Effect>, String> {
        let s = self.surface.clone();
        self.dispatched();
        self
                .env(async {
                    match stmt {
                        Stmt::Click { .. } => {
                            if let Some((combo, value)) = native_click {
                                s.select(*combo, value).await.map(Some)
                            } else {
                                s.click(r.unwrap()).await.map(Some).map_err(|e| {
                                    let message = e.to_string();
                                    if option && (message.contains("has no box") || message.contains("stable and visible") || message.contains("visible content quad")) {
                                        SurfaceError::Action("options of a native select are not clickable; use select <combobox> = \"<option>\"".into())
                                    } else { e }
                                })
                            }
                        },
                        Stmt::Fill { text, submit, .. } => {
                            // Popup dismissal and the single value-repair attempt
                            // belong inside fill, before submission. Never replay
                            // this dispatch: Enter may already have submitted.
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
                .await
    }
}
