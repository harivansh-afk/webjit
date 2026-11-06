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
}
#[async_trait::async_trait]
impl Surface for Page {
    async fn tree(&self) -> Result<Tree, SurfaceError> {
        Ok(Tree {
            url: "https://example.test/".into(),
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
        Ok(json!({"status":200,"body":{"changed":true},"replayable":false}))
    }
    async fn navigate(&self, _: &str) -> Result<(), SurfaceError> {
        Ok(())
    }
    async fn click(&self, _: Ref) -> Result<Effect, SurfaceError> {
        unreachable!()
    }
    async fn fill(&self, _: Ref, _: &str, _: bool) -> Result<Effect, SurfaceError> {
        unreachable!()
    }
    async fn select(&self, _: Ref, _: &str) -> Result<Effect, SurfaceError> {
        unreachable!()
    }
    async fn key(&self, _: &str) -> Result<Effect, SurfaceError> {
        unreachable!()
    }
    async fn scroll(&self, _: i64) -> Result<(), SurfaceError> {
        unreachable!()
    }
}
#[tokio::test]
async fn written_run_is_non_replayable_and_rejects_duplicates() {
    let page = Arc::new(Page::default());
    let mut exec = Executor::new(page.clone()).with_sdk(None);
    let r = exec
        .run_python(
            "r=fetch('/items',method='POST',body={'x':1},allow_write=True)\ndone('changed')",
        )
        .await;
    assert_eq!(r.status, Status::Done, "{}", r.reason);
    assert!(exec.proof_summary().is_none());
    assert!(r.vars.values().any(|v| v == "non-replayable"));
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
async fn registry_policy_refuses_writes_before_sending() {
    let page = Arc::new(Page::default());
    let mut exec = Executor::new(page.clone())
        .with_sdk(None)
        .with_navigation_policy(Some("https://example.test/"));
    let r = exec
        .run_python("fetch('/items',method='POST',allow_write=True)\ndone('changed')")
        .await;
    assert_eq!(r.status, Status::Deopt);
    assert!(r.reason.contains("registry replay cannot perform writes"));
    assert_eq!(page.writes.load(Ordering::SeqCst), 0);
}
