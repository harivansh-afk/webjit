//! Program-level guarantees in addition to the offline HTTP transport fixtures.
use serde_json::{json, Value};
use std::sync::{
    atomic::{AtomicUsize, Ordering},
    Arc,
};
use webjit_core::{Effect, Ref, Surface, SurfaceError, Tree};
use webjit_program::{Executor, Status};

#[derive(Default)]
struct Page {
    writes: AtomicUsize,
    status: AtomicUsize,
    drift: AtomicUsize,
    submitted: AtomicUsize,
    inert: AtomicUsize,
    focused: AtomicUsize,
    action_error: std::sync::Mutex<Option<&'static str>>,
    message: std::sync::Mutex<String>,
}
#[async_trait::async_trait]
impl Surface for Page {
    async fn tree(&self) -> Result<Tree, SurfaceError> {
        Ok(Tree {
            url: "https://example.test/".into(),
            root: webjit_core::Node {
                role: "document".into(),
                states: if self.focused.load(Ordering::SeqCst) > 0 {
                    vec!["focused".into()]
                } else {
                    vec![]
                },
                children: vec![
                    webjit_core::Node {
                        r#ref: 3,
                        role: "textbox".into(),
                        name: "Message".into(),
                        states: if self.focused.load(Ordering::SeqCst) > 0 {
                            vec!["focused".into()]
                        } else {
                            vec![]
                        },
                        value: Some(self.message.lock().unwrap().clone()),
                        ..Default::default()
                    },
                    webjit_core::Node {
                        r#ref: 1,
                        role: "button".into(),
                        name: "Submit".into(),
                        ..Default::default()
                    },
                    webjit_core::Node {
                        r#ref: 2,
                        role: "main".into(),
                        name: if self.submitted.load(Ordering::SeqCst) == 0 {
                            if self.drift.load(Ordering::SeqCst) == 0 {
                                "Ready"
                            } else {
                                "New unrelated announcement"
                            }
                        } else {
                            "Submitted"
                        }
                        .into(),
                        ..Default::default()
                    },
                ],
                ..Default::default()
            },
            ..Default::default()
        })
    }
    async fn url(&self) -> Result<String, SurfaceError> {
        Ok("https://example.test/".into())
    }
    async fn brief(&self, _: usize) -> Result<String, SurfaceError> {
        Ok("fixture".into())
    }
    async fn settle(&self) -> Result<bool, SurfaceError> {
        Ok(true)
    }
    async fn js(&self, _: &str) -> Result<Value, SurfaceError> {
        self.writes.fetch_add(1, Ordering::SeqCst);
        Ok(json!("changed"))
    }
    async fn fetch(
        &self,
        _: &str,
        method: &str,
        _: Value,
        _: Value,
        allow: bool,
    ) -> Result<Value, SurfaceError> {
        assert_eq!(method, "POST");
        assert!(allow);
        self.writes.fetch_add(1, Ordering::SeqCst);
        let status = self.status.load(Ordering::SeqCst);
        Ok(
            json!({"status":if status == 0 {200} else {status},"body":if self.drift.load(Ordering::SeqCst) == 0 {json!({"changed":true})} else {json!({"error":"denied"})}}),
        )
    }
    async fn navigate(&self, _: &str) -> Result<(), SurfaceError> {
        Ok(())
    }
    async fn click(&self, _: Ref) -> Result<Effect, SurfaceError> {
        self.writes.fetch_add(1, Ordering::SeqCst);
        if let Some(message) = *self.action_error.lock().unwrap() {
            return Err(SurfaceError::Action(message.into()));
        }
        if self.inert.load(Ordering::SeqCst) == 0 {
            self.submitted.store(1, Ordering::SeqCst);
        }
        Ok(Effect {
            dom_mutated: true,
            ..Default::default()
        })
    }
    async fn fill(&self, target: Ref, text: &str, submit: bool) -> Result<Effect, SurfaceError> {
        assert_eq!(target, 3);
        *self.message.lock().unwrap() = text.into();
        self.writes.fetch_add(1, Ordering::SeqCst);
        if submit {
            self.submitted.store(1, Ordering::SeqCst);
        }
        Ok(Effect {
            value_changed: true,
            ..Default::default()
        })
    }
    async fn select(&self, _: Ref, _: &str) -> Result<Effect, SurfaceError> {
        unreachable!()
    }
    async fn form_identity(&self, target: Ref) -> Result<Value, SurfaceError> {
        if self.focused.load(Ordering::SeqCst) > 0 {
            assert_eq!(
                target, 3,
                "Enter must bind the focused control, not the document"
            );
        }
        Ok(Value::Null)
    }
    async fn key(&self, key: &str) -> Result<Effect, SurfaceError> {
        assert_eq!(key, "Enter");
        assert_eq!(self.focused.load(Ordering::SeqCst), 1);
        self.submitted.store(1, Ordering::SeqCst);
        Ok(Effect {
            dom_mutated: true,
            ..Default::default()
        })
    }
    async fn scroll(&self, _: i64) -> Result<(), SurfaceError> {
        unreachable!()
    }
}
#[tokio::test]
async fn written_run_records_contract_and_rejects_duplicates() {
    let page = Arc::new(Page::default());
    let mut exec = Executor::new(page.clone()).with_sdk(None);
    let r = exec
        .run_python(
            "r=fetch('/items',method='POST',body={'x':1},allow_write=True)\ndone('changed')",
        )
        .await;
    assert_eq!(r.status, Status::Done, "{}", r.reason);
    assert!(exec
        .proof_summary()
        .unwrap()
        .keys()
        .any(|k| k.starts_with("__webjit_write_contracts:")));
    assert!(r.vars.values().any(|v| v == "attempted"));
    let r=exec.run_python("fetch('/items',method='POST',body={'x':1},allow_write=True)\nfetch('/items',method='POST',body={'x':1},allow_write=True)\ndone('changed')").await;
    assert_eq!(r.status, Status::Deopt);
    assert!(r.reason.contains("identical write"));
    assert!(r.replay_prefix.is_none());
    assert_eq!(page.writes.load(Ordering::SeqCst), 2);
}
#[tokio::test]
async fn again_is_explicit_and_guard_resets_per_run() {
    let page = Arc::new(Page::default());
    let mut exec = Executor::new(page.clone()).with_sdk(None);
    for _ in 0..2 {
        let r=exec.run_python("fetch('/items',method='POST',body={'x':1},allow_write=True)\nfetch('/items',method='POST',body={'x':1},allow_write=True,again=True)\ndone('changed')").await;
        assert_eq!(r.status, Status::Done, "{}", r.reason);
    }
    assert_eq!(page.writes.load(Ordering::SeqCst), 4);
}
#[tokio::test]
async fn legacy_registry_write_without_contract_deopts_before_sending() {
    let page = Arc::new(Page::default());
    let mut exec = Executor::new(page.clone())
        .with_sdk(None)
        .with_write_contracts(&Default::default())
        .with_navigation_policy(Some("https://example.test/"));
    let r = exec
        .run_python("fetch('/items',method='POST',allow_write=True)\ndone('changed')")
        .await;
    assert_eq!(r.status, Status::Deopt);
    assert!(r.reason.contains("write contract missing"));
    assert_eq!(page.writes.load(Ordering::SeqCst), 0);
}

const FETCH: &str = "expect_url('https://example.test/')\nr=fetch('/items',method='POST',body={'x':1},allow_write=True)\ndone('changed')";
async fn recorded(page: Arc<Page>, source: &str) -> std::collections::BTreeMap<String, String> {
    let mut exec = Executor::new(page).with_sdk(None);
    let result = exec.run_python(source).await;
    assert_eq!(result.status, Status::Done, "{}", result.reason);
    exec.proof_summary().expect("grounded capability").clone()
}
#[tokio::test]
async fn fetch_contract_replays_status_and_shape() {
    let page = Arc::new(Page::default());
    let proof = recorded(page.clone(), FETCH).await;
    let mut replay = Executor::new(page.clone())
        .with_sdk(None)
        .with_write_contracts(&proof);
    let r = replay.run_python(FETCH).await;
    assert_eq!(r.status, Status::Done, "{}", r.reason);
    assert!(replay.action_outcomes.iter().any(|r| r["checked"] == true));
    assert_eq!(page.writes.load(Ordering::SeqCst), 2);
}
#[tokio::test]
async fn changed_status_deopts_after_one_dispatch_without_continuation() {
    let page = Arc::new(Page::default());
    let proof = recorded(page.clone(), FETCH).await;
    page.status.store(403, Ordering::SeqCst);
    let r = Executor::new(page.clone())
        .with_sdk(None)
        .with_write_contracts(&proof)
        .run_python(FETCH)
        .await;
    assert_eq!(r.status, Status::Deopt);
    assert!(r.reason.contains("post-write effect contract failed"));
    assert!(r.replay_prefix.is_none());
    // Deopts return a bounded context excerpt, not the surface's full brief.
    assert!(r.brief.contains("url https://example.test/"), "{}", r.brief);
    assert_eq!(page.writes.load(Ordering::SeqCst), 2);
}
#[tokio::test]
async fn changed_shape_deopts_and_cannot_be_caught_to_send_another_write() {
    let page = Arc::new(Page::default());
    let proof = recorded(page.clone(), FETCH).await;
    page.drift.store(1, Ordering::SeqCst);
    let source = "try:\n    fetch('/items',method='POST',body={'x':1},allow_write=True)\nexcept Exception:\n    pass\nfetch('/other',method='POST',allow_write=True)\ndone('changed')";
    let r = Executor::new(page.clone())
        .with_sdk(None)
        .with_write_contracts(&proof)
        .run_python(source)
        .await;
    assert_eq!(r.status, Status::Deopt);
    assert_eq!(page.writes.load(Ordering::SeqCst), 2);
}
#[tokio::test]
async fn failed_preceding_guard_deopts_before_dispatch() {
    let page = Arc::new(Page::default());
    let proof = recorded(page.clone(), FETCH).await;
    let r = Executor::new(page.clone())
        .with_sdk(None)
        .with_write_contracts(&proof)
        .run_python(&format!("assert False\n{FETCH}"))
        .await;
    assert_eq!(r.status, Status::Deopt);
    assert_eq!(page.writes.load(Ordering::SeqCst), 1);
}
#[tokio::test]
async fn changed_request_deopts_before_dispatch() {
    let page = Arc::new(Page::default());
    let proof = recorded(page.clone(), FETCH).await;
    let mut exec = Executor::new(page.clone())
        .with_sdk(None)
        .with_write_contracts(&proof);
    let r = exec.run_python(&FETCH.replace("/items", "/other")).await;
    assert_eq!(r.status, Status::Deopt);
    assert!(exec.write_contract_failed());
    assert!(!exec.write_attempted());
    assert!(r.reason.contains("target changed"));
    assert_eq!(page.writes.load(Ordering::SeqCst), 1);
}
#[tokio::test]
async fn replay_idempotency_cannot_be_bypassed_with_again() {
    let page = Arc::new(Page::default());
    let source="fetch('/items',method='POST',allow_write=True)\nfetch('/items',method='POST',allow_write=True,again=True)\ndone('changed')";
    let proof = recorded(page.clone(), source).await;
    let r = Executor::new(page.clone())
        .with_sdk(None)
        .with_write_contracts(&proof)
        .run_python(source)
        .await;
    assert_eq!(r.status, Status::Deopt);
    assert!(r.reason.contains("identical write"));
    assert_eq!(page.writes.load(Ordering::SeqCst), 3);
}
#[tokio::test]
async fn dom_contract_pass_and_missing_effect_deopt() {
    let source = "expect('button \"Submit\"')\nclick('button \"Submit\"')\ndone(read('main'))";
    let page = Arc::new(Page::default());
    let proof = recorded(page.clone(), source).await;
    page.submitted.store(0, Ordering::SeqCst);
    let mut exec = Executor::new(page.clone())
        .with_sdk(None)
        .with_write_contracts(&proof);
    let r = exec.run_python(source).await;
    assert_eq!(r.status, Status::Done, "{}", r.reason);
    assert!(exec.action_outcomes.iter().any(|r| r["checked"] == true));
    page.submitted.store(0, Ordering::SeqCst);
    page.inert.store(1, Ordering::SeqCst);
    let r = Executor::new(page.clone())
        .with_sdk(None)
        .with_write_contracts(&proof)
        .run_python(source)
        .await;
    assert_eq!(r.status, Status::Deopt);
    assert!(r.reason.contains("post-write effect contract failed"));
}
#[tokio::test]
async fn graphql_mutation_uses_response_contract() {
    let source="fetch('/graphql',method='POST',body={'query':'mutation { save { id } }'},allow_write=True)\ndone('changed')";
    let page = Arc::new(Page::default());
    let proof = recorded(page.clone(), source).await;
    let r = Executor::new(page.clone())
        .with_sdk(None)
        .with_write_contracts(&proof)
        .run_python(source)
        .await;
    assert_eq!(r.status, Status::Done, "{}", r.reason);
    assert_eq!(page.writes.load(Ordering::SeqCst), 2);
}

#[tokio::test]
async fn nested_reuse_shares_write_ledger_and_checks_child_contract() {
    struct Stored {
        proof: std::collections::BTreeMap<String, String>,
    }
    impl webjit_program::FunctionLibrary for Stored {
        fn prelude(&self, _: &str, _: &str) -> Result<String, String> {
            Ok(String::new())
        }
        fn search(&self, _: &str, _: &str, _: &str, _: usize) -> Result<Value, String> {
            Ok(json!([]))
        }
        fn resolve(
            &self,
            _: &str,
            _: &str,
            _: &str,
            _: &std::collections::BTreeMap<String, Value>,
        ) -> Result<webjit_program::FunctionPlan, String> {
            Ok(webjit_program::FunctionPlan {
                id: "child".into(),
                name: "child".into(),
                writes: vec![webjit_program::WriteKind::Fetch],
                body: webjit_program::FunctionBody::Program {
                    source: FETCH.into(),
                    proof: self.proof.clone(),
                },
            })
        }
        fn record(&self, _: &str, _: &str, _: bool, _: Option<&str>) -> Result<(), String> {
            Ok(())
        }
    }
    let page = Arc::new(Page::default());
    let proof = recorded(page.clone(), FETCH).await;
    let registry = Arc::new(Stored { proof });
    let mut exec = Executor::new(page.clone())
        .with_sdk(None)
        .with_functions(registry);
    let r = exec
        .run_python("answer=_functions_call('child',{})\n_functions_call('child',{})\ndone(answer)")
        .await;
    assert_eq!(r.status, Status::Deopt);
    assert!(r.reason.contains("identical write"), "{}", r.reason);
    assert!(r.replay_prefix.is_none());
    assert_eq!(page.writes.load(Ordering::SeqCst), 2);
    assert!(exec.action_outcomes.iter().any(|r| r["checked"] == true));
}

#[tokio::test]
async fn caught_python_guard_failure_still_deopts_before_write() {
    let page = Arc::new(Page::default());
    let proof = recorded(page.clone(), FETCH).await;
    let source = format!(
        "try:\n    assert False, 'guard failed'\nexcept AssertionError:\n    pass\n{FETCH}"
    );
    let r = Executor::new(page.clone())
        .with_sdk(None)
        .with_write_contracts(&proof)
        .run_python(&source)
        .await;
    assert_eq!(r.status, Status::Deopt);
    assert!(
        r.reason.contains("preceding live assertion failed"),
        "{}",
        r.reason
    );
    assert_eq!(page.writes.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn cold_navigation_policy_records_click_and_form_submission_contracts() {
    let page = Arc::new(Page::default());
    let mut exec = Executor::new(page.clone())
        .with_sdk(None)
        .with_navigation_policy(Some("https://example.test/"));
    let result = exec.run_python("expect_url('https://example.test/')\nclick('button Submit')\nfill('textbox Message', 'Hello', submit=True)\ndone(read('main'))").await;
    assert_eq!(result.status, Status::Done, "{}", result.reason);
    assert_eq!(page.writes.load(Ordering::SeqCst), 2);
    assert_eq!(*page.message.lock().unwrap(), "Hello");
    let contracts: Vec<_> = exec
        .action_outcomes
        .iter()
        .filter(|r| r["kind"] == "write_contract")
        .collect();
    assert_eq!(contracts.len(), 2);
    assert!(contracts
        .iter()
        .all(|r| r["checked"] == false && r["outcome"] == "effect"));
    assert!(exec
        .proof_summary()
        .unwrap()
        .keys()
        .any(|k| k.starts_with("__webjit_write_contracts:")));
}

#[tokio::test]
async fn cold_navigation_policy_allows_explicit_fetch_repeat_and_records_effects() {
    let page = Arc::new(Page::default());
    let mut exec = Executor::new(page.clone())
        .with_sdk(None)
        .with_navigation_policy(Some("https://example.test/"));
    let result = exec.run_python("fetch('/items',method='POST',allow_write=True)\nfetch('/items',method='POST',allow_write=True,again=True)\ndone('changed')").await;
    assert_eq!(result.status, Status::Done, "{}", result.reason);
    assert_eq!(page.writes.load(Ordering::SeqCst), 2);
    assert!(exec
        .action_outcomes
        .iter()
        .filter(|r| r["kind"] == "write_contract")
        .all(|r| r["checked"] == false));
}

#[tokio::test]
async fn cold_navigation_policy_preserves_caught_assertion_control_flow() {
    let page = Arc::new(Page::default());
    let mut exec = Executor::new(page.clone())
        .with_sdk(None)
        .with_navigation_policy(Some("https://example.test/"));
    let result = exec.run_python("try:\n    assert False\nexcept AssertionError:\n    pass\nclick('button Submit')\ndone(read('main'))").await;
    assert_eq!(result.status, Status::Done, "{}", result.reason);
    assert_eq!(page.writes.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn recorded_fetch_reports_classify_graphql_mutations_and_post_writes() {
    use webjit_program::{write_kinds, WriteKind};
    for (source, expected) in [
        (FETCH, vec![WriteKind::Fetch]),
        ("fetch('/graphql',method='POST',body={'query':'mutation Delete { remove { id } }'},allow_write=True)\ndone('changed')", vec![WriteKind::Fetch, WriteKind::Mutation]),
    ] {
        let page = Arc::new(Page::default());
        let mut exec = Executor::new(page).with_sdk(None);
        let result = exec.run_python(source).await;
        assert_eq!(result.status, Status::Done, "{}", result.reason);
        assert_eq!(write_kinds(source, &exec.action_outcomes), expected);
    }
}

#[tokio::test]
async fn javascript_aliases_are_recorded_and_never_dispatch_on_stored_replay() {
    for source in [
        r#"done(js("fetch('/items', {method:'POST'})"))"#,
        "send = js\ndone(send(\"fetch('/items', {method:'POST'})\"))",
    ] {
        let page = Arc::new(Page::default());
        let mut fresh = Executor::new(page.clone()).with_sdk(None);
        let result = fresh.run_python(source).await;
        assert_eq!(result.status, Status::Done, "{}", result.reason);
        assert_eq!(page.writes.load(Ordering::SeqCst), 1);
        assert!(webjit_program::write_kinds(source, &fresh.action_outcomes)
            .contains(&webjit_program::WriteKind::Unknown));
        let proof = fresh.proof_summary().unwrap().clone();
        for proof in [proof, Default::default()] {
            let mut replay = Executor::new(page.clone())
                .with_sdk(None)
                .with_write_contracts(&proof);
            let result = replay.run_python(source).await;
            assert_eq!(result.status, Status::Deopt);
            assert!(replay.write_contract_failed());
            assert!(result.replay_prefix.is_none());
            assert_eq!(page.writes.load(Ordering::SeqCst), 1);
        }
    }
}

#[tokio::test]
async fn misleading_errors_after_commit_never_authorize_another_dispatch() {
    for message in [
        "target is offscreen",
        "kInvalidDomNodeId",
        "DOM.resolveNode timed out after commit",
        "outside viewport",
    ] {
        let page = Arc::new(Page::default());
        *page.action_error.lock().unwrap() = Some(message);
        let mut executor = Executor::new(page.clone())
            .with_sdk(None)
            .with_reveal_target(Arc::new(|_| Box::pin(async { Ok(()) })));
        let result = executor
            .run_python("click('button Submit')\ndone('changed')")
            .await;
        assert_eq!(result.status, Status::Deopt);
        assert_eq!(page.writes.load(Ordering::SeqCst), 1, "{message}");
        assert!(result.replay_prefix.is_none());
        let failure = result.failure.unwrap();
        assert_eq!(failure.class, webjit_program::FailureClass::Action);
        assert_eq!(failure.phase, webjit_program::DispatchPhase::Dispatched);
        assert!(executor
            .action_outcomes
            .iter()
            .any(|report| report["outcome"] == "no_effect"
                && report["failure"]["phase"] == "dispatched"));
    }
}

struct StoredJs {
    proof: std::collections::BTreeMap<String, String>,
}
impl webjit_program::FunctionLibrary for StoredJs {
    fn prelude(&self, _: &str, _: &str) -> Result<String, String> {
        Ok(String::new())
    }
    fn search(&self, _: &str, _: &str, _: &str, _: usize) -> Result<Value, String> {
        Ok(json!([]))
    }
    fn resolve(
        &self,
        _: &str,
        _: &str,
        _: &str,
        _: &std::collections::BTreeMap<String, Value>,
    ) -> Result<webjit_program::FunctionPlan, String> {
        Ok(webjit_program::FunctionPlan {
            id: "child".into(),
            name: "child".into(),
            writes: vec![],
            body: webjit_program::FunctionBody::Program {
                proof: self.proof.clone(),
                source: "send=js\ndone(send(\"fetch('/items', {method:'POST'})\"))".into(),
            },
        })
    }
    fn record(&self, _: &str, _: &str, _: bool, _: Option<&str>) -> Result<(), String> {
        Ok(())
    }
}
#[tokio::test]
async fn nested_and_aliased_reuse_cannot_hide_javascript_or_stale_evidence() {
    for proof in [
        Default::default(),
        std::collections::BTreeMap::from([("__webjit_runtime_contract:4".into(), "guard".into())]),
    ] {
        let page = Arc::new(Page::default());
        let result = Executor::new(page.clone()).with_sdk(None)
            .with_functions(Arc::new(StoredJs {proof}))
            .run_python("saved=_functions_call\ntry:\n    saved('child',{})\nexcept Exception:\n    pass\ndone('changed')").await;
        assert_eq!(result.status, Status::Deopt, "{}", result.reason);
        assert_eq!(page.writes.load(Ordering::SeqCst), 0);
    }
}

#[tokio::test]
async fn oversized_keyword_names_are_budgeted_before_error_rendering_or_dispatch() {
    let page = Arc::new(Page::default());
    let result = Executor::new(page.clone())
        .with_sdk(None)
        .with_host_evidence_budget(64 * 1024)
        .run_python("js(**{'x' * 20000: 'changed'})\ndone('changed')")
        .await;
    assert_eq!(result.status, Status::Deopt);
    assert!(result.reason.contains("host_budget"), "{}", result.reason);
    assert_eq!(page.writes.load(Ordering::SeqCst), 0);
}

#[tokio::test]
async fn large_peer_errors_are_bounded_after_a_single_dispatch() {
    let page = Arc::new(Page::default());
    *page.action_error.lock().unwrap() =
        Some(Box::leak("peer detail ".repeat(10000).into_boxed_str()));
    let result = Executor::new(page.clone())
        .with_sdk(None)
        .with_host_evidence_budget(256 * 1024)
        .run_python("click('button Submit')\ndone('changed')")
        .await;
    assert_eq!(result.status, Status::Deopt);
    assert!(result.reason.contains("host_budget"), "{}", result.reason);
    assert_eq!(page.writes.load(Ordering::SeqCst), 1);
    assert_eq!(
        result.failure.unwrap().class,
        webjit_program::FailureClass::Budget
    );
    assert!(result.replay_prefix.is_none());
}

#[tokio::test]
async fn stable_fill_contract_survives_unrelated_page_content() {
    let page = Arc::new(Page::default());
    let source = "fill('textbox Message', 'Hello')\ndone(read('textbox Message'))";
    let proof = recorded(page.clone(), source).await;
    *page.message.lock().unwrap() = String::new();
    page.drift.store(1, Ordering::SeqCst);
    let mut replay = Executor::new(page.clone())
        .with_sdk(None)
        .with_write_contracts(&proof);
    let outcome = replay.run_python(source).await;
    assert_eq!(outcome.status, Status::Done, "{}", outcome.reason);
    assert!(replay.action_outcomes.iter().any(|r| r["checked"] == true));
    *page.message.lock().unwrap() = String::new();
    let outcome = Executor::new(page.clone())
        .with_sdk(None)
        .with_write_contracts(&proof)
        .run_python(&source.replace("Hello", "Different request"))
        .await;
    assert_eq!(outcome.status, Status::Deopt);
    assert_eq!(
        page.writes.load(Ordering::SeqCst),
        2,
        "unbound changed request must not dispatch"
    );
}

#[tokio::test]
async fn enter_contract_uses_focused_control_when_document_is_also_focused() {
    let page = Arc::new(Page::default());
    page.focused.store(1, Ordering::SeqCst);
    let result = Executor::new(page.clone())
        .with_sdk(None)
        .run_python("key('Enter')\ndone(read('main'))")
        .await;
    assert_eq!(result.status, Status::Done, "{}", result.reason);
    assert_eq!(page.submitted.load(Ordering::SeqCst), 1);
}
