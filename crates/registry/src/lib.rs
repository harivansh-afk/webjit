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

/// Bump whenever replay eligibility or evidence validation becomes stricter.
pub const CONTRACT_VERSION: u32 = 1;
pub type ProofSummary = BTreeMap<String, String>;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Capability {
    #[serde(default = "default_language")]
    pub language: String,
    #[serde(default)]
    pub contract_version: u32,
    #[serde(default)]
    pub proof_summary: Option<ProofSummary>,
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
    pub fn replay_eligible(&self) -> bool {
        self.contract_version == CONTRACT_VERSION
            && self.language == "dsl"
            && self.proof_summary.as_ref().is_some_and(valid_proof)
    }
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
    "dsl".into()
}

pub struct Registry {
    pub root: PathBuf,
}

/// Host of the first URL in a goal, without a leading `www.`.
pub fn site_of(goal: &str) -> Option<String> {
    let url = goal
        .split_whitespace()
        .find(|w| w.starts_with("http://") || w.starts_with("https://"))?;
    let host = url
        .split("//")
        .nth(1)?
        .split('/')
        .next()?
        .split(':')
        .next()?;
    Some(host.trim_start_matches("www.").to_lowercase())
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
    if ruff_python_parser::parse_module(program).is_ok() {
        return parameterize_python(goal, program);
    }
    let quoted = Regex::new(r#""((?:[^"\\]|\\.)+)""#).unwrap();
    let mut literals: Vec<String> = Vec::new();
    for line in program.lines() {
        let l = line.trim();
        if l.starts_with("fill ") || l.starts_with("select ") {
            if let Some((_, rhs)) = l.split_once('=') {
                if let Some(m) = quoted.captures(rhs) {
                    literals.push(m[1].to_string());
                }
            }
        }
    }
    // Longest first so a literal that contains another is replaced whole.
    literals.sort_by_key(|s| std::cmp::Reverse(s.len()));
    literals.dedup();
    let mut goal_t = goal.to_string();
    let mut prog_t = program.to_string();
    let mut params = BTreeMap::new();
    let mut n = 0;
    for lit in literals {
        if lit.len() < 2 {
            continue;
        }
        let goal_lower = goal_t.to_lowercase();
        let Some(pos) = goal_lower.find(&lit.to_lowercase()) else {
            continue;
        };
        n += 1;
        let slot = format!("{{p{n}}}");
        let actual = goal_t[pos..pos + lit.len()].to_string();
        goal_t = goal_t.replacen(&actual, &slot, 1);
        prog_t = prog_t.replace(&lit, &slot);
        // Guards often use just the head word of the argument ("Zig" from "Zig programming
        // language"): give it a sub-slot bound to the head word of the new argument.
        if let Some(head) = lit.split_whitespace().next() {
            if head.len() >= 3 && head != lit && prog_t.contains(head) {
                prog_t = prog_t.replace(head, &format!("{{p{n}.head}}"));
            }
        }
        params.insert(format!("p{n}"), lit);
    }
    (goal_t, prog_t, params)
}

fn template_regex(template: &str) -> Result<Regex> {
    let mut pat = String::from("^");
    let slot = Regex::new(r"\{p\d+\}").unwrap();
    let mut last = 0;
    for m in slot.find_iter(template) {
        pat.push_str(&regex::escape(&squash(&template[last..m.start()])));
        let name = &template[m.start() + 1..m.end() - 1];
        pat.push_str(&format!("(?P<{name}>.+?)"));
        last = m.end();
    }
    pat.push_str(&regex::escape(&squash(&template[last..])));
    pat.push('$');
    Regex::new(&format!("(?is){pat}")).context("template regex")
}

impl Registry {
    pub fn default_root() -> PathBuf {
        if let Ok(d) = std::env::var("WEBJIT_REGISTRY") {
            return PathBuf::from(d);
        }
        directories::ProjectDirs::from("sh", "harivan", "webjit")
            .map(|p| p.data_dir().join("registry"))
            .unwrap_or_else(|| PathBuf::from(".webjit-registry"))
    }

    pub fn open(root: PathBuf) -> Self {
        Self { root }
    }

    fn site_dir(&self, site: &str) -> PathBuf {
        self.root.join(site.replace(['/', ':'], "_"))
    }

    pub fn list(&self, site: Option<&str>) -> Vec<(PathBuf, Capability)> {
        let mut out = Vec::new();
        let dirs: Vec<PathBuf> = match site {
            Some(s) => vec![self.site_dir(s)],
            None => std::fs::read_dir(&self.root)
                .map(|r| {
                    r.filter_map(|e| e.ok())
                        .map(|e| e.path())
                        .filter(|p| p.is_dir())
                        .collect()
                })
                .unwrap_or_default(),
        };
        for d in dirs {
            if let Ok(entries) = std::fs::read_dir(&d) {
                for e in entries.filter_map(|e| e.ok()) {
                    let p = e.path();
                    if p.extension().map(|x| x == "json").unwrap_or(false) {
                        if let Ok(s) = std::fs::read_to_string(&p) {
                            if let Ok(c) = serde_json::from_str::<Capability>(&s) {
                                out.push((p, c));
                            }
                        }
                    }
                }
            }
        }
        out
    }

    /// Find a stored program whose goal template matches this goal; bind its arguments.
    pub fn find(&self, goal: &str) -> Option<Bound> {
        let site = site_of(goal)?;
        let goal_n = squash(goal);
        let mut best: Option<Bound> = None;
        for (path, cap) in self.list(Some(&site)) {
            if !cap.replay_eligible() || cap.fail > cap.ok + 2 {
                continue;
            }
            let Ok(re) = template_regex(&cap.goal_template) else {
                continue;
            };
            let Some(m) = re.captures(&goal_n) else {
                continue;
            };
            let mut args = BTreeMap::new();
            let mut program = cap.program.clone();
            for name in re.capture_names().flatten() {
                let v = m
                    .name(name)
                    .map(|x| x.as_str().trim().to_string())
                    .unwrap_or_default();
                let head = v.split_whitespace().next().unwrap_or_default().to_string();
                if cap.language != "py" {
                    program = program.replace(&format!("{{{name}.head}}"), &head);
                    program = program.replace(&format!("{{{name}}}"), &v);
                }
                args.insert(name.to_string(), v);
            }
            if cap.language == "py" {
                program = rewrite_python_strings(&program, |value| {
                    let mut value = value.to_string();
                    for (name, v) in &args {
                        value = value.replace(&format!("{{{name}}}"), v);
                    }
                    value
                });
            }
            let cand = Bound {
                capability: cap,
                args,
                program,
                path,
            };
            let better = best
                .as_ref()
                .map(|b| cand.capability.goal_template.len() > b.capability.goal_template.len())
                .unwrap_or(true);
            if better {
                best = Some(cand);
            }
        }
        best
    }

    /// Store a successful (goal, program) pair as a capability. Returns its path.
    pub fn store(&self, goal: &str, program: &str, proof: &ProofSummary) -> Result<PathBuf> {
        self.store_language(goal, program, "dsl", proof)
    }

    pub fn store_language(
        &self,
        goal: &str,
        program: &str,
        language: &str,
        proof: &ProofSummary,
    ) -> Result<PathBuf> {
        anyhow::ensure!(
            language == "dsl" && valid_proof(proof),
            "registry requires evidence-checked DSL proof"
        );
        let site = site_of(goal).context("goal has no URL; cannot key the capability")?;
        let (goal_t, prog_t, params) = parameterize(goal, program);
        let dir = self.site_dir(&site);
        std::fs::create_dir_all(&dir)?;
        let slug: String = normalize(&goal_t)
            .chars()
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
            format!("{:08x}", h.finish() as u32)
        };
        let path = dir.join(format!("{slug}-{hash}.json"));
        let existing = std::fs::read_to_string(&path)
            .ok()
            .and_then(|s| serde_json::from_str::<Capability>(&s).ok());
        let cap = Capability {
            language: language.to_string(),
            contract_version: CONTRACT_VERSION,
            proof_summary: Some(proof.clone()),
            site,
            goal_template: goal_t,
            program: prog_t,
            params,
            created: chrono_now(),
            ok: existing.as_ref().map(|c| c.ok).unwrap_or(0),
            fail: 0,
        };
        std::fs::write(&path, serde_json::to_string_pretty(&cap)?)?;
        Ok(path)
    }

    pub fn record(&self, path: &PathBuf, success: bool) {
        if let Ok(s) = std::fs::read_to_string(path) {
            if let Ok(mut c) = serde_json::from_str::<Capability>(&s) {
                if success {
                    c.ok += 1
                } else {
                    c.fail += 1
                }
                let _ = std::fs::write(path, serde_json::to_string_pretty(&c).unwrap_or_default());
            }
        }
    }

    /// Remove entries that cannot participate in the current evidence contract.
    pub fn prune(&self, site: Option<&str>) -> Result<usize> {
        let mut removed = 0;
        for (path, cap) in self.list(site) {
            if !cap.replay_eligible() {
                std::fs::remove_file(path)?;
                removed += 1;
            }
        }
        Ok(removed)
    }

    pub fn clear(&self, site: Option<&str>) -> usize {
        let items = self.list(site);
        let n = items.len();
        for (p, _) in items {
            let _ = std::fs::remove_file(p);
        }
        n
    }
}

fn chrono_now() -> String {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    format!("unix:{secs}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn skips_and_prunes_legacy_or_missing_proofs_without_migration() {
        let dir = std::env::temp_dir().join(format!("webjit-reg-contract-{}", std::process::id()));
        let reg = Registry::open(dir.clone());
        let goal = "Read https://example.com title";
        let proof = BTreeMap::from([("title".into(), "read".into())]);
        let path = reg
            .store(
                goal,
                "require title\nread t = heading\nreturn {t} proved r1=t",
                &proof,
            )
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
        let program = "fill searchbox \"Search Wikipedia\" = \"Rust programming language\" submit\nexpect url **/wiki/*\nread s = main\nreturn {s}";
        let (g, p, params) = parameterize(goal, program);
        assert_eq!(params["p1"], "Rust programming language");
        assert!(g.contains("search for {p1},"), "{g}");
        assert!(p.contains("= \"{p1}\" submit"), "{p}");
    }

    #[test]
    fn find_binds_new_arguments() {
        let dir = std::env::temp_dir().join(format!("webjit-reg-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let reg = Registry::open(dir.clone());
        let goal = "Go to https://en.wikipedia.org and search for Rust programming language, report the first sentence.";
        let program =
            "fill searchbox \"Search Wikipedia\" = \"Rust programming language\" submit\nreturn ok";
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
        assert!(b.program.contains("= \"Zig programming language\" submit"));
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
    }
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
    let mut literals = Vec::new();
    rewrite_python_strings(program, |value| {
        literals.push(value.to_string());
        value.to_string()
    });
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
mod python_tests {
    use super::*;
    #[test]
    fn python_literals_bind_with_safe_escaping_and_language_tag() {
        let dir = std::env::temp_dir().join(format!("webjit-reg-py-{}", std::process::id()));
        let reg = Registry::open(dir.clone());
        let goal = "Go to https://example.com and search Rust programming language.";
        let program = "fill('searchbox', 'Rust programming language', submit=True)\ndone('ok')";
        let (g, p, params) = parameterize(goal, program);
        assert!(g.contains("{p1}"));
        assert!(p.contains("\"{p1}\""));
        assert_eq!(params["p1"], "Rust programming language");
        // Python has no evidence contract; parameter binding remains independently supported.
        assert!(reg
            .store_language(goal, program, "py", &BTreeMap::new())
            .is_err());
        let (template, program, params) = parameterize(goal, program);
        let site = reg.site_dir("example.com");
        std::fs::create_dir_all(&site).unwrap();
        let cap = Capability {
            language: "py".into(),
            contract_version: 0,
            proof_summary: None,
            site: "example.com".into(),
            goal_template: template,
            program,
            params,
            created: chrono_now(),
            ok: 0,
            fail: 0,
        };
        std::fs::write(
            site.join("legacy.json"),
            serde_json::to_string(&cap).unwrap(),
        )
        .unwrap();
        assert!(reg.find(goal).is_none());
        let bound =
            rewrite_python_strings(&cap.program, |v| v.replace("{p1}", "Zig's \"language\""));
        assert!(ruff_python_parser::parse_module(&bound).is_ok(), "{bound}");
        assert!(bound.contains("Zig's"));
        std::fs::remove_dir_all(dir).unwrap();
    }
}
