//! Experimental annotated-page-content lifter. No AX calls or silent fallback.
use anyhow::{Context, Result};
use base64::{engine::general_purpose::STANDARD, Engine};
use bdu_cdp::Page;
use bdu_core::{Node, Tree, SYNTHETIC_REF};
use prost::Message;
use serde_json::{json, Value};
use std::collections::HashMap;

#[allow(clippy::all)]
#[allow(rustdoc::invalid_html_tags)]
pub mod proto {
    include!("optimization_guide.proto.rs");
}
use proto::{content_attributes::ContentData, ContentNode};

pub async fn raw_snapshot(page: &Page) -> Result<Value> {
    page.cmd(
        "Page.getAnnotatedPageContent",
        json!({"includeActionableInformation": true}),
    )
    .await
}

pub fn decode(raw: &Value) -> Result<proto::AnnotatedPageContent> {
    let bytes = STANDARD.decode(
        raw["content"]
            .as_str()
            .context("APC response missing base64 content")?,
    )?;
    proto::AnnotatedPageContent::decode(bytes.as_slice()).context("decode AnnotatedPageContent")
}

pub async fn snapshot(page: &Page) -> Result<Tree> {
    let (raw, dom) = tokio::try_join!(
        raw_snapshot(page),
        page.cmd("DOM.getDocument", json!({"depth": -1, "pierce": true}))
    )?;
    let mut tree = tree_from_raw(&raw)?;
    crate::apc_dom::enrich(&mut tree.root, &dom);
    Ok(tree)
}

pub fn tree_from_raw(raw: &Value) -> Result<Tree> {
    let content = decode(raw)?;
    let mut labels = HashMap::new();
    fn collect(n: &ContentNode, labels: &mut HashMap<i32, String>) {
        if let Some(a) = &n.content_attributes {
            if let Some(id) = a.label_for_dom_node_id {
                labels.insert(id, text(n));
            }
        }
        for child in &n.children_nodes {
            collect(child, labels);
        }
    }
    let root = content.root_node.as_ref().context("APC has no root_node")?;
    collect(root, &mut labels);
    let focused = content
        .page_interaction_info
        .as_ref()
        .and_then(|p| p.focused_node_id);
    let mut synthetic = SYNTHETIC_REF;
    let frame = content.main_frame_data.as_ref();
    Ok(Tree {
        url: frame.and_then(|f| f.url.clone()).unwrap_or_default(),
        title: frame.and_then(|f| f.title.clone()).unwrap_or_default(),
        root: build(root, &labels, focused, &mut synthetic),
    })
}

fn text(n: &ContentNode) -> String {
    let Some(a) = &n.content_attributes else {
        return String::new();
    };
    if let Some(label) = &a.label {
        if !label.is_empty() {
            return label.trim().into();
        }
    }
    match &a.content_data {
        Some(ContentData::TextData(t)) => t.text_content.clone().unwrap_or_default(),
        Some(ContentData::ImageData(i)) => i.image_caption.clone().unwrap_or_default(),
        Some(ContentData::SvgRootData(s)) => s.inner_text.clone().unwrap_or_default(),
        _ => n
            .children_nodes
            .iter()
            .map(text)
            .filter(|s| !s.is_empty())
            .collect::<Vec<_>>()
            .join(" "),
    }
}

#[allow(deprecated)] // Chrome 149 supplies these legacy interaction fields.
fn build(
    n: &ContentNode,
    labels: &HashMap<i32, String>,
    mut focused: Option<i32>,
    synthetic: &mut u64,
) -> Node {
    let Some(a) = &n.content_attributes else {
        *synthetic += 1;
        return Node {
            r#ref: *synthetic,
            role: "generic".into(),
            children: n
                .children_nodes
                .iter()
                .map(|c| build(c, labels, focused, synthetic))
                .collect(),
            ..Default::default()
        };
    };
    if let Some(ContentData::IframeData(i)) = &a.content_data {
        if let Some(proto::iframe_data::Data::FrameData(f)) = &i.data {
            focused = f
                .frame_interaction_info
                .as_ref()
                .and_then(|i| i.focused_node_id);
        }
    }
    let mut role = match a.attribute_type.unwrap_or_default() {
        1 => "document",
        3 => "frame",
        4 => "paragraph",
        5 => "heading",
        6 | 7 => "list",
        8 => "form",
        9 => "image",
        10 => "table",
        11 => "cell",
        20 => "text",
        21 => "row",
        22 => "link",
        23 => "listitem",
        28 | 29 => "dialog",
        _ => "generic",
    }
    .to_string();
    let mut value = None;
    let mut href = None;
    let mut name = text(n).trim().to_string();
    let mut states = Vec::new();
    let children = n
        .children_nodes
        .iter()
        .map(|c| build(c, labels, focused, synthetic))
        .collect();
    if let Some(aria) = a.aria_role.and_then(|r| proto::AxRole::try_from(r).ok()) {
        let s = aria
            .as_str_name()
            .trim_start_matches("AX_ROLE_")
            .replace('_', "")
            .to_lowercase();
        if !matches!(s.as_str(), "none" | "unknown" | "genericcontainer") {
            role = s;
        }
    }
    for annotated in &a.annotated_roles {
        if role == "generic" {
            role = match annotated {
                5 => "banner",
                6 => "navigation",
                7 => "search",
                8 => "main",
                9 => "article",
                10 => "region",
                11 => "complementary",
                12 => "contentinfo",
                _ => "generic",
            }
            .into();
        }
        if *annotated == 13 {
            states.push("offscreen".into());
        }
    }
    match &a.content_data {
        Some(ContentData::AnchorData(anchor)) => href = anchor.url.clone(),
        Some(ContentData::FormControlData(f)) => {
            role = match f.form_control_type.unwrap_or_default() {
                2 => "checkbox",
                7 => "radio",
                5 => "spinbutton",
                8 => "searchbox",
                12 => "combobox",
                13 => "listbox",
                16..=19 | 21 | 27 | 29 | 30 => "button",
                28 => "slider",
                20 => "group",
                _ => "textbox",
            }
            .into();
            if let Some(label) = a.common_ancestor_dom_node_id.and_then(|id| labels.get(&id)) {
                name = label.clone();
            }
            if let Some(label) = &a.label {
                if !label.is_empty() {
                    name = label.clone();
                }
            }
            if name.is_empty() && role == "button" {
                name = f.field_value.clone().unwrap_or_default();
            }
            value = f
                .field_value
                .clone()
                .filter(|s| !s.is_empty() && role != "button");
            for (flag, state) in [
                (f.is_checked, "checked"),
                (f.is_required, "required"),
                (f.is_readonly, "readonly"),
            ] {
                if flag == Some(true) {
                    states.push(state.into());
                }
            }
        }
        _ => {}
    }
    if focused.is_some() && focused == a.common_ancestor_dom_node_id {
        states.push("focused".into());
    }
    if let Some(i) = &a.interaction_info {
        if i.is_disabled == Some(true) {
            states.push("disabled".into());
        }
        if i.is_clickable == Some(true) {
            states.push("clickable".into());
        }
        if i.clickability_reasons.contains(&8) || i.debug_clickability_reasons.contains(&8) {
            states.push("expanded".into());
        }
    }
    if let Some(g) = &a.geometry {
        if g.visible_bounding_box
            .as_ref()
            .is_some_and(|b| b.width.unwrap_or(0) <= 0 || b.height.unwrap_or(0) <= 0)
        {
            states.push("offscreen".into());
        }
    }
    let r = a
        .common_ancestor_dom_node_id
        .filter(|id| *id > 0)
        .map(|id| id as u64)
        .unwrap_or_else(|| {
            *synthetic += 1;
            *synthetic
        });
    let mut node = Node {
        r#ref: r,
        role,
        name,
        value,
        href,
        states,
        children,
    };
    if let Some(ContentData::FormControlData(f)) = &a.content_data {
        for o in &f.select_options {
            *synthetic += 1;
            node.children.push(Node {
                r#ref: *synthetic,
                role: "option".into(),
                name: o.text.clone().unwrap_or_default(),
                value: o.value.clone(),
                states: [(o.is_selected, "selected"), (o.is_disabled, "disabled")]
                    .into_iter()
                    .filter(|(v, _)| *v == Some(true))
                    .map(|(_, s)| s.into())
                    .collect(),
                ..Default::default()
            });
        }
    }
    node.name = node
        .name
        .split_ascii_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    node
}
