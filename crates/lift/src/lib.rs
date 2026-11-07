//! Bounded page observations and compact typed rendering.
mod ax;
mod brief;
mod dom;
mod table;
pub use brief::{compact, compact_observation, completeness, structure, Compact};
pub use dom::{
    ax_snapshot, complete_snapshot, raw_snapshot, resolve_target, snapshot, snapshot_subtree,
    tree_from_raw,
};
pub use table::table;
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
#[cfg(test)]
mod typed_controls {
    use super::*;
    use serde_json::json;
    #[test]
    fn false_and_mixed_control_states_survive_brief_lines() {
        let tree = tree_from_raw(&json!({"ax":{"nodes":[
            {"nodeId":"1","role":{"value":"RootWebArea"},"childIds":["2","3"]},
            {"nodeId":"2","backendDOMNodeId":2,"role":{"value":"checkbox"},"name":{"value":"Pink"},"properties":[{"name":"checked","value":{"value":"false"}},{"name":"disabled","value":{"value":false}}]},
            {"nodeId":"3","backendDOMNodeId":3,"role":{"value":"button"},"name":{"value":"Theatre"},"value":{"value":"all"},"properties":[{"name":"pressed","value":{"value":"mixed"}},{"name":"expanded","value":{"value":false}},{"name":"selected","value":{"value":true}}]}
        ]}})).unwrap();
        let brief = compact(&tree, 1500, false);
        assert!(
            brief.contains("checkbox \"Pink\" [checked=false, disabled=false]"),
            "{brief}"
        );
        let button = brief.lines().find(|l| l.contains("Theatre")).unwrap();
        for token in [
            "pressed=mixed",
            "expanded=false",
            "selected",
            "disabled=false",
            "= \"all\"",
        ] {
            assert!(button.contains(token), "{button}");
        }
    }
}

#[cfg(test)]
mod malformed_trees {
    use super::*;
    use crate::{
        ax::{build_tree, MAX_DEPTH},
        dom::link_dom_parents,
    };
    use serde_json::json;
    use webjit_core::{Node, Tree};
    #[test]
    fn raw_frame_scope_remains_incomplete_after_fixture_roundtrip() {
        let tree=tree_from_raw(&json!({"ax":{"nodes":[{"nodeId":"a","role":{"value":"RootWebArea"}}]},"completeness":{"complete":false}})).unwrap();
        assert_eq!(completeness(&tree, None)["complete"], false);
    }
    #[test]
    fn cycles_missing_children_and_duplicate_ids_are_incomplete() {
        for nodes in [
            json!([{"nodeId":"a","childIds":["b"]},{"nodeId":"b","childIds":["a"]}]),
            json!([{"nodeId":"a","childIds":["missing"]}]),
            json!([{"nodeId":"a"},{"nodeId":"a"}]),
        ] {
            let tree = build_tree(&json!({"nodes":nodes}), "", "").unwrap();
            assert_eq!(completeness(&tree, None)["complete"], false);
        }
    }
    #[test]
    fn deep_browser_trees_never_build_recursive_unbounded_values() {
        let nodes:Vec<_>=(0..10000).map(|i|json!({"nodeId":i.to_string(),"role":{"value":"group"},"name":{"value":"named"},"childIds":[(i+1).to_string()]})).collect();
        let tree = build_tree(&json!({"nodes":nodes}), "", "").unwrap();
        assert!(tree.root.walk().count() <= MAX_DEPTH);
        assert_eq!(completeness(&tree, None)["complete"], false);
        assert!(compact(&tree, 1500, false).contains("reason=partial_tree"));
    }
    #[test]
    fn restoring_subtree_identity_preserves_ax_incompleteness() {
        let ax = json!({"nodes":[{"nodeId":"a","role":{"value":"RootWebArea"},"childIds":["a"]}]});
        let tree = crate::dom::subtree_from_ax(&ax, "", "", 42).unwrap();
        assert_eq!(tree.root.r#ref, 42);
        assert_eq!(completeness(&tree, None)["complete"], false);
    }
    #[test]
    fn oversized_peer_material_is_rejected_before_copying() {
        let value = json!({"name":{"value":"x".repeat(65536)}});
        assert!(crate::dom::material_size(&value, 4096).is_none());
        assert!(crate::dom::material_size(&value, 128 * 1024).is_some());
    }
    #[test]
    fn scalar_partial_ax_nodes_are_incomplete_instead_of_panicking() {
        let mut nodes = vec![json!(42), json!("bad")];
        assert!(link_dom_parents(&mut nodes, &[json!(-1), json!(0)]));
        assert!(nodes.iter().all(serde_json::Value::is_object));
    }
    #[test]
    fn invalid_dom_parent_indices_never_index_or_form_cycles() {
        for parents in [
            json!([-1, 999]),
            json!([-1, 1]),
            json!([-1, -2]),
            json!([-1, "bad"]),
        ] {
            let mut nodes = vec![json!({"childIds":[]}); 2];
            assert!(link_dom_parents(&mut nodes, parents.as_array().unwrap()));
        }
    }
    #[test]
    fn literal_ellipsis_is_content_and_compact_coverage_uses_refs() {
        let tree = Tree {
            root: Node {
                r#ref: 1,
                role: "document".into(),
                children: vec![Node {
                    r#ref: 2,
                    role: "text".into(),
                    name: "Wait…".into(),
                    ..Default::default()
                }],
                ..Default::default()
            },
            ..Default::default()
        };
        let view = compact_observation(&tree, 1500, false);
        assert_eq!(view.completeness["complete"], true);
        let view = compact_observation(&tree, 0, true);
        assert_eq!(view.completeness["complete"], false);
    }
}
