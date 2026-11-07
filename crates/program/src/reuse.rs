//! Stored sub-programs share the current executor and tab, with an isolated Python heap.
use super::*;
use monty_types::{CallArgs, MontyObject};
use std::collections::BTreeMap;

pub struct ReuseProgram {
    pub proof: BTreeMap<String, String>,
    pub source: String,
    pub site: String,
}

/// Supplied by the host, keeping program execution independent of registry storage.
pub trait ReuseRegistry: Send + Sync {
    fn resolve(&self, id: &str, args: &BTreeMap<String, String>) -> Result<ReuseProgram, String>;
    fn record(&self, id: &str, success: bool);
}

#[derive(Default)]
pub(super) struct ReuseState {
    registry: Option<Arc<dyn ReuseRegistry>>,
    pub(super) depth: usize,
}

impl Executor {
    pub fn with_reuse(mut self, registry: Arc<dyn ReuseRegistry>) -> Self {
        self.reuse.registry = Some(registry);
        self
    }

    pub(super) async fn reuse_host(&mut self, args: &CallArgs) -> Result<MontyObject, String> {
        if args.args().len() > 1 || (args.arg(0).is_some() && args.kwarg("id").is_some()) {
            return Err("TypeError: reuse takes one id and keyword slot arguments".into());
        }
        let id = args
            .arg(0)
            .or_else(|| args.kwarg("id"))
            .and_then(|v| v.as_str().map(str::to_owned))
            .ok_or("TypeError: reuse id must be a string")?;
        let mut slots = BTreeMap::new();
        for (key, value) in args.kwargs() {
            let key = key
                .as_str()
                .ok_or("TypeError: slot names must be strings")?;
            if key == "id" {
                continue;
            }
            slots.insert(
                key.to_string(),
                value
                    .as_str()
                    .ok_or("TypeError: slot values must be strings")?
                    .to_string(),
            );
        }
        let registry = self
            .reuse
            .registry
            .clone()
            .ok_or("reuse is unavailable; configure the host registry")?;
        if self.reuse.depth >= 8 {
            return Err("reuse nesting exceeds eight calls; use a non-recursive program".into());
        }
        let bound = registry.resolve(&id, &slots)?;
        if !write_contract::replay_eligible(&bound.proof) {
            self.writes.failed = Some("stored program predates runtime write classification; inspect and run a new program".into());
            return Err(self.writes.failed.clone().unwrap());
        }
        let current = self.surface.url().await.map_err(surface_error)?;
        let host = url::Url::parse(&current).ok().and_then(|u| {
            u.host_str()
                .map(|h| h.trim_start_matches("www.").to_lowercase())
        });
        if host.as_deref() != Some(&bound.site) {
            return Err(format!(
                "reuse belongs to {}; navigate there first or edit a new variant",
                bound.site
            ));
        }
        let mut action_outcomes = std::mem::take(&mut self.action_outcomes);
        let mut evidence_log = std::mem::take(&mut self.evidence_log);
        let evidence = std::mem::take(&mut self.evidence);
        let guards = std::mem::take(&mut self.guards);
        let proof = self.proof_summary.take();
        let unverified = std::mem::take(&mut self.unverified);
        let navigation = self.first_navigation.take();
        let responses = std::mem::take(&mut self.sdk_responses);
        let repaired_targets = std::mem::take(&mut self.repaired_targets);
        let call_position = self.call_position;
        self.tree = None;
        let parent_expected = self.writes.expected.take();
        let parent_reports = std::mem::take(&mut self.writes.reports);
        self.writes.expected = Some(
            bound
                .proof
                .keys()
                .find_map(|k| k.strip_prefix(write_contract::KEY))
                .and_then(|v| serde_json::from_str(v).ok())
                .unwrap_or_default(),
        );
        self.reuse.depth += 1;
        let outcome = Box::pin(self.run_python(&bound.source)).await;
        self.reuse.depth -= 1;
        action_outcomes.append(&mut self.action_outcomes);
        self.action_outcomes = action_outcomes;
        evidence_log.append(&mut self.evidence_log);
        self.evidence_log = evidence_log;
        self.writes.expected = parent_expected;
        self.writes.reports = parent_reports;
        // run_python drains effects: restore them so callers cannot retry after a sub-action.
        self.effects.extend(outcome.effects);
        let accepted = outcome.status == Status::Done && self.proof_summary.is_some();
        let failure = if outcome.reason.is_empty() {
            format!("unverified: {}", self.unverified.join(", "))
        } else {
            outcome.reason
        };
        registry.record(&id, accepted);
        self.evidence.extend(evidence);
        self.guards.extend(guards);
        self.proof_summary = proof;
        self.unverified = unverified;
        self.first_navigation = navigation.or_else(|| self.first_navigation.take());
        self.sdk_responses.extend(responses);
        self.repaired_targets = repaired_targets;
        self.call_position = call_position;
        if !accepted {
            return Err(format!("reuse {id} failed grounding or execution: {failure}; inspect the page and repair the program"));
        }
        Ok(MontyObject::string(outcome.answer))
    }
}
