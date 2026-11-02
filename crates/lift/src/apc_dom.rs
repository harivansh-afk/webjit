//! Attribute enrichment for information absent from APC (heading level and ARIA states).
//! APC owns tree structure and refs. This never calls Accessibility or adds DOM-only nodes.
use bdu_core::Node;
use serde_json::Value;
use std::collections::HashMap;

type Attributes = HashMap<String, String>;
fn attrs(node: &Value) -> Attributes {
    node["attributes"]
        .as_array()
        .map(|a| {
            a.as_chunks::<2>()
                .0
                .iter()
                .filter_map(|p| Some((p[0].as_str()?.into(), p[1].as_str()?.into())))
                .collect()
        })
        .unwrap_or_default()
}
fn collect<'a>(
    n: &'a Value,
    nodes: &mut HashMap<u64, &'a Value>,
    ids: &mut HashMap<String, &'a Value>,
) {
    if let Some(id) = n["backendNodeId"].as_u64() {
        nodes.insert(id, n);
    }
    if let Some(id) = attrs(n).get("id") {
        ids.insert(id.clone(), n);
    }
    for key in ["children", "shadowRoots", "pseudoElements"] {
        for c in n[key].as_array().into_iter().flatten() {
            collect(c, nodes, ids);
        }
    }
    if n["contentDocument"].is_object() {
        collect(&n["contentDocument"], nodes, ids);
    }
}
fn normalize(s: &str) -> String {
    // Accessible names collapse HTML whitespace, but retain NBSP and other Unicode spaces.
    s.split_ascii_whitespace().collect::<Vec<_>>().join(" ")
}
fn name(n: &Value, ids: &HashMap<String, &Value>, depth: usize, referenced: bool) -> String {
    if depth > 32 {
        return String::new();
    }
    let a = attrs(n);
    if !referenced
        && (a.get("aria-hidden").is_some_and(|s| s == "true") || a.contains_key("hidden"))
    {
        return String::new();
    }
    if let Some(labelled) = a.get("aria-labelledby") {
        let names = labelled
            .split_whitespace()
            .filter_map(|id| ids.get(id))
            .map(|v| name(v, ids, depth + 1, true))
            .collect::<Vec<_>>()
            .join(" ");
        if !names.is_empty() {
            return names;
        }
    }
    if let Some(label) = a.get("aria-label").filter(|s| !s.is_empty()) {
        return label.clone();
    }
    if !referenced
        && (n["visibility"] == "hidden" || n["visibility"] == "collapse" || n["laidOut"] == false)
    {
        return String::new();
    }
    let tag_upper = n["nodeName"].as_str().unwrap_or("").to_uppercase();
    let tag = tag_upper.as_str();
    if tag == "IMG" {
        return a.get("alt").cloned().unwrap_or_default();
    }
    if n["nodeType"] == 3 {
        return if !referenced && n["rendered"].is_string() {
            n["rendered"].as_str().unwrap_or("").into()
        } else {
            n["nodeValue"].as_str().unwrap_or("").into()
        };
    }
    if tag == "SVG" {
        if let Some(title) = n["children"].as_array().into_iter().flatten().find(|c| {
            c["nodeName"]
                .as_str()
                .is_some_and(|s| s.eq_ignore_ascii_case("title"))
        }) {
            return name(title, ids, depth + 1, true);
        }
    }
    if tag.starts_with("::") {
        // Generated content may have a CSS accessibility text alternative.
        if let Some(alt) = n["content"]
            .as_str()
            .and_then(|s| s.split_once(" / ").map(|(_, alt)| alt))
        {
            return alt.trim_matches('"').into();
        }
        return n["rendered"].as_str().unwrap_or_default().into();
    }
    if tag == "INPUT"
        && a.get("type")
            .is_some_and(|s| ["button", "submit", "reset"].contains(&s.as_str()))
    {
        return a.get("value").cloned().unwrap_or_else(|| {
            if a.get("type").is_some_and(|s| s == "reset") {
                "Reset"
            } else {
                "Submit"
            }
            .into()
        });
    }
    if ["INPUT", "SELECT", "TEXTAREA"].contains(&tag) {
        return String::new();
    }
    let text = n["children"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|c| {
            let text = name(c, ids, depth + 1, referenced);
            let block = c["nodeType"] != 3
                && c["display"]
                    .as_str()
                    .is_some_and(|s| !s.is_empty() && !["inline", "contents"].contains(&s));
            if block && !text.is_empty() {
                format!(" {text} ")
            } else {
                text
            }
        })
        .collect::<String>();
    if !normalize(&text).is_empty() {
        text
    } else {
        a.get("title").cloned().unwrap_or_default()
    }
}

fn content_name(n: &crate::apc::proto::ContentNode, dom: &HashMap<u64, &Value>) -> String {
    use crate::apc::proto::content_attributes::ContentData;
    let Some(a) = &n.content_attributes else {
        return String::new();
    };
    if let Some(d) = a
        .common_ancestor_dom_node_id
        .and_then(|id| dom.get(&(id as u64)))
    {
        if attrs(d).get("aria-hidden").is_some_and(|s| s == "true") {
            return String::new();
        }
    }
    if let Some(label) = a.label.as_ref().filter(|s| !s.is_empty()) {
        return normalize(label);
    }
    match &a.content_data {
        Some(ContentData::TextData(t)) => t.text_content.clone().unwrap_or_default(),
        Some(ContentData::ImageData(i)) => i.image_caption.clone().unwrap_or_default(),
        Some(ContentData::SvgRootData(s)) => s.inner_text.clone().unwrap_or_default(),
        _ => {
            let mut out = String::new();
            let mut previous: Option<&crate::apc::proto::BoundingRect> = None;
            for c in &n.children_nodes {
                let text = content_name(c, dom);
                if text.is_empty() {
                    continue;
                }
                let bounds = c
                    .content_attributes
                    .as_ref()
                    .and_then(|a| a.geometry.as_ref())
                    .and_then(|g| g.outer_bounding_box.as_ref());
                let adjacent = previous.zip(bounds).is_some_and(|(p, b)| {
                    let right = p.x.unwrap_or(0) + p.width.unwrap_or(0);
                    (b.x.unwrap_or(0) - right).abs() <= 1
                        && (b.y.unwrap_or(0) - p.y.unwrap_or(0)).abs() <= 2
                });
                if !out.is_empty()
                    && !adjacent
                    && !out.ends_with(char::is_whitespace)
                    && !text.starts_with(char::is_whitespace)
                {
                    out.push(' ');
                }
                out.push_str(&text);
                previous = bounds;
            }
            out
        }
    }
}

pub(crate) fn enrich(root: &mut Node, dom: &Value, apc: Option<&crate::apc::proto::ContentNode>) {
    let mut nodes = HashMap::new();
    let mut ids = HashMap::new();
    collect(&dom["root"], &mut nodes, &mut ids);
    let mut names = HashMap::new();
    fn gather(
        n: &crate::apc::proto::ContentNode,
        dom: &HashMap<u64, &Value>,
        names: &mut HashMap<u64, String>,
    ) {
        if let Some(id) = n
            .content_attributes
            .as_ref()
            .filter(|a| {
                matches!(a.attribute_type, Some(5 | 9 | 22 | 24))
                    || a.aria_role.is_some_and(|r| ![0, 181].contains(&r))
            })
            .and_then(|a| a.common_ancestor_dom_node_id)
        {
            names
                .entry(id as u64)
                .or_insert_with(|| normalize(&content_name(n, dom)));
        }
        for c in &n.children_nodes {
            gather(c, dom, names);
        }
    }
    if let Some(apc) = apc {
        gather(apc, &nodes, &mut names);
    }
    let mut labels = HashMap::new();
    for d in nodes.values().filter(|n| n["nodeName"] == "LABEL") {
        let label = normalize(&name(d, &ids, 0, false));
        if let Some(target) = attrs(d)
            .get("for")
            .and_then(|id| ids.get(id))
            .and_then(|n| n["backendNodeId"].as_u64())
        {
            labels.insert(target, label.clone());
        }
        fn nested(d: &Value, label: &str, labels: &mut HashMap<u64, String>) {
            if matches!(
                d["nodeName"].as_str(),
                Some("INPUT" | "SELECT" | "TEXTAREA")
            ) {
                if let Some(id) = d["backendNodeId"].as_u64() {
                    labels.insert(id, label.into());
                }
            }
            for c in d["children"].as_array().into_iter().flatten() {
                nested(c, label, labels);
            }
        }
        nested(d, &label, &mut labels);
    }
    fn visit(
        n: &mut Node,
        names: &HashMap<u64, String>,
        labels: &HashMap<u64, String>,
        nodes: &HashMap<u64, &Value>,
        ids: &HashMap<String, &Value>,
    ) {
        if let Some(d) = nodes.get(&n.r#ref) {
            let a = attrs(d);
            if let Some(role) = a
                .get("role")
                .filter(|s| !["none", "presentation"].contains(&s.as_str()))
            {
                n.role = role.split_whitespace().next().unwrap_or("generic").into();
            }
            if n.role == "heading" {
                let level = a.get("aria-level").cloned().or_else(|| {
                    d["nodeName"]
                        .as_str()
                        .and_then(|s| s.strip_prefix('H'))
                        .filter(|s| ["1", "2", "3", "4", "5", "6"].contains(s))
                        .map(str::to_owned)
                });
                if let Some(level) = level {
                    n.states.push(format!("level={level}"));
                }
            }
            for state in ["disabled", "checked", "expanded", "selected", "pressed"] {
                if let Some(v) = a.get(&format!("aria-{state}")) {
                    n.states
                        .retain(|s| s != state && !s.starts_with(&format!("{state}=")));
                    if v == "true" {
                        n.states.push(state.into());
                    } else if v != "false" {
                        n.states.push(format!("{state}={v}"));
                    }
                }
            }
            if [
                "button",
                "link",
                "textbox",
                "searchbox",
                "combobox",
                "checkbox",
                "radio",
                "heading",
                "image",
            ]
            .contains(&n.role.as_str())
            {
                let explicit_name =
                    a.contains_key("aria-label") || a.contains_key("aria-labelledby");
                let computed = if explicit_name {
                    normalize(&name(d, ids, 0, false))
                } else {
                    names
                        .get(&n.r#ref)
                        .filter(|s| !s.is_empty())
                        .cloned()
                        .unwrap_or_else(|| normalize(&name(d, ids, 0, false)))
                };
                // Text inputs/selects are named by labels, never their descendant options.
                let control = ["textbox", "searchbox", "combobox", "checkbox", "radio"]
                    .contains(&n.role.as_str());
                let explicit = a.contains_key("aria-label") || a.contains_key("aria-labelledby");
                if control && !explicit {
                    n.name = labels
                        .get(&n.r#ref)
                        .cloned()
                        .or_else(|| a.get("title").cloned())
                        .or_else(|| a.get("placeholder").cloned())
                        .or_else(|| a.get("aria-placeholder").cloned())
                        .unwrap_or_default();
                } else if !computed.is_empty() {
                    n.name = computed;
                }
            }
        }
        for c in &mut n.children {
            visit(c, names, labels, nodes, ids);
        }
    }
    visit(root, &names, &labels, &nodes, &ids);
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    #[test]
    fn preserves_refs_and_enriches_levels_aria_and_names() {
        let mut root = Node {
            r#ref: 1,
            role: "document".into(),
            children: vec![
                Node {
                    r#ref: 2,
                    role: "heading".into(),
                    ..Default::default()
                },
                Node {
                    r#ref: 3,
                    role: "checkbox".into(),
                    name: "Wrong".into(),
                    ..Default::default()
                },
                Node {
                    r#ref: 4,
                    role: "link".into(),
                    ..Default::default()
                },
            ],
            ..Default::default()
        };
        let dom = json!({"root":{"backendNodeId":1,"children":[
            {"backendNodeId":2,"nodeName":"H3","children":[{"nodeType":3,"nodeValue":"Hello"}]},
            {"backendNodeId":3,"nodeName":"INPUT","attributes":["id","choice","role","button","aria-checked","mixed","aria-expanded","true"]},
            {"nodeName":"LABEL","attributes":["for","choice"],"children":[{"nodeType":3,"nodeValue":"Choice"}]},
            {"backendNodeId":4,"nodeName":"A","children":[{"nodeType":3,"nodeValue":"["},{"nodeType":3,"nodeValue":"1"},{"nodeType":3,"nodeValue":"]"},{"attributes":["aria-hidden","true"],"children":[{"nodeType":3,"nodeValue":"icon"}]}]}
        ]}});
        enrich(&mut root, &dom, None);
        assert_eq!(root.children[0].name, "Hello");
        assert_eq!(root.children[0].states, ["level=3"]);
        assert_eq!(root.children[1].role, "button");
        assert_eq!(root.children[1].states, ["checked=mixed", "expanded"]);
        assert_eq!(root.children[2].name, "[1]");
        assert_eq!(root.children[2].r#ref, 4);
        assert_eq!(root.children.len(), 3);
    }
}
