//! Fetch bodies are program data: they count against the fetch budget, never
//! against host evidence, and evidence keeps only a bounded excerpt. Every
//! response comes from an owned loopback server.
#[path = "support/data.rs"]
mod data;
use data::{executor, server, Server, KB, MB};
use webjit_program::{Status, FETCH_EXCERPT};

/// A JSON document of exactly `size` bytes with recognisable item names.
fn document(size: usize) -> Vec<u8> {
    let mut items = Vec::new();
    let mut length = 0;
    for i in 0.. {
        let item = format!(r#"{{"id":{i},"name":"Widget Alpha {i}"}}"#);
        if length + item.len() + 64 > size {
            break;
        }
        length += item.len() + 1;
        items.push(item);
    }
    let head = format!(r#"{{"items":[{}],"pad":""#, items.join(","));
    let tail = r#""}"#;
    let mut body = head.into_bytes();
    body.resize(size - tail.len(), b'x');
    body.extend_from_slice(tail.as_bytes());
    assert_eq!(body.len(), size);
    body
}

fn topics() -> Vec<u8> {
    serde_json::json!({"topic_list":{"topics":[
        {"title":"Older topic","id":7,"created_at":"2026-11-07T12:04:26.123Z","posts_count":2,"reply_count":1,"slug":"older-topic","category_id":3},
        {"title":"Newest topic","id":8,"created_at":"2026-11-07T12:28:09.123Z","posts_count":1,"reply_count":0,"slug":"newest-topic","category_id":4},
        {"title":"Pinned topic","id":9,"created_at":"2026-11-07T12:58:17.123Z","posts_count":1,"reply_count":0,"slug":"pinned-topic","pinned":true}
    ]}})
    .to_string()
    .into_bytes()
}

async fn api() -> Server {
    server(vec![
        ("/small.json", document(600 * KB)),
        ("/big.json", document(9 * MB)),
        ("/latest.json", topics()),
    ])
    .await
}

#[tokio::test]
async fn fetch_body_is_data_and_grounds_within_the_host_evidence_budget() {
    let s = api().await;
    let mut exec = executor(&s.url);
    let out = exec
        .run_python(&format!(
            "r = fetch('{}/small.json')['json']\ndone({{'first': r['items'][0]['name'], 'last': r['items'][-1]['id']}})",
            s.url
        ))
        .await;
    assert_eq!(out.status, Status::Done, "{}", out.reason);
    assert!(exec.unverified.is_empty(), "{:?}", exec.unverified);
    assert!(exec.proof_summary().is_some());
    assert!(exec.fetch_grounded_answer("Widget Alpha 0"));
    assert!(!exec.fetch_grounded_answer("Widget Omega 999999"));
}

#[tokio::test]
async fn fetch_evidence_keeps_the_request_and_a_bounded_excerpt() {
    let s = api().await;
    let mut exec = executor(&s.url);
    let out = exec
        .run_python(&format!(
            "r = fetch('{}/small.json')\ndone(r['status'])",
            s.url
        ))
        .await;
    assert_eq!(out.status, Status::Done, "{}", out.reason);
    let records: Vec<_> = exec
        .evidence_log
        .iter()
        .filter(|o| o["kind"] == "fetch")
        .collect();
    assert_eq!(records.len(), 1, "{:?}", exec.evidence_log);
    let record = records[0];
    assert_eq!(record["method"], "GET");
    assert_eq!(record["target"], format!("{}/small.json", s.url));
    assert_eq!(record["status"], 200);
    assert_eq!(record["bytes"], 600 * KB);
    assert_eq!(record["completeness"]["complete"], true);
    assert_eq!(record["excerpt_truncated"], true);
    let excerpt = record["text"].as_str().unwrap();
    assert!(excerpt.len() <= FETCH_EXCERPT, "{}", excerpt.len());
    assert!(
        excerpt.starts_with("items: id: 0\nname: Widget Alpha 0"),
        "{excerpt}"
    );
    assert!(
        !excerpt.contains("pad"),
        "excerpt reached the end of a 600 KB body"
    );
}

#[tokio::test]
async fn oversized_fetch_fails_with_the_named_per_response_limit() {
    let s = api().await;
    let mut exec = executor(&s.url);
    let out = exec
        .run_python(&format!(
            "a = fetch('{0}/small.json')\nb = fetch('{0}/big.json')\ndone(a['status'])",
            s.url
        ))
        .await;
    assert_eq!(out.status, Status::Deopt);
    assert!(
        out.reason.contains(&format!(
            "fetch budget exceeded: 9 MB over 8 MB per response after GET {}/big.json (9 MB); narrow the request or fetch in a new program",
            s.url
        )),
        "{}",
        out.reason
    );
    assert!(!out.reason.contains("host_budget"), "{}", out.reason);
    let fetched: Vec<_> = exec
        .evidence_log
        .iter()
        .filter(|o| o["kind"] == "fetch")
        .map(|o| o["target"].as_str().unwrap().to_owned())
        .collect();
    assert_eq!(fetched, [format!("{}/small.json", s.url)]);
}

#[tokio::test]
async fn total_fetch_budget_names_the_limit_and_request() {
    let s = api().await;
    let mut exec = executor(&s.url).with_fetch_budget(MB, 8 * MB);
    let out = exec
        .run_python(&format!(
            "a = fetch('{0}/small.json?n=1')\nb = fetch('{0}/small.json?n=2')\ndone(a['status'])",
            s.url
        ))
        .await;
    assert_eq!(out.status, Status::Deopt);
    assert!(
        out.reason.contains(&format!(
            "fetch budget exceeded: 1.2 MB over 1 MB after GET {}/small.json?n=2 (0.6 MB); narrow the request or fetch in a new program",
            s.url
        )),
        "{}",
        out.reason
    );
}

#[tokio::test]
async fn ten_600_kb_fetches_fit_one_program() {
    let s = api().await;
    let mut exec = executor(&s.url);
    let out = exec
        .run_python(&format!(
            "names = []\nfor i in range(10):\n    names.append(fetch(f'{}/small.json?i={{i}}')['json']['items'][i]['name'])\ndone(names)",
            s.url
        ))
        .await;
    assert_eq!(out.status, Status::Done, "{}", out.reason);
    assert!(exec.unverified.is_empty(), "{:?}", exec.unverified);
    assert_eq!(
        serde_json::from_str::<Vec<String>>(&out.answer).unwrap()[9],
        "Widget Alpha 9"
    );
    assert_eq!(
        exec.evidence_log
            .iter()
            .filter(|o| o["kind"] == "fetch")
            .count(),
        10
    );
}

#[tokio::test]
async fn fetch_topics_fstring_fixture_grounds_from_the_data_store() {
    let s = api().await;
    let source = include_str!("fixtures/fetch_topics_fstring.py")
        .replace("https://meta.discourse.org", &s.url);
    let mut exec = executor(&s.url);
    let out = exec.run_python(&source).await;
    assert_eq!(out.status, Status::Done, "{}", out.reason);
    assert!(exec.unverified.is_empty(), "{:?}", exec.unverified);
    assert!(exec.proof_summary().is_some());
    let answer: serde_json::Value = serde_json::from_str(&out.answer).unwrap();
    assert_eq!(answer[0]["title"], "Newest topic");
    assert_eq!(answer[0]["url"], format!("{}/t/newest-topic/8", s.url));
    assert_eq!(answer[0]["replies"], 0);
    assert_eq!(answer.as_array().unwrap().len(), 2);
}
