//! Budgeted rendering with emitted-reference coverage metadata.
use crate::{ax::MAX_DEPTH, INTERACTIVE};
use serde_json::{json, Value};
use std::collections::{HashMap, HashSet};
use webjit_core::{Node, Tree};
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
pub struct Compact {
    pub text: String,
    pub completeness: Value,
}
pub fn compact(tree: &Tree, budget_tokens: usize, interactive_only: bool) -> String {
    compact_observation(tree, budget_tokens, interactive_only).text
}
pub fn compact_observation(tree: &Tree, budget_tokens: usize, interactive_only: bool) -> Compact {
    let (text, omitted) = compact_body(tree, budget_tokens.saturating_sub(45), interactive_only);
    let status = content_status(tree, omitted);
    let marker = if status["complete"] == true {
        "completeness=complete".to_owned()
    } else {
        format!(
            "completeness={} reason={} continuation={}",
            if tree.root.states.iter().any(|s| s == "budget") {
                "incomplete"
            } else {
                "partial"
            },
            status["reason"].as_str().unwrap_or("budget"),
            status["continuation"]["command"]
        )
    };
    Compact {
        text: format!("{text}\n{marker}"),
        completeness: status,
    }
}

/// Completeness is about the represented content, including folded/filtered nodes.
pub fn completeness(tree: &Tree, brief: Option<&str>) -> Value {
    let omitted = brief.is_some_and(|text| {
        // Parse delivered lines once. Labels are compared only on their own line,
        // so identical labels elsewhere cannot hide truncation.
        let lines: HashMap<u64, &str> = text
            .lines()
            .filter_map(|line| {
                let line = line.trim_start();
                let (reference, _) = line.strip_prefix('e')?.split_once(' ')?;
                Some((reference.parse().ok()?, line))
            })
            .collect();
        tree.root
            .walk()
            .filter(|n| !(n.role == "image" && n.name.is_empty()))
            .any(|n| {
                lines.get(&n.r#ref).is_none_or(|line| {
                    (!n.name.is_empty() && !line.contains(&webjit_core::quote(&n.name)))
                        || n.value
                            .as_ref()
                            .is_some_and(|v| !line.contains(&webjit_core::quote(v)))
                })
            })
    });
    content_status(tree, omitted)
}
fn content_status(tree: &Tree, omitted: bool) -> Value {
    let partial = tree.root.states.iter().any(|s| s == "partial");
    let reason = if tree.root.states.iter().any(|s| s == "budget") {
        Some("budget")
    } else if tree.root.states.iter().any(|s| s == "pending_render") {
        Some("pending_render")
    } else if tree.root.states.iter().any(|s| s == "cross-origin") {
        Some("cross-origin")
    } else if partial {
        Some("partial_tree")
    } else if omitted {
        Some("budget")
    } else {
        None
    };
    json!({"complete":reason.is_none(), "reason":reason,
        "continuation":reason.map(|_| json!({"command":["get","text"]}))})
}

struct RenderLine {
    text: String,
    reference: Option<u64>,
    full: bool,
}
impl RenderLine {
    fn note(text: String) -> Self {
        Self {
            text,
            reference: None,
            full: false,
        }
    }
}
fn compact_body(tree: &Tree, budget_tokens: usize, interactive_only: bool) -> (String, bool) {
    let expected = tree
        .root
        .walk()
        .filter(|n| !(n.role == "image" && n.name.is_empty()))
        .count();
    let covered = |lines: &[RenderLine]| {
        lines
            .iter()
            .filter(|l| l.full)
            .filter_map(|l| l.reference)
            .collect::<HashSet<_>>()
            .len()
            == expected
    };
    let budget = budget_tokens.saturating_mul(4);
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
                    if used + line.text.len() < cap && lines.len() < 8192 {
                        used += line.text.len() + 1;
                        lines.push(line);
                    } else {
                        omitted += 1;
                    }
                }
                if role != "main" {
                    dialog_used += used;
                }
                if omitted > 0 {
                    lines.push(RenderLine::note(format!(
                        "... {omitted} more {role} lines (use get text or snapshot --full)"
                    )));
                }
                emitted.extend(node.walk().map(|n| n.r#ref));
            }
        }
        render(&tree.root, 0, text_cap, keep.as_ref(), &mut lines, &emitted);
        if tree.root.children.is_empty() {
            // A genuinely empty document is complete evidence, not a budget.
            lines.push(RenderLine::note(
                "(empty document: no content rendered)".into(),
            ));
        }
        let body = lines
            .iter()
            .map(|l| l.text.as_str())
            .collect::<Vec<_>>()
            .join("\n");
        if head.len() + body.len() <= budget || text_cap == 0 {
            if head.len() + body.len() <= budget {
                let omitted = !covered(&lines);
                return (head + &body, omitted);
            }
            let mut out = head.clone();
            let mut used = head.len();
            let mut shown = 0;
            let mut refs = HashSet::new();
            for l in &lines {
                if used + l.text.len() + 40 > budget {
                    continue;
                }
                out.push_str(&l.text);
                if l.full {
                    if let Some(r) = l.reference {
                        refs.insert(r);
                    }
                }
                out.push('\n');
                used += l.text.len() + 1;
                shown += 1;
            }
            out.push_str(&format!(
                "... {} more lines (use get text or snapshot --full)",
                lines.len() - shown
            ));
            return (out, refs.len() != expected);
        }
    }
    (head, true)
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
    out: &mut Vec<RenderLine>,
    emitted: &HashSet<u64>,
) {
    if out.len() >= 8192 || depth >= MAX_DEPTH || emitted.contains(&n.r#ref) {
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
    // The document's own URL is already in the header: filtering a data: URL
    // or clipping a long one there is not omitted page content.
    let href = n
        .href
        .as_deref()
        .filter(|h| n.role != "document" && !h.starts_with("data:"));
    let mut node = Node {
        r#ref: n.r#ref,
        role: n.role.clone(),
        name: clip(
            &n.name,
            120.min(if n.role == "text" {
                text_cap
            } else {
                usize::MAX
            }),
        ),
        value: n.value.as_ref().map(|v| clip(v, 80)),
        href: href.map(|h| clip(h, 100)),
        states: n.states.clone(),
        children: Vec::new(),
    };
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
    if INTERACTIVE.contains(&n.role.as_str()) {
        // State is evidence: budget labels/URLs/values, never clip the state suffix.
        node.value = node.value.map(|v| clip(&v, 80));
        node.href = node.href.map(|h| clip(&h, 60));
        let text = format!("{}{}", "  ".repeat(depth.min(12)), node.line());
        out.push(RenderLine {
            text,
            reference: Some(n.r#ref),
            full: node.name == n.name && node.value == n.value && node.href.as_deref() == href,
        });
    } else {
        let line = format!("{}{}", "  ".repeat(depth.min(12)), node.line());
        let text = clip(&line, 300);
        let full = text == line
            && node.name == n.name
            && node.value == n.value
            && node.href.as_deref() == href;
        out.push(RenderLine {
            text,
            reference: Some(n.r#ref),
            full,
        });
    }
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
            out.push(RenderLine::note(format!(
                "{}... {} more {}",
                "  ".repeat((depth + 1).min(12)),
                run - limit,
                role
            )));
        }
        i = j;
    }
}
