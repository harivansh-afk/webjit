//! A conservative allocation allowance shared by nested and parallel programs.
//! Charges are cumulative until the outer run ends, so caught exceptions cannot
//! release an allowance while evidence remains in vars, logs or parent frames.
use super::*;

pub const HOST_EVIDENCE_LIMIT: usize = 64 * 1024 * 1024;
/// Fetch bodies are data, not evidence: one program may hold this much response
/// data in total, and no single response may exceed half of it.
pub const FETCH_DATA_LIMIT: usize = 16 * 1024 * 1024;
/// Evidence keeps only this much of a fetch body; the body itself stays in the data store.
pub const FETCH_EXCERPT: usize = 2048;
pub(super) const REF_HISTORY_BYTES: usize = 1024 * 1024;
pub(super) const REF_LIMIT: usize = 4096;
const ERROR: &str = "incomplete completeness=incomplete reason=host_budget: host evidence exceeds its memory budget; read a smaller subtree or fewer records in a new program";

#[derive(Clone)]
pub(super) struct HostBudget(Arc<std::sync::Mutex<Allowance>>);
struct Allowance {
    used: usize,
    limit: usize,
    exhausted: bool,
}
impl Default for HostBudget {
    fn default() -> Self {
        Self::new(HOST_EVIDENCE_LIMIT)
    }
}
impl HostBudget {
    fn new(limit: usize) -> Self {
        Self(Arc::new(std::sync::Mutex::new(Allowance {
            used: 0,
            limit,
            exhausted: false,
        })))
    }
    pub(super) fn reset(&self) {
        let mut budget = self.0.lock().unwrap();
        budget.used = 0;
        budget.exhausted = false;
    }
    pub(super) fn charge(&self, bytes: usize) -> Result<(), String> {
        let mut budget = self.0.lock().unwrap();
        if budget.exhausted || bytes > budget.limit.saturating_sub(budget.used) {
            budget.exhausted = true;
            return Err(ERROR.into());
        }
        budget.used += bytes;
        Ok(())
    }
    pub(super) fn check(&self) -> Result<(), String> {
        self.charge(0)
    }
    pub(super) fn tree(&self, tree: &Tree) -> Result<(), String> {
        // Includes room for prose, JSON, Monty values, vars and grounding copies.
        let bytes = tree
            .root
            .walk()
            .fold(tree.url.len() + tree.title.len(), |total, n| {
                total
                    .saturating_add(std::mem::size_of_val(n))
                    .saturating_add(n.role.len())
                    .saturating_add(n.name.len())
                    .saturating_add(n.value.as_ref().map_or(0, String::len))
                    .saturating_add(n.href.as_ref().map_or(0, String::len))
                    .saturating_add(n.states.iter().map(|s| s.len() + 24).sum::<usize>())
            });
        self.charge(bytes.saturating_mul(8))
    }
    pub(super) fn json(&self, value: &serde_json::Value) -> Result<(), String> {
        self.charge(json_size(value).saturating_mul(8))
    }
}
impl Executor {
    /// Bound all host evidence independently of Monty's Python heap allowance.
    pub fn with_host_evidence_budget(mut self, bytes: usize) -> Self {
        self.host_budget = HostBudget::new(bytes);
        self
    }
    /// Bound fetch response data per program and per response.
    pub fn with_fetch_budget(mut self, total: usize, per_response: usize) -> Self {
        self.fetch_budget = FetchBudget::new(total, per_response);
        self
    }
}

/// Per-program allowance for fetch response data, separate from host evidence.
/// A rejected response is dropped, so nothing of it remains to account for.
#[derive(Clone)]
pub(super) struct FetchBudget(Arc<std::sync::Mutex<DataAllowance>>);
struct DataAllowance {
    used: usize,
    total: usize,
    per_response: usize,
}
impl Default for FetchBudget {
    /// `WEBJIT_FETCH_BUDGET_MB` sets the total; each response may use half of it.
    fn default() -> Self {
        let total = std::env::var("WEBJIT_FETCH_BUDGET_MB")
            .ok()
            .and_then(|v| v.trim().parse::<f64>().ok())
            .filter(|mb| mb.is_finite() && *mb > 0.)
            .map(|mb| (mb * 1024. * 1024.) as usize)
            .unwrap_or(FETCH_DATA_LIMIT);
        Self::new(total, total / 2)
    }
}
impl FetchBudget {
    pub(super) fn new(total: usize, per_response: usize) -> Self {
        Self(Arc::new(std::sync::Mutex::new(DataAllowance {
            used: 0,
            total,
            per_response,
        })))
    }
    pub(super) fn reset(&self) {
        self.0.lock().unwrap().used = 0;
    }
    pub(super) fn charge(&self, method: &str, url: &str, bytes: usize) -> Result<(), String> {
        let mut budget = self.0.lock().unwrap();
        let next = budget.used.saturating_add(bytes);
        let (over, limit) = if bytes > budget.per_response {
            (
                bytes,
                format!("{} per response", megabytes(budget.per_response)),
            )
        } else if next > budget.total {
            (next, megabytes(budget.total))
        } else {
            budget.used = next;
            return Ok(());
        };
        Err(format!(
            "fetch budget exceeded: {} over {limit} after {} {url} ({}); narrow the request or fetch in a new program",
            megabytes(over),
            method.to_uppercase(),
            megabytes(bytes)
        ))
    }
}
fn megabytes(bytes: usize) -> String {
    let mb = bytes as f64 / (1024. * 1024.);
    if mb.fract() == 0. {
        format!("{mb} MB")
    } else {
        format!("{mb:.1} MB")
    }
}

/// A fetch response held as program data: grounding reads it, evidence keeps an excerpt.
pub(crate) struct FetchBody {
    pub method: String,
    pub url: String,
    pub status: Option<u64>,
    pub bytes: u64,
    pub complete: bool,
    /// Body text first, so an evidence excerpt is its prefix; response metadata follows.
    pub text: String,
}
impl FetchBody {
    pub(super) fn excerpt(&self) -> &str {
        let mut end = self.text.len().min(FETCH_EXCERPT);
        while !self.text.is_char_boundary(end) {
            end -= 1;
        }
        &self.text[..end]
    }
}

pub(super) fn json_size(value: &serde_json::Value) -> usize {
    use serde_json::Value;
    64usize.saturating_add(match value {
        Value::String(s) => s.len().saturating_mul(6),
        Value::Array(a) => a.iter().fold(0usize, |n, v| n.saturating_add(json_size(v))),
        Value::Object(o) => o.iter().fold(0usize, |n, (k, v)| {
            n.saturating_add(k.len().saturating_mul(6))
                .saturating_add(json_size(v))
        }),
        _ => 0,
    })
}

/// Ref history survives runs, but never retains more than 4096 identities / 1 MiB.
pub(super) fn remember_refs<'a>(
    memory: &RefMemory,
    nodes: impl Iterator<Item = &'a webjit_core::Node>,
) {
    let mut memory = memory.lock().unwrap();
    let mut retained: usize = memory
        .values()
        .map(|(role, name)| role.len() + name.len() + 64)
        .sum();
    for node in nodes {
        let size = node
            .role
            .len()
            .saturating_add(node.name.len())
            .saturating_add(64);
        if size > REF_HISTORY_BYTES {
            continue;
        }
        if memory.len() >= REF_LIMIT || retained.saturating_add(size) > REF_HISTORY_BYTES {
            memory.clear();
            retained = 0;
        }
        if let Some((role, name)) =
            memory.insert(node.r#ref, (node.role.clone(), node.name.clone()))
        {
            retained = retained.saturating_sub(role.len() + name.len() + 64);
        }
        retained = retained.saturating_add(size);
    }
}
