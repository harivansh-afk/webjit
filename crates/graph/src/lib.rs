//! Deterministic, private page-transition retrieval. No model, task execution or prefetch.
mod page;
mod retrieval;
mod seed;
mod store;
pub use page::{blocked_page, page_type, url_template, PageType};
pub use retrieval::{brief_section, route, Path};
pub use seed::{seed, seed_with_policy, tree_from_html, SeedReport};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
pub use store::Store;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
pub struct Action {
    /// Slot-bearing setup observed before this transition (e.g. fill, then Enter).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub setup: Vec<Action>,
    pub kind: String,
    pub role: String,
    pub name_template: String,
    pub slot: Option<String>,
    pub submit: bool,
    pub index: usize,
}
impl Action {
    pub fn from_report(report: &serde_json::Value) -> Option<Self> {
        let kind = report["kind"].as_str()?;
        if !matches!(kind, "click" | "fill" | "select" | "key" | "navigate") {
            return None;
        }
        let target = &report["graph_target"];
        let raw = report["resolved_target"]
            .as_str()
            .or_else(|| report["target"].as_str())
            .unwrap_or("");
        let raw = raw
            .rsplit_once(" (e")
            .map(|(target, _)| target)
            .unwrap_or(raw);
        let parsed = webjit_program::parse_target(raw).unwrap_or_default();
        let role = target["role"].as_str().unwrap_or(match kind {
            "navigate" => "document",
            "key" => "",
            _ => &parsed.role,
        });
        if matches!(kind, "click" | "fill" | "select") && role.is_empty() {
            return None;
        }
        let name = target["name"]
            .as_str()
            .unwrap_or(&parsed.name)
            .to_lowercase();
        let slot = match kind {
            "fill" => Some("query"),
            "select" => Some("value"),
            "navigate" => Some("url"),
            _ if role == "link" => Some("title"),
            _ => None,
        }
        .map(str::to_owned);
        let name_template = if role == "link" {
            "{title}".into()
        } else if name.contains("search") {
            "Search".into()
        } else if kind == "key" {
            report["keys"]
                .as_str()
                .or_else(|| report["target"].as_str())
                .filter(|s| matches!(*s, "Enter" | "Return" | "Tab" | "Escape"))
                .unwrap_or("{key}")
                .into()
        } else if name.is_empty() {
            String::new()
        } else {
            "{label}".into()
        };
        Some(Self {
            setup: Vec::new(),
            kind: kind.into(),
            role: role.into(),
            name_template,
            slot,
            submit: report["submit"] == true,
            index: target["index"]
                .as_u64()
                .map(|n| n as usize)
                .unwrap_or(parsed.index),
        })
    }
    pub fn display(&self) -> String {
        let value = match self.kind.as_str() {
            "fill" => "{query}",
            "select" => "{value}",
            "navigate" => "{url}",
            _ => "",
        };
        format!(
            "{} {} {} {}{}",
            self.kind,
            self.role,
            self.name_template,
            value,
            if self.submit { " + Enter" } else { "" }
        )
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
pub struct DataCall {
    pub function: String,
    pub method: String,
    pub template: String,
    pub fields: Vec<String>,
    pub source: Option<sources::Source>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Page {
    pub page_type: PageType,
    pub calls: Vec<DataCall>,
    pub count: u64,
    pub last_seen: u64,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Transition {
    pub from: String,
    pub to: String,
    pub action: Action,
    pub url_template: String,
    pub count: u64,
    pub last_seen: u64,
    /// Static GET traversal is observed link/form evidence, never a browser effect.
    pub evidence: String,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Graph {
    pub version: u32,
    pub platform: Option<String>,
    pub pages: BTreeMap<String, Page>,
    pub edges: Vec<Transition>,
}
impl Default for Graph {
    fn default() -> Self {
        Self {
            version: 1,
            platform: None,
            pages: BTreeMap::new(),
            edges: Vec::new(),
        }
    }
}
fn now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}
