//! Conservative saved-program write metadata. Only observed read-only clicks may auto-replay.
use ruff_python_ast::{
    self as ast,
    visitor::{walk_expr, Visitor},
};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeSet;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WriteKind {
    Fill,
    Select,
    Press,
    Submit,
    Click,
    Fetch,
    Mutation,
    Navigate,
    Unknown,
}
impl WriteKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Fill => "fill",
            Self::Select => "select",
            Self::Press => "press",
            Self::Submit => "submit",
            Self::Click => "click",
            Self::Fetch => "fetch",
            Self::Mutation => "mutation",
            Self::Navigate => "navigate",
            Self::Unknown => "unknown",
        }
    }
}

pub fn write_kinds(source: &str, reports: &[Value]) -> Vec<WriteKind> {
    struct Statements {
        kinds: BTreeSet<WriteKind>,
        click: bool,
        js: bool,
    }
    impl<'a> Visitor<'a> for Statements {
        fn visit_expr(&mut self, expr: &'a ast::Expr) {
            if let ast::Expr::Call(call) = expr {
                if let ast::Expr::Name(name) = call.func.as_ref() {
                    let mut insert = |kind| {
                        self.kinds.insert(kind);
                    };
                    match name.id.as_str() {
                        "fill" => {
                            insert(WriteKind::Fill);
                            let submit = call.arguments.args.get(2).or_else(|| {
                                call.arguments
                                    .keywords
                                    .iter()
                                    .find(|k| {
                                        k.arg.as_ref().is_some_and(|a| a.as_str() == "submit")
                                    })
                                    .map(|k| &k.value)
                            });
                            if submit.is_some_and(
                                |v| !matches!(v, ast::Expr::BooleanLiteral(b) if !b.value),
                            ) {
                                insert(WriteKind::Submit);
                            }
                        }
                        "select" => insert(WriteKind::Select),
                        "press" | "key" => insert(WriteKind::Press),
                        "click" => self.click = true,
                        "fetch" => {
                            let allow = call.arguments.args.get(4).or_else(|| {
                                call.arguments
                                    .keywords
                                    .iter()
                                    .find(|k| {
                                        k.arg.as_ref().is_some_and(|a| a.as_str() == "allow_write")
                                    })
                                    .map(|k| &k.value)
                            });
                            if allow.is_some_and(
                                |v| !matches!(v, ast::Expr::BooleanLiteral(b) if !b.value),
                            ) {
                                insert(WriteKind::Fetch);
                            }
                        }
                        // Unexecuted JavaScript has no observed effect to classify.
                        "js" => self.js = true,
                        _ => (),
                    }
                }
            }
            walk_expr(self, expr);
        }
    }
    let Ok(module) = ruff_python_parser::parse_module(source) else {
        return vec![WriteKind::Unknown];
    };
    let mut statements = Statements {
        kinds: BTreeSet::new(),
        click: false,
        js: false,
    };
    statements.visit_body(&module.syntax().body);
    // Permission to fetch is not itself an effect. Runtime classification also
    // covers aliases and parsed GraphQL queries that the source scan cannot.
    if reports.iter().any(|r| r["kind"] == "fetch") {
        statements.kinds.remove(&WriteKind::Fetch);
    }
    for (kind, actions) in [
        (WriteKind::Fill, &["fill"][..]),
        (WriteKind::Select, &["select"][..]),
        (WriteKind::Press, &["key", "press"][..]),
        (WriteKind::Submit, &["fill"][..]),
    ] {
        if reports
            .iter()
            .any(|r| r["kind"].as_str().is_some_and(|a| actions.contains(&a)))
        {
            statements.kinds.remove(&kind);
        }
    }
    let mut clicks = 0;
    for report in reports {
        if report["write"] == false && report["search"].is_string() {
            if report["kind"] == "click" {
                clicks += 1;
            }
            continue;
        }
        let effect = &report["effect"];
        match report["kind"].as_str() {
            Some("js") => {
                // Runtime classified the settled effect; an unobserved call stays unknown.
                if report["write"] != false {
                    statements.kinds.insert(WriteKind::Unknown);
                }
            }
            Some("unknown") => {
                statements.kinds.insert(WriteKind::Unknown);
            }
            Some("fill") => {
                statements.kinds.insert(WriteKind::Fill);
            }
            Some("select") => {
                statements.kinds.insert(WriteKind::Select);
            }
            Some("key" | "press") => {
                statements.kinds.insert(WriteKind::Press);
            }
            Some("fetch") if report["write"] == true => {
                statements.kinds.insert(WriteKind::Fetch);
                if report["mutation"] == true {
                    statements.kinds.insert(WriteKind::Mutation);
                }
            }
            Some("click") => {
                clicks += 1;
                if report["write"] == false {
                    continue;
                }
                if effect["form_submitted"] == true {
                    statements.kinds.insert(WriteKind::Submit);
                } else {
                    let role = report["graph_target"]["role"].as_str().unwrap_or("");
                    let control = matches!(
                        role,
                        "button"
                            | "checkbox"
                            | "radio"
                            | "switch"
                            | "combobox"
                            | "listbox"
                            | "option"
                            | "textbox"
                            | "searchbox"
                            | "slider"
                            | "spinbutton"
                            | "menuitemcheckbox"
                            | "menuitemradio"
                    );
                    let states = |which: &str| {
                        report[which]["states"]
                            .as_array()
                            .into_iter()
                            .flatten()
                            .filter(|state| state.as_str() != Some("focused"))
                            .collect::<Vec<_>>()
                    };
                    if report["write"] == true
                        || effect["value_changed"] == true
                        || (control
                            && effect["dom_mutated"] == true
                            && (report["control_changed"] == true
                                || (report["before"].is_object()
                                    && report["after"].is_object()
                                    && (report["before"]["value"] != report["after"]["value"]
                                        || states("before") != states("after")))))
                    {
                        statements.kinds.insert(WriteKind::Click);
                    } else if role.is_empty()
                        || !effect.is_object()
                        || (effect["request_started"] == true
                            && effect.get("non_get_request").is_none())
                    {
                        statements.kinds.insert(WriteKind::Unknown);
                    }
                }
            }
            _ => (),
        }
        if report["submit"] == true || effect["form_submitted"] == true {
            statements.kinds.insert(WriteKind::Submit);
        }
    }
    if statements.click && clicks == 0 {
        statements.kinds.insert(WriteKind::Unknown);
    }
    if statements.js && !reports.iter().any(|r| r["kind"] == "js") {
        statements.kinds.insert(WriteKind::Unknown);
    }
    statements.kinds.into_iter().collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    #[test]
    fn derives_each_write_kind_from_statements_and_effects() {
        for (source, report, expected) in [
            ("fill('textbox', 'x')", json!({}), vec![WriteKind::Fill]),
            (
                "fill('textbox', 'x', submit=True)",
                json!({}),
                vec![WriteKind::Fill, WriteKind::Submit],
            ),
            (
                "select('combobox', 'x')",
                json!({}),
                vec![WriteKind::Select],
            ),
            ("press('Return')", json!({}), vec![WriteKind::Press]),
            (
                "click('button')",
                json!({"kind":"click","effect":{"form_submitted":true}}),
                vec![WriteKind::Submit],
            ),
            (
                "click('button')",
                json!({"kind":"click","effect":{"non_get_request":true}}),
                vec![WriteKind::Unknown],
            ),
            (
                "click('checkbox')",
                json!({"kind":"click","graph_target":{"role":"checkbox"},"control_changed":true,"effect":{"dom_mutated":true}}),
                vec![WriteKind::Click],
            ),
            (
                "click('checkbox')",
                json!({"kind":"click","effect":{"value_changed":true}}),
                vec![WriteKind::Click],
            ),
            (
                "click('button')",
                json!({"kind":"click","graph_target":{"role":"button"},"before":{"states":[]},"after":{"states":["pressed"]},"effect":{"dom_mutated":true}}),
                vec![WriteKind::Click],
            ),
            (
                "fetch('/api', allow_write=True)",
                json!({}),
                vec![WriteKind::Fetch],
            ),
            (
                "site.remove()",
                json!({"kind":"fetch","write":true,"mutation":true}),
                vec![WriteKind::Fetch, WriteKind::Mutation],
            ),
            (
                "navigate('/post')",
                json!({"kind":"navigate","effect":{"non_get_request":true}}),
                vec![],
            ),
            ("click('button')", json!({}), vec![WriteKind::Unknown]),
        ] {
            assert_eq!(write_kinds(source, &[report]), expected, "{source}");
        }
    }
    #[test]
    fn javascript_is_classified_by_its_observed_effect() {
        assert_eq!(write_kinds("x = js('1+1')", &[]), vec![WriteKind::Unknown]);
        assert_eq!(
            write_kinds(
                "x = js('1+1')",
                &[
                    json!({"kind":"js","write":true,"outcome":"unknown","effect":{"dom_mutated":true}})
                ]
            ),
            vec![WriteKind::Unknown]
        );
        assert!(write_kinds(
            "x = js('document.title')\ndone(x)",
            &[json!({"kind":"js","write":false,"outcome":"read","effect":{"dom_mutated":false}})]
        )
        .is_empty());
    }
    #[test]
    fn get_permission_and_page_posts_are_not_program_writes() {
        assert!(write_kinds(
            "fetch('/api', allow_write=True)",
            &[json!({"kind":"fetch","write":false,"allow_write":true})]
        )
        .is_empty());
        assert!(write_kinds("click('link Catalogue')", &[
            json!({"kind":"click","write":false,"effect":{"navigation_started":true,"non_get_request":true}})
        ]).is_empty());
    }
    #[test]
    fn recorded_link_navigation_and_non_control_dom_changes_are_read_only() {
        for report in [
            json!({"kind":"click","graph_target":{"role":"link"},"effect":{"navigation_started":true,"request_started":true,"non_get_request":false}}),
            json!({"kind":"click","graph_target":{"role":"heading"},"effect":{"dom_mutated":true}}),
            json!({"kind":"click","graph_target":{"role":"button"},"control_changed":false,"effect":{"dom_mutated":true}}),
            json!({"kind":"click","graph_target":{"role":"button"},"before":{"states":[]},"after":{"states":["focused"]},"control_changed":false,"effect":{"dom_mutated":true}}),
        ] {
            assert!(write_kinds("click('link')", &[report]).is_empty());
        }
        assert!(write_kinds("done(read('main'))", &[]).is_empty());
        assert!(write_kinds("fetch('/api')", &[]).is_empty());
    }
}
