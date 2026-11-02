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

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Capability {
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

#[derive(Clone, Debug)]
pub struct Bound {
    pub capability: Capability,
    pub args: BTreeMap<String, String>,
    pub program: String,
    pub path: PathBuf,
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
        if let Ok(d) = std::env::var("BDU_REGISTRY") {
            return PathBuf::from(d);
        }
        directories::ProjectDirs::from("sh", "harivan", "bdu")
            .map(|p| p.data_dir().join("registry"))
            .unwrap_or_else(|| PathBuf::from(".bdu-registry"))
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
            if cap.fail > cap.ok + 2 {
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
                program = program.replace(&format!("{{{name}.head}}"), &head);
                program = program.replace(&format!("{{{name}}}"), &v);
                args.insert(name.to_string(), v);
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
    pub fn store(&self, goal: &str, program: &str) -> Result<PathBuf> {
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
            format!("{:08x}", h.finish() as u32)
        };
        let path = dir.join(format!("{slug}-{hash}.json"));
        let existing = std::fs::read_to_string(&path)
            .ok()
            .and_then(|s| serde_json::from_str::<Capability>(&s).ok());
        let cap = Capability {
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
        let dir = std::env::temp_dir().join(format!("bdu-reg-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let reg = Registry::open(dir.clone());
        let goal = "Go to https://en.wikipedia.org and search for Rust programming language, report the first sentence.";
        let program =
            "fill searchbox \"Search Wikipedia\" = \"Rust programming language\" submit\nreturn ok";
        reg.store(goal, program).unwrap();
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
