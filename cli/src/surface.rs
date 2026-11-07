//! `Surface` over a real Chrome tab: lift for state, settle for quiescence, CDP input for
//! actions. Refs are backend DOM node ids, so a ref from an earlier CLI invocation still
//! resolves as long as the node exists.

use std::sync::Arc;

use anyhow::{anyhow, Context, Result};
use async_trait::async_trait;
use serde_json::{json, Value};
use tokio::sync::Mutex;
use webjit_cdp::{Browser, Page};
use webjit_core::{Effect, Ref, Surface, SurfaceError, Tabs, Target, Tree};
use webjit_settle::{NavigationBarrier, Settler};

use crate::profile::span;

// Bounded decoded bodies shared by requests() and the page brief. Public CDP
// Recording remains owned by slice 4; this adapter never reparses a retained row.
#[derive(Default)]
struct BodyCache {
    entries: std::collections::VecDeque<(u64, String, bool, Value, usize)>,
    bytes: usize,
}
impl BodyCache {
    fn with<R>(&mut self, response: &Value, read: impl FnOnce(&Value) -> R) -> R {
        use std::hash::{Hash, Hasher};
        let Some(raw) = response["body"].as_str() else {
            return read(&Value::Null);
        };
        let mime = response["mime"].as_str().unwrap_or("");
        let is_json = webjit_cdp::recording::json_mime(mime);
        let mut hash = std::collections::hash_map::DefaultHasher::new();
        raw.hash(&mut hash);
        mime.hash(&mut hash);
        let key = hash.finish();
        if let Some((_, _, _, value, _)) = self
            .entries
            .iter()
            .find(|(id, text, json, _, _)| *id == key && text == raw && *json == is_json)
        {
            return read(value);
        }
        let value = if is_json {
            serde_json::from_str(raw).unwrap_or_else(|_| json!(raw))
        } else {
            json!(raw)
        };
        let bytes = raw.len().saturating_add(value_allocation(&value));
        const LIMIT: usize = 32 * 1024 * 1024;
        if bytes > LIMIT {
            return read(&value);
        }
        while self.bytes.saturating_add(bytes) > LIMIT || self.entries.len() >= 64 {
            if let Some((_, _, _, _, bytes)) = self.entries.pop_front() {
                self.bytes -= bytes;
            } else {
                break;
            }
        }
        self.bytes += bytes;
        self.entries
            .push_back((key, raw.to_owned(), is_json, value, bytes));
        read(&self.entries.back().unwrap().3)
    }
}

pub(crate) fn value_allocation(v: &Value) -> usize {
    match v {
        Value::String(s) => s.capacity(),
        Value::Array(a) => {
            a.capacity() * std::mem::size_of::<Value>()
                + a.iter().map(value_allocation).sum::<usize>()
        }
        Value::Object(o) => o
            .iter()
            .map(|(k, v)| {
                k.capacity() + std::mem::size_of::<(String, Value)>() + 48 + value_allocation(v)
            })
            .sum(),
        _ => 0,
    }
}

pub(crate) fn bound_ref_memory(
    memory: &mut std::collections::HashMap<Ref, (String, String)>,
    current: &std::collections::HashSet<Ref>,
    limit: usize,
) {
    // An enormous label is useful on its live node, but must not be copied
    // across future commands as repair history. Missing history fails closed.
    memory.retain(|_, (role, name)| role.len().saturating_add(name.len()) <= 4096);
    let mut ids: Vec<_> = memory.keys().copied().collect();
    ids.sort_unstable_by_key(|id| {
        (
            std::cmp::Reverse(current.contains(id)),
            std::cmp::Reverse(*id),
        )
    });
    let mut bytes = 0usize;
    let keep: std::collections::HashSet<_> = ids
        .into_iter()
        .filter(|id| {
            let (role, name) = &memory[id];
            let size = role.len() + name.len();
            if bytes + size > 256 * 1024 {
                return false;
            }
            bytes += size;
            true
        })
        .take(limit)
        .collect();
    memory.retain(|id, _| keep.contains(id));
}

pub struct ChromeSurface {
    pub page: Page,
    bodies: std::sync::Mutex<BodyCache>,
    settler: Settler,
    navigation: Option<NavigationBarrier>,
    native_settled: Mutex<Option<bool>>,
    post_action_stamp: std::sync::Mutex<Option<Value>>,
    exhausted: std::sync::atomic::AtomicBool,
    settle_micros: std::sync::atomic::AtomicU64,
    /// Tree cached between a settle and the next action, to avoid a second lift.
    cache: Mutex<Option<(Tree, Value)>>,
    /// Backend identities are reusable only under the same readiness certificate.
    read_targets: Mutex<Vec<(Target, Ref, Value)>>,
    /// Explicitly queried containers are expanded even on a budgeted huge page.
    subtrees: Mutex<Vec<Ref>>,
    pub foreground: bool,
    pub ref_memory: webjit_program::RefMemory,
    /// Keep same-session calls ordered through attachment and navigation too.
    pub(crate) _session_lock: Option<std::fs::File>,
}

impl ChromeSurface {
    pub async fn attach(browser: &Browser, target: &str, foreground: bool) -> Result<Self> {
        let page = browser.attach(target).await?;
        // Cookie bootstrap redirects can be publicly cached by an edge. Reusing
        // that first 302 after Set-Cookie loops forever on a fresh profile.
        // This applies only to our tab, including attached/headed Chrome.
        page.cmd("Network.setCacheDisabled", json!({"cacheDisabled":true}))
            .await?;
        let use_agent = page.agent_available().await?;
        let navigation = if use_agent {
            Some(NavigationBarrier::attach(page.clone()).await?)
        } else {
            None
        };
        // Keep the existing effect instrumentation on both engines.
        let settler = Settler::attach(page.clone()).await?;
        Ok(Self {
            page,
            bodies: Default::default(),
            settler,
            navigation,
            native_settled: Mutex::new(None),
            post_action_stamp: std::sync::Mutex::new(None),
            exhausted: std::sync::atomic::AtomicBool::new(false),
            settle_micros: std::sync::atomic::AtomicU64::new(0),
            cache: Mutex::new(None),
            read_targets: Mutex::new(Vec::new()),
            subtrees: Mutex::new(Vec::new()),
            foreground,
            ref_memory: Default::default(),
            _session_lock: None,
        })
    }

    /// A read materializes its whole target, independently of overview budgets.
    pub async fn read_tree(&self, target: Option<Target>) -> Result<Tree, SurfaceError> {
        // A cancelled prior host call may not have reached its scope cleanup.
        // Never mistake that subtree's certificate for a document certificate.
        self.page
            .eval("if (window.__webjitQuiet?.scope) __webjitQuiet.setScope(null)")
            .await
            .map_err(err)?;
        // A globally certified page is already safe to read in any subtree.
        // Changing scope would invalidate that certificate and force new frames.
        let stamp = self.settler.content_stamp().await.map_err(err)?;
        let scoped = stamp.is_null();
        if let Some(backend) = if scoped {
            self.read_backend(target.as_ref(), &stamp).await?
        } else {
            None
        } {
            let resolved = self
                .page
                .cmd("DOM.resolveNode", json!({"backendNodeId":backend}))
                .await
                .map_err(err)?;
            if let Some(object) = resolved["object"]["objectId"].as_str() {
                self.page
                    .cmd(
                        "Runtime.callFunctionOn",
                        json!({"objectId":object,
                    "functionDeclaration":"function(){ __webjitQuiet.setScope(this); }"}),
                    )
                    .await
                    .map_err(err)?;
                // A document readiness cap does not exhaust a newly selected
                // subtree's fence. Certify that scope with its own normal wait.
                self.exhausted
                    .store(false, std::sync::atomic::Ordering::Relaxed);
                let _ = self
                    .page
                    .cmd("Runtime.releaseObject", json!({"objectId":object}))
                    .await;
            }
        }
        let result = match tokio::time::timeout(
            std::time::Duration::from_secs(13),
            self.read_scoped_tree(target),
        )
        .await
        {
            Ok(result) => result,
            Err(_) => self.budget_tree().await,
        };
        if scoped {
            let _ = self.page.eval("__webjitQuiet.setScope(null)").await;
        }
        result
    }

    async fn read_scoped_tree(&self, target: Option<Target>) -> Result<Tree, SurfaceError> {
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(12);
        loop {
            let ready = self.settle().await?;
            let before = self.settler.content_stamp().await.map_err(err)?;
            let backend = self.read_backend(target.as_ref(), &before).await?;
            let mut tree = self.materialize_tree(target.as_ref(), backend).await?;
            let after = self.settler.content_stamp().await.map_err(err)?;
            if ready && !before.is_null() && before == after {
                return Ok(tree);
            }
            if !ready || std::time::Instant::now() >= deadline {
                mark_budget(&mut tree);
                return Ok(tree);
            }
        }
    }

    async fn read_backend(
        &self,
        target: Option<&Target>,
        stamp: &Value,
    ) -> Result<Option<Ref>, SurfaceError> {
        let Some(target) = target else {
            return Ok(None);
        };
        if let Some(backend) = target.r#ref {
            return Ok(Some(backend));
        }
        if target.role == "document" && target.name.is_empty() && target.index == 0 {
            return Ok(None);
        }
        let mut cache = self.read_targets.lock().await;
        cache.retain(|(_, _, generation)| !stamp.is_null() && generation == stamp);
        if let Some((_, backend, _)) = cache.iter().find(|(t, _, _)| t == target) {
            return Ok(Some(*backend));
        }
        let _profile = span("read.resolve");
        // A failed query (detached document, mid-navigation) is not a lookup
        // failure: the document lift below reports its own error or evidence.
        let backend = webjit_lift::resolve_target(&self.page, target)
            .await
            .ok()
            .flatten();
        if let Some(backend) = backend.filter(|_| !stamp.is_null()) {
            if cache.len() >= 64 {
                cache.remove(0);
            }
            cache.push((target.clone(), backend, stamp.clone()));
        }
        Ok(backend)
    }

    /// A resolved backend lifts only its subtree. Otherwise the document path
    /// is unchanged: the bounded overview, a subtree for a target it resolves,
    /// and the complete lift when the overview is partial.
    async fn materialize_tree(
        &self,
        target: Option<&Target>,
        backend: Option<Ref>,
    ) -> Result<Tree, SurfaceError> {
        let _profile = span("read");
        let subtree = |backend: Ref, exhausted: bool| async move {
            let _profile = span("lift.subtree");
            let mut tree = webjit_lift::snapshot_subtree(&self.page, backend)
                .await
                .map_err(err)?;
            if tree.root.states.iter().any(|s| s == "partial") {
                return Err(SurfaceError::Action("incomplete partial_tree: selected subtree contains inaccessible content; choose an accessible target".into()));
            }
            if exhausted {
                mark_budget(&mut tree);
            }
            Ok(tree)
        };
        if let Some(backend) = backend {
            return subtree(backend, false).await;
        }
        let _profile = span("lift.document");
        let tree = self.tree().await?;
        let exhausted = tree.root.states.iter().any(|s| s == "budget");
        if !tree.root.states.iter().any(|s| s == "partial") {
            return Ok(tree);
        }
        if let Some(target) = target {
            let backend = target
                .r#ref
                .or_else(|| webjit_core::resolve(&tree, target).ok().map(|n| n.r#ref));
            if let Some(backend) = backend {
                return subtree(backend, exhausted).await;
            }
        }
        let _profile = span("lift.complete");
        let mut tree = webjit_lift::complete_snapshot(&self.page)
            .await
            .map_err(err)?;
        if tree.root.states.iter().any(|s| s == "partial") {
            return Err(incomplete_tree_error(&tree));
        }
        if exhausted {
            mark_budget(&mut tree);
        }
        Ok(tree)
    }

    pub async fn scroll_report(&self, dy: i64) -> Result<Value, SurfaceError> {
        let before = self.page.eval("[scrollX,scrollY]").await.map_err(err)?;
        let mark = self.settler.mark_action(None).await.map_err(err)?;
        self.scroll(dy).await?;
        self.settle().await?;
        let effect = self.settler.effect(mark).await.map_err(err)?;
        let after = self.page.eval("[scrollX,scrollY]").await.map_err(err)?;
        let mut report = webjit_program::effect_report(
            "scroll",
            &dy.to_string(),
            serde_json::from_value(effect).map_err(|e| err(e.into()))?,
        );
        report["effect"]["scroll_changed"] = json!(before != after);
        if before != after {
            report["outcome"] = json!("effect");
            report["reason"] = Value::Null;
        }
        Ok(report)
    }

    pub(crate) async fn trim_ref_memory(&self, limit: usize) {
        let cache = self.cache.lock().await;
        let current: std::collections::HashSet<_> = cache
            .as_ref()
            .into_iter()
            .flat_map(|(tree, _)| tree.root.walk().map(|n| n.r#ref))
            .collect();
        bound_ref_memory(&mut self.ref_memory.lock().unwrap(), &current, limit);
    }

    async fn record_action(&self, kind: &str, r: Option<Ref>, fallback: &str) {
        let target = if let Some(r) = r {
            self.cache
                .lock()
                .await
                .as_ref()
                .and_then(|(t, _)| {
                    t.root
                        .walk()
                        .find(|n| n.r#ref == r)
                        .map(|n| format!("{} {}", n.role, webjit_core::quote(&n.name)))
                })
                .unwrap_or_else(|| format!("e{r}"))
        } else {
            fallback.to_string()
        };
        self.settler.record_action(kind, &target);
    }

    async fn invalidate(&self) {
        *self.cache.lock().await = None;
        *self.native_settled.lock().await = None;
        *self.post_action_stamp.lock().unwrap() = None;
        self.subtrees.lock().await.clear();
    }

    async fn object(&self, r: Ref) -> Result<String> {
        let v = self
            .page
            .cmd(
                "DOM.resolveNode",
                json!({"backendNodeId": r, "objectGroup": "webjit-write"}),
            )
            .await?;
        Ok(v["object"]["objectId"]
            .as_str()
            .context("target is detached")?
            .into())
    }

    async fn call(&self, oid: &str, function: &str) -> Result<Value> {
        let v = self
            .page
            .cmd(
                "Runtime.callFunctionOn",
                json!({"objectId": oid,
            "functionDeclaration": function, "returnByValue": true}),
            )
            .await?;
        if v.get("exceptionDetails").is_some() {
            return Err(anyhow!(
                "target script failed: {}",
                v["exceptionDetails"]["exception"]["description"]
                    .as_str()
                    .or_else(|| v["exceptionDetails"]["text"].as_str())
                    .unwrap_or("unknown script error")
            ));
        }
        Ok(v["result"]["value"].clone())
    }

    /// The program's observation/action surface is this tab. Follow ordinary
    /// new-tab links here, still dispatching one real click and its handlers.
    async fn follow_in_tab(&self, oid: &str) -> Result<Value> {
        self.call(oid, r#"function(){
            if (this.tagName !== 'A' || !/^https?:/.test(this.href) ||
                (this.getAttribute('target') || document.querySelector('base[target]')?.target || '').toLowerCase() !== '_blank') return null;
            const target = this.getAttribute('target'); this.setAttribute('target','_self'); return [target];
        }"#).await
    }

    async fn restore_link_target(&self, oid: &str, target: Value) {
        if let Some(target) = target.as_array().and_then(|a| a.first()) {
            // Navigation can destroy the old context. Restore only that old
            // node; never touch or click the destination document.
            let _ = self.call(oid, &format!("function(){{const target={target}; if(target===null)this.removeAttribute('target');else this.setAttribute('target',target)}}")).await;
        }
    }

    /// Preparation may identify detachment; no browser input has been dispatched.
    pub async fn prepare_target(
        &self,
        r: Ref,
        editable: bool,
    ) -> Result<(), webjit_program::PreparationError> {
        self.actionable(r, editable)
            .await
            .map(|_| ())
            .map_err(
                |error| match error.downcast::<webjit_program::PreparationError>() {
                    Ok(error) => error,
                    Err(error) => webjit_program::PreparationError::Failed(err(error)),
                },
            )
    }

    async fn check_action_node(&self, oid: &str, editable: bool) -> Result<()> {
        let state = self.call(oid, r#"function(){
            if(!this.isConnected) return 'detached';
            const style=this.ownerDocument.defaultView.getComputedStyle(this);
            if(style.visibility==='hidden' || style.visibility==='collapse' || style.display==='none' || !this.getClientRects().length) return 'not visible';
            if(this.matches(':disabled') || this.closest('[aria-disabled=true]')) return 'disabled';
            if(this.readOnly || this.getAttribute('aria-readonly')==='true') return 'readonly';
            return 'ready';
        }"#).await?;
        match state.as_str() {
            Some("detached") => Err(webjit_program::PreparationError::Detached.into()),
            Some("readonly") if !editable => Ok(()),
            Some("ready") => Ok(()),
            Some(reason) => Err(anyhow!(
                "target is {reason}; inspect an actionable control before retrying"
            )),
            None => Err(anyhow!(
                "target state unavailable; inspect the page before retrying"
            )),
        }
    }

    /// Measure document/navigation effects in the managed top page even when the
    /// control belongs to a same-origin child frame. Retain that actual control
    /// for value/checkedness evidence, rather than the top page's active iframe.
    async fn mark_target(&self, oid: &str) -> Result<(u64, u64, String, u64, u64)> {
        let mark = self.settler.mark_action(None).await?;
        self.call(
            oid,
            r#"function(){
            const q = window.top.__webjitQuiet;
            q.action.target = this;
            q.action.value = q.controlState(this);
        }"#,
        )
        .await?;
        Ok(mark)
    }

    async fn actionable(&self, r: Ref, editable: bool) -> Result<(f64, f64, String)> {
        // One deadline covers lifting, scrolling, animation frames, hit testing and retries.
        let mut reason = "target did not become stable and visible".to_string();
        let result = tokio::time::timeout(self.settler.budget(), async {
            // Scrolling can start animation-frame work that ends only on input.
            // Actionability checks live DOM state/geometry, not page-wide idle.
            // Cached labels are used only to describe an interceptor below.
            let tree = self.cache.lock().await.as_ref().map(|(tree, _)| tree.clone());
            let oid = self.object(r).await?;
            self.check_action_node(&oid, editable).await?;
            self.page.cmd("DOM.scrollIntoViewIfNeeded", json!({"backendNodeId": r})).await?;
            let mut previous = Value::Null;
            let mut obstruction = None;
            loop {
                self.settler.stable_frame().await?;
                self.check_action_node(&oid, editable).await?;
                let quads = self.page.cmd("DOM.getContentQuads", json!({"backendNodeId": r})).await?;
                if previous != quads || quads["quads"].as_array().is_none_or(|q| q.is_empty()) {
                    previous = quads;
                    continue;
                }
                let q = quads["quads"].as_array().and_then(|qs| qs.iter().find(|q| {
                    let Some(q) = q.as_array() else { return false };
                    if q.len() != 8 { return false; }
                    let area: f64 = (0..4).map(|i| {
                        let j = (i + 1) % 4;
                        q[2*i].as_f64().unwrap_or(0.0) * q[2*j+1].as_f64().unwrap_or(0.0)
                          - q[2*j].as_f64().unwrap_or(0.0) * q[2*i+1].as_f64().unwrap_or(0.0)
                    }).sum();
                    area.abs() > 2.0
                })).and_then(Value::as_array).context("target has no visible content quad")?;
                let x = (0..4).map(|i| q[2*i].as_f64().unwrap_or(0.0)).sum::<f64>() / 4.0;
                let y = (0..4).map(|i| q[2*i+1].as_f64().unwrap_or(0.0)).sum::<f64>() / 4.0;
                // Content quads and Input coordinates are viewport-relative; this Chrome's
                // DOM hit test uses document CSS coordinates after scrolling.
                let metrics = self.page.cmd("Page.getLayoutMetrics", json!({})).await?;
                let (hit_x, hit_y) = document_hit_point(x, y, &metrics)?;
                let hit = match self.page.cmd("DOM.getNodeForLocation", json!({"x": hit_x, "y": hit_y,
                    "includeUserAgentShadowDOM": true})).await {
                    Ok(hit) => hit["backendNodeId"].as_u64(),
                    Err(error) if error.to_string().contains("No node found") => None,
                    Err(error) => return Err(error),
                };
                let Some(hit) = hit else {
                    reason = "no hit target on the last stable frame".into();
                    self.page.cmd("DOM.scrollIntoViewIfNeeded", json!({"backendNodeId": r})).await?;
                    previous = Value::Null;
                    continue;
                };
                if hit == r { return Ok((x.round(), y.round(), oid)); }
                let hit_oid = self.object(hit).await?;
                let check = self.page.cmd("Runtime.callFunctionOn", json!({"objectId": hit_oid,
                    "arguments": [{"objectId": oid}], "returnByValue": true,
                    "functionDeclaration": "function(target){ for(let n=this; n; n=n.assignedSlot || n.parentNode || n.host) {if(n===target) return true;} return false; }"})).await?;
                if check["result"]["value"] == true { return Ok((x.round(), y.round(), oid)); }
                let description = if let Some(n) = tree.as_ref().and_then(|t| t.root.walk().find(|n| n.r#ref == hit)) {
                    format!("{} {}", n.role, webjit_core::quote(&n.name))
                } else {
                    let n = self.page.cmd("DOM.describeNode", json!({"backendNodeId": hit})).await?;
                    n["node"]["localName"].as_str().unwrap_or("unknown").to_string()
                };
                reason = format!("click intercepted by {description}");
                let stamp = self.settler.content_stamp().await?;
                if !stamp.is_null() && obstruction.as_ref() == Some(&(hit, stamp.clone())) {
                    return Err(anyhow!("{reason}; dismiss the covering element and retry"));
                }
                obstruction = Some((hit, stamp));
                // A miss is evidence only after readiness and another stable frame.
                // Re-scroll every retry: late layout may have moved the target.
                self.settler.settle().await?;
                self.page.cmd("DOM.scrollIntoViewIfNeeded", json!({"backendNodeId": r})).await?;
                previous = Value::Null;
            }
        }).await;
        result.unwrap_or_else(|_| {
            Err(anyhow!(
                "incomplete actionability: {reason}; wait for a stable frame and retry"
            ))
        })
    }

    async fn prepare_action(&self) {
        self.exhausted
            .store(false, std::sync::atomic::Ordering::Relaxed);
        if let Some(navigation) = &self.navigation {
            navigation.mark_action().await;
        }
    }

    async fn wait(&self) -> Result<bool> {
        if self.exhausted.load(std::sync::atomic::Ordering::Relaxed) {
            if !self.settler.content_stamp().await?.is_null() {
                self.exhausted
                    .store(false, std::sync::atomic::Ordering::Relaxed);
            } else {
                return Ok(false);
            }
        }
        let _profile = span("readiness");
        let started = std::time::Instant::now();
        let result = tokio::time::timeout(self.settler.budget(), async {
            if let Some(navigation) = &self.navigation {
                match navigation
                    .settle(self.settler.budget().as_millis() as u64)
                    .await
                {
                    Ok(result) if result.stable => self.settler.settle().await,
                    Ok(_) => Ok(false),
                    Err(error) => Err(error),
                }
            } else {
                // Lifting a document while it is still being replaced can initialize
                // Chrome's full AX cache before a huge page's size is known.
                self.settler.settle().await
            }
        })
        .await
        .unwrap_or(Ok(false));
        if matches!(result, Ok(false)) {
            self.exhausted
                .store(true, std::sync::atomic::Ordering::Relaxed);
        }
        self.settle_micros.fetch_add(
            started.elapsed().as_micros() as u64,
            std::sync::atomic::Ordering::Relaxed,
        );
        result
    }

    async fn actor_write(
        &self,
        r: Ref,
        mut action: Value,
        submit: bool,
    ) -> Result<Effect, SurfaceError> {
        self.prepare_action().await;
        let oid = self.object(r).await.map_err(err)?;
        let mark = self.mark_target(&oid).await.map_err(err)?;
        let target = if action.get("click").is_some() {
            self.follow_in_tab(&oid).await.map_err(err)?
        } else {
            Value::Null
        };
        action["robust"] = json!(true);
        let result = self.page.agent_invoke(r, action).await;
        self.restore_link_target(&oid, target).await;
        let result = result.map_err(err)?;
        if submit {
            self.key_event("Enter", 0).await.map_err(err)?;
        }
        let mut effect = self.finish(mark).await?;
        effect.obscured_bypassed = result["effect"]["obscured_bypassed"]
            .as_bool()
            .unwrap_or(false);
        effect.handler_fired = result["effect"]["handler_fired"].as_bool().unwrap_or(false);
        Ok(effect)
    }

    async fn finish(&self, mark: (u64, u64, String, u64, u64)) -> Result<Effect, SurfaceError> {
        self.invalidate().await;
        self.settler.restart_quiet_window().await.map_err(err)?;
        let quiet = self.wait().await.map_err(err)?;
        *self.native_settled.lock().await = Some(quiet);
        let mut effect = self.settler.effect(mark).await.map_err(err)?;
        *self.post_action_stamp.lock().unwrap() = effect
            .as_object_mut()
            .and_then(|v| v.remove("stamp"))
            .filter(|stamp| !stamp.is_null());
        let _ = self
            .page
            .cmd(
                "Runtime.releaseObjectGroup",
                json!({"objectGroup": "webjit-write"}),
            )
            .await;
        serde_json::from_value(effect).map_err(|e| err(e.into()))
    }

    async fn mouse(&self, kind: &str, x: f64, y: f64, extra: Value) -> Result<()> {
        let mut p = json!({"type": kind, "x": x, "y": y});
        if let Some(o) = extra.as_object() {
            for (k, v) in o {
                p[k] = v.clone();
            }
        }
        self.page
            .cmd("Input.dispatchMouseEvent", p)
            .await
            .map(|_| ())
    }

    async fn dismiss_input_popup(&self, oid: &str) -> Result<()> {
        // Chrome handles browser UI before delivering the key to the renderer.
        // Do not let that same Escape clear a search input or invoke a page's
        // suggestion/cancel handler (Wikipedia clears its query on Escape).
        let guard = self.page.cmd("Runtime.callFunctionOn", json!({
            "objectId":oid, "objectGroup":"webjit-write",
            "functionDeclaration":r#"function(){
                const w=this.ownerDocument.defaultView, controller=new w.AbortController();
                const stop=e=>{if(e.key==='Escape'){e.preventDefault();e.stopImmediatePropagation()}};
                for(const type of ['keydown','keyup']) w.addEventListener(type,stop,{capture:true,signal:controller.signal});
                return ()=>controller.abort();
            }"#
        })).await?;
        let cleanup = guard["result"]["objectId"]
            .as_str()
            .context("could not guard Escape; inspect the input and retry")?;
        let dispatched = self.key_event("Escape", 0).await;
        let restored = self.call(cleanup, "function(){this()}").await;
        dispatched?;
        restored?;
        Ok(())
    }

    async fn key_event(&self, key: &str, modifiers: u64) -> Result<()> {
        let (code, vk, text) = key_info(key);
        let (code, vk) = if key.len() == 1 && key.as_bytes()[0].is_ascii_alphanumeric() {
            let ch = key.as_bytes()[0].to_ascii_uppercase();
            (
                format!(
                    "{}{}",
                    if ch.is_ascii_digit() { "Digit" } else { "Key" },
                    char::from(ch)
                ),
                u64::from(ch),
            )
        } else {
            (code.to_owned(), vk)
        };
        for t in ["keyDown", "keyUp"] {
            let mut p = json!({"type": t, "key": key, "code": code, "windowsVirtualKeyCode": vk, "modifiers": modifiers});
            if t == "keyDown" {
                if let Some(tx) = text {
                    p["text"] = Value::String(tx.into());
                }
            }
            self.page.cmd("Input.dispatchKeyEvent", p).await?;
        }
        Ok(())
    }
}

fn incomplete_tree_error(tree: &Tree) -> SurfaceError {
    let reason = if tree.root.states.iter().any(|s| s == "cross-origin") {
        "cross-origin"
    } else {
        "partial_tree"
    };
    SurfaceError::Action(format!("incomplete reason={reason}: selected scope contains inaccessible content; read an accessible target instead"))
}

fn key_info(key: &str) -> (&'static str, u64, Option<&'static str>) {
    match key {
        "Enter" => ("Enter", 13, Some("\r")),
        "Tab" => ("Tab", 9, None),
        "Escape" => ("Escape", 27, None),
        "Backspace" => ("Backspace", 8, None),
        "Delete" => ("Delete", 46, None),
        "ArrowDown" => ("ArrowDown", 40, None),
        "ArrowUp" => ("ArrowUp", 38, None),
        "ArrowLeft" => ("ArrowLeft", 37, None),
        "ArrowRight" => ("ArrowRight", 39, None),
        "Home" => ("Home", 36, None),
        "End" => ("End", 35, None),
        "PageDown" => ("PageDown", 34, None),
        "PageUp" => ("PageUp", 33, None),
        "Space" | " " => ("Space", 32, Some(" ")),
        _ => ("", 0, None),
    }
}

fn mark_budget(tree: &mut Tree) {
    for state in ["pending_render", "budget"] {
        if !tree.root.states.iter().any(|s| s == state) {
            tree.root.states.push(state.into());
        }
    }
}

fn err(e: anyhow::Error) -> SurfaceError {
    SurfaceError::Action(format!("{e:#}"))
}

impl ChromeSurface {
    async fn budget_tree(&self) -> Result<Tree, SurfaceError> {
        let mut tree = match self.cache.lock().await.clone() {
            Some((tree, _)) => tree,
            None => tokio::time::timeout(
                std::time::Duration::from_secs(1),
                webjit_lift::snapshot(&self.page),
            )
            .await
            .map_err(|_| {
                SurfaceError::Action(
                    "renderer unavailable: could not capture partial content; retry observation"
                        .into(),
                )
            })?
            .map_err(err)?,
        };
        mark_budget(&mut tree);
        Ok(tree)
    }

    async fn tree_within_budget(&self) -> Result<Tree, SurfaceError> {
        {
            // Validate the small certificate before paying for an owned Tree.
            let cache = self.cache.lock().await;
            if let Some((tree, stamp)) = cache.as_ref() {
                if !stamp.is_null() && self.settler.content_stamp().await.map_err(err)? == *stamp {
                    return Ok(tree.clone());
                }
            }
        }
        let deadline = std::time::Instant::now() + webjit_cdp::budget::HOST_CALL;
        loop {
            let ready = self.settle().await?;
            let post = self.post_action_stamp.lock().unwrap().take();
            let before = match post {
                Some(stamp) => stamp,
                None => self.settler.content_stamp().await.map_err(err)?,
            };
            let _s = span("lift");
            let t = webjit_lift::snapshot(&self.page).await.map_err(err)?;
            let mut t = t;
            if t.root.states.iter().any(|s| s == "partial") {
                for r in self.subtrees.lock().await.clone() {
                    let subtree = webjit_lift::snapshot_subtree(&self.page, r)
                        .await
                        .map_err(err)?;
                    fn replace(
                        node: &mut webjit_core::Node,
                        r: Ref,
                        subtree: &webjit_core::Node,
                    ) -> bool {
                        if node.r#ref == r {
                            *node = subtree.clone();
                            return true;
                        }
                        node.children.iter_mut().any(|n| replace(n, r, subtree))
                    }
                    if !replace(&mut t.root, r, &subtree.root) {
                        t.root.children.push(subtree.root);
                    }
                }
            }
            let _readiness_profile = span("readiness.check");
            let stamp = self.settler.content_stamp().await.map_err(err)?;
            let consistent = ready && !before.is_null() && stamp == before;
            if !consistent {
                mark_budget(&mut t);
            }
            *self.cache.lock().await =
                Some((t.clone(), if consistent { stamp } else { Value::Null }));
            if consistent || !ready || std::time::Instant::now() >= deadline {
                return Ok(t);
            }
        }
    }
}

#[async_trait]
impl Surface for ChromeSurface {
    fn http_replay_surface(&self, url: &str) -> Option<Arc<dyn Surface>> {
        Some(Arc::new(webjit_program::http_replay::HttpSurface {
            session: self.page.clone(),
            anonymous: false,
            url: url.to_owned(),
        }))
    }

    async fn tree(&self) -> Result<Tree, SurfaceError> {
        match tokio::time::timeout(
            std::time::Duration::from_secs(13),
            self.tree_within_budget(),
        )
        .await
        {
            Ok(result) => result,
            Err(_) => self.budget_tree().await,
        }
    }

    async fn fresh_tree(&self) -> Result<Tree, SurfaceError> {
        *self.cache.lock().await = None;
        self.tree().await
    }

    async fn brief(&self, budget_tokens: usize) -> Result<String, SurfaceError> {
        let t = self.tree().await?;
        let _s = span("compact");
        let brief = webjit_lift::compact(&t, budget_tokens, false);
        Ok(
            match webjit_core::blocked_text(&format!("{}\n{}", t.title, t.root.text())) {
                Some(text) => format!("BLOCKED: {text}\n{brief}"),
                None => brief,
            },
        )
    }

    async fn find_css(&self, query: &str) -> Result<Vec<Ref>, SurfaceError> {
        // DOM.querySelectorAll returns frontend IDs. Translate them before exposing refs.
        let root = self
            .page
            .cmd("DOM.getDocument", json!({"depth":0}))
            .await
            .map_err(err)?;
        let result = self
            .page
            .cmd(
                "DOM.querySelectorAll",
                json!({"nodeId":root["root"]["nodeId"], "selector":query}),
            )
            .await
            .map_err(err)?;
        let ids = result["nodeIds"].as_array().ok_or_else(|| {
            SurfaceError::Lookup("CSS query returned no node identities; retry find".into())
        })?;
        if ids.len() > 4096 {
            return Err(SurfaceError::Lookup(
                "incomplete CSS query: more than 4096 matches; narrow the selector and retry find"
                    .into(),
            ));
        }
        let mut refs = Vec::with_capacity(ids.len());
        for batch in ids.chunks(32) {
            let mut tasks = tokio::task::JoinSet::new();
            for (index, id) in batch.iter().enumerate() {
                let page = self.page.clone();
                let id = id.clone();
                tasks.spawn(async move {
                    (
                        index,
                        page.cmd("DOM.describeNode", json!({"nodeId":id})).await,
                    )
                });
            }
            let mut ordered = vec![None; batch.len()];
            while let Some(result) = tasks.join_next().await {
                let (index, node) = result.map_err(|e| err(e.into()))?;
                ordered[index] = Some(
                    node.map_err(err)?["node"]["backendNodeId"]
                        .as_u64()
                        .ok_or_else(|| {
                            SurfaceError::Lookup("CSS target detached; retry find".into())
                        })?,
                );
            }
            refs.extend(ordered.into_iter().flatten());
        }
        if self
            .cache
            .lock()
            .await
            .as_ref()
            .is_some_and(|(t, _)| t.root.states.iter().any(|s| s == "partial"))
        {
            let mut subtrees = self.subtrees.lock().await;
            for r in &refs {
                if subtrees.len() < 64 && !subtrees.contains(r) {
                    subtrees.push(*r);
                }
            }
            *self.cache.lock().await = None;
        }
        Ok(refs)
    }

    async fn table(&self, target: Ref) -> Result<Value, SurfaceError> {
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(12);
        loop {
            let ready = self.settle().await?;
            let before = self.settler.content_stamp().await.map_err(err)?;
            let mut value = webjit_lift::table(&self.page, target).await.map_err(err)?;
            let after = self.settler.content_stamp().await.map_err(err)?;
            if ready && !before.is_null() && before == after {
                return Ok(value);
            }
            if !ready || std::time::Instant::now() >= deadline {
                value["completeness"] = json!({"complete":false,"reason":"budget"});
                return Ok(value);
            }
        }
    }

    async fn locale(&self) -> Result<String, SurfaceError> {
        Ok(self
            .page
            .eval("document.documentElement.lang || navigator.language")
            .await
            .map_err(err)?
            .as_str()
            .unwrap_or("en-US")
            .to_string())
    }

    async fn requests(&self, filter: Option<&str>) -> Result<Value, SurfaceError> {
        self.page.conn.flush_recording().await;
        let recording = self.page.conn.recording.lock().unwrap();
        let mut bodies = self.bodies.lock().unwrap();
        Ok(Value::Array(recording.rows.iter().filter(|row|row["session"]==self.page.session && filter.is_none_or(|f|row["request"]["url"].as_str().unwrap_or("").contains(f)))
            .map(|row|{let response=&row["response"];
                bodies.with(response,|body|json!({"url":row["request"]["url"],"method":row["request"]["method"],"status":response["status"],"mime":response["mime"],"size":response["size"],"action":row["action"]["index"],"body":body}))
            }).collect()))
    }
    async fn js(&self, expression: &str) -> Result<Value, SurfaceError> {
        self.record_action("js", None, expression).await;
        self.invalidate().await;
        self.settler.mark_script();
        // Older in-page hooks have no markAction; they fall back to restart.
        self.page
            .js(&format!(
                "(window.__webjitQuiet && ((window.__webjitQuiet.markAction || window.__webjitQuiet.restart || Object)()), ({expression}))"
            ))
            .await
            .map_err(err)
    }
    async fn js_observed(&self, expression: &str) -> Result<(Value, Option<Effect>), SurfaceError> {
        self.record_action("js", None, expression).await;
        self.invalidate().await;
        let mark = self.settler.mark_action(None).await.map_err(err)?;
        let value = self.page.js(expression).await.map_err(err)?;
        self.settle().await?;
        let effect = self.settler.effect(mark).await.map_err(err)?;
        // An undecodable effect report classifies as unknown rather than read-only.
        Ok((value, serde_json::from_value(effect).ok()))
    }
    async fn fetch(
        &self,
        url: &str,
        method: &str,
        body: Value,
        headers: Value,
        allow_write: bool,
    ) -> Result<Value, SurfaceError> {
        self.sdk_fetch(
            url,
            method,
            body,
            headers,
            json!({"allow_write": allow_write}),
        )
        .await
    }

    async fn sdk_fetch(
        &self,
        url: &str,
        method: &str,
        body: Value,
        headers: Value,
        options: Value,
    ) -> Result<Value, SurfaceError> {
        let allow_write = options["allow_write"].as_bool().unwrap_or(true);
        self.record_action("fetch", None, url).await;
        self.invalidate().await;
        let page_url = self.url().await?;
        let mut allowed = webjit_program::sdk::Sdk::origins_from_user_dir(&page_url);
        allowed.extend(
            self.page
                .conn
                .recording
                .lock()
                .unwrap()
                .observed_origins(&self.page.session),
        );
        webjit_program::sdk_fetch::fetch(
            &self.page,
            url,
            method,
            body,
            headers,
            allow_write,
            allowed,
            options,
        )
        .await
        .map_err(SurfaceError::Action)
    }

    async fn document_status(&self) -> Result<Option<u16>, SurfaceError> {
        // CDP's loader id identifies the committed document, excluding iframe responses,
        // subresource failures and responses from earlier documents (including redirects).
        let frame = self
            .page
            .cmd("Page.getFrameTree", json!({}))
            .await
            .map_err(err)?;
        let frame = &frame["frameTree"]["frame"];
        Ok(self.page.conn.document_status(
            &self.page.session,
            frame["id"].as_str().unwrap_or_default(),
            frame["loaderId"].as_str().unwrap_or_default(),
        ))
    }

    async fn navigate(&self, url: &str) -> Result<(), SurfaceError> {
        let url = webjit_cdp::navigation_url(url);
        let url = url.as_str();
        self.record_action("navigate", None, url).await;
        let _s = span("navigate");
        self.invalidate().await;
        self.prepare_action().await;
        self.settler.restart_quiet_window().await.map_err(err)?;
        let r = self
            .page
            .cmd("Page.navigate", json!({"url": url}))
            .await
            .map_err(err)?;
        if let Some(e) = r.get("errorText").and_then(Value::as_str) {
            return Err(SurfaceError::Action(format!(
                "navigate {url}: {e}; check the URL and network connection, then retry"
            )));
        }
        Ok(())
    }

    async fn click(&self, r: Ref) -> Result<Effect, SurfaceError> {
        self.record_action("click", Some(r), "").await;
        if self.navigation.is_some() {
            return self
                .actor_write(r, json!({"click":{"button":"left","count":1}}), false)
                .await;
        }
        let _s = span("click");
        if self.foreground {
            let _ = self.page.bring_to_front().await;
        }
        let (x, y, oid) = self.actionable(r, false).await.map_err(err)?;
        let mark = self.mark_target(&oid).await.map_err(err)?;
        let target = self.follow_in_tab(&oid).await.map_err(err)?;
        let dispatched = async {
            self.mouse("mouseMoved", x, y, json!({}))
                .await
                .map_err(err)?;
            self.mouse(
                "mousePressed",
                x,
                y,
                json!({"button": "left", "clickCount": 1}),
            )
            .await
            .map_err(err)?;
            self.mouse(
                "mouseReleased",
                x,
                y,
                json!({"button": "left", "clickCount": 1}),
            )
            .await
            .map_err(err)
        }
        .await;
        self.restore_link_target(&oid, target).await;
        dispatched?;
        self.finish(mark).await
    }

    async fn submission_requests(&self) -> Result<Value, SurfaceError> {
        let frames = self
            .page
            .cmd("Page.getFrameTree", json!({}))
            .await
            .map_err(err)?;
        let frame = frames["frameTree"]["frame"]["id"]
            .as_str()
            .unwrap_or_default();
        let recording = self.page.conn.recording.lock().unwrap();
        if !recording.enabled() {
            return Ok(Value::Null);
        }
        Ok(Value::Array(
            recording
                .rows
                .iter()
                .filter(|r| r["session"] == self.page.session && r["request"]["frame_id"] == frame)
                .map(|r| {
                    json!({"seq":r["seq"],"url":r["request"]["url"],"method":r["request"]["method"],
                "resource_type":r["request"]["resource_type"],"page_url":r["page_url"]})
                })
                .collect(),
        ))
    }

    async fn form_identity(&self, r: Ref) -> Result<Value, SurfaceError> {
        let oid = self.object(r).await.map_err(err)?;
        self.call(&oid, "function(){const f=this.form || this.closest?.('form'); const hint=this.type==='search' || !!this.closest?.('[role=search]'); return f ? {name:f.getAttribute('aria-label') || f.getAttribute('name') || '',action:f.action,method:f.method,target:f.target,control_name:this.getAttribute('name') || '',submit_action:this.getAttribute('formaction'),submit_method:this.getAttribute('formmethod'),search_hint:hint} : hint ? {search_hint:true} : null}")
            .await.map_err(err)
    }

    async fn fill_control(&self, r: Ref) -> Result<Ref, SurfaceError> {
        let oid = self.object(r).await.map_err(err)?;
        let result = self.page.cmd("Runtime.callFunctionOn", json!({"objectId":oid,
            "functionDeclaration":"function(){return this instanceof HTMLLabelElement ? this.control : this}",
            "objectGroup":"webjit-write"})).await.map_err(err)?;
        let control = result["result"]["objectId"].as_str().ok_or_else(|| {
            SurfaceError::Lookup(format!(
                "label e{r} has no associated control; inspect the field"
            ))
        })?;
        let node = self
            .page
            .cmd("DOM.describeNode", json!({"objectId":control}))
            .await
            .map_err(err)?;
        node["node"]["backendNodeId"].as_u64().ok_or_else(|| {
            SurfaceError::Lookup("fill control is detached; inspect the field".into())
        })
    }

    async fn fill(&self, r: Ref, text: &str, submit: bool) -> Result<Effect, SurfaceError> {
        self.record_action("fill", Some(r), "").await;
        if self.navigation.is_some() {
            return self
                .actor_write(r, json!({"type":{"text":text,"mode":"replace"}}), submit)
                .await;
        }
        let _s = span("fill");
        if self.foreground {
            let _ = self.page.bring_to_front().await;
        }
        let (_, _, oid) = self.actionable(r, true).await.map_err(err)?;
        let mark = self.mark_target(&oid).await.map_err(err)?;
        // Browser suggestions are outside the DOM/AX tree. Suppress them where
        // Chrome permits it, and dismiss with a real key event after focusing.
        let autocomplete = self.call(&oid, "function(){const old=this.getAttribute('autocomplete'); this.setAttribute('autocomplete','off'); return old}").await.map_err(err)?;
        let read = "function(){return 'value' in this ? this.value : this.textContent}";
        let result = async {
            for attempt in 0..2 {
                self.call(&oid, "function(){this.focus()}").await.map_err(err)?;
                self.dismiss_input_popup(&oid).await.map_err(err)?;
                if self.call(&oid, "function(){return this.getRootNode().activeElement === this}").await.map_err(err)? != true {
                    return Err(SurfaceError::Action(format!("fill focus moved away from e{r}; inspect the field before retrying")));
                }
                if attempt == 0 {
                    self.call(&oid, "function(){this.select && this.select(); if(this.isContentEditable){const s=getSelection(),r=document.createRange();r.selectNodeContents(this);s.removeAllRanges();s.addRange(r)}}").await.map_err(err)?;
                    self.key_event("Backspace", 0).await.map_err(err)?;
                } else {
                    // Use the browser's editing command rather than the page's
                    // select method; insertText preserves Unicode and replaces
                    // the selection without an intermediate empty input event.
                    self.page.cmd("Input.dispatchKeyEvent", json!({"type":"keyDown", "key":"a", "code":"KeyA", "modifiers":2, "windowsVirtualKeyCode":65, "commands":["selectAll"]})).await.map_err(err)?;
                    self.page.cmd("Input.dispatchKeyEvent", json!({"type":"keyUp", "key":"a", "code":"KeyA", "modifiers":2, "windowsVirtualKeyCode":65})).await.map_err(err)?;
                }
                self.page.cmd("Input.insertText", json!({"text":text})).await.map_err(err)?;
                // Dismiss again because insertion itself can open suggestions.
                self.dismiss_input_popup(&oid).await.map_err(err)?;
                self.settler.restart_quiet_window().await.map_err(err)?;
                if !self.wait().await.map_err(err)? {
                    return Err(SurfaceError::Action(format!("fill page did not settle for e{r}; inspect pending page work before retrying")));
                }
                if self.call(&oid, read).await.map_err(err)?.as_str() == Some(text) {
                    if submit {
                        self.dismiss_input_popup(&oid).await.map_err(err)?;
                        if self.call(&oid, "function(){return this.getRootNode().activeElement === this ? ('value' in this ? this.value : this.textContent) : null}").await.map_err(err)?.as_str() != Some(text) {
                            continue;
                        }
                        self.key_event("Enter", 0).await.map_err(err)?;
                    }
                    return Ok(());
                }
            }
            Err(SurfaceError::Action(format!(
                "fill value did not equal requested text for e{r} after retry; inspect the field and its input handlers"
            )))
        }.await;
        // Also restore on errors. A submitted navigation may have destroyed the
        // old document, in which case there is no surviving attribute to restore.
        let restore = self.page.cmd("Runtime.callFunctionOn", json!({"objectId":oid,
            "arguments":[{"value":autocomplete}],
            "functionDeclaration":"function(old){if(old===null)this.removeAttribute('autocomplete');else this.setAttribute('autocomplete',old)}"})).await;
        result?;
        if !submit {
            restore.map_err(err)?;
        }
        let effect = self.finish(mark).await?;
        if !submit
            && self
                .call(&self.object(r).await.map_err(err)?, read)
                .await
                .map_err(err)?
                .as_str()
                != Some(text)
        {
            return Err(SurfaceError::Action(format!("fill value changed after completion for e{r}; inspect the field and its input handlers")));
        }
        Ok(effect)
    }

    async fn select(&self, r: Ref, value: &str) -> Result<Effect, SurfaceError> {
        self.record_action("select", Some(r), "").await;
        if self.navigation.is_some() {
            return self
                .actor_write(r, json!({"select":{"value":value}}), false)
                .await;
        }
        let _s = span("select");
        let (_, _, oid) = self.actionable(r, false).await.map_err(err)?;
        let mark = self.mark_target(&oid).await.map_err(err)?;
        let res = self
            .page
            .cmd(
                "Runtime.callFunctionOn",
                json!({"objectId": oid, "arguments": [{"value": value}], "returnByValue": true,
                       "functionDeclaration": r#"function(v){
                    const opts = Array.from(this.options || []);
                    const o = opts.find(o => o.value === v) || opts.find(o => o.label.trim().toLowerCase() === v.trim().toLowerCase());
                    if (!o || o.disabled || o.parentElement?.disabled) return false;
                    this.value = o.value;
                    this.dispatchEvent(new Event('input', {bubbles: true}));
                    this.dispatchEvent(new Event('change', {bubbles: true}));
                    return true;
                }"#}),
            )
            .await
            .map_err(err)?;
        if res["result"]["value"].as_bool() != Some(true) {
            return Err(SurfaceError::Action(format!("no enabled option {value:?} in e{r}; inspect the available options and retry select")));
        }
        self.finish(mark).await
    }

    async fn key(&self, keys: &str) -> Result<Effect, SurfaceError> {
        self.record_action("key", None, keys).await;
        let _s = span("key");
        self.prepare_action().await;
        let mark = self.settler.mark_action(None).await.map_err(err)?;
        let mut mods = 0;
        let mut key = keys;
        for part in keys.split('+') {
            match part {
                "Control" | "Ctrl" => mods |= 2,
                "Alt" => mods |= 1,
                "Shift" => mods |= 8,
                "Meta" | "Cmd" => mods |= 4,
                k => key = k,
            }
        }
        if key == "Enter" && mods == 0 {
            let active = self
                .page
                .cmd(
                    "Runtime.evaluate",
                    json!({
                        "expression":"(()=>{let e=document.activeElement;while(e?.shadowRoot?.activeElement)e=e.shadowRoot.activeElement;return e})()", "objectGroup":"webjit-write"
                    }),
                )
                .await
                .map_err(err)?;
            if let Some(oid) = active["result"]["objectId"].as_str() {
                let value = self.call(oid, "function(){return this.matches('input:not([type=button]):not([type=submit]):not([type=reset]),textarea') ? this.value : null}").await.map_err(err)?;
                if !value.is_null() {
                    self.dismiss_input_popup(oid).await.map_err(err)?;
                    let after = self.call(oid, "function(){return this.getRootNode().activeElement === this ? this.value : null}").await.map_err(err)?;
                    if after != value {
                        return Err(SurfaceError::Action("field value or focus changed while dismissing suggestions; inspect the field before pressing Enter again".into()));
                    }
                }
            }
        }
        self.key_event(key, mods).await.map_err(err)?;
        self.finish(mark).await
    }

    async fn scroll(&self, dy: i64) -> Result<(), SurfaceError> {
        self.record_action("scroll", None, &dy.to_string()).await;
        let _s = span("scroll");
        self.prepare_action().await;
        let m = self
            .page
            .cmd("Page.getLayoutMetrics", json!({}))
            .await
            .map_err(err)?;
        let w = m["cssVisualViewport"]["clientWidth"]
            .as_f64()
            .unwrap_or(800.0);
        let h = m["cssVisualViewport"]["clientHeight"]
            .as_f64()
            .unwrap_or(600.0);
        // Gesture completion is the compositor acknowledgement. MouseWheel's
        // command reply only acknowledges enqueueing and can precede scrolling.
        self.page
            .cmd(
                "Input.synthesizeScrollGesture",
                json!({
                    "x": w / 2.0, "y": h / 2.0, "yDistance": -(dy as f64),
                    "gestureSourceType": "mouse", "preventFling": true,
                }),
            )
            .await
            .map_err(err)?;
        self.invalidate().await;
        self.settler.restart_quiet_window().await.map_err(err)?;
        Ok(())
    }

    fn settle_time_ms(&self) -> Option<f64> {
        Some(
            self.settle_micros
                .load(std::sync::atomic::Ordering::Relaxed) as f64
                / 1000.,
        )
    }

    async fn settle(&self) -> Result<bool, SurfaceError> {
        let _s = span("settle");
        // Writes have already settled for their effect report. Preserve that
        // outcome, including a navigation cap, for the one-shot caller.
        if let Some(quiet) = self.native_settled.lock().await.take() {
            return Ok(quiet);
        }
        *self.cache.lock().await = None;
        self.wait().await.map_err(err)
    }

    async fn wait_for_change(&self, budget: std::time::Duration) -> Result<bool, SurfaceError> {
        let expression = format!(
            r#"new Promise(resolve => {{
            const q = window.__webjitQuiet;
            if (!q) {{ resolve(false); return; }}
            const changed = () => {{ q.cancelTimer(cap); q.listeners.delete(changed); resolve(true); }};
            const cap = q.timer(() => {{ q.listeners.delete(changed); resolve(false); }}, {});
            q.listeners.add(changed);
        }})"#,
            budget.as_millis()
        );
        self.page
            .eval(&expression)
            .await
            .map(|v| v == true)
            .map_err(err)
    }

    async fn url(&self) -> Result<String, SurfaceError> {
        Ok(self
            .page
            .eval("location.href")
            .await
            .map_err(err)?
            .as_str()
            .unwrap_or_default()
            .to_string())
    }
}

/// Opens background tabs for parallel program segments.
pub struct ChromeTabs {
    pub browser: Arc<Browser>,
    pub opened: Mutex<Vec<String>>,
}

#[async_trait]
impl Tabs for ChromeTabs {
    async fn open(&self) -> Result<Arc<dyn Surface>, SurfaceError> {
        let id = self
            .browser
            .new_target("about:blank", true)
            .await
            .map_err(err)?;
        self.opened.lock().await.push(id.clone());
        let s = ChromeSurface::attach(&self.browser, &id, false)
            .await
            .map_err(err)?;
        Ok(Arc::new(s))
    }
}

impl ChromeTabs {
    pub async fn close_all(&self) {
        for id in self.opened.lock().await.drain(..) {
            let _ = self.browser.close_target(&id).await;
        }
    }
}

// Keep document coordinates confined to the DOM hit test; mouse dispatch stays in viewport CSS pixels.
fn document_hit_point(x: f64, y: f64, metrics: &Value) -> Result<(i64, i64)> {
    let viewport = &metrics["cssVisualViewport"];
    let page_x = viewport["pageX"]
        .as_f64()
        .context("missing visual viewport pageX")?;
    let page_y = viewport["pageY"]
        .as_f64()
        .context("missing visual viewport pageY")?;
    Ok(((x + page_x).round() as i64, (y + page_y).round() as i64))
}

#[cfg(test)]
mod hit_test_tests {
    use super::*;

    #[test]
    fn hit_test_uses_document_css_offsets_without_device_scaling() {
        let metrics = json!({"cssVisualViewport": {"pageX": 20.25, "pageY": 2000.5, "scale": 2},
            "visualViewport": {"pageX": 40.5, "pageY": 4001}});
        assert_eq!(
            document_hit_point(100.4, 50.25, &metrics).unwrap(),
            (121, 2051)
        );
        assert_eq!(
            document_hit_point(
                10.0,
                20.0,
                &json!({"cssVisualViewport": {"pageX": 0, "pageY": 0}})
            )
            .unwrap(),
            (10, 20)
        );
    }

    #[test]
    fn missing_offsets_fail_instead_of_testing_the_wrong_point() {
        assert!(document_hit_point(10.0, 20.0, &json!({})).is_err());
    }

    #[tokio::test]
    #[ignore = "requires disposable stock Chromium at WEBJIT_CDP and network"]
    async fn delayed_content_is_read_through_guards() -> Result<()> {
        let browser = Browser::connect(&std::env::var("WEBJIT_CDP")?).await?;
        let target = browser.new_target("about:blank", true).await?;
        let result = async {
            let s = Arc::new(ChromeSurface::attach(&browser, &target, true).await?);
            s.navigate("data:text/html,<div role=progressbar aria-valuenow=50 style='width:100px;height:8px'>Chart</div><div role=progressbar style='opacity:0;width:100px;height:8px'></div>").await?;
            let start = std::time::Instant::now();
            anyhow::ensure!(s.settle().await?,"static charts and transparent indicators are not loading shells");
            anyhow::ensure!(start.elapsed() < std::time::Duration::from_secs(1),"static progress chart delayed settle");
            s.navigate("https://the-internet.herokuapp.com/dynamic_loading/2").await?;
            s.settle().await?;
            let out = webjit_program::Executor::new(s).run_python(
                "click('button Start')\nexpect_text('Hello World!')\ndone(read('heading Hello World!'))"
            ).await;
            anyhow::ensure!(out.status == webjit_program::Status::Done, "{}",out.reason);
            anyhow::ensure!(out.answer.contains("Hello World!"), "{}",out.answer);
            Ok(())
        }.await;
        browser.close_target(&target).await?;
        result
    }

    #[tokio::test]
    #[ignore = "requires disposable stock Chromium at WEBJIT_CDP and network"]
    async fn huge_page_brief_and_selected_subtree() -> Result<()> {
        let browser = Browser::connect(&std::env::var("WEBJIT_CDP")?).await?;
        let target = browser.new_target("about:blank", true).await?;
        let result = async {
            let s = Arc::new(ChromeSurface::attach(&browser, &target, false).await?);
            s.navigate("https://html.spec.whatwg.org/").await?;
            s.settle().await?;
            let start = std::time::Instant::now();
            let brief = s.brief(1200).await?;
            println!(
                "HTML spec brief: {:?}, {} bytes",
                start.elapsed(),
                brief.len()
            );
            anyhow::ensure!(brief.contains("HTML"), "missing document content");
            anyhow::ensure!(
                s.tree().await?.root.states.contains(&"partial".into()),
                "expected bounded tree"
            );
            anyhow::ensure!(
                s.tree()
                    .await?
                    .root
                    .walk()
                    .any(|n| n.role == "text" && !n.name.is_empty()),
                "overview must contain visible document text"
            );
            let refs = s.find_css("#syntax").await?;
            anyhow::ensure!(refs.len() == 1, "missing syntax heading");
            let tree = s.tree().await?;
            let index = tree.index();
            let node = index
                .get(&refs[0])
                .context("selected subtree absent from tree")?;
            anyhow::ensure!(node.text().contains("HTML syntax"), "{}", node.text());
            let out = webjit_program::Executor::new(s.clone())
                .run_python("nodes = find('#syntax', by='css')\ndone(read(nodes[0]))")
                .await;
            anyhow::ensure!(out.status == webjit_program::Status::Done, "{}", out.reason);
            anyhow::ensure!(out.answer.contains("HTML syntax"), "{}", out.answer);
            s.page.eval("{const n=document.createElement('div');n.id='webjit-subtree-test';n.innerHTML='<p>Scoped subtree text</p>';document.body.append(n)}").await?;
            let out = webjit_program::Executor::new(s)
                .run_python("nodes = find('#webjit-subtree-test', by='css')\ndone(read(nodes[0]))")
                .await;
            anyhow::ensure!(out.status == webjit_program::Status::Done,"{}",out.reason);
            anyhow::ensure!(out.answer.contains("Scoped subtree text"),"{}",out.answer);
            Ok(())
        }
        .await;
        browser.close_target(&target).await?;
        result
    }
}

#[cfg(test)]
mod observation_contract_tests {
    use super::*;
    #[tokio::test]
    #[ignore = "requires disposable stock Chromium at WEBJIT_CDP"]
    async fn inaccessible_frame_marks_document_but_not_accessible_subtree() -> Result<()> {
        let browser = Browser::connect(&std::env::var("WEBJIT_CDP")?).await?;
        let target = browser.new_target("about:blank", true).await?;
        let result = async {
            let surface = ChromeSurface::attach(&browser, &target, false).await?;
            surface.navigate("data:text/html,<main><p>Safe text</p><iframe sandbox srcdoc='<p>Restricted text</p>'></iframe></main>").await?;
            assert!(surface.settle().await?);
            let tree = surface.tree().await?;
            assert_eq!(webjit_lift::completeness(&tree, None)["reason"], "cross-origin");
            let main = surface.find_css("main").await?[0];
            let error = surface.read_tree(Some(Target { r#ref: Some(main), ..Default::default() })).await.unwrap_err();
            assert!(error.to_string().contains("reason=cross-origin"), "{error}");
            let paragraph = surface.find_css("main > p").await?[0];
            let tree = surface.read_tree(Some(Target { r#ref: Some(paragraph), ..Default::default() })).await?;
            assert_eq!(webjit_lift::completeness(&tree, None)["complete"], true);
            assert!(tree.root.prose().contains("Safe text"));
            Ok::<_, anyhow::Error>(())
        }.await;
        browser.close_target(&target).await?;
        result
    }

    #[tokio::test]
    #[ignore = "requires disposable stock Chromium at WEBJIT_CDP"]
    async fn css_batches_preserve_selector_order_and_cache_rejects_mutation() -> Result<()> {
        let browser = Browser::connect(&std::env::var("WEBJIT_CDP")?).await?;
        let target = browser.new_target("about:blank", true).await?;
        let result = async {
            let surface = ChromeSurface::attach(&browser, &target, false).await?;
            let buttons = (0..80)
                .map(|i| format!("<button>Button {i}</button>"))
                .collect::<String>();
            surface
                .navigate(&format!("data:text/html,<main>{buttons}</main>"))
                .await?;
            let tree = surface.tree().await?;
            let refs = surface.find_css("button").await?;
            assert_eq!(refs.len(), 80);
            let index = tree.index();
            for (i, r) in refs.iter().enumerate() {
                assert_eq!(index[r].name, format!("Button {i}"));
            }
            surface
                .page
                .eval("document.querySelector('button').textContent='Changed'")
                .await?;
            let tree = surface.tree().await?;
            assert!(tree
                .root
                .walk()
                .any(|n| n.role == "button" && n.name == "Changed"));
            surface.trim_ref_memory(8).await;
            Ok(())
        }
        .await;
        browser.close_target(&target).await?;
        result
    }
}

#[cfg(test)]
mod body_cache_tests {
    use super::*;
    #[test]
    fn ref_history_bounds_bytes_and_keeps_current_identities_first() {
        let mut memory: std::collections::HashMap<Ref, (String, String)> = (0..500)
            .map(|id| (id, ("button".into(), "x".repeat(2048))))
            .collect();
        memory.insert(999, ("button".into(), "x".repeat(100000)));
        bound_ref_memory(&mut memory, &std::collections::HashSet::from([1]), 2048);
        assert!(memory.contains_key(&1));
        assert!(!memory.contains_key(&999));
        assert!(
            memory
                .values()
                .map(|(r, n)| r.len() + n.len())
                .sum::<usize>()
                <= 256 * 1024
        );
    }
    #[test]
    fn decoded_bodies_are_reused_without_stale_values_and_eviction_is_bounded() {
        let mut cache = BodyCache::default();
        let row = json!({"mime":"application/json","body":"{\"price\":17}"});
        for _ in 0..4 {
            assert_eq!(cache.with(&row, |body| body["price"].clone()), 17);
        }
        assert_eq!(cache.entries.len(), 1);
        let row = json!({"mime":"text/plain","body":"{\"price\":17}"});
        assert!(cache.with(&row, Value::is_string));
        for n in 0..100 {
            let row = json!({"mime":"application/json","body":format!("{{\"price\":{n}}}")});
            assert_eq!(cache.with(&row, |body| body["price"].clone()), n);
        }
        assert!(cache.entries.len() <= 64 && cache.bytes <= 32 * 1024 * 1024);
    }
}
