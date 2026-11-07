//! The provenance shadow evaluator follows user-defined functions: composed
//! strings ground when every non-literal piece comes from a host return, and
//! every fallback to lexical grounding names its cause in the evidence.
#[path = "support/data.rs"]
mod data;
use data::{executor, server, Server};
use webjit_program::Status;

fn latest() -> Vec<u8> {
    serde_json::json!({"topic_list":{"topics":[
        {"title":"Pinned welcome","id":1,"created_at":"2026-11-07T13:00:00.000Z","slug":"pinned-welcome","category_id":1,"pinned":true,"pinned_globally":true},
        {"title":"Import from phpBB fails","id":2,"created_at":"2026-11-07T12:04:26.123Z","slug":"import-from-phpbb-fails","category_id":3},
        {"title":"Composer loses draft","id":3,"created_at":"2026-11-07T12:28:09.123Z","slug":"composer-loses-draft","category_id":4},
        {"title":"Docker rebuild stuck","id":4,"created_at":"2026-11-07T12:58:17.123Z","slug":"docker-rebuild-stuck","category_id":5},
        {"title":"Feature idea: chat threads","id":5,"created_at":"2026-11-07T11:58:17.123Z","slug":"feature-idea-chat-threads","category_id":2},
        {"title":"Theme component question","id":6,"created_at":"2026-11-07T10:58:17.123Z","slug":"theme-component-question","category_id":3},
        {"title":"Oldest of all","id":7,"created_at":"2026-11-07T09:58:17.123Z","slug":"oldest-of-all","category_id":4}
    ]}})
    .to_string()
    .into_bytes()
}
fn site() -> Vec<u8> {
    serde_json::json!({"categories":[
        {"id":1,"name":"Product Support"},
        {"id":2,"name":"Contribute"},
        {"id":3,"name":"Migration","parent_category_id":1},
        {"id":4,"name":"Bug","parent_category_id":2},
        {"id":5,"name":"Self-hosting","parent_category_id":1}
    ]})
    .to_string()
    .into_bytes()
}
async fn api() -> Server {
    server(vec![("/latest.json", latest()), ("/site.json", site())]).await
}
fn program(url: &str) -> String {
    include_str!("fixtures/fetch_topics_defs.py").replace("https://meta.discourse.org", url)
}
fn provenance(exec: &webjit_program::Executor) -> Vec<String> {
    exec.evidence_log
        .iter()
        .filter(|o| o["kind"] == "provenance")
        .map(|o| o["text"].as_str().unwrap().to_owned())
        .collect()
}

#[tokio::test]
async fn user_defined_function_composes_grounded_category_names() {
    let s = api().await;
    let mut exec = executor(&s.url);
    let out = exec.run_python(&program(&s.url)).await;
    assert_eq!(out.status, Status::Done, "{}", out.reason);
    assert_eq!(exec.unverified, Vec::<String>::new());
    assert!(exec.proof_summary().is_some(), "answer must be storable");
    assert!(provenance(&exec).is_empty(), "{:?}", provenance(&exec));
    let answer: serde_json::Value = serde_json::from_str(&out.answer).unwrap();
    let categories: Vec<_> = answer
        .as_array()
        .unwrap()
        .iter()
        .map(|row| row["category"].as_str().unwrap())
        .collect();
    assert_eq!(
        categories,
        [
            "Product Support > Self-hosting",
            "Contribute > Bug",
            "Product Support > Migration",
            "Contribute",
            "Product Support > Migration"
        ]
    );
}

#[tokio::test]
async fn fabricated_function_result_stays_unverified() {
    let s = api().await;
    let mut exec = executor(&s.url);
    let source = program(&s.url).replace(
        "return f\"{p['name']} > {c['name']}\" if p else c['name']",
        "return 'Secret'",
    );
    let out = exec.run_python(&source).await;
    assert_eq!(out.status, Status::Done, "{}", out.reason);
    assert_eq!(exec.unverified, ["Secret"]);
    assert!(exec.proof_summary().is_none());
}

#[tokio::test]
async fn mutated_grounded_value_stays_unverified() {
    let s = api().await;
    let mut exec = executor(&s.url);
    let source = program(&s.url).replace(
        "return f\"{p['name']} > {c['name']}\" if p else c['name']",
        "return (f\"{p['name']} > {c['name']}\" if p else c['name']).replace('Migration', 'Migrations')",
    );
    let out = exec.run_python(&source).await;
    assert_eq!(out.status, Status::Done, "{}", out.reason);
    assert!(
        exec.unverified
            .iter()
            .any(|u| u == "Product Support > Migrations"),
        "{:?}",
        exec.unverified
    );
    assert!(exec.proof_summary().is_none());
}

#[tokio::test]
async fn recursion_exhausts_the_step_budget_and_names_it() {
    let s = api().await;
    let mut exec = executor(&s.url);
    let source = format!(
        "r = fetch('{}/latest.json')\ntopics = r['json']['topic_list']['topics']\ndef fib(n):\n    return n if n < 2 else fib(n - 1) + fib(n - 2)\ndone({{'title': topics[1]['title'], 'fib': fib(16)}})",
        s.url
    );
    let out = exec.run_python(&source).await;
    assert_eq!(out.status, Status::Done, "{}", out.reason);
    assert_eq!(exec.unverified, ["987"]);
    assert_eq!(
        provenance(&exec),
        ["step budget exceeded in 'fib' at line 4"]
    );
}

#[tokio::test]
async fn unsupported_construct_is_named_and_lexical_grounding_still_applies() {
    let s = api().await;
    let mut exec = executor(&s.url);
    let source = format!(
        "r = fetch('{}/latest.json')\ntopics = r['json']['topic_list']['topics']\nnames = []\ni = 0\nwhile i < 2:\n    names.append(topics[i]['title'])\n    i += 1\ndone(names)",
        s.url
    );
    let out = exec.run_python(&source).await;
    assert_eq!(out.status, Status::Done, "{}", out.reason);
    assert_eq!(
        provenance(&exec),
        ["unsupported construct 'while' at line 5"]
    );
    assert_eq!(exec.unverified, Vec::<String>::new());
    assert!(exec.proof_summary().is_some());
}
