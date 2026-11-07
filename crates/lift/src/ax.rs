//! Validated, bounded AX materialization.
use crate::INTERACTIVE;
use anyhow::{Context, Result};
use serde_json::Value;
use std::collections::{HashMap, HashSet};
use webjit_core::{Node, Tree};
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

// Bound the produced tree too: downstream Node consumers recurse over this value.
pub(crate) const MAX_DEPTH: usize = 96;
pub(crate) const MAX_NODES: usize = 100_000;
const MAX_TEXT_BYTES: usize = 16 * 1024 * 1024;

pub(crate) fn build_tree(ax: &Value, url: &str, title: &str) -> Result<Tree> {
    let nodes = ax["nodes"]
        .as_array()
        .context("AX nodes missing; retry the page observation")?;
    let mut partial = ax["partial"] == true || nodes.len() > MAX_NODES;
    let mut by_id = HashMap::new();
    let mut has_parent = HashSet::new();
    let mut edges = 0usize;
    for n in nodes.iter().take(MAX_NODES) {
        if let Some(id) = n["nodeId"].as_str() {
            partial |= by_id.insert(id, n).is_some();
        } else {
            partial = true;
        }
        for c in n["childIds"].as_array().into_iter().flatten() {
            edges += 1;
            if edges > MAX_NODES * 4 {
                partial = true;
                break;
            }
            if let Some(c) = c.as_str() {
                has_parent.insert(c);
            } else {
                partial = true;
            }
        }
    }
    let root_id = nodes
        .iter()
        .find_map(|n| n["nodeId"].as_str().filter(|i| !has_parent.contains(i)))
        .or_else(|| {
            partial = true;
            nodes.first().and_then(|n| n["nodeId"].as_str())
        });
    // Iterative postorder validates cycles, duplicate children, missing ids and
    // depth before constructing any recursive Node values.
    let mut visited = HashSet::new();
    let mut pending = Vec::new();
    let mut built: HashMap<&str, Node> = HashMap::new();
    if let Some(root) = root_id {
        pending.push((root, 0, false));
    }
    let mut counter = 1_000_000;
    let mut text_bytes = 0usize;
    while let Some((id, depth, finish)) = pending.pop() {
        let Some(n) = by_id.get(id) else {
            partial = true;
            continue;
        };
        if !finish {
            if depth >= MAX_DEPTH || !visited.insert(id) {
                partial = true;
                continue;
            }
            // Check browser-provided text lengths before allocating owned fields.
            let size = n["role"]["value"].as_str().map_or(0, str::len)
                + ["name", "value", "description"]
                    .iter()
                    .filter_map(|key| n[*key]["value"].as_str())
                    .map(str::len)
                    .sum::<usize>()
                + n["properties"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(|p| p["value"]["value"].as_str())
                    .map(str::len)
                    .sum::<usize>();
            text_bytes = text_bytes.saturating_add(size);
            if text_bytes > MAX_TEXT_BYTES {
                partial = true;
                break;
            }
            pending.push((id, depth, true));
            if let Some(children) = n["childIds"].as_array() {
                for child in children.iter().rev().take(MAX_NODES) {
                    if let Some(child) = child.as_str() {
                        if pending.len() < MAX_NODES {
                            pending.push((child, depth + 1, false));
                        } else {
                            partial = true;
                        }
                    }
                }
                partial |= children.len() > MAX_NODES;
            }
        } else {
            let mut children = Vec::new();
            for cid in n["childIds"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(Value::as_str)
            {
                if let Some(child) = built.remove(cid) {
                    if child.role == "__splice__" {
                        children.extend(child.children);
                    } else {
                        children.push(child);
                    }
                } else {
                    partial = true;
                }
            }
            built.insert(id, build_node(n, children, &mut counter));
        }
    }
    partial |= visited.len() != by_id.len();
    let mut root = root_id.and_then(|id| built.remove(id)).unwrap_or_default();
    if partial {
        root.states.push("partial".into());
    }
    Ok(Tree {
        url: url.to_owned(),
        title: title.to_owned(),
        root,
    })
}

fn build_node(n: &Value, children: Vec<Node>, counter: &mut u64) -> Node {
    let role = n["role"]["value"].as_str().unwrap_or("generic").to_string();
    let ignored = n["ignored"].as_bool().unwrap_or(false);
    if ignored || DROP_ROLES.contains(&role.as_str()) {
        return Node {
            role: "__splice__".into(),
            children,
            ..Default::default()
        };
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
                Value::Bool(false)
                    if matches!(
                        pname,
                        "disabled" | "checked" | "pressed" | "selected" | "expanded"
                    ) =>
                {
                    states.push(format!("{pname}=false"))
                }
                Value::String(s)
                    if s == "false"
                        && matches!(pname, "checked" | "pressed" | "selected" | "expanded") =>
                {
                    states.push(format!("{pname}=false"))
                }
                Value::String(s) if s != "false" && s != "none" => states.push(if s == "true" {
                    pname.to_string()
                } else {
                    format!("{pname}={s}")
                }),
                _ => {}
            }
        } else if pname == "hidden" && pv.as_bool() == Some(true) {
            return Node {
                role: "__splice__".into(),
                children: vec![],
                ..Default::default()
            };
        }
    }
    if INTERACTIVE.contains(&role.as_str())
        && !states
            .iter()
            .any(|s| s == "disabled" || s == "disabled=false")
    {
        states.push("disabled=false".into());
    }
    if name.is_empty() && value.is_none() && SPLICE_UNNAMED.contains(&role.as_str()) {
        return Node {
            role: "__splice__".into(),
            children,
            ..Default::default()
        };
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
    Node {
        r#ref: r,
        role,
        name,
        value,
        href,
        states,
        children,
    }
}
