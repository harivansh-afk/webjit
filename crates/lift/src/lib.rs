//! Lift a page into a typed [`Tree`] and render it within a token budget.
//!
//! Defaults to `Accessibility.getFullAXTree`; `WEBJIT_LIFT=apc` selects the experimental
//! annotated-page-content lifter. Both use backend DOM node ids as action refs.

pub mod apc;
mod apc_dom;
mod apc_layout;

use std::collections::{HashMap, HashSet};

use anyhow::{Context, Result};
use webjit_cdp::Page;
use webjit_core::{Node, Tree};
use serde_json::{json, Value};

/// Roles with no meaning for a reader: dropped, children spliced into the parent.
/// Chrome's layout-table roles are presentational tables used for page layout (Hacker News).
const DROP_ROLES: &[&str] = &[
    "InlineTextBox",
    "LineBreak",
    "none",
    "presentation",
    "LabelText",
    "LayoutTable",
    "LayoutTableRow",
    "LayoutTableCell",
];
const SPLICE_UNNAMED: &[&str] = &["generic", "group", "Section", "Pre", "Div", "Span"];
pub const INTERACTIVE: &[&str] = &[
    "button",
    "link",
    "textbox",
    "searchbox",
    "combobox",
    "checkbox",
    "radio",
    "switch",
    "slider",
    "spinbutton",
    "menuitem",
    "menuitemcheckbox",
    "menuitemradio",
    "tab",
    "option",
    "listbox",
    "textarea",
    "treeitem",
    "MenuListPopup",
];
const STATE_PROPS: &[&str] = &[
    "focused",
    "disabled",
    "checked",
    "expanded",
    "selected",
    "pressed",
    "required",
    "readonly",
    "invalid",
    "modal",
    "busy",
    "multiselectable",
    "hasPopup",
];

/// Raw CDP material for a fixture: `{url, title, ax: Accessibility.getFullAXTree result}`.
pub async fn raw_snapshot(page: &Page) -> Result<Value> {
    page.cmd("Accessibility.enable", json!({})).await.ok();
    let ax = page.cmd("Accessibility.getFullAXTree", json!({})).await?;
    let meta = page
        .eval("({url: location.href, title: document.title})")
        .await
        .unwrap_or(Value::Null);
    Ok(json!({"url": meta["url"], "title": meta["title"], "ax": ax}))
}

/// Build a tree from fixture material produced by [`raw_snapshot`].
pub fn tree_from_raw(raw: &Value) -> Result<Tree> {
    build_tree(
        &raw["ax"],
        raw["url"].as_str().unwrap_or_default(),
        raw["title"].as_str().unwrap_or_default(),
    )
}

/// Full typed tree of the page's main frame.
pub async fn snapshot(page: &Page) -> Result<Tree> {
    match std::env::var("WEBJIT_LIFT").as_deref().unwrap_or("ax") {
        "ax" => ax_snapshot(page).await,
        "apc" => apc::snapshot(page).await,
        other => anyhow::bail!("unknown WEBJIT_LIFT {other:?}; expected ax or apc"),
    }
}

/// Explicit AX source, independent of WEBJIT_LIFT.
pub async fn ax_snapshot(page: &Page) -> Result<Tree> {
    page.cmd("Accessibility.enable", json!({})).await.ok();
    let ax = page.cmd("Accessibility.getFullAXTree", json!({})).await?;
    let meta = page
        .eval("({url: location.href, title: document.title})")
        .await
        .unwrap_or(Value::Null);
    build_tree(
        &ax,
        meta["url"].as_str().unwrap_or_default(),
        meta["title"].as_str().unwrap_or_default(),
    )
}

fn build_tree(ax: &Value, url: &str, title: &str) -> Result<Tree> {
    let nodes = ax["nodes"].as_array().context("nodes")?;
    let mut by_id: HashMap<&str, &Value> = HashMap::new();
    let mut has_parent: HashSet<&str> = HashSet::new();
    for n in nodes {
        if let Some(id) = n["nodeId"].as_str() {
            by_id.insert(id, n);
        }
        for c in n["childIds"].as_array().into_iter().flatten() {
            if let Some(c) = c.as_str() {
                has_parent.insert(c);
            }
        }
    }
    let root_id = nodes
        .iter()
        .find(|n| {
            n["nodeId"]
                .as_str()
                .map(|i| !has_parent.contains(i))
                .unwrap_or(false)
        })
        .and_then(|n| n["nodeId"].as_str())
        .context("no root")?;
    let mut counter = 1_000_000_u64;
    let root = build(root_id, &by_id, &mut counter).unwrap_or_default();
    Ok(Tree {
        url: url.to_string(),
        title: title.to_string(),
        root,
    })
}

fn build(id: &str, by_id: &HashMap<&str, &Value>, counter: &mut u64) -> Option<Node> {
    let n = by_id.get(id)?;
    let role = n["role"]["value"].as_str().unwrap_or("generic").to_string();
    let mut children = Vec::new();
    for c in n["childIds"].as_array().into_iter().flatten() {
        if let Some(cid) = c.as_str() {
            if let Some(child) = build(cid, by_id, counter) {
                if child.role == "__splice__" {
                    children.extend(child.children);
                } else {
                    children.push(child);
                }
            }
        }
    }
    let ignored = n["ignored"].as_bool().unwrap_or(false);
    if ignored || DROP_ROLES.contains(&role.as_str()) {
        return Some(Node {
            role: "__splice__".into(),
            children,
            ..Default::default()
        });
    }
    let mut name = n["name"]["value"]
        .as_str()
        .unwrap_or_default()
        .trim()
        .to_string();
    if role == "checkbox"
        && name.contains('|')
        && name
            .split('|')
            .next()
            .is_some_and(|v| v.parse::<f64>().is_ok())
    {
        if let Some(label) = n["description"]["value"]
            .as_str()
            .filter(|s| !s.trim().is_empty())
        {
            name = label.trim().to_string();
        } else if let Some(label) = children
            .iter()
            .find(|c| c.role == "text" && !c.name.is_empty())
        {
            name = label.name.clone();
        }
    }
    // AX exposes number/range values as JSON numbers, text/select values as strings.
    let value = match &n["value"]["value"] {
        Value::String(s) => Some(s.trim().to_string()),
        Value::Number(n) => Some(n.to_string()),
        _ => None,
    };
    let mut href = None;
    let mut states = Vec::new();
    for p in n["properties"].as_array().into_iter().flatten() {
        let pname = p["name"].as_str().unwrap_or_default();
        let pv = &p["value"]["value"];
        if pname == "url" {
            href = pv.as_str().map(str::to_string);
        } else if STATE_PROPS.contains(&pname) {
            match pv {
                Value::Bool(true) => states.push(pname.to_string()),
                Value::String(s) if s != "false" && s != "none" => states.push(if s == "true" {
                    pname.to_string()
                } else {
                    format!("{pname}={s}")
                }),
                _ => {}
            }
        } else if pname == "hidden" && pv.as_bool() == Some(true) {
            return Some(Node {
                role: "__splice__".into(),
                children: vec![],
                ..Default::default()
            });
        }
    }
    if name.is_empty() && value.is_none() && SPLICE_UNNAMED.contains(&role.as_str()) {
        return Some(Node {
            role: "__splice__".into(),
            children,
            ..Default::default()
        });
    }
    let r = n["backendDOMNodeId"].as_u64().unwrap_or_else(|| {
        *counter += 1;
        *counter
    });
    let role = match role.as_str() {
        "StaticText" => "text".to_string(),
        "RootWebArea" => "document".to_string(),
        other => other.to_string(),
    };
    Some(Node {
        r#ref: r,
        role,
        name,
        value,
        href,
        states,
        children,
    })
}

/// One line of page structure so programs read the right container instead of guessing:
/// `structure: main, navigation x2, banner | tables: 1 (30 rows) | lists: 2 (12, 5 items) |
/// forms: 1 (textbox "Username", textbox "Password", button "Login") | headings: 4`
pub fn structure(tree: &Tree) -> String {
    use std::collections::BTreeMap;
    let mut landmarks: BTreeMap<&str, usize> = BTreeMap::new();
    let mut tables: Vec<usize> = Vec::new();
    let mut lists: Vec<usize> = Vec::new();
    let mut forms: Vec<String> = Vec::new();
    let mut headings = 0usize;
    for n in tree.root.walk() {
        match n.role.as_str() {
            "main" | "navigation" | "banner" | "contentinfo" | "search" | "complementary"
            | "region" | "article" | "dialog" | "alertdialog" => {
                *landmarks.entry(n.role.as_str()).or_default() += 1;
            }
            "table" | "grid" => tables.push(
                n.children.iter().filter(|c| c.role == "row").count()
                    + n.children
                        .iter()
                        .filter(|c| c.role == "rowgroup")
                        .map(|g| g.children.len())
                        .sum::<usize>(),
            ),
            "list" => lists.push(n.children.iter().filter(|c| c.role == "listitem").count()),
            "heading" => headings += 1,
            "form" => {
                let fields: Vec<String> = n
                    .walk()
                    .filter(|c| INTERACTIVE.contains(&c.role.as_str()))
                    .take(6)
                    .map(|c| format!("{} {}", c.role, webjit_core::quote(&c.name)))
                    .collect();
                forms.push(fields.join(", "));
            }
            _ => {}
        }
    }
    let mut parts = Vec::new();
    for dialog in tree
        .root
        .walk()
        .filter(|n| matches!(n.role.as_str(), "dialog" | "alertdialog"))
    {
        parts.push(format!(
            "{} {}",
            dialog.role,
            webjit_core::quote(&clip(&dialog.name, 120))
        ));
    }
    if !landmarks.is_empty() {
        parts.push(
            landmarks
                .iter()
                .map(|(k, v)| {
                    if *v > 1 {
                        format!("{k} x{v}")
                    } else {
                        k.to_string()
                    }
                })
                .collect::<Vec<_>>()
                .join(", "),
        );
    }
    if !tables.is_empty() {
        parts.push(format!(
            "tables: {} ({} rows)",
            tables.len(),
            tables
                .iter()
                .map(|r| r.to_string())
                .collect::<Vec<_>>()
                .join(", ")
        ));
    }
    if !lists.is_empty() {
        parts.push(format!(
            "lists: {} ({} items)",
            lists.len(),
            lists
                .iter()
                .take(8)
                .map(|r| r.to_string())
                .collect::<Vec<_>>()
                .join(", ")
        ));
    }
    if !forms.is_empty() {
        parts.push(format!(
            "forms: {} ({})",
            forms.len(),
            forms
                .iter()
                .take(3)
                .cloned()
                .collect::<Vec<_>>()
                .join(" ; ")
        ));
    }
    if headings > 0 {
        parts.push(format!("headings: {headings}"));
    }
    if parts.is_empty() {
        String::new()
    } else {
        format!("structure: {}\n", parts.join(" | "))
    }
}

/// Render within `budget_tokens` (4 chars per token). Drops long static text first, then
/// folds runs of same-role siblings, then truncates with a count of omitted lines.
/// `interactive_only` keeps controls, headings and their ancestors.
pub fn compact(tree: &Tree, budget_tokens: usize, interactive_only: bool) -> String {
    let budget = budget_tokens * 4;
    let mut keep: Option<HashSet<u64>> = None;
    if interactive_only {
        let mut set = HashSet::new();
        fn mark(n: &Node, path: &mut Vec<u64>, set: &mut HashSet<u64>) {
            path.push(n.r#ref);
            let is_hit =
                INTERACTIVE.contains(&n.role.as_str()) || n.role == "heading" || n.href.is_some();
            if is_hit {
                set.extend(path.iter().copied());
            }
            for c in &n.children {
                mark(c, path, set);
            }
            path.pop();
        }
        mark(&tree.root, &mut Vec::new(), &mut set);
        keep = Some(set);
    }
    let head = format!(
        "url {}\ntitle {}\n{}",
        clip(&tree.url, 100),
        webjit_core::quote(&clip(&tree.title, 120)),
        clip(&structure(tree), 600) + "\n"
    );
    for text_cap in [200usize, 80, 40, 0] {
        let mut lines = Vec::new();
        let mut emitted = HashSet::new();
        let mut dialog_used = 0;
        for role in ["dialog", "alertdialog", "main"] {
            for node in tree.root.walk().filter(|n| n.role == role) {
                if emitted.contains(&node.r#ref) {
                    continue;
                }
                let mut section = Vec::new();
                render(node, 0, text_cap, keep.as_ref(), &mut section, &emitted);
                let cap = if role == "main" {
                    usize::MAX
                } else {
                    (budget / 2).saturating_sub(dialog_used)
                };
                let mut used = 0;
                let mut omitted = 0;
                for line in section {
                    if used + line.len() < cap {
                        used += line.len() + 1;
                        lines.push(line);
                    } else {
                        omitted += 1;
                    }
                }
                if role != "main" {
                    dialog_used += used;
                }
                if omitted > 0 {
                    lines.push(format!(
                        "... {omitted} more {role} lines (use focus or full)"
                    ));
                }
                emitted.extend(node.walk().map(|n| n.r#ref));
            }
        }
        render(&tree.root, 0, text_cap, keep.as_ref(), &mut lines, &emitted);
        let body = lines.join("\n");
        if head.len() + body.len() <= budget || text_cap == 0 {
            if head.len() + body.len() <= budget {
                return head + &body;
            }
            let mut out = head.clone();
            let mut used = head.len();
            let mut shown = 0;
            for l in &lines {
                if used + l.len() + 40 > budget {
                    continue;
                }
                out.push_str(l);
                out.push('\n');
                used += l.len() + 1;
                shown += 1;
            }
            out.push_str(&format!(
                "... {} more lines (use focus or full)",
                lines.len() - shown
            ));
            return out;
        }
    }
    head
}

fn clip(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        s.to_string()
    } else {
        s.chars().take(max.saturating_sub(1)).collect::<String>() + "…"
    }
}

fn render(
    n: &Node,
    depth: usize,
    text_cap: usize,
    keep: Option<&HashSet<u64>>,
    out: &mut Vec<String>,
    emitted: &HashSet<u64>,
) {
    if emitted.contains(&n.r#ref) {
        return;
    }
    if n.role == "image" && n.name.is_empty() {
        return;
    }
    if let Some(k) = keep {
        if !k.contains(&n.r#ref) {
            return;
        }
    }
    let mut node = n.clone();
    node.children.clear();
    if n.role == "text" {
        if text_cap == 0 {
            return;
        }
        if node.name.chars().count() > text_cap {
            node.name = node.name.chars().take(text_cap).collect::<String>() + "…";
        }
    }
    node.name = clip(&node.name, 120);
    node.href = node
        .href
        .filter(|h| !h.starts_with("data:"))
        .map(|h| clip(&h, 100));
    out.push(clip(
        &format!("{}{}", "  ".repeat(depth.min(12)), node.line()),
        300,
    ));
    // Facet groups can contain hundreds of values. Show the form's controls before
    // spending the remaining budget on expanded groups, so later facets stay discoverable.
    if text_cap < 200 && n.role == "form" {
        for group in [false, true] {
            for child in n.children.iter().filter(|c| (c.role == "group") == group) {
                render(child, depth + 1, text_cap, keep, out, emitted);
            }
        }
        return;
    }
    // Fold long runs of same-role siblings: keep the first eight, count the rest.
    let mut i = 0;
    while i < n.children.len() {
        let role = &n.children[i].role;
        let mut j = i;
        while j < n.children.len() && &n.children[j].role == role {
            j += 1;
        }
        let run = j - i;
        let popup = matches!(n.role.as_str(), "combobox" | "listbox" | "MenuListPopup");
        let limit = if (popup && role == "option" && run > 8) || (run > 12 && text_cap < 200) {
            8
        } else {
            run
        };
        for c in &n.children[i..i + limit] {
            render(c, depth + 1, text_cap, keep, out, emitted);
        }
        if limit < run {
            out.push(format!(
                "{}... {} more {}",
                "  ".repeat(depth + 1),
                run - limit,
                role
            ));
        }
        i = j;
    }
}

/// Line diff of two compact renders: `+` added, `-` removed, unchanged lines dropped.
pub fn diff(before: &str, after: &str) -> String {
    let a: HashSet<&str> = before.lines().collect();
    let b: HashSet<&str> = after.lines().collect();
    let mut out = Vec::new();
    for l in before.lines() {
        if !b.contains(l) {
            out.push(format!("- {}", l.trim_start()));
        }
    }
    for l in after.lines() {
        if !a.contains(l) {
            out.push(format!("+ {}", l.trim_start()));
        }
    }
    out.join("\n")
}
