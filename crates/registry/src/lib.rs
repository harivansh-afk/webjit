//! Compiled programs: a goal that succeeded once replays with zero model calls.
//!
//! A successful run compiles into a [`Capability`]: the program text with the goal's literal
//! arguments replaced by `{slots}`, a goal template that matches the same request with new
//! arguments, and the site it belongs to. Lookup binds the template's groups to the slots and
//! yields a concrete program for the executor. Any deopt on replay falls through to the model,
//! which recompiles. Guards in the program fail closed, so a changed site never acts blindly.

use std::collections::BTreeMap;
use std::path::PathBuf;

use anyhow::{Context, Result};
use regex::Regex;
use serde::{Deserialize, Serialize};
pub use webjit_program::WriteKind;

/// Bump whenever replay eligibility or evidence validation becomes stricter.
pub const CONTRACT_VERSION: u32 = 4;
/// Disk structure and proof semantics evolve independently of replay policy.
pub const SCHEMA_VERSION: u32 = 1;
pub const EVIDENCE_VERSION: u32 = 1;
pub type ProofSummary = BTreeMap<String, String>;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Capability {
    #[serde(default)]
    pub schema_version: u32,
    #[serde(default)]
    pub evidence_version: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub platform: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub base: Option<String>,
    #[serde(default = "default_language")]
    pub language: String,
    #[serde(default)]
    pub contract_version: u32,
    #[serde(default)]
    pub proof_summary: Option<ProofSummary>,
    /// Missing metadata predates write classification and must fail closed.
    #[serde(default = "legacy_writes")]
    pub writes: Vec<WriteKind>,
    pub site: String,
    /// Goal with `{p1}`, `{p2}` slots; matched case-insensitively, whitespace-insensitively.
    pub goal_template: String,
    /// Program text with the same slots.
    pub program: String,
    pub params: BTreeMap<String, String>,
    pub created: String,
    #[serde(default)]
    pub ok: u32,
    #[serde(default)]
    pub fail: u32,
}

impl Capability {
    pub fn search_sites(&self) -> Vec<&str> {
        self.proof_summary
            .iter()
            .flat_map(|p| p.keys())
            .filter_map(|key| key.strip_prefix("__webjit_search:"))
            .collect()
    }
    pub fn write_label(&self) -> String {
        self.writes
            .iter()
            .map(|kind| kind.as_str())
            .collect::<Vec<_>>()
            .join(", ")
    }

    pub fn check_write_reuse(&self, task: Option<&str>, confirm_writes: bool) -> Result<()> {
        anyhow::ensure!(
            task.is_some_and(|t| !t.trim().is_empty()),
            "reuse requires a task; pass the user's new request"
        );
        anyhow::ensure!(self.writes.is_empty() || confirm_writes,
            "saved program [writes: {}] requires confirm_writes=True; obtain user authorization before reusing it", self.write_label());
        Ok(())
    }
    pub fn replay_eligible(&self) -> bool {
        self.schema_version == SCHEMA_VERSION
            && self.evidence_version == EVIDENCE_VERSION
            && self.contract_version == CONTRACT_VERSION
            && self.language == "py"
            && self.proof_summary.as_ref().is_some_and(valid_proof)
    }
}

fn legacy_writes() -> Vec<WriteKind> {
    vec![WriteKind::Unknown]
}

fn valid_proof(proof: &ProofSummary) -> bool {
    !proof.is_empty()
        && proof.iter().all(|(label, kind)| {
            !label.trim().is_empty() && matches!(kind.as_str(), "read" | "guard")
        })
}

#[derive(Clone, Debug)]
pub struct Bound {
    pub capability: Capability,
    pub args: BTreeMap<String, String>,
    pub program: String,
    pub path: PathBuf,
}

fn default_language() -> String {
    "legacy".into()
}

#[derive(Clone)]
pub struct Registry {
    pub root: PathBuf,
}

/// Host of the first URL in a goal, without a leading `www.`.
pub fn site_of(goal: &str) -> Option<String> {
    webjit_core::url::site_key(goal_url(goal)?).ok()
}

fn goal_url(goal: &str) -> Option<&str> {
    goal.split_whitespace().find(|word| {
        word.get(..7)
            .is_some_and(|prefix| prefix.eq_ignore_ascii_case("http://"))
            || word
                .get(..8)
                .is_some_and(|prefix| prefix.eq_ignore_ascii_case("https://"))
    })
}

/// First literal navigate URL, parsed as Python rather than scanning quoted source.
pub fn first_navigation_url(source: &str) -> Option<String> {
    use ruff_python_ast::{
        self as ast,
        visitor::{walk_expr, Visitor},
    };
    struct Navigation(Option<String>);
    impl<'a> Visitor<'a> for Navigation {
        fn visit_expr(&mut self, expr: &'a ast::Expr) {
            if self.0.is_some() {
                return;
            }
            if let ast::Expr::Call(call) = expr {
                if matches!(call.func.as_ref(), ast::Expr::Name(n) if n.id.as_str() == "navigate") {
                    if let Some(ast::Expr::StringLiteral(s)) =
                        call.arguments.args.first().or_else(|| {
                            call.arguments
                                .keywords
                                .iter()
                                .find(|k| k.arg.as_ref().is_some_and(|a| a.as_str() == "url"))
                                .map(|k| &k.value)
                        })
                    {
                        self.0 = Some(s.value.to_str().to_owned());
                    }
                }
            }
            walk_expr(self, expr);
        }
    }
    let parsed = ruff_python_parser::parse_module(source).ok()?;
    let mut nav = Navigation(None);
    nav.visit_body(&parsed.syntax().body);
    nav.0
}

fn normalize(s: &str) -> String {
    s.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}

/// Whitespace-collapsed but case-preserving, so bound arguments keep the user's casing.
fn squash(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Literals the model typed (fill/select values, navigate query values) that also appear in
/// the goal become parameters. Returns (template goal, template program, params).
pub fn parameterize(goal: &str, program: &str) -> (String, String, BTreeMap<String, String>) {
    parameterize_python(goal, program)
}

fn template_regex(template: &str) -> Result<Regex> {
    let template = squash(template);
    let mut pat = String::from("^");
    let slot = Regex::new(r"\{p\d+\}").unwrap();
    let mut last = 0;
    for m in slot.find_iter(&template) {
        pat.push_str(&regex::escape(&template[last..m.start()]));
        let name = &template[m.start() + 1..m.end() - 1];
        pat.push_str(&format!("(?P<{name}>.+?)"));
        last = m.end();
    }
    pat.push_str(&regex::escape(&template[last..]));
    pat.push('$');
    Regex::new(&format!("(?is){pat}")).context("template regex")
}

impl Registry {
    pub fn default_root() -> PathBuf {
        webjit_core::data_dir().join("registry")
    }

    pub fn open(root: PathBuf) -> Self {
        Self { root }
    }

    /// Compatibility wrapper. Checked callers can use `list_checked` and `status`.
    pub fn list(&self, site: Option<&str>) -> Vec<(PathBuf, Capability)> {
        match self.snapshot(site) {
            Ok(snapshot) => {
                for d in &snapshot.status.diagnostics {
                    eprintln!("registry {}: {}", d.path.display(), d.message);
                }
                snapshot
                    .entries
                    .iter()
                    .map(|e| (e.path.clone(), e.cap.clone()))
                    .collect()
            }
            Err(e) => {
                eprintln!("registry: {e:#}");
                Vec::new()
            }
        }
    }

    /// Find a stored program whose goal template matches this goal; bind its arguments.
    pub fn find(&self, goal: &str) -> Option<Bound> {
        match self.find_checked(goal) {
            Ok(found) => found,
            Err(e) => {
                eprintln!("registry: {e:#}");
                None
            }
        }
    }

    pub fn find_checked(&self, goal: &str) -> Result<Option<Bound>> {
        let Some(site) = site_of(goal) else {
            return Ok(None);
        };
        let snapshot = self.snapshot(Some(&site))?;
        for d in &snapshot.status.diagnostics {
            eprintln!("registry {}: {}", d.path.display(), d.message);
        }
        let goal_n = squash(goal);
        let mut best: Option<Bound> = None;
        for entry in &snapshot.entries {
            let cap = &entry.cap;
            if !cap.replay_eligible() || cap.fail > cap.ok.saturating_add(2) {
                continue;
            }
            let Some(re) = &entry.template else {
                continue;
            };
            let Some(m) = re.captures(&goal_n) else {
                continue;
            };
            let mut args = BTreeMap::new();

            for name in re.capture_names().flatten() {
                let v = m
                    .name(name)
                    .map(|x| x.as_str().trim().to_string())
                    .unwrap_or_default();
                args.insert(name.to_string(), v);
            }

            let mut values = cap.params.clone();
            values.extend(args.clone());
            let program = rewrite_python_strings(&cap.program, |value| {
                values
                    .iter()
                    .find(|(name, _)| value == format!("{{{name}}}"))
                    .map(|(_, value)| value.clone())
                    .unwrap_or_else(|| value.to_string())
            });
            let cand = Bound {
                capability: nearest::bind_capability(cap, &values)?,
                args: values,
                program,
                path: entry.path.clone(),
            };
            let better = best
                .as_ref()
                .map(|b| cand.capability.goal_template.len() > b.capability.goal_template.len())
                .unwrap_or(true);
            if better {
                best = Some(cand);
            }
        }
        Ok(best)
    }

    /// Store a successful (goal, program) pair as a capability. Returns its path.
    pub fn store(&self, goal: &str, program: &str, proof: &ProofSummary) -> Result<PathBuf> {
        self.store_linked(goal, program, proof, &[], None)
    }

    /// Store a new, independently grounded variant and retain its ancestry.
    pub fn store_linked(
        &self,
        goal: &str,
        program: &str,
        proof: &ProofSummary,
        reports: &[serde_json::Value],
        base: Option<&str>,
    ) -> Result<PathBuf> {
        let input_bytes = proof.iter().fold(
            goal.len()
                .saturating_add(program.len())
                .saturating_add(base.map_or(0, str::len)),
            |total, (label, kind)| total.saturating_add(label.len()).saturating_add(kind.len()),
        );
        anyhow::ensure!(
            input_bytes <= MAX_ENTRY_BYTES as usize,
            "task/program/proof exceeds {MAX_ENTRY_BYTES} bytes; shorten it and retry"
        );
        if let Some(id) = base {
            self.bind(id, &BTreeMap::new())?;
        }
        let language = "py";
        anyhow::ensure!(
            valid_proof(proof),
            "registry requires evidence-checked Python proof"
        );
        let task_url = goal_url(goal)
            .context("goal has no URL; include an absolute HTTP(S) URL in the task")?;
        let site = webjit_core::url::site_key(task_url)?;
        let (goal_t, prog_t, params) = parameterize(goal, program);
        // Serialize global retention, then the site's read-modify-write transaction.
        let _root = self.mutation_lock()?;
        let dir = self.prepare_site(&site)?;
        let site_lock = disk::lock(&dir.join(".lock"))?;
        let slug: String = normalize(&goal_t)
            .chars()
            .take(96)
            .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
            .collect::<String>()
            .split('-')
            .filter(|s| !s.is_empty())
            .take(10)
            .collect::<Vec<_>>()
            .join("-");
        let hash = {
            use std::hash::{Hash, Hasher};
            let mut h = std::collections::hash_map::DefaultHasher::new();
            normalize(&goal_t).hash(&mut h);
            language.hash(&mut h);
            if let Some(base) = base {
                base.hash(&mut h);
                program.hash(&mut h);
            }
            format!("{:08x}", h.finish() as u32)
        };
        let path = dir.join(format!("{slug}-{hash}.json"));
        let existing: Option<Capability> = disk::load_capability(&path)?;
        if let Some(cap) = &existing {
            anyhow::ensure!(
                cap.schema_version <= SCHEMA_VERSION && cap.evidence_version <= EVIDENCE_VERSION,
                "{} uses a future registry version; upgrade webjit or move the entry aside",
                path.display()
            );
            anyhow::ensure!(
                cap.site == site,
                "{} has a mismatched site; inspect it and move it aside",
                path.display()
            );
        }
        let cap = Capability {
            schema_version: SCHEMA_VERSION,
            evidence_version: EVIDENCE_VERSION,
            platform: Site::from_goal(goal).platform,
            base: base.map(str::to_owned),
            language: language.to_string(),
            contract_version: CONTRACT_VERSION,
            proof_summary: Some(proof.clone()),
            writes: webjit_program::write_kinds(program, reports),
            site,
            goal_template: goal_t,
            program: prog_t,
            params,
            created: chrono_now(),
            ok: existing
                .as_ref()
                .map(|c| c.ok)
                .unwrap_or(0)
                .saturating_add(1),
            fail: existing.as_ref().map(|c| c.fail).unwrap_or(0),
        };
        let bytes = serde_json::to_vec_pretty(&cap)?;
        anyhow::ensure!(
            bytes.len() as u64 <= MAX_ENTRY_BYTES,
            "capability exceeds {MAX_ENTRY_BYTES} bytes; shorten the task/program and retry"
        );
        webjit_core::storage::write_private_atomic(&path, &bytes)?;
        drop(site_lock);
        self.gc_locked(Limits::default(), Some(&path))?;
        Ok(path)
    }

    /// Compatibility wrapper reports failures to stderr; use `record_checked` to handle them.
    #[allow(clippy::ptr_arg)] // Preserve the original public wrapper signature.
    pub fn record(&self, path: &PathBuf, success: bool) {
        if let Err(e) = self.record_checked(path, success) {
            eprintln!("registry: {e:#}");
        }
    }

    /// Compatibility wrapper counts successful removals and reports deletion failures.
    pub fn clear(&self, site: Option<&str>) -> usize {
        let (removed, result) = self.clear_progress(site);
        if let Err(e) = result {
            eprintln!("registry clear removed {removed} entries before failing: {e:#}");
        }
        removed
    }
}

mod disk;
pub use disk::{Diagnostic, GcReport, Limits, Status, MAX_ENTRY_BYTES};
mod nearest;
pub use nearest::{brief_section, id as capability_id, Nearest, Site};

fn chrono_now() -> String {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    format!("unix:{secs}")
}

/// Parse real Python literals, so quote escapes and string contents cannot turn
/// bound goal arguments into executable source. Never substitute into f-strings.
fn rewrite_python_strings(source: &str, mut replace: impl FnMut(&str) -> String) -> String {
    use ruff_python_ast::{
        self as ast,
        visitor::{walk_expr, Visitor},
    };
    use ruff_text_size::Ranged;
    struct Literals(Vec<(std::ops::Range<usize>, String)>);
    impl<'a> Visitor<'a> for Literals {
        fn visit_expr(&mut self, expr: &'a ast::Expr) {
            if let ast::Expr::StringLiteral(s) = expr {
                self.0
                    .push((s.range().into(), s.value.to_str().to_string()));
            } else if !matches!(expr, ast::Expr::FString(_)) {
                walk_expr(self, expr);
            }
        }
    }
    let Ok(parsed) = ruff_python_parser::parse_module(source) else {
        return source.to_string();
    };
    let mut literals = Literals(Vec::new());
    literals.visit_body(&parsed.syntax().body);
    literals.0.sort_by_key(|(r, _)| r.start);
    let mut out = source.to_string();
    for (range, value) in literals.0.into_iter().rev() {
        let next = replace(&value);
        if next != value {
            out.replace_range(range, &serde_json::to_string(&next).unwrap());
        }
    }
    out
}

fn parameterize_python(goal: &str, program: &str) -> (String, String, BTreeMap<String, String>) {
    use ruff_python_ast::{
        self as ast,
        visitor::{walk_expr, Visitor},
    };
    // Only goal inputs become slots; requirement labels must not wildcard a task.
    struct Inputs(Vec<String>);
    impl<'a> Visitor<'a> for Inputs {
        fn visit_expr(&mut self, expr: &'a ast::Expr) {
            if let ast::Expr::Call(call) = expr {
                if let ast::Expr::Name(name) = call.func.as_ref() {
                    let input = match name.id.as_str() {
                        "fill" => Some((1, "text")),
                        "select" => Some((1, "value")),
                        "find" => Some((0, "query")),
                        _ => None,
                    };
                    if let Some((index, keyword)) = input {
                        if let Some(ast::Expr::StringLiteral(value)) =
                            call.arguments.args.get(index).or_else(|| {
                                call.arguments
                                    .keywords
                                    .iter()
                                    .find(|k| k.arg.as_ref().is_some_and(|a| a.as_str() == keyword))
                                    .map(|k| &k.value)
                            })
                        {
                            self.0.push(value.value.to_str().to_owned());
                        }
                    }
                }
                if let ast::Expr::Attribute(attr) = call.func.as_ref() {
                    if matches!(attr.value.as_ref(), ast::Expr::Name(name) if name.id.as_str() == "site")
                    {
                        for value in call
                            .arguments
                            .args
                            .iter()
                            .chain(call.arguments.keywords.iter().map(|k| &k.value))
                        {
                            if let ast::Expr::StringLiteral(value) = value {
                                self.0.push(value.value.to_str().to_owned());
                            }
                        }
                    }
                }
            }
            walk_expr(self, expr);
        }
    }
    let mut inputs = Inputs(Vec::new());
    if let Ok(parsed) = ruff_python_parser::parse_module(program) {
        inputs.visit_body(&parsed.syntax().body);
    }
    let mut literals = inputs.0;
    literals.sort_by_key(|s| std::cmp::Reverse(s.len()));
    literals.dedup();
    let mut goal_t = goal.to_string();
    let mut params = BTreeMap::new();
    for literal in literals {
        if literal.len() < 2 {
            continue;
        }
        let Ok(re) = Regex::new(&format!("(?i){}", regex::escape(&literal))) else {
            continue;
        };
        let Some(found) = re.find(&goal_t) else {
            continue;
        };
        let slot = format!("p{}", params.len() + 1);
        goal_t.replace_range(found.range(), &format!("{{{slot}}}"));
        params.insert(slot, literal);
    }
    let prog_t = rewrite_python_strings(program, |value| {
        params
            .iter()
            .find(|(_, literal)| literal.as_str() == value)
            .map(|(slot, _)| format!("{{{slot}}}"))
            .unwrap_or_else(|| value.to_string())
    });
    (goal_t, prog_t, params)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn writes_persist_and_legacy_requires_confirmation_until_restored() {
        let dir = std::env::temp_dir().join(format!("webjit-reg-writes-{}", std::process::id()));
        let reg = Registry::open(dir.clone());
        let goal = "Submit Hello at https://example.com/";
        let proof = BTreeMap::from([("submitted".into(), "read".into())]);
        let path = reg
            .store(goal, "fill('textbox', 'Hello', submit=True)", &proof)
            .unwrap();
        let cap = reg.find(goal).unwrap().capability;
        assert_eq!(cap.writes, vec![WriteKind::Fill, WriteKind::Submit]);
        assert_eq!(cap.write_label(), "fill, submit");
        assert!(cap
            .check_write_reuse(Some(goal), false)
            .unwrap_err()
            .to_string()
            .contains("[writes: fill, submit]"));
        assert!(cap.check_write_reuse(Some(goal), true).is_ok());
        for task in [None, Some(""), Some("  ")] {
            assert!(cap.check_write_reuse(task, true).is_err());
        }
        let mut legacy: serde_json::Value =
            serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
        legacy.as_object_mut().unwrap().remove("writes");
        std::fs::write(&path, serde_json::to_vec(&legacy).unwrap()).unwrap();
        let cap = reg.find(goal).unwrap().capability;
        assert_eq!(cap.writes, vec![WriteKind::Unknown]);
        assert!(cap.check_write_reuse(Some(goal), false).is_err());
        reg.store(goal, "done(read('main'))", &proof).unwrap();
        let cap = reg.find(goal).unwrap().capability;
        assert!(cap.writes.is_empty());
        assert!(cap.check_write_reuse(Some(goal), false).is_ok());
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn skips_and_prunes_legacy_or_missing_proofs_without_migration() {
        let dir = std::env::temp_dir().join(format!("webjit-reg-contract-{}", std::process::id()));
        let reg = Registry::open(dir.clone());
        let goal = "Read https://example.com title";
        let proof = BTreeMap::from([("title".into(), "read".into())]);
        let path = reg
            .store(goal, "t=read('heading')\ndone(t)", &proof)
            .unwrap();
        assert!(reg.find(goal).is_some());
        let original = std::fs::read_to_string(&path).unwrap();
        for field in ["contract_version", "proof_summary"] {
            let mut legacy: serde_json::Value = serde_json::from_str(&original).unwrap();
            legacy.as_object_mut().unwrap().remove(field);
            let bytes = serde_json::to_string(&legacy).unwrap();
            std::fs::write(&path, &bytes).unwrap();
            assert!(reg.find(goal).is_none());
            assert_eq!(std::fs::read_to_string(&path).unwrap(), bytes);
            assert_eq!(reg.prune(None).unwrap(), 1);
            assert!(!path.exists());
        }
        reg.store(goal, "program", &proof).unwrap();
        assert_eq!(reg.prune(None).unwrap(), 0);
        assert!(reg.store(goal, "program", &BTreeMap::new()).is_err());
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn parameterizes_fill_literals_that_appear_in_the_goal() {
        let goal = "Go to https://en.wikipedia.org and search for Rust programming language, report the first sentence.";
        let program = "fill('searchbox Search Wikipedia', 'Rust programming language', submit=True)\nexpect_url('**/wiki/*')\ns=read('main')\ndone(s)";
        let (g, p, params) = parameterize(goal, program);
        assert_eq!(params["p1"], "Rust programming language");
        assert!(g.contains("search for {p1},"), "{g}");
        assert!(p.contains("\"{p1}\", submit=True"), "{p}");
    }

    #[test]
    fn find_binds_new_arguments() {
        let dir = std::env::temp_dir().join(format!("webjit-reg-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let reg = Registry::open(dir.clone());
        let goal = "Go to https://en.wikipedia.org and search for Rust programming language, report the first sentence.";
        let program =
            "fill('searchbox Search Wikipedia', 'Rust programming language', submit=True)\ndone('ok')";
        reg.store(
            goal,
            program,
            &BTreeMap::from([("title".into(), "read".into())]),
        )
        .unwrap();
        let b = reg
            .find("Go to https://en.wikipedia.org and search for Zig programming language, report the first sentence.")
            .expect("match");
        assert_eq!(b.args["p1"], "Zig programming language");
        assert!(b
            .program
            .contains("\"Zig programming language\", submit=True"));
        assert!(reg
            .find("Go to https://en.wikipedia.org and list the main page sections")
            .is_none());
        assert!(reg.find("Go to https://example.com and search for Zig programming language, report the first sentence.").is_none());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn site_key() {
        assert_eq!(
            site_of("open https://www.GitHub.com/vercel-labs/x now").as_deref(),
            Some("github.com")
        );
        assert!(site_of("no url here").is_none());
        assert_eq!(
            site_of("open HTTPS://Example.COM now").as_deref(),
            Some("example.com")
        );
        assert_eq!(
            site_of("open https://user@safe.test").as_deref(),
            Some("safe.test")
        );
    }
    #[test]
    fn template_spacing_and_requirement_labels_are_not_goal_wildcards() {
        let regex = template_regex("{p1} {p2}").unwrap();
        let matched = regex.captures("first second").unwrap();
        assert_eq!(&matched["p1"], "first");
        assert_eq!(&matched["p2"], "second");
        let goal = "https://example.com report the information link";
        let (template, _, params) = parameterize(
            goal,
            "navigate('https://example.com')\ndone(read('link Learn more'))",
        );
        assert_eq!(template, goal);
        assert!(params.is_empty());
    }
}
