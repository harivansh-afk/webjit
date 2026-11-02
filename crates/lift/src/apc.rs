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
        page.cmd(
            "DOMSnapshot.captureSnapshot",
            json!({"computedStyles": ["display", "visibility", "content"]})
        )
    )?;
    let content = decode(&raw)?;
    let mut tree = tree_from_content(&content)?;
    crate::apc_dom::enrich(&mut tree.root, &crate::apc_layout::document(&dom), None);
    Ok(tree)
}

pub fn tree_from_raw(raw: &Value) -> Result<Tree> {
    tree_from_content(&decode(raw)?)
}

fn tree_from_content(content: &proto::AnnotatedPageContent) -> Result<Tree> {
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
        .and_then(|p| p.focused_node_id)
        .or_else(|| {
            content
                .main_frame_data
                .as_ref()?
                .frame_interaction_info
                .as_ref()?
                .focused_node_id
        });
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
    let mut name = if matches!(a.attribute_type, Some(5 | 9 | 11 | 20 | 22 | 24 | 25))
        || a.aria_role.is_some_and(|r| ![0, 181].contains(&r))
    {
        text(n).trim().to_string()
    } else {
        a.label.clone().unwrap_or_default()
    };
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
        Some(ContentData::IframeData(i)) => {
            if let Some(proto::iframe_data::Data::FrameData(f)) = &i.data {
                name = f.title.clone().unwrap_or_default();
                href = f.url.clone();
            }
        }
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
                31 => "InputTime",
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
            if name.is_empty() && ["textbox", "searchbox"].contains(&role.as_str()) {
                name = f.placeholder.clone().unwrap_or_default();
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
        if i.is_disabled == Some(true) || i.interaction_disabled_reasons.contains(&2) {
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

#[cfg(test)]
#[allow(deprecated)]
mod tests {
    use super::*;
    use proto::{BoundingRect, ContentAttributes, FormControlData, Geometry};
    fn encoded(node: ContentNode) -> Value {
        let content = proto::AnnotatedPageContent {
            root_node: Some(node),
            main_frame_data: Some(proto::FrameData {
                url: Some("https://example.com".into()),
                title: Some("Example".into()),
                ..Default::default()
            }),
            page_interaction_info: Some(proto::PageInteractionInfo {
                focused_node_id: Some(42),
                ..Default::default()
            }),
            ..Default::default()
        };
        json!({"content": STANDARD.encode(content.encode_to_vec())})
    }
    #[test]
    fn decodes_controls_frames_geometry_and_action_refs() {
        let raw = encoded(ContentNode {
            content_attributes: Some(ContentAttributes {
                attribute_type: Some(3),
                common_ancestor_dom_node_id: Some(7),
                ..Default::default()
            }),
            children_nodes: vec![ContentNode {
                content_attributes: Some(ContentAttributes {
                    attribute_type: Some(24),
                    common_ancestor_dom_node_id: Some(42),
                    label: Some("Choice".into()),
                    content_data: Some(ContentData::FormControlData(FormControlData {
                        form_control_type: Some(2),
                        is_checked: Some(true),
                        is_required: Some(true),
                        ..Default::default()
                    })),
                    interaction_info: Some(proto::InteractionInfo {
                        is_disabled: Some(true),
                        is_clickable: Some(true),
                        clickability_reasons: vec![8],
                        ..Default::default()
                    }),
                    geometry: Some(Geometry {
                        visible_bounding_box: Some(BoundingRect {
                            width: Some(0),
                            height: Some(0),
                            ..Default::default()
                        }),
                        ..Default::default()
                    }),
                    ..Default::default()
                }),
                ..Default::default()
            }],
        });
        let tree = tree_from_raw(&raw).unwrap();
        assert_eq!(tree.url, "https://example.com");
        assert_eq!(tree.root.role, "frame");
        let n = &tree.root.children[0];
        assert_eq!(
            (n.r#ref, n.role.as_str(), n.name.as_str()),
            (42, "checkbox", "Choice")
        );
        for state in [
            "checked",
            "required",
            "focused",
            "disabled",
            "clickable",
            "expanded",
            "offscreen",
        ] {
            assert!(n.states.iter().any(|s| s == state), "{state}");
        }
        assert!(bdu_core::resolve(
            &tree,
            &bdu_core::Target {
                r#ref: Some(42),
                ..Default::default()
            }
        )
        .is_ok());
    }
    #[test]
    fn options_have_synthetic_refs_and_selection() {
        let tree = tree_from_raw(&encoded(ContentNode {
            content_attributes: Some(ContentAttributes {
                attribute_type: Some(24),
                common_ancestor_dom_node_id: Some(8),
                content_data: Some(ContentData::FormControlData(FormControlData {
                    form_control_type: Some(12),
                    field_value: Some("v".into()),
                    select_options: vec![proto::SelectOption {
                        value: Some("v".into()),
                        text: Some("Visible".into()),
                        is_selected: Some(true),
                        is_disabled: Some(true),
                    }],
                    ..Default::default()
                })),
                ..Default::default()
            }),
            ..Default::default()
        }))
        .unwrap();
        assert_eq!(tree.root.role, "combobox");
        assert_eq!(tree.root.value.as_deref(), Some("v"));
        let option = &tree.root.children[0];
        assert!(option.r#ref >= SYNTHETIC_REF);
        assert_eq!(option.states, ["selected", "disabled"]);
    }
    #[test]
    fn rejects_invalid_or_missing_protobuf() {
        for raw in [
            json!({}),
            json!({"content":"!"}),
            json!({"content":"//8="}),
            json!({"content":""}),
        ] {
            assert!(tree_from_raw(&raw).is_err());
        }
    }
}
