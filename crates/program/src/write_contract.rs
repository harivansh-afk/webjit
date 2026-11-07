//! Recorded write effects live inside capability proof metadata; values are never answer evidence.
use super::*;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, HashSet};

/// Runtime evidence revision, independent of the registry disk format.
/// Entries without it predate JavaScript/alias effect classification.
pub const RUNTIME_KEY: &str = "__webjit_runtime_contract:4";
pub fn replay_eligible(proof: &BTreeMap<String, String>) -> bool {
    proof.get(RUNTIME_KEY).is_some_and(|kind| kind == "guard")
}
pub const KEY: &str = "__webjit_write_contracts:";
#[derive(Default)]
pub(super) struct Writes {
    // None collects first-run effects. Some installs a stored replay contract,
    // including an empty legacy contract. Navigation policy is independent.
    pub expected: Option<Vec<Value>>,
    pub reports: Vec<Value>,
    pub seen: HashSet<String>,
    pub failed: Option<String>,
    pub attempted: bool,
}
pub(super) fn digest(value: &Value) -> String {
    format!("{:x}", Sha256::digest(value.to_string().as_bytes()))
}
pub(super) fn shape(value: &Value, budget: &budget::HostBudget) -> Result<Value, String> {
    // Charge each intermediate before serializing it. Nested arrays encode child
    // shapes as strings, so even a small response can expand substantially here.
    Ok(match value {
        Value::Object(object) => Value::Object(
            object
                .iter()
                .map(|(key, value)| {
                    budget.charge(key.len().saturating_mul(8).saturating_add(64))?;
                    Ok((key.clone(), shape(value, budget)?))
                })
                .collect::<Result<_, String>>()?,
        ),
        Value::Array(array) => {
            let mut shapes = std::collections::BTreeSet::new();
            for value in array {
                let child = shape(value, budget)?;
                budget.json(&child)?;
                shapes.insert(child.to_string());
            }
            json!({"array":shapes})
        }
        Value::Null => json!("null"),
        Value::Bool(_) => json!("boolean"),
        Value::Number(_) => json!("number"),
        Value::String(_) => json!("string"),
    })
}
/// Hash the borrowed document directly: no recursively cloned JSON tree.
pub(super) fn node_digest(node: &webjit_core::Node) -> String {
    fn field(hash: &mut Sha256, value: Option<&str>) {
        hash.update([u8::from(value.is_some())]);
        if let Some(value) = value {
            hash.update((value.len() as u64).to_le_bytes());
            hash.update(value.as_bytes());
        }
    }
    fn visit(hash: &mut Sha256, node: &webjit_core::Node) {
        field(hash, Some(&node.role));
        field(hash, Some(&node.name));
        field(hash, node.value.as_deref());
        field(hash, node.href.as_deref());
        hash.update((node.children.len() as u64).to_le_bytes());
        for child in &node.children {
            visit(hash, child);
        }
    }
    let mut hash = Sha256::new();
    visit(&mut hash, node);
    format!("{:x}", hash.finalize())
}
pub(super) fn node_value(node: &webjit_core::Node) -> Value {
    json!({"role":node.role,"name":node.name,"value":node.value,"href":node.href,
        "children":node.children.iter().map(node_value).collect::<Vec<_>>()})
}
impl Executor {
    /// Set even for an empty proof: legacy writes without a contract fail before dispatch.
    pub fn with_write_contracts(mut self, proof: &BTreeMap<String, String>) -> Self {
        self.writes.expected = Some(Vec::new());
        for key in proof.keys().filter_map(|k| k.strip_prefix(KEY)) {
            match serde_json::from_str(key) {
                Ok(contracts) => self.writes.expected = Some(contracts),
                Err(_) => {
                    self.writes.failed =
                        Some("invalid stored write contract; repair the program".into())
                }
            }
        }
        self
    }
    pub fn write_attempted(&self) -> bool {
        self.writes.attempted
    }
    /// A rejected stored contract must return to the caller, not fall through
    /// to a fresh execution of the same program without that contract.
    pub fn write_contract_failed(&self) -> bool {
        self.writes.expected.as_ref().is_some_and(|expected| {
            self.writes.failed.is_some() || expected.len() != self.writes.reports.len()
        })
    }
    pub(super) fn before_write(&mut self, identity: Value, again: bool) -> Result<Value, String> {
        let key = digest(&identity);
        let replay = self.writes.expected.is_some();
        let failure = if let Some(reason) = &self.writes.failed {
            Some(reason.clone())
        } else if replay
            && self
                .writes
                .expected
                .as_ref()
                .and_then(|v| v.get(self.writes.reports.len()))
                .is_none_or(|c| c["identity"] != identity || c["effect"].is_null())
        {
            Some("write contract missing or target changed; inspect the live page and repair the program".into())
        } else if self.writes.seen.contains(&key) && (replay || !again) {
            Some("identical write already attempted in this program run; inspect its effect before continuing".into())
        } else {
            None
        };
        if let Some(reason) = failure {
            self.failure = Some(RuntimeFailure {
                class: FailureClass::Contract,
                phase: self.dispatch_phase,
                message: reason.clone(),
            });
            self.writes.failed = Some(reason.clone());
            return Err(reason);
        }
        self.writes.seen.insert(key.clone());
        self.writes.attempted = true;
        self.writes.failed = Some(
            "write did not complete its effect check; inspect the live page before continuing"
                .into(),
        );
        Ok(identity)
    }
    pub(super) fn after_write(&mut self, identity: Value, effect: Value) -> Result<(), String> {
        let report = json!({"identity":identity,"effect":effect});
        let checked = self.writes.expected.is_some();
        let matches = self
            .writes
            .expected
            .as_ref()
            .is_none_or(|v| v.get(self.writes.reports.len()) == Some(&report));
        self.writes.reports.push(report.clone());
        self.action_outcomes.push(json!({"kind":"write_contract","outcome":if matches {"effect"} else {"failed"},"checked":checked,"report":report}));
        if (checked && effect.is_null()) || !matches {
            let reason = "post-write effect contract failed after dispatch; do not repeat the write; inspect the live page and recorded effect".to_owned();
            self.failure = Some(RuntimeFailure {
                class: FailureClass::Contract,
                phase: self.dispatch_phase,
                message: reason.clone(),
            });
            self.writes.failed = Some(reason.clone());
            return Err(reason);
        }
        self.writes.failed = None;
        Ok(())
    }
    pub(super) fn finish_writes(&mut self) -> Result<(), String> {
        if let Some(reason) = &self.writes.failed {
            return Err(reason.clone());
        }
        if self
            .writes
            .expected
            .as_ref()
            .is_some_and(|v| v.len() != self.writes.reports.len())
        {
            return Err("stored write contract was not executed; inspect the live page and repair the program".into());
        }
        if self.writes.reports.iter().any(|r| r["effect"].is_null()) {
            self.proof_summary = None;
        }
        if let Some(proof) = &mut self.proof_summary {
            proof.insert(RUNTIME_KEY.into(), "guard".into());
        }
        if !self.writes.reports.is_empty() {
            if let Some(proof) = &mut self.proof_summary {
                proof.insert(
                    format!("{KEY}{}", json!(self.writes.reports)),
                    "guard".into(),
                );
            }
        }
        Ok(())
    }
}

/// Keep Python assertion semantics while making a caught failed guard sticky on replay.
pub(super) fn instrument_assertions(source: &str, module: &ruff_python_ast::ModModule) -> String {
    use ruff_python_ast::{
        self as ast,
        visitor::{walk_stmt, Visitor},
    };
    use ruff_text_size::Ranged;
    struct Assertions(Vec<std::ops::Range<usize>>);
    impl<'a> Visitor<'a> for Assertions {
        fn visit_stmt(&mut self, stmt: &'a ast::Stmt) {
            if let ast::Stmt::Assert(assertion) = stmt {
                self.0.push(assertion.test.range().into());
            }
            walk_stmt(self, stmt);
        }
    }
    let mut assertions = Assertions(vec![]);
    assertions.visit_body(&module.body);
    assertions.0.sort_by_key(|range| range.start);
    let mut code = source.to_owned();
    for range in assertions.0.into_iter().rev() {
        code.replace_range(
            range.clone(),
            &format!("_write_guard(bool({}))", &source[range]),
        );
    }
    code
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn response_shape_expansion_is_bounded_before_serialization() {
        let mut value = json!(1);
        for _ in 0..80 {
            value = json!([value]);
        }
        let budget = budget::HostBudget::default();
        assert!(shape(&value, &budget).unwrap_err().contains("host_budget"));
    }
}
