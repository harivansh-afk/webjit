//! Attribute enrichment for information absent from APC (heading level and ARIA states).
//! APC owns tree structure and refs. This never calls Accessibility or adds DOM-only nodes.
use webjit_core::Node;
use serde_json::Value;
use std::collections::{HashMap, HashSet};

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
/// Index DOM nodes by backend id and element id. `excluded` collects every node inside an
/// `aria-hidden="true"` subtree or the non-summary content of a closed `<details>`: AX omits
/// both, and the lifted tree follows it.
fn collect<'a>(
    n: &'a Value,
    hidden: bool,
    nodes: &mut HashMap<u64, &'a Value>,
    ids: &mut HashMap<String, &'a Value>,
    excluded: &mut HashSet<u64>,
) {
    let a = attrs(n);
    let hidden = hidden || a.get("aria-hidden").is_some_and(|s| s == "true");
    if let Some(id) = n["backendNodeId"].as_u64() {
        nodes.insert(id, n);
        if hidden {
            excluded.insert(id);
        }
    }
    if let Some(id) = a.get("id") {
        ids.insert(id.clone(), n);
    }
    let closed = n["nodeName"] == "DETAILS" && !a.contains_key("open");
    for key in ["children", "shadowRoots", "pseudoElements"] {
        for c in n[key].as_array().into_iter().flatten() {
            let hidden = hidden || (closed && c["nodeName"] != "SUMMARY");
            collect(c, hidden, nodes, ids, excluded);
        }
    }
    if n["contentDocument"].is_object() {
        collect(&n["contentDocument"], hidden, nodes, ids, excluded);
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
    let tag_upper = n["nodeName"].as_str().unwrap_or("").to_uppercase();
    let tag = tag_upper.as_str();
    if tag == "WBR" {
        // A word-break opportunity has no box; the accessible name treats it as a space.
        return " ".into();
    }
    if !referenced
        && (n["visibility"] == "hidden" || n["visibility"] == "collapse" || n["laidOut"] == false)
    {
        return String::new();
    }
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

pub(crate) fn enrich(root: &mut Node, dom: &Value) {
    let mut nodes = HashMap::new();
    let mut ids = HashMap::new();
    let mut excluded = HashSet::new();
    collect(&dom["root"], false, &mut nodes, &mut ids, &mut excluded);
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
        labels: &HashMap<u64, String>,
        nodes: &HashMap<u64, &Value>,
        ids: &HashMap<String, &Value>,
        excluded: &HashSet<u64>,
    ) {
        n.children.retain(|c| !excluded.contains(&c.r#ref));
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
                let computed = normalize(&name(d, ids, 0, false));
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
            visit(c, labels, nodes, ids, excluded);
        }
    }
    visit(root, &labels, &nodes, &ids, &excluded);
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
                Node {
                    r#ref: 5,
                    role: "link".into(),
                    name: "parent".into(),
                    ..Default::default()
                },
                Node {
                    r#ref: 6,
                    role: "link".into(),
                    ..Default::default()
                },
                Node {
                    r#ref: 8,
                    role: "link".into(),
                    name: "Collapsed".into(),
                    ..Default::default()
                },
                Node {
                    r#ref: 9,
                    role: "text".into(),
                    name: "Summary".into(),
                    ..Default::default()
                },
            ],
            ..Default::default()
        };
        let dom = json!({"root":{"backendNodeId":1,"children":[
            {"backendNodeId":2,"nodeName":"H3","children":[{"nodeType":3,"nodeValue":"Hello"}]},
            {"backendNodeId":3,"nodeName":"INPUT","attributes":["id","choice","role","button","aria-checked","mixed","aria-expanded","true"]},
            {"nodeName":"LABEL","attributes":["for","choice"],"children":[{"nodeType":3,"nodeValue":"Choice"}]},
            {"backendNodeId":4,"nodeName":"A","children":[{"nodeType":3,"nodeValue":"["},{"nodeType":3,"nodeValue":"1"},{"nodeType":3,"nodeValue":"]"},{"attributes":["aria-hidden","true"],"children":[{"nodeType":3,"nodeValue":"icon"}]}]},
            {"nodeName":"SPAN","attributes":["aria-hidden","true"],"children":[{"backendNodeId":5,"nodeName":"A","children":[{"nodeType":3,"nodeValue":"parent"}]}]},
            {"backendNodeId":6,"nodeName":"A","children":[{"nodeType":3,"nodeValue":"forward_"},{"nodeName":"WBR"},{"nodeType":3,"nodeValue":"any"}]},
            {"backendNodeId":7,"nodeName":"DETAILS","children":[{"nodeName":"SUMMARY","children":[{"backendNodeId":9,"nodeType":3,"nodeValue":"Summary"}]},{"backendNodeId":8,"nodeName":"A","children":[{"nodeType":3,"nodeValue":"Collapsed"}]}]}
        ]}});
        enrich(&mut root, &dom);
        assert_eq!(root.children[0].name, "Hello");
        assert_eq!(root.children[0].states, ["level=3"]);
        assert_eq!(root.children[1].role, "button");
        assert_eq!(root.children[1].states, ["checked=mixed", "expanded"]);
        assert_eq!(root.children[2].name, "[1]");
        assert_eq!(root.children[2].r#ref, 4);
        assert_eq!(root.children[3].name, "forward_ any");
        assert_eq!(root.children[4].name, "Summary");
        assert_eq!(
            root.children.len(),
            5,
            "aria-hidden and closed details content removed"
        );
    }
}
