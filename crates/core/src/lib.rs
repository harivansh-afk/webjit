//! Typed state, typed actions, and the `Surface` contract every browser backend implements.
//!
//! The model never sees pixels. It sees a compact text rendering of a [`Tree`], one node per
//! line, and emits a program over it. A [`Ref`] is Chrome's backend DOM node id, so it is
//! stable for the life of the node and valid across CLI invocations without a daemon.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

pub type Ref = u64;

/// Quote for the model: only `\` and `"` are escaped, so non-ASCII text stays readable.
pub fn quote(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push(' '),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// Refs at or above this value are synthetic (nodes without a backend DOM id) and are not
/// shown to the model; they cannot be acted on.
pub const SYNTHETIC_REF: Ref = 1_000_000;

/// One accessible node. `href` is set for links; `states` holds flags such as `focused`,
/// `disabled`, `checked`, `expanded`, `offscreen`.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct Node {
    pub r#ref: Ref,
    pub role: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub value: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub href: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub states: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub children: Vec<Node>,
}

impl Node {
    /// `e12 button "Submit" [disabled]`
    pub fn line(&self) -> String {
        let mut out = if self.r#ref >= SYNTHETIC_REF {
            self.role.clone()
        } else {
            format!("e{} {}", self.r#ref, self.role)
        };
        if !self.name.is_empty() {
            out.push_str(&format!(" {}", quote(&self.name)));
        }
        if let Some(v) = &self.value {
            out.push_str(&format!(" = {}", quote(v)));
        }
        if let Some(h) = &self.href {
            out.push_str(&format!(" -> {h}"));
        }
        if !self.states.is_empty() {
            out.push_str(&format!(" [{}]", self.states.join(", ")));
        }
        out
    }

    /// Controls retain their role and state even when they have no accessible name.
    pub fn is_control(&self) -> bool {
        matches!(
            self.role.as_str(),
            "checkbox"
                | "radio"
                | "switch"
                | "combobox"
                | "textbox"
                | "searchbox"
                | "slider"
                | "spinbutton"
                | "option"
                | "tab"
                | "menuitemcheckbox"
                | "menuitemradio"
        ) || (self.role == "button" && self.has_state("hasPopup=listbox"))
    }

    pub fn walk(&self) -> Walk<'_> {
        Walk { stack: vec![self] }
    }

    /// Names and values of the subtree, space separated: what a reader would see.
    pub fn text(&self) -> String {
        if let Some(link) = self.link_text() {
            return link;
        }
        // A container's accessible name is computed from its descendants (links, buttons,
        // headings, cells), so only leaves contribute names; values always count.
        let mut parts = Vec::new();
        for n in self.walk() {
            if !n.name.is_empty() && (n.children.is_empty() || n.role == "image") {
                parts.push(n.name.clone());
            }
            if let Some(v) = &n.value {
                parts.push(v.clone());
            }
        }
        parts.join(" ")
    }

    /// Subtree as `role "name" = value -> href` lines, without refs. Links keep their URLs
    /// so ids that only appear in URLs stay visible to the model.
    pub fn lines(&self) -> String {
        let mut out = Vec::new();
        for n in self.walk() {
            if n.name.is_empty()
                && n.value.is_none()
                && n.href.is_none()
                && !n.is_control()
                && n.states.is_empty()
            {
                continue;
            }
            let mut line = n.role.clone();
            if !n.name.is_empty() {
                line.push_str(&format!(" {}", quote(&n.name)));
            }
            if let Some(v) = &n.value {
                line.push_str(&format!(" = {}", quote(v)));
            }
            if let Some(h) = &n.href {
                line.push_str(&format!(" -> {h}"));
            }
            if !n.states.is_empty() {
                line.push_str(&format!(" [{}]", n.states.join(", ")));
            }
            out.push(line);
        }
        out.join("\n")
    }

    fn link_text(&self) -> Option<String> {
        (self.role == "link")
            .then(|| {
                self.href
                    .as_ref()
                    .map(|href| format!("{} -> {href}", self.name))
            })
            .flatten()
    }

    /// Readable text for an answer: headings, list items and table rows on their own lines,
    /// cells joined by ` | `, everything else flowed as sentences. Direct links include hrefs.
    pub fn prose(&self) -> String {
        self.link_text().unwrap_or_else(|| self.prose_contents())
    }

    fn prose_contents(&self) -> String {
        fn rec(n: &Node, out: &mut Vec<String>, cur: &mut Vec<String>) {
            let block = matches!(
                n.role.as_str(),
                "heading"
                    | "listitem"
                    | "row"
                    | "paragraph"
                    | "article"
                    | "region"
                    | "main"
                    | "navigation"
                    | "list"
                    | "table"
                    | "form"
                    | "dialog"
                    | "blockquote"
                    | "code"
            );
            if block && !cur.is_empty() {
                out.push(cur.join(" "));
                cur.clear();
            }
            if n.role == "row" {
                let cells: Vec<String> = n
                    .children
                    .iter()
                    .map(|c| c.prose_contents().replace('\n', " "))
                    .filter(|t| !t.is_empty())
                    .collect();
                if !cells.is_empty() {
                    out.push(cells.join(" | "));
                }
                return;
            }
            if n.is_control() {
                let mut piece = n.role.clone();
                if !n.name.is_empty() {
                    piece.push_str(&format!(" {}", quote(&n.name)));
                }
                if let Some(v) = &n.value {
                    piece.push_str(&format!(" = {}", quote(v)));
                }
                let flags: Vec<&str> = n
                    .states
                    .iter()
                    .map(String::as_str)
                    .filter(|s| *s != "focusable" && !s.starts_with("hasPopup"))
                    .collect();
                if !flags.is_empty() {
                    piece.push_str(&format!(" [{}]", flags.join(", ")));
                }
                cur.push(piece);
                if n.role != "combobox" {
                    for c in &n.children {
                        rec(c, out, cur);
                    }
                }
                return;
            }
            // A named node whose children are only text repeats its own name (links,
            // buttons, headings): say it once.
            if !n.name.is_empty()
                && !n.children.is_empty()
                && n.children.iter().all(|c| c.role == "text")
            {
                cur.push(n.name.clone());
                if let Some(v) = &n.value {
                    cur.push(format!("= {v}"));
                }
                return;
            }
            if n.role == "text" || n.children.is_empty() {
                if !n.name.is_empty() {
                    cur.push(n.name.clone());
                }
                if let Some(v) = &n.value {
                    cur.push(format!("= {v}"));
                }
            } else if n.role != "text"
                && !n.name.is_empty()
                && !matches!(
                    n.role.as_str(),
                    "link"
                        | "button"
                        | "cell"
                        | "listitem"
                        | "heading"
                        | "paragraph"
                        | "generic"
                        | "group"
                        | "article"
                        | "main"
                        | "region"
                        | "table"
                        | "list"
                        | "form"
                        | "navigation"
                        | "dialog"
                        | "document"
                        | "term"
                        | "DisclosureTriangle"
                )
            {
                cur.push(n.name.clone());
            }
            for c in &n.children {
                rec(c, out, cur);
            }
            if block && !cur.is_empty() {
                out.push(cur.join(" "));
                cur.clear();
            }
        }
        let mut out = Vec::new();
        let mut cur = Vec::new();
        rec(self, &mut out, &mut cur);
        if !cur.is_empty() {
            out.push(cur.join(" "));
        }
        out.join("\n")
    }

    pub fn has_state(&self, s: &str) -> bool {
        self.states.iter().any(|x| x == s)
    }
}

pub struct Walk<'a> {
    stack: Vec<&'a Node>,
}

impl<'a> Iterator for Walk<'a> {
    type Item = &'a Node;
    fn next(&mut self) -> Option<&'a Node> {
        let n = self.stack.pop()?;
        for c in n.children.iter().rev() {
            self.stack.push(c);
        }
        Some(n)
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct Tree {
    pub url: String,
    pub title: String,
    pub root: Node,
}

impl Tree {
    pub fn index(&self) -> HashMap<Ref, &Node> {
        self.root.walk().map(|n| (n.r#ref, n)).collect()
    }

    pub fn render(&self) -> String {
        let mut out = vec![
            format!("url {}", self.url),
            format!("title {}", quote(&self.title)),
        ];
        fn rec(n: &Node, depth: usize, out: &mut Vec<String>) {
            out.push(format!("{}{}", "  ".repeat(depth), n.line()));
            for c in &n.children {
                rec(c, depth + 1, out);
            }
        }
        rec(&self.root, 0, &mut out);
        out.join("\n")
    }
}

/// An element the model names, resolved on fresh state: role plus accessible name.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct Target {
    pub role: String,
    pub name: String,
    pub index: usize,
    pub r#ref: Option<Ref>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub variable: Option<String>,
}

/// One statement of a program. Parsed from the terse line syntax by `webjit-program`.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(tag = "op", rename_all = "lowercase")]
pub enum Stmt {
    /// Opaque goal requirement, numbered r1, r2, ... in declaration order.
    Require {
        label: String,
    },
    Screenshot,
    /// Page data, stored as JSON text for DSL substitution.
    Data {
        operation: String,
        var: String,
        expr: String,
    },
    Navigate {
        url: String,
    },
    Click {
        target: Target,
    },
    Fill {
        target: Target,
        text: String,
        submit: bool,
    },
    Select {
        target: Target,
        value: String,
    },
    Key {
        keys: String,
    },
    Scroll {
        dy: i64,
    },
    /// Guard: fails the program when the condition does not hold after settle.
    Expect {
        url: Option<String>,
        text: Option<String>,
        target: Option<Target>,
        absent: bool,
    },
    /// Store page content in a variable for the answer.
    Read {
        var: String,
        target: Option<Target>,
        pattern: Option<String>,
        all: bool,
        /// Structured `role "name" = value -> href` lines instead of readable prose.
        #[serde(default)]
        lines: bool,
    },
    /// Ends the program; `{var}` placeholders are substituted.
    Return {
        answer: String,
    },
}

impl Stmt {
    pub fn op(&self) -> &'static str {
        match self {
            Stmt::Require { .. } => "require",
            Stmt::Screenshot => "screenshot",
            Stmt::Data { .. } => "data",
            Stmt::Navigate { .. } => "navigate",
            Stmt::Click { .. } => "click",
            Stmt::Fill { .. } => "fill",
            Stmt::Select { .. } => "select",
            Stmt::Key { .. } => "key",
            Stmt::Scroll { .. } => "scroll",
            Stmt::Expect { .. } => "expect",
            Stmt::Read { .. } => "read",
            Stmt::Return { .. } => "return",
        }
    }
    pub fn is_action(&self) -> bool {
        matches!(
            self,
            Stmt::Click { .. }
                | Stmt::Fill { .. }
                | Stmt::Select { .. }
                | Stmt::Key { .. }
                | Stmt::Scroll { .. }
        )
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct Program {
    pub steps: Vec<Stmt>,
}

#[derive(Debug, thiserror::Error)]
pub enum SurfaceError {
    #[error("no element matches {0}")]
    Lookup(String),
    #[error("action failed: {0}")]
    Action(String),
    #[error("{0}")]
    Other(#[from] anyhow::Error),
}

/// Observable consequences of a write, measured through its settle boundary.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Effect {
    pub focus_moved: bool,
    pub value_changed: bool,
    pub dom_mutated: bool,
    pub request_started: bool,
    pub navigation_started: bool,
    pub url_changed: bool,
    #[serde(default)]
    pub obscured_bypassed: bool,
    #[serde(default)]
    pub handler_fired: bool,
}

impl Effect {
    pub fn any(&self) -> bool {
        self.handler_fired
            || self.focus_moved
            || self.value_changed
            || self.dom_mutated
            || self.request_started
            || self.navigation_started
            || self.url_changed
    }
}

/// A page the executor can observe and act on. One tab = one surface.
///
/// Writes return effects after settling. Navigation and scrolling require explicit `settle`.
#[async_trait::async_trait]
pub trait Surface: Send + Sync {
    /// Fresh full typed tree of the page.
    async fn tree(&self) -> Result<Tree, SurfaceError>;
    async fn fresh_tree(&self) -> Result<Tree, SurfaceError> {
        self.tree().await
    }

    /// Compact rendering of the page within a token budget: what the model reads.
    async fn brief(&self, budget_tokens: usize) -> Result<String, SurfaceError>;
    /// Validate block metadata against typed state, retaining title/heading and node context.
    async fn verified_brief(&self, budget_tokens: usize) -> Result<String, SurfaceError> {
        let brief = self.brief(budget_tokens).await?;
        let Ok(tree) = self.tree().await else {
            return Ok(brief);
        };
        let body = if brief.starts_with("BLOCKED:") {
            brief.split_once('\n').map_or("", |(_, body)| body)
        } else {
            &brief
        };
        Ok(match blocked_tree(&tree) {
            Some(marker) => format!("BLOCKED: {marker}\n{body}"),
            None => body.to_string(),
        })
    }
    /// CSS queries return backend node IDs, the same identity space as tree refs.
    async fn find_css(&self, _query: &str) -> Result<Vec<Ref>, SurfaceError> {
        Err(SurfaceError::Action("CSS queries unavailable".into()))
    }
    async fn requests(&self, _filter: Option<&str>) -> Result<serde_json::Value, SurfaceError> {
        Ok(serde_json::json!([]))
    }
    async fn js(&self, _expression: &str) -> Result<serde_json::Value, SurfaceError> {
        Err(SurfaceError::Action("js unavailable".into()))
    }
    async fn fetch(
        &self,
        _url: &str,
        _method: &str,
        _body: serde_json::Value,
        _headers: serde_json::Value,
        _allow_write: bool,
    ) -> Result<serde_json::Value, SurfaceError> {
        Err(SurfaceError::Action("fetch unavailable".into()))
    }
    /// SDK metadata supplies browser-managed fetch options separately from headers.
    async fn sdk_fetch(
        &self,
        url: &str,
        method: &str,
        body: serde_json::Value,
        headers: serde_json::Value,
        _options: serde_json::Value,
    ) -> Result<serde_json::Value, SurfaceError> {
        self.fetch(url, method, body, headers, true).await
    }
    /// HTTP status of the current top-level document, when observed by the backend.
    async fn document_status(&self) -> Result<Option<u16>, SurfaceError> {
        Ok(None)
    }
    async fn navigate(&self, url: &str) -> Result<(), SurfaceError>;
    async fn click(&self, r: Ref) -> Result<Effect, SurfaceError>;
    async fn fill(&self, r: Ref, text: &str, submit: bool) -> Result<Effect, SurfaceError>;
    async fn select(&self, r: Ref, value: &str) -> Result<Effect, SurfaceError>;
    async fn key(&self, keys: &str) -> Result<Effect, SurfaceError>;
    async fn scroll(&self, dy: i64) -> Result<(), SurfaceError>;
    /// Wait until the page is quiet. Returns false on timeout (the caller proceeds anyway).
    async fn settle(&self) -> Result<bool, SurfaceError>;
    /// Cumulative time inside existing settle waits, if the surface measures it.
    fn settle_time_ms(&self) -> Option<f64> {
        None
    }
    async fn url(&self) -> Result<String, SurfaceError>;
}

/// Opens extra tabs for parallel segments.
#[async_trait::async_trait]
pub trait Tabs: Send + Sync {
    async fn open(&self) -> Result<std::sync::Arc<dyn Surface>, SurfaceError>;
}

/// Case-folded, whitespace-collapsed text for name matching.
pub fn normalize(s: &str) -> String {
    s.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}

/// Match visible block messages, excluding URL metadata and numeric substrings.
pub fn blocked_tree(tree: &Tree) -> Option<String> {
    blocked_text(&tree.title)
        .or_else(|| {
            tree.root
                .walk()
                .filter(|n| n.role == "heading")
                .find_map(|n| blocked_text(&n.name))
        })
        .or_else(|| blocked_text(&tree.render()))
}

/// Match visible block messages, excluding URL metadata and numeric substrings.
pub fn blocked_text(text: &str) -> Option<String> {
    let interactive = text
        .lines()
        .filter(|l| {
            [
                "button", "link", "textbox", "checkbox", "combobox", "option",
            ]
            .iter()
            .any(|r| l.contains(&format!(" {r} ")))
        })
        .count();
    for line in text.lines().filter(|l| !l.starts_with("url ")) {
        let lower = line.to_lowercase();
        for marker in [
            "access denied",
            "forbidden",
            "temporarily unavailable",
            "captcha",
            "verify you are human",
            "confirm you are a human",
            "press & hold",
            "access to this page has been denied",
            "403",
        ] {
            if lower.contains(marker) {
                // "Forbidden City Entry" is ordinary content (for example IGN's
                // Zelda walkthrough), not a server denial. HTTP codes are
                // detected separately; a bare Forbidden error is a heading.
                if marker == "forbidden" {
                    let heading = lower.trim();
                    if heading != "forbidden"
                        && !heading.starts_with("forbidden:")
                        && !heading.starts_with("forbidden -")
                        && !heading.starts_with("forbidden |")
                    {
                        continue;
                    }
                }
                if marker == "403"
                    && !(lower.trim_start().starts_with("title ")
                        || lower.contains("heading ")
                        || interactive < 40)
                {
                    continue;
                }
                if marker == "403" && (lower.contains("unit 403") || lower.contains("link ")) {
                    continue;
                }
                if marker == "403"
                    && !lower
                        .replace("403(b)", "403b")
                        .replace("403 (b)", "403b")
                        .split(|c: char| !c.is_alphanumeric())
                        .any(|w| w == "403")
                {
                    continue;
                }
                return Some(marker.to_string());
            }
        }
    }
    None
}

fn typo_distance(a: &str, b: &str) -> usize {
    if b.is_empty() {
        return 3;
    }
    let a: Vec<_> = a.chars().take(120).collect();
    let b: Vec<_> = b.chars().take(120).collect();
    if a.len().abs_diff(b.len()) > 2 {
        return 3;
    }
    let mut row: Vec<_> = (0..=b.len()).collect();
    for (i, ca) in a.iter().enumerate() {
        let mut diagonal = row[0];
        row[0] = i + 1;
        for (j, cb) in b.iter().enumerate() {
            let previous = row[j + 1];
            row[j + 1] = (row[j] + 1)
                .min(previous + 1)
                .min(diagonal + usize::from(ca != cb));
            diagonal = previous;
        }
    }
    row[b.len()].min(3)
}

fn name_tier(name: &str, want: &str) -> usize {
    let name = normalize(name);
    if want.is_empty() {
        3
    } else if name == want {
        0
    } else if name.contains(want) {
        1
    } else if !name.is_empty() && want.contains(&name) {
        2
    } else {
        4
    }
}

/// Roles that can substitute only with the same accessible name.
pub fn compatible_role(a: &str, b: &str) -> bool {
    let a = a.to_lowercase();
    let b = b.to_lowercase();
    let heading = |s: &str| s == "heading" || matches!(s, "h1" | "h2" | "h3" | "h4" | "h5" | "h6");
    a == b
        || (heading(&a) && heading(&b))
        || [
            &["textbox", "searchbox", "combobox"][..],
            &["button", "link"][..],
        ]
        .iter()
        .any(|group| group.contains(&a.as_str()) && group.contains(&b.as_str()))
}

/// Resolve a target on a tree: exact name, then substring, then role only; `index` picks
/// among matches. A ref that is no longer in the tree is an error, never the root.
pub fn resolve<'a>(tree: &'a Tree, t: &Target) -> Result<&'a Node, SurfaceError> {
    if let Some(r) = t.r#ref {
        return tree
            .index()
            .get(&r)
            .copied()
            .ok_or_else(|| SurfaceError::Lookup(format!("ref e{r} is no longer on the page")));
    }
    let role = t.role.trim().to_lowercase();
    let want = normalize(&t.name);
    let nodes: Vec<&Node> = tree.root.walk().collect();
    let role_ok = |n: &Node| role.is_empty() || n.role.to_lowercase() == role;
    let tiers: [Vec<&Node>; 4] = std::array::from_fn(|tier| {
        nodes
            .iter()
            .copied()
            .filter(|n| {
                role_ok(n)
                    && !(want.is_empty() && role.is_empty())
                    && name_tier(&n.name, &want) == tier
            })
            .collect()
    });
    let mut landmarks = std::collections::HashSet::new();
    for landmark in tree
        .root
        .walk()
        .filter(|n| matches!(n.role.as_str(), "dialog" | "alertdialog" | "main" | "form"))
    {
        landmarks.extend(landmark.walk().map(|n| n.r#ref));
    }
    let hints = || {
        let mut candidates: Vec<_> = nodes
            .iter()
            .copied()
            .filter(|n| role_ok(n) && !n.name.is_empty())
            .collect();
        candidates.sort_by_key(|n| {
            (
                name_tier(&n.name, &want),
                std::cmp::Reverse(
                    normalize(&n.name)
                        .split_whitespace()
                        .filter(|w| want.contains(w))
                        .count(),
                ),
                typo_distance(&normalize(&n.name), &want),
                !landmarks.contains(&n.r#ref),
            )
        });
        let mut names = Vec::new();
        for node in candidates {
            let name = quote(&node.name);
            if !names.contains(&name) {
                names.push(name);
            }
            if names.len() == 5 {
                break;
            }
        }
        format!(
            "; {} on page: {}",
            if role.is_empty() { "names" } else { &role },
            if names.is_empty() {
                "(none)".into()
            } else {
                names.join(", ")
            }
        )
    };
    // Cross-role recovery must keep an exact, nonempty label. Never choose an
    // arbitrary control merely because it belongs to a related role group.
    if !want.is_empty() && tiers[0].is_empty() {
        let matches: Vec<_> = nodes
            .iter()
            .copied()
            .filter(|n| compatible_role(&role, &n.role) && normalize(&n.name) == want)
            .collect();
        if let Some(node) = matches.get(t.index) {
            return Ok(node);
        }
    }
    for matches in tiers.iter() {
        if !matches.is_empty() {
            return matches.get(t.index).copied().ok_or_else(|| {
                SurfaceError::Lookup(format!(
                    "only {} matches for {} {:?}{}",
                    matches.len(),
                    t.role,
                    t.name,
                    hints()
                ))
            });
        }
    }
    Err(SurfaceError::Lookup(format!(
        "{} {:?}{}",
        if t.role.is_empty() { "any" } else { &t.role },
        t.name,
        hints()
    )))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tree() -> Tree {
        Tree {
            url: "https://x/".into(),
            title: "T".into(),
            root: Node {
                r#ref: 1,
                role: "document".into(),
                children: vec![
                    Node {
                        r#ref: 2,
                        role: "button".into(),
                        name: "Log In".into(),
                        ..Default::default()
                    },
                    Node {
                        r#ref: 3,
                        role: "link".into(),
                        name: "Logout now".into(),
                        href: Some("/out".into()),
                        ..Default::default()
                    },
                    Node {
                        r#ref: 4,
                        role: "link".into(),
                        name: "Logout now".into(),
                        ..Default::default()
                    },
                ],
                ..Default::default()
            },
        }
    }

    #[test]
    fn houston_unit_is_not_a_block() {
        let page = format!(
            "title Houston condos\ne42 link \"2601 S Braeswood Blvd Unit 403, Houston, TX\"\n{}",
            "e43 button \"Details\"\n".repeat(50)
        );
        assert_eq!(blocked_text(&page), None);
        assert_eq!(blocked_text(&(page.clone() + "\ne44 text \"403\"")), None);
        assert_eq!(
            blocked_text(&(page + "\ne45 heading \"403 Forbidden\"")),
            Some("403".into())
        );
    }

    #[test]
    fn cylinder_hint_precedes_navigation_and_landmarks_break_ties() {
        let mut t = tree();
        t.root.children = [
            "Buy menu",
            "Sell menu",
            "Research menu",
            "Finance menu",
            "Account",
        ]
        .iter()
        .enumerate()
        .map(|(i, n)| Node {
            r#ref: i as u64 + 20,
            role: "button".into(),
            name: (*n).into(),
            ..Default::default()
        })
        .collect();
        t.root.children.push(Node {
            r#ref: 50,
            role: "main".into(),
            children: vec![Node {
                r#ref: 51,
                role: "button".into(),
                name: "Cylinders".into(),
                ..Default::default()
            }],
            ..Default::default()
        });
        let error = resolve(
            &t,
            &Target {
                role: "button".into(),
                name: "Cylinder".into(),
                index: 9,
                ..Default::default()
            },
        )
        .unwrap_err()
        .to_string();
        assert!(error.contains("on page: \"Cylinders\""), "{error}");
        let error = resolve(
            &t,
            &Target {
                role: "button".into(),
                name: "ZZZ".into(),
                ..Default::default()
            },
        )
        .unwrap_err()
        .to_string();
        assert!(error.contains("on page: \"Cylinders\""), "{error}");
    }

    #[test]
    fn typed_blocks_use_interactive_count_and_title() {
        let mut t = Tree {
            root: Node {
                role: "document".into(),
                name: "403".into(),
                children: (0..50)
                    .map(|i| Node {
                        r#ref: i,
                        role: "button".into(),
                        name: "Details".into(),
                        ..Default::default()
                    })
                    .collect(),
                ..Default::default()
            },
            ..Default::default()
        };
        assert_eq!(blocked_tree(&t), None);
        t.title = "403".into();
        assert_eq!(blocked_tree(&t), Some("403".into()));
        t.title.clear();
        t.root.children.clear();
        assert_eq!(blocked_tree(&t), Some("403".into()));
    }

    #[test]
    fn prose_preserves_popup_roles() {
        let popup = Node {
            role: "button".into(),
            name: "minimum square feet".into(),
            states: vec!["hasPopup=listbox".into()],
            ..Default::default()
        };
        assert!(popup.prose().contains("button \"minimum square feet\""));
        let combo = Node {
            role: "combobox".into(),
            name: "Make".into(),
            ..Default::default()
        };
        assert!(combo.prose().contains("combobox \"Make\""));
    }

    #[test]
    fn detect_blocks_in_visible_text() {
        for text in [
            "Access Denied",
            "Forbidden",
            "This site is temporarily unavailable",
            "CAPTCHA",
            "Verify you are human",
            "Error 403",
            "Press & Hold to confirm you are a human",
            "Access to this page has been denied",
        ] {
            assert!(blocked_text(text).is_some(), "{text}");
        }
        assert_eq!(blocked_text("url https://x/403\nProduct 14031"), None);
        assert_eq!(blocked_text("401(k)/403(b) calculator"), None);
        assert_eq!(blocked_text("403 (b) plan"), None);
        assert_eq!(
            blocked_text(
                "Walkthrough\nDivine Beast Vah Medoh Forbidden City Entry Divine Beast Vah Naboris"
            ),
            None
        );
        assert_eq!(
            blocked_text("Forbidden: request rejected"),
            Some("forbidden".into())
        );
    }

    #[test]
    fn lookup_hints_use_role_and_resolution_tiers() {
        let mut tree = tree();
        tree.root.children = [
            "Sort by",
            "Search products",
            "Search",
            "Price",
            "Brand",
            "Color",
            "Size",
        ]
        .iter()
        .enumerate()
        .map(|(i, name)| Node {
            r#ref: i as u64 + 2,
            role: "combobox".into(),
            name: (*name).into(),
            ..Default::default()
        })
        .collect();
        let error = resolve(
            &tree,
            &Target {
                role: "combobox".into(),
                name: "Search".into(),
                index: 9,
                ..Default::default()
            },
        )
        .unwrap_err()
        .to_string();
        assert!(
            error.contains(
                "on page: \"Search\", \"Search products\", \"Sort by\", \"Price\", \"Brand\""
            ),
            "{error}"
        );
        assert!(!error.contains("Color"));
        assert!(resolve(&tree, &Target::default()).is_err());
    }

    #[test]
    fn resolves_by_tiers() {
        let t = tree();
        assert_eq!(
            resolve(
                &t,
                &Target {
                    role: "button".into(),
                    name: "log in".into(),
                    ..Default::default()
                }
            )
            .unwrap()
            .r#ref,
            2
        );
        assert_eq!(
            resolve(
                &t,
                &Target {
                    role: "link".into(),
                    name: "logout".into(),
                    index: 1,
                    ..Default::default()
                }
            )
            .unwrap()
            .r#ref,
            4
        );
        assert_eq!(
            resolve(
                &t,
                &Target {
                    role: "link".into(),
                    ..Default::default()
                }
            )
            .unwrap()
            .r#ref,
            3
        );
        assert!(resolve(
            &t,
            &Target {
                r#ref: Some(99),
                ..Default::default()
            }
        )
        .is_err());
        assert!(resolve(
            &t,
            &Target {
                role: "table".into(),
                ..Default::default()
            }
        )
        .is_err());
    }

    #[test]
    fn lines_keep_hrefs() {
        let t = tree();
        assert!(t.root.lines().contains("link \"Logout now\" -> /out"));
        assert_eq!(t.root.children[0].line(), "e2 button \"Log In\"");
    }
}

#[cfg(test)]
mod prose_tests {
    use super::*;

    #[test]
    fn prose_says_link_text_once() {
        let n = Node {
            r#ref: 1,
            role: "paragraph".into(),
            children: vec![
                Node {
                    r#ref: 2,
                    role: "text".into(),
                    name: "Rust is a".into(),
                    ..Default::default()
                },
                Node {
                    r#ref: 3,
                    role: "link".into(),
                    name: "general-purpose programming language".into(),
                    href: Some("/x".into()),
                    children: vec![Node {
                        r#ref: 4,
                        role: "text".into(),
                        name: "general-purpose programming language".into(),
                        ..Default::default()
                    }],
                    ..Default::default()
                },
                Node {
                    r#ref: 5,
                    role: "text".into(),
                    name: "that emphasizes".into(),
                    ..Default::default()
                },
            ],
            ..Default::default()
        };
        assert_eq!(
            n.prose(),
            "Rust is a general-purpose programming language that emphasizes"
        );
    }
}

/// The role-and-name target that would resolve to this ref on a fresh tree, so a program
/// written with refs can be stored and replayed on a new document.
pub fn canonical(tree: &Tree, r: Ref) -> Option<Target> {
    let node = tree.index().get(&r).copied()?;
    let want = normalize(&node.name);
    let same: Vec<&Node> = tree
        .root
        .walk()
        .filter(|n| n.role == node.role && normalize(&n.name) == want)
        .collect();
    let index = same.iter().position(|n| n.r#ref == r).unwrap_or(0);
    Some(Target {
        role: node.role.clone(),
        name: node.name.clone(),
        index,
        r#ref: None,
        variable: None,
    })
}

/// Insert the bounded data hint immediately after the structural summary.
pub fn data_brief(brief: &str, endpoints: &[String], flag: Option<&str>) -> String {
    if flag != Some("1") || endpoints.is_empty() {
        return brief.into();
    }
    let hint = format!(
        "data: {} json endpoints (e.g. {})",
        endpoints.len(),
        endpoints
            .iter()
            .take(2)
            .cloned()
            .collect::<Vec<_>>()
            .join(", ")
    );
    let hint: String = hint.chars().take(120).collect();
    let mut lines: Vec<_> = brief.lines().map(str::to_string).collect();
    let at = lines
        .iter()
        .position(|s| s.starts_with("structure:"))
        .map_or(lines.len().min(2), |i| i + 1);
    lines.insert(at, hint);
    lines.join("\n")
}

#[cfg(test)]
mod data_brief_tests {
    use super::*;
    #[test]
    fn brief_data_flag_changes_only_the_hint_line() {
        let brief = "title\nstructure: main\ne1 button Search";
        let endpoints = vec!["/api/search".into()];
        for flag in [None, Some(""), Some("0"), Some("true")] {
            assert_eq!(
                data_brief(brief, &endpoints, flag).as_bytes(),
                brief.as_bytes()
            );
        }
        let enabled = data_brief(brief, &endpoints, Some("1"));
        assert_eq!(
            enabled,
            "title\nstructure: main\ndata: 1 json endpoints (e.g. /api/search)\ne1 button Search"
        );
        assert_eq!(
            enabled
                .replace("data: 1 json endpoints (e.g. /api/search)\n", "")
                .as_bytes(),
            brief.as_bytes()
        );
    }
    #[test]
    fn data_hint_is_optional_bounded_and_follows_structure() {
        let brief = "title
structure: main
e1 button Search";
        assert_eq!(data_brief(brief, &[], Some("1")), brief);
        let result = data_brief(
            brief,
            &["/api/search".into(), "/graphql operation Search".into()],
            Some("1"),
        );
        assert_eq!(
            result.lines().nth(2),
            Some("data: 2 json endpoints (e.g. /api/search, /graphql operation Search)")
        );
        let result = data_brief(brief, &["é".repeat(200)], Some("1"));
        assert_eq!(result.lines().nth(2).unwrap().chars().count(), 120);
    }
}

/// Opt-in, character-bounded SDK hint. Routed function precedes lexical fallbacks.
pub fn sdk_brief(
    brief: &str,
    functions: &[(String, String)],
    preferred: Option<&str>,
    enabled: bool,
) -> String {
    if !enabled || functions.is_empty() {
        return brief.into();
    }
    let mut functions = functions.to_vec();
    functions.sort_by_key(|(name, _)| (Some(name.as_str()) != preferred, name.clone()));
    let hint = format!(
        "sdk: {}",
        functions
            .iter()
            .map(|(_, doc)| format!("site.{doc}"))
            .collect::<Vec<_>>()
            .join("; ")
    );
    let hint: String = hint.chars().take(600).collect();
    let mut lines: Vec<_> = brief.lines().map(str::to_owned).collect();
    let at = lines
        .iter()
        .position(|s| s.starts_with("structure:"))
        .map_or(lines.len().min(2), |i| i + 1);
    lines.insert(at, hint);
    lines.join("\n")
}

#[cfg(test)]
mod sdk_brief_tests {
    #[test]
    fn bounded_opt_in_and_ranked() {
        let brief = "title\nstructure: main\ne1 link";
        let funcs = vec![
            ("a".into(), "a(): first".into()),
            ("b".into(), format!("b(): {}", "猫".repeat(800))),
        ];
        assert_eq!(super::sdk_brief(brief, &funcs, None, false), brief);
        let text = super::sdk_brief(brief, &funcs, Some("b"), true);
        assert!(text.contains("structure: main\nsdk: site.b():"));
        assert_eq!(text.lines().nth(2).unwrap().chars().count(), 600);
    }
}
