use serde_json::json;
use webjit_core::{Node, Tree};
use webjit_lift::{compact, structure, tree_from_raw};

fn node(id: u64, role: &str, name: &str) -> Node {
    Node {
        r#ref: id,
        role: role.into(),
        name: name.into(),
        ..Default::default()
    }
}

#[test]
fn houston_svg_does_not_hide_listings_or_dialog() {
    let mut logo = node(2, "image", "Google");
    logo.href = Some(format!("data:image/svg+xml,{}", "x".repeat(5397 - 40)));
    assert_eq!(logo.line().chars().count(), 5397);
    let mut dialog = node(5, "dialog", "Filter");
    dialog.children = vec![
        node(6, "textbox", "Max Price"),
        node(7, "button", "minimum square feet"),
    ];
    let tree = Tree {
        root: Node {
            children: vec![
                logo,
                node(3, "link", "2601 S Braeswood Blvd Unit 403, Houston, TX"),
                dialog,
            ],
            ..node(1, "document", "")
        },
        ..Default::default()
    };
    let brief = compact(&tree, 1500, true);
    assert!(!brief.contains("data:"));
    assert!(brief.contains("Unit 403"));
    assert!(brief.find("dialog \"Filter\"").unwrap() < brief.find("image \"Google\"").unwrap());
    assert!(structure(&tree).contains("dialog \"Filter\""));
    assert!(brief.contains("Max Price"));
}

#[test]
fn main_filters_follow_folded_options_before_navigation() {
    let mut popup = node(100, "combobox", "Search within");
    popup.children = (0..80)
        .map(|i| node(101 + i, "option", &format!("Year {i}")))
        .collect();
    let mut main = node(200, "main", "");
    main.children = vec![popup, node(300, "button", "Cylinders")];
    let mut nav = node(400, "navigation", "");
    nav.children = (0..100)
        .map(|i| node(401 + i, "button", &format!("Navigation {i}")))
        .collect();
    let tree = Tree {
        root: Node {
            children: vec![nav, main],
            ..node(1, "document", "")
        },
        ..Default::default()
    };
    let brief = compact(&tree, 1500, true);
    assert!(brief.contains("Cylinders"));
    assert!(brief.contains("72 more option"));
    assert_eq!(brief.matches(" option ").count(), 8);
    assert!(brief.len() <= 6000);
}

#[test]
fn huge_names_and_urls_are_bounded_without_hiding_following_controls() {
    let mut link = node(2, "link", &"é".repeat(500));
    link.href = Some(format!("https://example.com/{}", "x".repeat(500)));
    let tree = Tree {
        root: Node {
            children: vec![link, node(3, "button", "Cylinders")],
            ..node(1, "document", "")
        },
        ..Default::default()
    };
    let brief = compact(&tree, 1500, false);
    assert!(brief.contains("Cylinders"));
    assert!(brief.lines().all(|l| l.chars().count() <= 300));
    assert!(brief.contains('…'));
}

#[test]
fn price_checkbox_uses_visible_description() {
    let tree = tree_from_raw(&json!({"ax":{"nodes":[{"nodeId":"1","backendDOMNodeId":1,"role":{"value":"checkbox"},"name":{"value":"0.0|49.99 (3)"},"description":{"value":"$0 - $49.99 (3)"}}]}})).unwrap();
    assert_eq!(tree.root.name, "$0 - $49.99 (3)");
}

#[test]
fn expanded_filter_values_do_not_hide_later_facets() {
    let mut form = node(2, "form", "");
    let mut makes = node(3, "group", "Make");
    makes.children = (0..150)
        .flat_map(|i| {
            vec![
                node(100 + i * 2, "checkbox", &format!("Make {i}")),
                node(101 + i * 2, "text", "Make"),
            ]
        })
        .collect();
    form.children = vec![
        node(4, "button", "Make"),
        makes,
        node(5, "button", "Cylinders"),
    ];
    let tree = Tree {
        root: Node {
            children: vec![form],
            ..node(1, "main", "")
        },
        ..Default::default()
    };
    let brief = compact(&tree, 1500, false);
    assert!(brief.contains("button \"Cylinders\""));
    assert!(brief.find("button \"Cylinders\"").unwrap() < brief.find("group \"Make\"").unwrap());
}

#[test]
fn numeric_and_empty_control_values_survive_ax_lifting() {
    for (raw, expected) in [
        (serde_json::json!(42), "42"),
        (serde_json::json!(-3.5), "-3.5"),
        (serde_json::json!(""), ""),
    ] {
        let tree = webjit_lift::tree_from_raw(&serde_json::json!({
            "ax": {"nodes": [{"nodeId":"1", "backendDOMNodeId": 1,
                "role":{"value":"spinbutton"}, "value":{"value":raw}}]}
        }))
        .unwrap();
        assert_eq!(tree.root.value.as_deref(), Some(expected));
    }
}

#[test]
fn cross_origin_reason_survives_raw_fixture_and_compact_rendering() {
    let raw = serde_json::json!({
        "url":"https://example.test/", "title":"Frames",
        "ax":{"nodes":[{"nodeId":"1","role":{"value":"RootWebArea"},"name":{"value":"Frames"}}]},
        "completeness":{"complete":false,"reason":"cross-origin"}
    });
    let tree = webjit_lift::tree_from_raw(&raw).unwrap();
    let status = webjit_lift::compact_observation(&tree, 1500, false).completeness;
    assert_eq!(status["complete"], false);
    assert_eq!(status["reason"], "cross-origin");
    assert!(status["continuation"]["command"].is_array());
}

#[test]
fn empty_document_and_long_document_url_are_complete_observations() {
    let long_url = format!("https://example.test/{}", "segment/".repeat(20));
    for url in [
        "data:text/html,<body></body>",
        "about:blank",
        long_url.as_str(),
    ] {
        let raw = serde_json::json!({
            "url":url, "title":"",
            "ax":{"nodes":[{"nodeId":"1","backendDOMNodeId":1,"role":{"value":"RootWebArea"},"name":{"value":""},
                "properties":[{"name":"url","value":{"type":"string","value":url}}]}]}
        });
        let tree = webjit_lift::tree_from_raw(&raw).unwrap();
        assert_eq!(tree.root.href.as_deref(), Some(url));
        let compact = webjit_lift::compact_observation(&tree, 1500, false);
        assert_eq!(compact.completeness["complete"], true, "{}", compact.text);
        assert!(
            compact
                .text
                .contains("(empty document: no content rendered)"),
            "{}",
            compact.text
        );
        assert_eq!(
            webjit_lift::completeness(&tree, Some(&compact.text))["complete"],
            true,
            "{url}: {}",
            compact.text
        );
    }
}
