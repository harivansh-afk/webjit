//! Typed state, typed actions, and the `Surface` contract every browser backend implements.
//!
//! The model never sees pixels. It sees a compact text rendering of a [`Tree`], one node per
//! line, and emits a program over it. A [`Ref`] is Chrome's backend DOM node id, so it is
//! stable for the life of the node and valid across CLI invocations without a daemon.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

pub mod storage;
pub mod table;
pub mod target;
pub mod typed;
pub use target::{
    canonical, compatible_role, resolve, resolve_write, stable_target, target_suggestions,
    TargetIndex,
};
pub mod url;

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
/// `path` descends from that anchor by role and one-based position among same-role
/// siblings (`region "Tags" > heading:nth-of-type(2)`), never by the text it contains.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct Target {
    pub role: String,
    pub name: String,
    pub index: usize,
    pub r#ref: Option<Ref>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub path: Vec<(String, usize)>,
}

impl Target {
    /// The form a program writes: `eNN`, `role "name" @n`, then `> role:nth-of-type(k)` steps.
    pub fn text(&self) -> String {
        if let Some(r) = self.r#ref {
            return format!("e{r}");
        }
        let mut out = self.role.clone();
        if !self.name.is_empty() {
            if !out.is_empty() {
                out.push(' ');
            }
            out.push_str(&quote(&self.name));
        }
        if self.index > 0 {
            out.push_str(&format!(" @{}", self.index + 1));
        }
        for (role, nth) in &self.path {
            out.push_str(&format!(" > {role}:nth-of-type({nth})"));
        }
        out
    }
}

/// A typed browser primitive called by the Python runtime.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(tag = "op", rename_all = "lowercase")]
pub enum Stmt {
    Screenshot,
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
}

impl Stmt {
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
    pub form_submitted: bool,
    #[serde(default)]
    pub non_get_request: bool,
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
    /// An HTTP-only replay context sharing this browser's cookies, with no DOM access.
    fn http_replay_surface(&self, _url: &str) -> Option<std::sync::Arc<dyn Surface>> {
        None
    }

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

    /// Complete structured rows for a physical table/grid container.
    async fn table(&self, _target: Ref) -> Result<serde_json::Value, SurfaceError> {
        Err(SurfaceError::Action(
            "table extraction unavailable; use read_lines instead".into(),
        ))
    }
    async fn locale(&self) -> Result<String, SurfaceError> {
        Ok("en-US".into())
    }

    async fn requests(&self, _filter: Option<&str>) -> Result<serde_json::Value, SurfaceError> {
        Ok(serde_json::json!([]))
    }
    async fn js(&self, _expression: &str) -> Result<serde_json::Value, SurfaceError> {
        Err(SurfaceError::Action("js unavailable".into()))
    }
    /// Evaluate JavaScript and report its settled page effect. `None` means the
    /// backend cannot observe effects, so the call classifies as an unknown write.
    async fn js_observed(
        &self,
        expression: &str,
    ) -> Result<(serde_json::Value, Option<Effect>), SurfaceError> {
        Ok((self.js(expression).await?, None))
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
    /// Bounded request metadata for the active top-level frame. Null means unavailable;
    /// no submission may be certified read-only without observed network evidence.
    async fn submission_requests(&self) -> Result<serde_json::Value, SurfaceError> {
        Ok(serde_json::Value::Null)
    }
    /// Stable form association for a write target. DOM backends include the submission
    /// destination/method; refs, focus, input values and autocomplete IDs are not identity.
    async fn form_identity(&self, r: Ref) -> Result<serde_json::Value, SurfaceError> {
        let tree = self.tree().await?;
        Ok(tree
            .root
            .walk()
            .filter(|n| n.role == "form")
            .find(|n| n.walk().any(|child| child.r#ref == r))
            .map(|n| serde_json::json!({"role":n.role,"name":n.name}))
            .unwrap_or(serde_json::Value::Null))
    }
    /// Resolve an HTML label to its associated control; other nodes retain their identity.
    async fn fill_control(&self, r: Ref) -> Result<Ref, SurfaceError> {
        Ok(r)
    }
    async fn fill(&self, r: Ref, text: &str, submit: bool) -> Result<Effect, SurfaceError>;
    async fn select(&self, r: Ref, value: &str) -> Result<Effect, SurfaceError>;
    async fn key(&self, keys: &str) -> Result<Effect, SurfaceError>;
    async fn scroll(&self, dy: i64) -> Result<(), SurfaceError>;
    /// Wait until ready. False means incomplete evidence; callers must fail closed.
    async fn settle(&self) -> Result<bool, SurfaceError>;
    /// Wait for page activity when a guard or pending target needs new evidence.
    async fn wait_for_change(&self, _budget: std::time::Duration) -> Result<bool, SurfaceError> {
        self.settle().await
    }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exact_compatible_labels_beat_weak_role_repairs_and_ambiguity_stops() {
        let mut tree = tree();
        tree.root.children[0].name = "Unrelated button".into();
        tree.root.children[1].name = "Checkout".into();
        let target = Target {
            role: "button".into(),
            name: "Checkout".into(),
            ..Default::default()
        };
        assert_eq!(resolve_write(&tree, &target).unwrap().0.r#ref, 3);
        tree.root.children[2].name = "Checkout".into();
        assert!(resolve_write(&tree, &target)
            .unwrap_err()
            .to_string()
            .contains("ambiguous"));
    }

    #[test]
    fn write_repairs_require_one_candidate_at_the_first_matching_tier() {
        let mut tree = tree();
        tree.root.children[0].name = "Add to Cart!".into();
        tree.root.children[1].role = "button".into();
        tree.root.children[1].name = "Add".into();
        for name in ["add TO cart", "Add to Cart", "to cart"] {
            let (node, repaired) = resolve_write(
                &tree,
                &Target {
                    role: "button".into(),
                    name: name.into(),
                    ..Default::default()
                },
            )
            .unwrap();
            assert_eq!(node.r#ref, 2);
            assert!(repaired);
        }
        assert!(resolve_write(
            &tree,
            &Target {
                role: "button".into(),
                name: "ad".into(),
                ..Default::default()
            }
        )
        .is_err());
        tree.root.children[0].name = "Cart (3) $50.00".into();
        let (node, repaired) = resolve_write(
            &tree,
            &Target {
                role: "button".into(),
                name: "Cart (2) $45.00".into(),
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(node.r#ref, 2);
        assert!(repaired);
        tree.root.children[1].name = "Cart (4) $60.00".into();
        assert!(resolve_write(
            &tree,
            &Target {
                role: "button".into(),
                name: "Cart (2) $45.00".into(),
                ..Default::default()
            }
        )
        .is_err());
        tree.root.children.retain(|n| n.r#ref == 2);
        let (_, repaired) = resolve_write(
            &tree,
            &Target {
                role: "button".into(),
                name: "Basket".into(),
                ..Default::default()
            },
        )
        .unwrap();
        assert!(repaired);
    }

    #[test]
    fn normalized_write_matches_cannot_select_the_first_of_duplicate_labels() {
        let mut tree = tree();
        tree.root.children[0].name = "Add to Cart".into();
        tree.root.children[1].role = "button".into();
        tree.root.children[1].name = "Add-to-Cart!".into();
        assert!(resolve_write(
            &tree,
            &Target {
                role: "button".into(),
                name: "add to cart".into(),
                ..Default::default()
            }
        )
        .is_err());
        // Explicit exact selectors retain ordinal behavior.
        assert_eq!(
            resolve_write(
                &tree,
                &Target {
                    role: "button".into(),
                    name: "Add to Cart".into(),
                    ..Default::default()
                }
            )
            .unwrap()
            .0
            .r#ref,
            2
        );
    }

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

/// Shared application identity and persistent storage root.
pub const APP_NAME: &str = "webjit";
pub fn data_dir() -> std::path::PathBuf {
    std::env::var_os("XDG_DATA_HOME")
        .filter(|v| !v.is_empty())
        .map(std::path::PathBuf::from)
        .or_else(|| directories::BaseDirs::new().map(|base| base.data_dir().to_owned()))
        .unwrap_or_else(|| {
            std::env::temp_dir().join(format!("webjit-{}", unsafe { libc::getuid() }))
        })
        .join(APP_NAME)
}

/// The JIT switch controls recording and compilation.
pub fn jit_enabled() -> bool {
    std::env::var("WEBJIT_JIT").as_deref() != Ok("0")
}
pub fn atlas_dir() -> std::path::PathBuf {
    data_dir().join("atlas")
}
