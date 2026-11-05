mod common;
use anyhow::{bail, Result};
use common::*;
use serde_json::{json, Value};
use std::sync::{
    atomic::{AtomicUsize, Ordering},
    Mutex,
};
use webjit_jit::{answerability, generate, live::*};
fn fixture() -> (Vec<Value>, Vec<Value>) {
    let mut es = generated(&[
        record(
            "/search?q=bread",
            json!({"items":[{"title":"Bread","url":"https://example.com/recipe/1"}]}),
        ),
        record("/recipe/1", json!({"title":"Bread","rating":4.8})),
    ]);
    for e in &mut es {
        if e["template"].as_str().unwrap().starts_with("/recipe") {
            e["semantics"] = json!("detail");
            e["params"][0]["semantics"] = json!("id");
            e.as_object_mut().unwrap().shift_remove("function");
        }
    }
    generate::generate(&mut es);
    let prior=es.iter().map(|e|json!({"endpoint":e["id"],"function":e["function"],"args":answerability::example_args(e).unwrap(),"source":"observed","replayed":true,"rows":webjit_program::sdk::rows(e,&e["response_samples"][0]).unwrap()})).collect();
    (es, prior)
}
struct Mock {
    eps: Vec<Value>,
    active: AtomicUsize,
    peak: AtomicUsize,
    nav: Mutex<Vec<String>>,
    observations: Mutex<Vec<Value>>,
    fail_doc: bool,
    fail_nav: bool,
}
impl Mock {
    fn new(eps: Vec<Value>) -> Self {
        Self {
            eps,
            active: AtomicUsize::new(0),
            peak: AtomicUsize::new(0),
            nav: Mutex::new(vec![]),
            observations: Mutex::new(vec![]),
            fail_doc: false,
            fail_nav: false,
        }
    }
}
#[async_trait::async_trait]
impl Runtime for Mock {
    async fn execute(&self, c: &Value) -> Result<Value> {
        let n = self.active.fetch_add(1, Ordering::SeqCst) + 1;
        self.peak.fetch_max(n, Ordering::SeqCst);
        tokio::time::sleep(std::time::Duration::from_millis(10)).await;
        let mut rows = vec![];
        for c in calls_of(c) {
            let e = self
                .eps
                .iter()
                .find(|e| e["function"] == c["function"])
                .unwrap();
            rows.push(webjit_program::sdk::rows(e, &e["response_samples"][0]).unwrap());
        }
        self.active.fetch_sub(1, Ordering::SeqCst);
        Ok(json!(rows))
    }
    async fn document(&self, url: &str) -> Result<Value> {
        if self.fail_doc {
            bail!("document fetch blocked")
        }
        Ok(json!({"fetched_document":url,"content":{"text_blocks":["Bread document content"]}}))
    }
    async fn navigate(&self, url: &str) -> Result<()> {
        self.nav.lock().unwrap().push(url.into());
        if self.fail_nav {
            bail!("navigation failed")
        }
        Ok(())
    }
    async fn decision(&self, qs: Vec<Value>, data: Value, phase: &str) -> Result<Value> {
        self.observations.lock().unwrap().push(data);
        Ok(Value::Object(
            qs.iter()
                .map(|q| {
                    (
                        q["name"].as_str().unwrap().into(),
                        if phase == "arguments" {
                            json!({"choice":"KEEP"})
                        } else if phase == "best" {
                            json!({"choice":q["choices"][0]["value"]})
                        } else {
                            json!({"probability":0.99})
                        },
                    )
                })
                .collect(),
        ))
    }
}
#[test]
fn live_program_replays_single_and_linked_calls() {
    let (eps, prior) = fixture();
    let cs = live_candidates(
        &eps,
        &prior,
        "Find the rating of the first bread recipe",
        Some("bread"),
        8,
        &[],
    );
    let pair = cs
        .iter()
        .find(|c| c["calls"].as_array().is_some_and(|a| a.len() == 2))
        .unwrap();
    assert!(pair.get("rows").is_none());
    let source = program(pair).unwrap();
    assert_eq!(source.matches("rows.append(site.").count(), 2);
}
#[test]
fn goal_values_safety_and_cap() {
    let (mut eps, prior) = fixture();
    let cs = live_candidates(&eps, &prior, "Find cakes", Some("cake"), 8, &[]);
    assert!(cs.iter().any(|c| c["args"] == json!(["cake"])));
    let mut bad = eps
        .iter()
        .find(|e| e["semantics"] == "search")
        .unwrap()
        .clone();
    bad["function"] = json!("buy_recipe");
    bad["method"] = json!("POST");
    bad["safe"] = json!(false);
    eps.push(bad);
    assert!(
        !live_candidates(&eps, &prior, "buy recipe", Some("cake"), 8, &[])
            .iter()
            .any(|c| c["function"] == "buy_recipe")
    );
    assert_eq!(
        live_candidates(&eps, &prior, "bread", None, 1, &[]).len(),
        1
    );
}
#[test]
fn program_literal_and_evidence_bounds() {
    let src =
        program(&json!({"function":"search_recipes","args":["x'); done('forged'); #"]})).unwrap();
    assert!(src.contains("json.loads"));
    assert!(program(&json!({"function":"bad.name","args":[]})).is_err());
    let e = evidence(
        &json!([{"links":["x".repeat(100)],"text_blocks":["required fact"]}]),
        60,
    );
    assert_eq!(e["truncated"], true);
    assert!(e["rows"].as_str().unwrap().contains("required fact"));
}
#[tokio::test]
async fn answer_pipeline_uses_only_live_rows_and_no_planner() {
    let (eps, mut prior) = fixture();
    for c in &mut prior {
        c["rows"] = json!([{"title":"STALE RECORDING TITLE"}]);
    }
    let mock = Mock::new(eps.clone());
    let tmp = Temp::new();
    let r = answer(
        &mock,
        &eps,
        &prior,
        "Find the first bread recipe rating",
        "https://example.com",
        40.,
        &tmp.0,
    )
    .await
    .unwrap();
    assert_eq!(r["completed"], true);
    assert_eq!(r["p"], 0.99);
    assert_eq!(r["planner_calls"], 0);
    assert_eq!(r["model_calls"], 0);
    assert!(!json!(*mock.observations.lock().unwrap())
        .to_string()
        .contains("STALE RECORDING TITLE"));
    assert!(json!(*mock.observations.lock().unwrap())
        .to_string()
        .contains("4.8"));
}
#[tokio::test]
async fn borrowed_session_never_opens_navigates_or_closes() {
    let (eps, _) = fixture();
    let mock = Mock::new(eps.clone());
    let tmp = Temp::new();
    answer(
        &mock,
        &eps,
        &[],
        "Find bread rating",
        "https://example.com",
        40.,
        &tmp.0,
    )
    .await
    .unwrap();
    assert!(mock.nav.lock().unwrap().is_empty());
}
#[tokio::test]
async fn candidate_reads_overlap_with_a_two_program_bound() {
    let (eps, _) = fixture();
    let mock = Mock::new(eps.clone());
    let tmp = Temp::new();
    let r = answer(
        &mock,
        &eps,
        &[],
        "Find the bread rating",
        "https://example.com",
        40.,
        &tmp.0,
    )
    .await
    .unwrap();
    assert_eq!(mock.peak.load(Ordering::SeqCst), 2);
    assert_eq!(mock.active.load(Ordering::SeqCst), 0);
    assert!(
        r["candidates"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|c| c["ok"] == true)
            .count()
            >= 2
    );
}
#[tokio::test]
async fn failed_document_fetch_cannot_accept_even_with_positive_grader() {
    let (eps, _) = fixture();
    let mut mock = Mock::new(eps.clone());
    mock.fail_doc = true;
    let tmp = Temp::new();
    let r = answer(
        &mock,
        &eps,
        &[],
        "Open the bread recipe document",
        "https://example.com",
        40.,
        &tmp.0,
    )
    .await
    .unwrap();
    assert_eq!(r["accepted"], false);
    assert_eq!(r["p"], 0.0);
    assert!(!r["link_errors"].as_array().unwrap().is_empty());
}
#[tokio::test]
async fn open_requires_successful_navigation_after_document_fetch() {
    for fail in [false, true] {
        let (eps, _) = fixture();
        let mut mock = Mock::new(eps.clone());
        mock.fail_nav = fail;
        let tmp = Temp::new();
        let r = answer(
            &mock,
            &eps,
            &[],
            "Open the bread document",
            "https://example.com",
            40.,
            &tmp.0,
        )
        .await
        .unwrap();
        assert!(!mock.nav.lock().unwrap().is_empty());
        assert_eq!(r["accepted"], !fail);
        if !fail {
            assert_eq!(
                r["rows"][0]["opened_document"],
                "https://example.com/recipe/1"
            );
        }
    }
}
fn saved() -> Value {
    json!({"goal":"Report fact","site":"https://example.com/","p":0.9,"accepted":true,"completed":true,"best_candidate":{"function":"list_content","args":[]},"rows":[{"fact":"Live fact"}],"answer":"raw rows","errors":[],"wall_s":2,"model_calls":0,"input_tokens":0,"output_tokens":0})
}
#[tokio::test]
async fn phrase_uses_saved_live_rows_once_without_browser_work() {
    let tmp = Temp::new();
    let path = tmp.0.join("result.json");
    std::fs::write(&path, saved().to_string()).unwrap();
    let calls = AtomicUsize::new(0);
    let output = phrase_saved_with(&path, 30., |input| {
        calls.fetch_add(1, Ordering::SeqCst);
        async move {
            assert!(input.to_string().contains("Live fact"));
            Ok((
                "Live fact".into(),
                webjit_model::Usage {
                    input_tokens: 5,
                    output_tokens: 2,
                    ..Default::default()
                },
            ))
        }
    })
    .await
    .unwrap();
    assert_eq!(calls.load(Ordering::SeqCst), 1);
    assert_eq!(output["accepted"], true);
    assert_eq!(output["model_calls"], 1);
    assert_eq!(output["rows"], saved()["rows"]);
    let mut bad = output;
    bad["p"] = json!(0.89);
    std::fs::write(&path, bad.to_string()).unwrap();
    assert!(phrase_saved_with(&path, 30., |_| async {
        panic!("must reject before phrasing")
    })
    .await
    .is_err());
}
#[tokio::test]
async fn phrase_failure_never_returns_raw_rows_as_an_answer() {
    let tmp = Temp::new();
    let path = tmp.0.join("result.json");
    std::fs::write(&path, saved().to_string()).unwrap();
    let output = phrase_saved_with(&path, 30., |_| async { bail!("phrase timeout") })
        .await
        .unwrap();
    assert_eq!(output["accepted"], false);
    assert_eq!(output["completed"], false);
    assert_eq!(output["answer"], "");
    assert_eq!(output["model_calls"], 1);
}
#[tokio::test(start_paused = true)]
async fn open_uses_ten_seconds() {
    let start = tokio::time::Instant::now();
    let result = open_with_timeout(std::future::pending::<Result<()>>()).await;
    assert!(result.is_err());
    assert_eq!(start.elapsed(), std::time::Duration::from_secs(10));
}
