//! Playwright-derived action contracts exercised through caller-authored `do` programs.
//! Browser tests remain red for missing semantics; never turn them into expected failures.
use super::*;

fn program(run: &Run, filename: &str, source: &str) -> Value {
    let path = run.root.join(filename);
    fs::write(&path, source).unwrap();
    run.cli(&[
        "do",
        path.to_str().unwrap(),
        "--task",
        "Verify local actionability",
    ])
}

fn execute(name: &str) -> (Run, Value) {
    let run = Run::new(name);
    run.start();
    let source = fs::read_to_string(
        fixtures()
            .join("playwright_actionability")
            .join(format!("{name}.py")),
    )
    .unwrap()
    .replace("{{base}}", &run.server.base);
    let result = program(&run, "action.py", &source);
    (run, result)
}

/// Probe after the action in a separate invocation, including after rejected programs.
/// JS only observes fixture evidence; browser interaction uses the public host actions.
fn probe(run: &Run) -> Value {
    let result = program(
        run,
        "probe.py",
        "done(js(\"JSON.stringify({audit:window.audit,text:document.getElementById('report').textContent,value:document.getElementById('target')?.value,checked:document.getElementById('target')?.checked,attemptFrame:window.attemptFrame})\"))",
    );
    assert_eq!(result["success"], true, "fixture probe failed: {result}");
    serde_json::from_str(result["answer"].as_str().unwrap()).expect("fixture probe JSON")
}

fn actions<'a>(result: &'a Value, kind: &str) -> Vec<&'a Value> {
    result["action_outcomes"]
        .as_array()
        .expect("do exposes action_outcomes")
        .iter()
        .filter(|a| a["kind"] == kind)
        .collect()
}

fn passed(result: &Value, answer: &str, expected: &[(&str, &str)]) {
    assert_eq!(result["success"], true, "{result}");
    assert_eq!(result["answer"], answer, "{result}");
    // Exactly the requested actions, including retries/idempotent skips: no duplicate writes.
    let actual: Vec<_> = result["action_outcomes"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|a| {
            matches!(
                a["kind"].as_str(),
                Some("click" | "fill" | "select" | "key")
            )
        })
        .collect();
    assert_eq!(
        actual.len(),
        expected.len(),
        "unexpected dispatch count: {result}"
    );
    for (action, (kind, effect)) in actual.iter().zip(expected) {
        assert_eq!(action["kind"], *kind, "{result}");
        assert_eq!(action["outcome"], "effect", "{result}");
        assert_eq!(action["effect"][*effect], true, "{result}");
        assert_eq!(
            action["effect"]["url_changed"], false,
            "local action must not invent navigation: {result}"
        );
        assert_eq!(action["effect"]["navigation_started"], false, "{result}");
        assert!(
            action["reason"].is_null(),
            "successful action has a reason: {result}"
        );
        assert!(
            action["target"].as_str().is_some_and(|s| !s.is_empty()),
            "{result}"
        );
    }
}

fn rejected(result: &Value, kind: &str, reasons: &[&str], dispatched: bool) {
    assert_eq!(result["success"], false, "{result}");
    assert_eq!(result["answer"], "", "rejection must not answer: {result}");
    let error = result["error"]
        .as_str()
        .expect("action failure has a cause")
        .to_lowercase();
    assert!(
        reasons.iter().any(|r| error.contains(r)),
        "wrong rejection cause: {result}"
    );
    let reports = actions(result, kind);
    assert_eq!(
        reports.len(),
        1,
        "missing/duplicate effect report: {result}"
    );
    let action = reports[0];
    assert_eq!(action["outcome"], "no_effect", "{result}");
    assert!(
        action["reason"]
            .as_str()
            .is_some_and(|r| reasons.iter().any(|s| r.to_lowercase().contains(s))),
        "{result}"
    );
    assert!(
        action["target"].as_str().is_some_and(|s| !s.is_empty()),
        "{result}"
    );
    assert!(
        action["effect"]
            .as_object()
            .is_some_and(|flags| !flags.is_empty()
                && flags
                    .iter()
                    .all(|(key, value)| value == false || (dispatched && key == "focus_moved"))),
        "blocked actions cannot report effects: {result}"
    );
}

macro_rules! invisible_case {
    ($name:ident) => {
        #[test]
        #[ignore = "Playwright actionability: isolated stock Chromium"]
        fn $name() {
            let (run, result) = execute(stringify!($name));
            let evidence = probe(&run);
            assert_eq!(evidence["audit"]["clicks"], 0, "{evidence}");
            assert_eq!(evidence["text"], "UNCHANGED", "{evidence}");
            rejected(&result, "click", &["visible", "hidden", "quad"], false);
        }
    };
}
invisible_case!(display_none);
invisible_case!(visibility_hidden);
invisible_case!(zero_size);

macro_rules! disabled_click_case {
    ($name:ident) => {
        #[test]
        #[ignore = "Playwright actionability: isolated stock Chromium"]
        fn $name() {
            let (run, result) = execute(stringify!($name));
            let evidence = probe(&run);
            assert_eq!(evidence["audit"]["clicks"], 0, "{evidence}");
            assert_eq!(evidence["text"], "UNCHANGED", "{evidence}");
            rejected(&result, "click", &["disabled"], false);
        }
    };
}
disabled_click_case!(disabled_click);
disabled_click_case!(fieldset_disabled_click);
disabled_click_case!(aria_disabled_click);

macro_rules! uneditable_case {
    ($name:ident, $reason:literal) => {
        #[test]
        #[ignore = "Playwright actionability: isolated stock Chromium"]
        fn $name() {
            let (run, result) = execute(stringify!($name));
            let evidence = probe(&run);
            assert_eq!(
                evidence["value"], "original",
                "refused fill changed the control: {evidence}"
            );
            assert_eq!(
                evidence["audit"]["inputs"], 0,
                "refused fill dispatched input: {evidence}"
            );
            assert_eq!(evidence["text"], "UNCHANGED", "{evidence}");
            rejected(&result, "fill", &[$reason], false);
        }
    };
}
uneditable_case!(disabled_input_fill, "disabled");
uneditable_case!(disabled_textarea_fill, "disabled");
uneditable_case!(fieldset_disabled_fill, "disabled");
uneditable_case!(readonly_fill, "readonly");
uneditable_case!(aria_readonly_fill, "readonly");

#[test]
#[ignore = "Playwright actionability: isolated stock Chromium"]
fn opacity_zero() {
    let (run, result) = execute("opacity_zero");
    let evidence = probe(&run);
    assert_eq!(evidence["audit"]["clicks"], 1, "{evidence}");
    passed(&result, "CLICKED", &[("click", "dom_mutated")]);
}

#[test]
#[ignore = "Playwright actionability: isolated stock Chromium"]
fn self_hit() {
    let (run, result) = execute("self_hit");
    let evidence = probe(&run);
    assert_eq!(
        evidence["audit"],
        json!({"clicks":1,"self":true}),
        "{evidence}"
    );
    passed(&result, "SELF-HIT", &[("click", "dom_mutated")]);
}

#[test]
#[ignore = "Playwright actionability: isolated stock Chromium"]
fn descendant_hit() {
    let (run, result) = execute("descendant_hit");
    let evidence = probe(&run);
    assert_eq!(
        evidence["audit"],
        json!({"clicks":1,"descendant":true}),
        "{evidence}"
    );
    passed(&result, "CHILD-HIT", &[("click", "dom_mutated")]);
}

#[test]
#[ignore = "Playwright actionability: isolated stock Chromium"]
fn covered_click() {
    let (run, result) = execute("covered_click");
    let evidence = probe(&run);
    assert_eq!(evidence["audit"]["clicks"], 0, "{evidence}");
    assert_eq!(
        evidence["audit"]["overlayClicks"], 0,
        "must not dispatch through overlay: {evidence}"
    );
    assert!(
        evidence["audit"]["waitedFrames"].as_u64().unwrap_or(0) >= 2,
        "must wait across frames before rejecting: {evidence}"
    );
    rejected(&result, "click", &["intercept"], false);
    assert!(
        result["error"]
            .as_str()
            .unwrap()
            .contains("Blocking overlay"),
        "identify covering element: {result}"
    );
}

#[test]
#[ignore = "Playwright actionability: isolated stock Chromium"]
fn overlay_removed() {
    let (run, result) = execute("overlay_removed");
    let evidence = probe(&run);
    assert_eq!(
        evidence["audit"],
        json!({"clicks":1,"overlayClicks":0,"removed":true}),
        "{evidence}"
    );
    passed(&result, "UNCOVERED", &[("click", "dom_mutated")]);
}

#[test]
#[ignore = "Playwright actionability: isolated stock Chromium"]
fn stable_animation() {
    let (run, result) = execute("stable_animation");
    let evidence = probe(&run);
    assert_eq!(evidence["audit"]["clicks"], 1, "{evidence}");
    assert_eq!(
        evidence["audit"]["started"], true,
        "animation was never exercised: {evidence}"
    );
    assert_eq!(
        evidence["audit"]["finished"], true,
        "clicked during animation: {evidence}"
    );
    assert_eq!(evidence["audit"]["sameBoxAtClick"], true, "{evidence}");
    assert!(
        evidence["audit"]["stableFrames"].as_u64().unwrap() >= 2,
        "need identical boxes in two animation frames: {evidence}"
    );
    passed(&result, "STABLE", &[("click", "dom_mutated")]);
}

#[test]
#[ignore = "Playwright actionability: isolated stock Chromium"]
fn scroll_into_view() {
    let (run, result) = execute("scroll_into_view");
    let evidence = probe(&run);
    assert_eq!(evidence["audit"]["clicks"], 1, "{evidence}");
    assert_eq!(evidence["audit"]["inView"], true, "{evidence}");
    assert!(
        evidence["audit"]["x"].as_f64().unwrap() > 0.
            && evidence["audit"]["y"].as_f64().unwrap() > 0.,
        "both scroll axes must be exercised: {evidence}"
    );
    passed(&result, "SCROLLED", &[("click", "dom_mutated")]);
}

#[test]
#[ignore = "Playwright actionability: isolated stock Chromium"]
fn detached_reresolve() {
    let (run, result) = execute("detached_reresolve");
    let evidence = probe(&run);
    assert_eq!(
        evidence["audit"]["replacements"], 1,
        "detachment was never exercised: {evidence}"
    );
    assert_eq!(evidence["audit"]["oldClicks"], 0, "{evidence}");
    assert_eq!(
        evidence["audit"]["clicks"], 1,
        "must re-resolve and click replacement once: {result}; {evidence}"
    );
    passed(&result, "REPLACEMENT", &[("click", "dom_mutated")]);
}

macro_rules! fill_case {
    ($name:ident, $answer:literal) => {
        #[test]
        #[ignore = "Playwright actionability: isolated stock Chromium"]
        fn $name() {
            let (run, result) = execute(stringify!($name));
            let evidence = probe(&run);
            assert!(
                evidence["audit"]["inputs"].as_u64().unwrap() > 0,
                "{result}; {evidence}"
            );
            passed(&result, $answer, &[("fill", "value_changed")]);
        }
    };
}
#[test]
#[ignore = "webjit actionability: covered fill must not dispatch"]
fn covered_fill() {
    let (run, result) = execute("covered_fill");
    let evidence = probe(&run);
    assert_eq!(evidence["audit"]["inputs"], 0, "{evidence}");
    assert_eq!(evidence["value"], "", "{evidence}");
    assert_eq!(evidence["text"], "UNCHANGED", "{evidence}");
    rejected(&result, "fill", &["intercept"], false);
}

#[test]
#[ignore = "webjit actionability: fill waits for stable geometry"]
fn moving_fill() {
    let (run, result) = execute("moving_fill");
    let evidence = probe(&run);
    assert_eq!(evidence["audit"]["started"], true, "{evidence}");
    assert_eq!(evidence["audit"]["finished"], true, "{evidence}");
    assert_eq!(evidence["audit"]["sameBoxAtInput"], true, "{evidence}");
    assert!(
        evidence["audit"]["stableFrames"].as_u64().unwrap() >= 2,
        "{evidence}"
    );
    assert!(
        evidence["audit"]["inputs"].as_u64().unwrap() > 0,
        "{evidence}"
    );
    passed(&result, "FILLED", &[("fill", "value_changed")]);
}
fill_case!(contenteditable_fill, "EDITED");

macro_rules! select_case {
    ($name:ident) => {
        #[test]
        #[ignore = "Playwright actionability: isolated stock Chromium"]
        fn $name() {
            let (run, result) = execute(stringify!($name));
            let evidence = probe(&run);
            assert_eq!(evidence["value"], "CA", "{evidence}");
            assert_eq!(evidence["audit"], json!({"inputs":1,"changes":1}), "select must emit input and change once: {evidence}");
            passed(&result, "CA", &[("select", "value_changed")]);
            assert_eq!(actions(&result, "select")[0]["state"]["value"], "Canada", "effect report must show selected label: {result}");
        }
    };
}
select_case!(select_by_value);
select_case!(select_by_label);

macro_rules! checked_case {
    ($name:ident, $checked:literal, $answer:literal) => {
        #[test]
        #[ignore = "Playwright actionability: isolated stock Chromium"]
        fn $name() {
            let (run, result) = execute(stringify!($name));
            let evidence = probe(&run);
            assert_eq!(evidence["checked"], $checked, "{evidence}");
            assert_eq!(
                evidence["audit"]["changes"], 1,
                "idempotent repeat must not toggle or emit change: {evidence}"
            );
            passed(&result, $answer, &[("click", "value_changed")]);
            let state = &actions(&result, "click")[0]["state"]["states"];
            assert!(
                state.as_array().unwrap().contains(&json!(if $checked {
                    "checked"
                } else {
                    "checked=false"
                })),
                "{result}"
            );
        }
    };
}
checked_case!(check_idempotent, true, "CHECKED");
checked_case!(uncheck_idempotent, false, "UNCHECKED");

#[test]
#[ignore = "Playwright actionability: isolated stock Chromium"]
fn press_modifiers() {
    let (run, result) = execute("press_modifiers");
    let evidence = probe(&run);
    assert_eq!(
        evidence["audit"]["keys"],
        json!([
            {"ctrl":true,"shift":true,"alt":false,"meta":false},
            {"ctrl":false,"shift":false,"alt":false,"meta":false}
        ]),
        "modifiers must be held for the chord and released for the next key: {evidence}"
    );
    passed(
        &result,
        "RELEASED",
        &[
            ("fill", "value_changed"),
            ("key", "dom_mutated"),
            ("key", "dom_mutated"),
        ],
    );
}

macro_rules! scope_case {
    ($name:ident, $value:literal, $answer:literal) => {
        #[test]
        #[ignore = "Playwright actionability: isolated stock Chromium"]
        fn $name() {
            let (run, result) = execute(stringify!($name));
            let evidence = probe(&run);
            assert_eq!(evidence["audit"]["clicks"], 1, "{result}; {evidence}");
            assert!(
                evidence["audit"]["inputs"].as_u64().unwrap() > 0,
                "{evidence}"
            );
            assert_eq!(evidence["audit"]["value"], $value, "{evidence}");
            passed(
                &result,
                $answer,
                &[("fill", "value_changed"), ("click", "dom_mutated")],
            );
        }
    };
}
scope_case!(frame_target, "FRAME-TEXT", "FRAME-SAVED");
scope_case!(shadow_target, "SHADOW-TEXT", "SHADOW-SAVED");

#[test]
#[ignore = "Playwright actionability: isolated stock Chromium"]
fn strict_ambiguity() {
    let (run, result) = execute("strict_ambiguity");
    let evidence = probe(&run);
    assert_eq!(
        evidence["audit"],
        json!({"first":0,"second":0}),
        "ambiguous locator must not dispatch: {evidence}"
    );
    assert_eq!(result["success"], false, "{result}");
    assert_eq!(result["answer"], "", "{result}");
    let error = result["error"].as_str().unwrap();
    assert!(error.contains("ambiguous"), "{result}");
    let candidates = error
        .split("closest:")
        .nth(1)
        .unwrap_or("")
        .lines()
        .next()
        .unwrap_or("");
    let refs: std::collections::HashSet<_> = candidates
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|s| {
            s.strip_prefix('e').is_some_and(|digits| {
                !digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit())
            })
        })
        .collect();
    assert!(
        refs.len() >= 2,
        "ambiguity must list distinct candidate refs: {result}"
    );
    assert!(
        candidates.matches("button \"Duplicate\"").count() == 2,
        "ambiguity must name the candidates: {result}"
    );
    assert!(
        actions(&result, "click")
            .iter()
            .all(|a| a["outcome"] != "effect"),
        "{result}"
    );
}

#[test]
#[ignore = "Playwright actionability: isolated stock Chromium"]
fn no_visible_effect() {
    let (run, result) = execute("no_visible_effect");
    let evidence = probe(&run);
    assert_eq!(
        evidence["audit"]["handlers"], 1,
        "one handler invocation is not a visible effect: {evidence}"
    );
    assert_eq!(evidence["text"], "UNCHANGED", "{evidence}");
    rejected(&result, "click", &["no effect"], true);
}

macro_rules! delayed_case {
    ($name:ident, $answer:literal) => {
        #[test]
        #[ignore = "Playwright actionability: isolated stock Chromium"]
        fn $name() {
            let (run, result) = execute(stringify!($name));
            let evidence = probe(&run);
            assert_eq!(evidence["audit"], json!({"clicks":1,"armed":true,"ready":true}), "must wait for the armed transition: {result}; {evidence}");
            passed(&result, $answer, &[("click", "dom_mutated")]);
        }
    };
}
delayed_case!(enabled_after_delay, "ENABLED");
delayed_case!(visible_after_delay, "VISIBLE");
