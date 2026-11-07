#[path = "support/functions.rs"]
mod functions;
use async_trait::async_trait;
use std::{
    collections::VecDeque,
    sync::{
        atomic::{AtomicUsize, Ordering},
        Arc, Mutex,
    },
    time::Duration,
};
use webjit_core::{Node, Ref, Surface, SurfaceError, Tabs, Tree};
use webjit_program::{Executor, Status};

fn node(r: Ref, role: &str, name: &str) -> Node {
    Node {
        r#ref: r,
        role: role.into(),
        name: name.into(),
        ..Default::default()
    }
}
fn fixture() -> Tree {
    let mut link = node(4, "link", "Save");
    link.href = Some("https://example.com/save".into());
    let mut email = node(5, "textbox", "Email");
    email.value = Some("a@b.c".into());
    let mut receipt = node(8, "link", "Receipt");
    receipt.value = Some("paid".into());
    receipt.href = Some("https://example.com/receipts/42".into());
    let mut article = node(6, "article", "Invoice");
    article.children = vec![node(7, "heading", "Total: 42"), receipt];
    Tree {
        url: "https://example.com/dashboard?tab=1".into(),
        root: Node {
            children: vec![
                node(1, "button", "Save draft"),
                node(2, "button", "Save"),
                node(3, "button", "Save"),
                link,
                email,
                article,
                node(9, "combobox", "Country"),
            ],
            ..node(0, "main", "")
        },
        ..Default::default()
    }
}
#[tokio::test]
async fn read_only_link_prefix_survives_repair_but_control_writes_do_not() {
    for (statement, allowed) in [
        ("click('link \"Receipt\"')", true),
        ("fill('textbox \"Email\"','new@example.test')", false),
    ] {
        let page = Arc::new(MockSurface::new(vec![fixture()]));
        if allowed {
            *page.click_url.lock().unwrap() = Some("https://example.com/receipts/42".into());
        }
        let mut exec = Executor::new(page).with_sdk(None);
        let result = exec
            .run_python(&format!("{statement}\nraise ValueError('repair')"))
            .await;
        assert_eq!(result.status, Status::Deopt, "{}", result.reason);
        assert_eq!(
            result.replay_prefix.as_deref(),
            allowed.then_some(statement),
            "{}; reports={:?}",
            result.reason,
            exec.action_outcomes
        );
    }
}
struct MockSurface {
    table_data: Option<serde_json::Value>,
    no_effect: bool,
    ready: bool,
    trees: Mutex<VecDeque<Tree>>,
    url: Mutex<String>,
    calls: Mutex<Vec<String>>,
    failure: Mutex<Option<&'static str>>,
    click_url: Mutex<Option<String>>,
    predispatch_error: Mutex<Option<&'static str>>,
    pending_settles: AtomicUsize,
    no_box: bool,
    js_mutates: bool,
    delay: Duration,
    active: Arc<AtomicUsize>,
    peak: Arc<AtomicUsize>,
}
impl MockSurface {
    fn new(trees: Vec<Tree>) -> Self {
        Self {
            table_data: None,
            js_mutates: false,
            no_effect: false,
            ready: true,
            url: Mutex::new(trees[0].url.clone()),
            trees: Mutex::new(trees.into()),
            calls: Mutex::new(vec![]),
            failure: Mutex::new(None),
            click_url: Mutex::new(None),
            predispatch_error: Mutex::new(None),
            pending_settles: AtomicUsize::new(0),
            no_box: false,
            delay: Duration::ZERO,
            active: Arc::new(AtomicUsize::new(0)),
            peak: Arc::new(AtomicUsize::new(0)),
        }
    }
    fn record(&self, call: String) -> Result<(), SurfaceError> {
        let fail = self
            .failure
            .lock()
            .unwrap()
            .is_some_and(|f| call.starts_with(f));
        self.calls.lock().unwrap().push(call);
        if fail {
            Err(SurfaceError::Action("scripted failure".into()))
        } else {
            Ok(())
        }
    }
    fn calls(&self) -> Vec<String> {
        self.calls.lock().unwrap().clone()
    }
    fn count(&self, op: &str) -> usize {
        self.calls().iter().filter(|c| c.starts_with(op)).count()
    }
}
#[async_trait]
impl Surface for MockSurface {
    async fn tree(&self) -> Result<Tree, SurfaceError> {
        self.record("tree".into())?;
        let mut trees = self.trees.lock().unwrap();
        Ok(if trees.len() > 1 {
            trees.pop_front().unwrap()
        } else {
            trees[0].clone()
        })
    }
    async fn find_css(&self, query: &str) -> Result<Vec<Ref>, SurfaceError> {
        if query == "#omitted" {
            Ok(vec![999])
        } else {
            Ok(vec![])
        }
    }
    async fn brief(&self, budget: usize) -> Result<String, SurfaceError> {
        assert_eq!(budget, 1500);
        self.record("brief".into())?;
        Ok(self.trees.lock().unwrap()[0].render())
    }
    async fn navigate(&self, url: &str) -> Result<(), SurfaceError> {
        self.record(format!("navigate {url}"))?;
        *self.url.lock().unwrap() = url.into();
        Ok(())
    }
    async fn click(&self, r: Ref) -> Result<webjit_core::Effect, SurfaceError> {
        if let Some(error) = self.predispatch_error.lock().unwrap().take() {
            return Err(SurfaceError::Action(error.into()));
        }
        if self.no_box {
            return Err(SurfaceError::Action(format!(
                "e{r} has no box (not rendered?)"
            )));
        }
        self.record(format!("click {r}"))?;
        if let Some(url) = self.click_url.lock().unwrap().clone() {
            *self.url.lock().unwrap() = url.clone();
            for tree in self.trees.lock().unwrap().iter_mut() {
                tree.url = url.clone();
            }
        }
        Ok(webjit_core::Effect {
            dom_mutated: !self.no_effect,
            ..Default::default()
        })
    }
    async fn fill_control(&self, r: Ref) -> Result<Ref, SurfaceError> {
        let trees = self.trees.lock().unwrap();
        let n = trees[0].root.walk().find(|n| n.r#ref == r).unwrap();
        if n.role == "label" {
            n.children
                .first()
                .map(|n| n.r#ref)
                .ok_or_else(|| SurfaceError::Lookup("label has no control".into()))
        } else {
            Ok(r)
        }
    }
    async fn fill(
        &self,
        r: Ref,
        text: &str,
        submit: bool,
    ) -> Result<webjit_core::Effect, SurfaceError> {
        self.record(format!("fill {r} {text} {submit}"))?;
        fn set(node: &mut Node, r: Ref, text: &str) {
            if node.r#ref == r {
                node.value = Some(text.into());
            }
            for child in &mut node.children {
                set(child, r, text);
            }
        }
        for tree in self.trees.lock().unwrap().iter_mut() {
            set(&mut tree.root, r, text);
        }
        Ok(webjit_core::Effect {
            value_changed: true,
            ..Default::default()
        })
    }
    async fn table(&self, _: Ref) -> Result<serde_json::Value, SurfaceError> {
        self.table_data
            .clone()
            .ok_or_else(|| SurfaceError::Action("no mock table".into()))
    }
    async fn select(&self, r: Ref, value: &str) -> Result<webjit_core::Effect, SurfaceError> {
        self.record(format!("select {r} {value}"))
            .map(|_| webjit_core::Effect {
                value_changed: true,
                ..Default::default()
            })
    }
    async fn key(&self, keys: &str) -> Result<webjit_core::Effect, SurfaceError> {
        self.record(format!("key {keys}"))
            .map(|_| webjit_core::Effect {
                value_changed: true,
                ..Default::default()
            })
    }
    async fn scroll(&self, dy: i64) -> Result<(), SurfaceError> {
        self.record(format!("scroll {dy}"))
    }
    async fn settle(&self) -> Result<bool, SurfaceError> {
        self.record("settle".into())?;
        let n = self.active.fetch_add(1, Ordering::SeqCst) + 1;
        self.peak.fetch_max(n, Ordering::SeqCst);
        tokio::time::sleep(self.delay).await;
        self.active.fetch_sub(1, Ordering::SeqCst);
        let pending = self
            .pending_settles
            .try_update(Ordering::SeqCst, Ordering::SeqCst, |n| n.checked_sub(1))
            .is_ok();
        Ok(self.ready && !pending)
    }
    async fn fetch(
        &self,
        _url: &str,
        _method: &str,
        _body: serde_json::Value,
        _headers: serde_json::Value,
        _allow_write: bool,
    ) -> Result<serde_json::Value, SurfaceError> {
        Ok(
            serde_json::json!({"status":200,"body":{"items":[{"name":"Observed","url":"https://example.com/detail"}]}}),
        )
    }
    async fn js(&self, expr: &str) -> Result<serde_json::Value, SurfaceError> {
        self.record(format!("js {expr}"))?;
        if expr.contains("?.getAttribute(") {
            return Ok(serde_json::Value::Null);
        }
        Ok(serde_json::json!({"items":[{"name":"Observed","url":"https://example.com/detail"}]}))
    }
    async fn js_observed(
        &self,
        expr: &str,
    ) -> Result<(serde_json::Value, Option<webjit_core::Effect>), SurfaceError> {
        let value = self.js(expr).await?;
        Ok((
            value,
            Some(webjit_core::Effect {
                dom_mutated: self.js_mutates,
                ..Default::default()
            }),
        ))
    }
    async fn url(&self) -> Result<String, SurfaceError> {
        self.record("url".into())?;
        Ok(self.url.lock().unwrap().clone())
    }
}

#[tokio::test]
async fn javascript_is_classified_by_its_settled_effect_and_replays_under_a_read_contract() {
    let src = "x = js('document.title')\ndone(x)";
    let mut proven = None;
    for (mutates, replay) in [(false, false), (true, false), (false, true), (true, true)] {
        let mut page = MockSurface::new(vec![fixture()]);
        page.js_mutates = mutates;
        let page = Arc::new(page);
        let mut exec = Executor::new(page.clone()).with_sdk(None);
        if replay {
            exec = exec.with_write_contracts(proven.as_ref().unwrap());
        }
        let result = exec.run_python(src).await;
        let kinds = webjit_program::write_kinds(src, &exec.action_outcomes);
        if !mutates {
            assert_eq!(result.status, Status::Done, "{}", result.reason);
            assert!(kinds.is_empty(), "{kinds:?}");
            assert!(!exec.write_attempted());
            assert_eq!(exec.action_outcomes[0]["outcome"], "read");
            let proof = exec.proof_summary().unwrap().clone();
            assert_eq!(
                proof.get("__webjit_js_read_only:1").map(String::as_str),
                Some("guard")
            );
            // A stored function built from that run replays its js nested in
            // another program; the parent's contract state is restored afterwards.
            let programs = Arc::new(functions::Programs::default());
            let id = programs.insert_with_reports(
                "https://example.com/",
                "read the title via js",
                src,
                &proof,
                &exec.action_outcomes,
            );
            let page = Arc::new(MockSurface::new(vec![fixture()]));
            let mut nested = Executor::new(page.clone())
                .with_sdk(None)
                .with_functions(programs);
            let result = nested
                .run_python(&format!(
                    "answer=_functions_call({id:?},{{}})\ndone(answer)"
                ))
                .await;
            assert_eq!(result.status, Status::Done, "{}", result.reason);
            assert_eq!(page.count("js"), 1, "{:?}", page.calls());
            proven = Some(proof);
        } else if !replay {
            assert_eq!(result.status, Status::Done, "{}", result.reason);
            assert_eq!(kinds, vec![webjit_program::WriteKind::Unknown]);
            assert!(exec.write_attempted());
            // A first run whose js changed the page never earns the js read proof,
            // so a contract from it refuses js before dispatch.
            let unproven = exec.proof_summary().unwrap().clone();
            assert!(!unproven.contains_key("__webjit_js_read_only:1"));
            let page = Arc::new(MockSurface::new(vec![fixture()]));
            let mut refused = Executor::new(page.clone())
                .with_sdk(None)
                .with_write_contracts(&unproven);
            let refusal = refused.run_python(src).await;
            assert_eq!(refusal.status, Status::Deopt);
            assert_eq!(page.count("js"), 0, "{:?}", page.calls());
        } else {
            assert_eq!(result.status, Status::Deopt);
            assert!(
                result.reason.contains("changed the page"),
                "{}",
                result.reason
            );
        }
    }
}
#[tokio::test]
async fn python_computes_over_structured_reads_in_one_session() {
    let surface = Arc::new(MockSurface::new(vec![fixture()]));
    let mut exec = Executor::new(surface);
    let o = exec
        .run_python(
            r#"
rows = read_lines('main')
answers = []
for row in rows:
    if row['role'] == 'link' and row['href']:
        answers.append(f"{row['name']}: {row['href']}")
if len(answers) == 2:
    done('\n'.join(answers))
else:
    done(f'wrong count: {len(answers)}')
"#,
        )
        .await;
    assert_eq!(o.status, Status::Done, "{}", o.reason);
    assert_eq!(
        o.answer,
        "Save: https://example.com/save\nReceipt: https://example.com/receipts/42"
    );
}

#[tokio::test]
async fn python_host_errors_are_catchable_and_uncaught_errors_have_lines() {
    let surface = Arc::new(MockSurface::new(vec![fixture()]));
    let mut exec = Executor::new(surface).with_expect_wait(Duration::ZERO);
    let o = exec
        .run_python("try:\n    click('button missing')\nexcept LookupError as e:\n    done(str(e))")
        .await;
    assert_eq!(o.status, Status::Done, "{}", o.reason);
    assert!(o.answer.contains("missing"), "{}", o.answer);
    let o = exec
        .run_python("x = 1\nif x:\n    click('button missing')\ndone('unreachable')")
        .await;
    assert_eq!(o.status, Status::Deopt);
    assert_eq!(o.step, 3, "{}", o.reason);
    assert!(o.reason.contains("LookupError"));
    assert!(o.reason.contains("click('button missing')"));
    let o = exec.run_python("x = 42").await;
    assert_eq!(o.reason, "program ended without return");
}

#[tokio::test]
async fn python_typed_reads_and_sandbox() {
    let surface = Arc::new(MockSurface::new(vec![fixture()]));
    let mut exec = Executor::new(surface);
    let o = exec.run_python("assert len(read_all('button')) == 3\nassert '42' in read_re('Total: (\\\\d+)')\ndone(read('heading'))").await;
    assert_eq!(o.status, Status::Done, "{}", o.reason);
    assert_eq!(o.answer, "Total: 42");
    for src in [
        "import os\ndone('bad')",
        "if True:\n    import time\ndone('bad')",
        "f = exec\nf('import os')",
        "open('/etc/passwd')",
    ] {
        let o = exec.run_python(src).await;
        assert_eq!(o.status, Status::Deopt, "{src}");
    }
    let o = exec
        .run_python("x = 'a' * (1024 * 1024 * 128)\ndone(x)")
        .await;
    assert_eq!(o.status, Status::Deopt);
    assert!(o.reason.contains("MemoryError"), "{}", o.reason);
}

#[tokio::test]
async fn python_stdlib_and_done_stops_before_later_effects() {
    let surface = Arc::new(MockSurface::new(vec![fixture()]));
    let mut exec = Executor::new(surface.clone());
    let o = exec
        .run_python(
            r#"import re, json, math
assert re.search(r'\d+', 'n=42').group() == '42'
assert math.sqrt(9) == 3
answer = json.loads('{"count": 2}')
done(f"{answer['count']} rows")
click('button Save @1')"#,
        )
        .await;
    assert_eq!(o.status, Status::Done, "{}", o.reason);
    assert_eq!(o.answer, "2 rows");
    assert_eq!(surface.count("click"), 0);
}

#[tokio::test]
async fn python_control_reads_preserve_states_and_unnamed_controls() {
    let mut tree = fixture();
    tree.root.children.retain(|n| n.role != "combobox");
    for (i, role) in ["checkbox", "radio", "combobox", "spinbutton"]
        .iter()
        .enumerate()
    {
        let mut n = node(20 + i as u64, role, "");
        n.states = [
            "checked", "disabled", "focused", "expanded", "selected", "required",
        ]
        .map(str::to_string)
        .to_vec();
        n.value = Some("42".into());
        tree.root.children.push(n);
    }
    let mut exec = Executor::new(Arc::new(MockSurface::new(vec![tree])));
    let o = exec
        .run_python(
            r#"
for role in ['checkbox', 'radio', 'combobox', 'spinbutton']:
    s = state(role)
    assert s['role'] == role and s['name'] == '' and s['value'] == '42' and s['href'] is None
    assert s['states'] == ['checked', 'disabled', 'focused', 'expanded', 'selected', 'required']
    assert state(role) == [r for r in read_lines('main') if r['role'] == role][0]
    assert '[checked, disabled, focused, expanded, selected, required]' in read(role)
assert state('link Save')['href'] == 'https://example.com/save'
done('ok')
"#,
        )
        .await;
    assert_eq!(o.status, Status::Done, "{}", o.reason);
}

#[tokio::test]
async fn python_exists_is_one_observation_without_retry_or_deopt() {
    let surface = Arc::new(MockSurface::new(vec![fixture()]));
    let mut exec = Executor::new(surface.clone());
    let o = exec
        .run_python(
            "assert not exists('button missing')\nassert exists('textbox Email')\ndone('ok')",
        )
        .await;
    assert_eq!(o.status, Status::Done, "{}", o.reason);
    assert_eq!(surface.count("tree"), 2);
    assert_eq!(surface.count("brief"), 0);
}

#[tokio::test]
async fn python_reads_refresh_after_fill_and_between_reads() {
    let mut before = fixture();
    before.root.children.push(node(20, "spinbutton", "Count"));
    let mut after = before.clone();
    after.root.children.last_mut().unwrap().value = Some("42".into());
    let surface = Arc::new(MockSurface::new(vec![before, after]));
    let mut exec = Executor::new(surface.clone());
    let o = exec.run_python("fill('spinbutton Count', '42')\nassert state('spinbutton Count')['value'] == '42'\nassert read_lines('spinbutton Count')[0]['value'] == '42'\nassert '42' in read('spinbutton Count')\ndone('ok')").await;
    assert_eq!(o.status, Status::Done, "{}", o.reason);
    assert_eq!(surface.count("fill"), 1);
    assert_eq!(surface.count("tree"), 8); // Includes form association and post-action evidence snapshots.
}

#[tokio::test]
async fn python_unnamed_unchecked_controls_and_live_script_changes() {
    let mut before = fixture();
    before.root.children.push(node(20, "checkbox", ""));
    let mut after = before.clone();
    after
        .root
        .children
        .last_mut()
        .unwrap()
        .states
        .push("checked".into());
    let surface = Arc::new(MockSurface::new(vec![before, after]));
    let mut exec = Executor::new(surface);
    let o = exec.run_python("assert [r for r in read_lines('main') if r['role'] == 'checkbox'][0]['states'] == []\nassert state('checkbox')['states'] == ['checked']\ndone('ok')").await;
    assert_eq!(o.status, Status::Done, "{}", o.reason);
}

#[tokio::test]
async fn python_grounding_is_automatic_and_fresh() {
    let mut exec = Executor::new(Arc::new(MockSurface::new(vec![fixture()]))).with_sdk(None);
    let o = exec.run_python("x=read('heading')\ndone(x)").await;
    assert_eq!(o.status, Status::Done);
    assert!(exec.proof_summary().is_some());
    let o = exec.run_python("done('999')").await;
    assert_eq!(o.status, Status::Done);
    assert_eq!(exec.unverified, ["999"]);
    assert!(exec.proof_summary().is_none());
    let o = exec
        .run_python("expect_text('Total: 42')\ndone('42')")
        .await;
    assert_eq!(o.status, Status::Done);
    assert!(exec.unverified.is_empty());
    assert!(exec.proof_summary().is_some());
    let o = exec
        .run_python(
            "try:\n    read_all('button missing')\nexcept LookupError:\n    pass\ndone('999')",
        )
        .await;
    assert_eq!(o.status, Status::Done);
    assert!(exec.proof_summary().is_none());
}

#[tokio::test]
async fn python_navigation_rejects_guesses_before_browser_and_accepts_read_links() {
    let surface = Arc::new(MockSurface::new(vec![fixture()]));
    let mut exec = Executor::new(surface.clone())
        .with_sdk(None)
        .with_navigation_policy(Some("https://example.com/"));
    let o = exec
        .run_python("navigate('https://unseen.invalid/guessed')\ndone('bad')")
        .await;
    assert_eq!(o.status, Status::Deopt);
    assert!(!surface
        .calls
        .lock()
        .unwrap()
        .iter()
        .any(|s| s.starts_with("navigate ")));
    let o = exec
        .run_python("rows=read_lines('article')\nnavigate(rows[-1]['href'])\ndone('ok')")
        .await;
    assert_eq!(o.status, Status::Done, "{}", o.reason);
}

#[tokio::test]
async fn python_sdk_prelude_schema_and_provenance() {
    let mut exec = Executor::new(Arc::new(MockSurface::new(vec![fixture()])))
        .with_sdk(Some(sdk_fixture()))
        .with_navigation_policy(Some("https://example.com/"));
    let o = exec
        .run_python("rows=site.search_e_test()\nnavigate(rows[0]['url'])\ndone(rows[0]['name'])")
        .await;
    assert_eq!(o.status, Status::Done, "{}", o.reason);
    assert_eq!(o.answer, "Observed");
    assert_eq!(exec.sdk_calls, 1);
    let o = exec
        .run_python("_sdk_result('e_test', [{'name':'fake'}])\ndone('bad')")
        .await;
    assert_eq!(o.status, Status::Deopt);
    assert!(o.reason.contains("live fetch"));
    let mut sdk = sdk_fixture();
    sdk.endpoints[0]["response_schema"]["required"] = serde_json::json!(["missing"]);
    let mut exec = Executor::new(Arc::new(MockSurface::new(vec![fixture()]))).with_sdk(Some(sdk));
    let o = exec
        .run_python("rows=site.search_e_test()\ndone(rows[0]['_schema_warning'])")
        .await;
    assert_eq!(o.status, Status::Done, "{}", o.reason);
    assert!(o.answer.contains("SDK schema mismatch"), "{}", o.answer);
    assert_eq!(exec.sdk_warnings.len(), 1);
    assert_eq!(exec.sdk_events[0]["success"], true);
}

#[tokio::test]
async fn python_sdk_missing_arguments_repair_in_one_step() {
    let mut sdk = sdk_fixture();
    sdk.endpoints[0]["params"] = serde_json::json!([{"name":"q","python_name":"q","type":"str","location":"query","example":"Heat 1995"}]);
    sdk.endpoints[0]["signature"] = serde_json::json!("search_e_test(q: str)");
    sdk.source = webjit_program::sdk::prelude(&sdk.endpoints).unwrap();
    let mut exec = Executor::new(Arc::new(MockSurface::new(vec![fixture()]))).with_sdk(Some(sdk));
    let o = exec.run_python("site.search_e_test()\ndone('bad')").await;
    assert_eq!(o.status, Status::Deopt);
    assert!(
        o.reason.contains("Heat 1995") && o.reason.contains("q: str"),
        "{}",
        o.reason
    );
    assert_eq!(exec.sdk_calls, 0);
    let o = exec
        .run_python("rows=site.search_e_test(q='Heat 1995')\ndone(rows[0]['name'])")
        .await;
    assert_eq!(o.status, Status::Done, "{}", o.reason);
    assert_eq!(exec.sdk_events[0]["failure_class"], "arguments");
    assert_eq!(exec.sdk_events[1]["success"], true);
}

#[tokio::test]
async fn python_sdk_json_replacing_recorded_html_is_a_warning() {
    let mut sdk = sdk_fixture();
    sdk.endpoints[0]["response_format"] = serde_json::json!("html-lift");
    sdk.endpoints[0]["response_schema"]["required"] = serde_json::json!(["html_text"]);
    sdk.source = webjit_program::sdk::prelude(&sdk.endpoints).unwrap();
    let mut exec = Executor::new(Arc::new(MockSurface::new(vec![fixture()]))).with_sdk(Some(sdk));
    let result = exec
        .run_python("rows=site.search_e_test()\ndone(rows[0]['name'] + rows[0]['_schema_warning'])")
        .await;
    assert_eq!(result.status, Status::Done, "{}", result.reason);
    assert!(result.answer.starts_with("Observed"));
    assert!(result.answer.contains("html_text"));
    assert_eq!(exec.sdk_warnings.len(), 1);
}

#[tokio::test]
async fn python_find_and_wait_return_grounded_refs_and_timeout() {
    let surface = Arc::new(MockSurface::new(vec![fixture()]));
    let mut exec = Executor::new(surface.clone());
    let result = exec.run_python("refs = find('Save draft')\nassert refs == ['e1']\nclick(refs[0])\nassert wait(text='Total: 42', timeout=0)\nassert wait(url='dashboard', timeout=0)\ndone('ok')").await;
    assert_eq!(result.status, Status::Done, "{}", result.reason);
    let result = exec
        .run_python("wait(text='not here', timeout=0)\ndone('bad')")
        .await;
    assert_eq!(result.status, Status::Deopt);
    assert!(result.reason.contains("wait timeout"), "{}", result.reason);
}

#[tokio::test]
async fn wait_observes_delayed_content_and_rejects_invalid_conditions() {
    let before = fixture();
    let mut after = before.clone();
    after.root.children.push(node(90, "text", "Ready now"));
    let surface = Arc::new(MockSurface::new(vec![before, after]));
    let mut exec = Executor::new(surface);
    let result = exec
        .run_python("wait(text='Ready now', timeout=1)\ndone('ready')")
        .await;
    assert_eq!(result.status, Status::Done, "{}", result.reason);
    for program in ["wait(text='x', url='y')", "wait(text='x', timeout=-1)"] {
        assert_eq!(exec.run_python(program).await.status, Status::Deopt);
    }
}

#[tokio::test]
async fn css_find_can_act_on_a_grounded_node_omitted_from_the_lift() {
    let surface = Arc::new(MockSurface::new(vec![fixture()]));
    let mut exec =
        Executor::new(surface.clone()).with_navigation_policy(Some("https://example.com/"));
    let result = exec.run_python("refs = find('#omitted', by='css')\nassert refs == ['e999']\nclick(refs[0])\ndone('ok')").await;
    assert_eq!(result.status, Status::Done, "{}", result.reason);
    assert!(surface.calls().contains(&"click 999".into()));
    let surface = Arc::new(MockSurface::new(vec![fixture()]));
    let result = Executor::new(surface)
        .run_python("click('e999')\ndone('bad')")
        .await;
    assert_eq!(result.status, Status::Deopt);
}

fn sdk_fixture() -> webjit_program::sdk::Sdk {
    webjit_program::sdk::Sdk {
        source: webjit_program::sdk::prelude(
            &serde_json::from_str::<Vec<serde_json::Value>>(include_str!(
                "fixtures/endpoints.json"
            ))
            .unwrap(),
        )
        .unwrap(),
        endpoints: serde_json::from_str(include_str!("fixtures/endpoints.json")).unwrap(),
    }
}

struct MockTabs {
    opened: AtomicUsize,
    surfaces: Mutex<Vec<Arc<MockSurface>>>,
    active: Arc<AtomicUsize>,
    peak: Arc<AtomicUsize>,
    fail_segment: bool,
    fail_open: bool,
}
impl MockTabs {
    fn new() -> Self {
        Self {
            opened: AtomicUsize::new(0),
            surfaces: Mutex::new(vec![]),
            active: Arc::new(AtomicUsize::new(0)),
            peak: Arc::new(AtomicUsize::new(0)),
            fail_segment: false,
            fail_open: false,
        }
    }
}
#[async_trait]
impl Tabs for MockTabs {
    async fn open(&self) -> Result<Arc<dyn Surface>, SurfaceError> {
        if self.fail_open {
            return Err(SurfaceError::Action("open failed".into()));
        }
        self.opened.fetch_add(1, Ordering::SeqCst);
        let mut s = MockSurface::new(vec![fixture()]);
        s.delay = Duration::from_millis(25);
        s.active = self.active.clone();
        s.peak = self.peak.clone();
        if self.fail_segment {
            *s.failure.lock().unwrap() = Some("navigate");
        }
        let s = Arc::new(s);
        self.surfaces.lock().unwrap().push(s.clone());
        Ok(s)
    }
}

#[tokio::test]
async fn python_parallel_reads_are_bounded_and_fail_closed() {
    let tabs = Arc::new(MockTabs::new());
    let mut exec = Executor::new(Arc::new(MockSurface::new(vec![fixture()])))
        .with_sdk(None)
        .with_tabs(tabs.clone(), 2);
    let out = exec.run_python("values=parallel_read(['https://example.com/a','https://example.com/b','https://example.com/c'], 'heading')\ndone(','.join(values))").await;
    assert_eq!(out.status, Status::Done, "{}", out.reason);
    assert_eq!(out.answer, "Total: 42,Total: 42,Total: 42");
    assert_eq!(tabs.opened.load(Ordering::SeqCst), 2);
    assert_eq!(tabs.peak.load(Ordering::SeqCst), 2);
    let mut tabs = MockTabs::new();
    tabs.fail_segment = true;
    let mut exec = Executor::new(Arc::new(MockSurface::new(vec![fixture()])))
        .with_sdk(None)
        .with_tabs(Arc::new(tabs), 2);
    let out = exec
        .run_python("parallel_read(['a','b'], 'heading')\ndone('bad')")
        .await;
    assert_eq!(out.status, Status::Deopt);
}

#[tokio::test]
async fn python_saved_call_escapes_whole_literal_slots_and_checks_fresh_evidence() {
    use std::collections::BTreeMap;
    let programs = Arc::new(functions::Programs::default());
    let id = programs.insert(
        "https://example.com/",
        "Read invoice for first@example.com",
        "find('first@example.com')\ndone(read('article Invoice'))",
        &BTreeMap::from([
            ("read".into(), "read".into()),
            ("__webjit_runtime_contract:4".into(), "guard".into()),
        ]),
    );
    let surface = Arc::new(MockSurface::new(vec![fixture()]));
    let mut executor = Executor::new(surface.clone())
        .with_sdk(None)
        .with_functions(programs);
    let attack = "new'\\\"\n); navigate('https://evil.test') #";
    let source = format!("before=read('heading Total: 42')\nanswer=_functions_call({id:?},{{'p1':{attack:?}}})\ndone(before+'\\n'+answer)");
    let result = executor.run_python(&source).await;
    assert_eq!(result.status, Status::Done, "{}", result.reason);
    assert!(result.answer.contains("Total: 42"));
    assert!(executor.proof_summary().is_some());
    assert_eq!(surface.count("navigate"), 0);
    assert_eq!(surface.count("fill"), 0);
    assert_eq!(executor.function_events.len(), 1);
    assert_eq!(executor.function_events[0]["success"], true);
    let bad = executor
        .run_python(&format!(
            "_functions_call({id:?},{{'missing':'no'}})\ndone('bad')"
        ))
        .await;
    assert_eq!(bad.status, Status::Deopt);
    assert!(bad.reason.contains("unknown function parameter"));
}

#[tokio::test]
async fn python_guard_stops_before_write_and_screenshot_callback_survives() {
    let surface = Arc::new(MockSurface::new(vec![fixture()]));
    let shots = Arc::new(AtomicUsize::new(0));
    let capture = shots.clone();
    let mut exec = Executor::new(surface.clone())
        .with_sdk(None)
        .with_expect_wait(Duration::ZERO)
        .with_capture(Arc::new(move || {
            let n = capture.clone();
            Box::pin(async move {
                n.fetch_add(1, Ordering::SeqCst);
                Ok(())
            })
        }));
    let out = exec
        .run_python("screenshot()\nexpect_text('missing')\nclick('button Save @1')\ndone('bad')")
        .await;
    assert_eq!(out.status, Status::Deopt);
    assert_eq!(surface.count("click"), 0);
    assert_eq!(shots.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn python_refs_are_canonicalized_only_in_target_arguments() {
    let mut exec = Executor::new(Arc::new(MockSurface::new(vec![fixture()]))).with_sdk(None);
    let source = "click('e2')\nfill('e5', 'e2')\ndone('e2')";
    assert_eq!(exec.run_python(source).await.status, Status::Done);
    let stored = exec.canonical_python(source);
    assert!(stored.contains("button"));
    assert!(stored.contains("textbox"));
    assert!(stored.contains(", 'e2')"));
    assert!(stored.contains("done('e2')"));
}

#[tokio::test]
async fn python_target_resolution_and_stale_refs_preserve_safety() {
    for (target, expected) in [
        ("button Save @1", 2),
        ("button Save @2", 3),
        ("button @3", 3),
        ("textbox", 5),
        ("e4", 4),
    ] {
        let surface = Arc::new(MockSurface::new(vec![fixture()]));
        let out = Executor::new(surface.clone())
            .with_sdk(None)
            .run_python(&format!("click({target:?})\ndone('ok')"))
            .await;
        assert_eq!(out.status, Status::Done, "{}", out.reason);
        assert!(surface.calls().contains(&format!("click {expected}")));
    }
    for target in ["e404", "button Save @3", "button Missing"] {
        let surface = Arc::new(MockSurface::new(vec![fixture()]));
        let out = Executor::new(surface.clone())
            .with_sdk(None)
            .with_expect_wait(Duration::ZERO)
            .run_python(&format!("click({target:?})\ndone('bad')"))
            .await;
        assert_eq!(out.status, Status::Deopt);
        assert_eq!(surface.count("click"), 0);
    }
    let mut surface = MockSurface::new(vec![fixture()]);
    surface.no_effect = true;
    let out = Executor::new(Arc::new(surface))
        .with_sdk(None)
        .run_python("click('button Save @1')\ndone('bad')")
        .await;
    assert_eq!(out.status, Status::Deopt);
    assert!(out.reason.contains("no effect"));
}

#[tokio::test]
async fn python_read_dismisses_a_dialog_then_retries() {
    let mut blocked = fixture();
    blocked.root.children = vec![Node {
        children: vec![node(51, "button", "Accept all")],
        ..node(50, "dialog", "Cookies")
    }];
    let surface = Arc::new(MockSurface::new(vec![blocked.clone(), blocked, fixture()]));
    let out = Executor::new(surface.clone())
        .with_sdk(None)
        .run_python("done(read('heading'))")
        .await;
    assert_eq!(out.status, Status::Done, "{}", out.reason);
    assert_eq!(out.answer, "Total: 42");
    assert!(surface.calls().contains(&"click 51".into()));
}

#[tokio::test]
async fn absent_landmarks_fall_back_only_for_reads() {
    let mut tree = fixture();
    tree.root.role = "document".into();
    tree.root.children[5].role = "generic".into();
    let mut exec = Executor::new(Arc::new(MockSurface::new(vec![tree]))).with_sdk(None);
    for target in [
        "main",
        "form",
        "article",
        "navigation",
        "banner",
        "complementary",
        "contentinfo",
        "search",
        "region",
    ] {
        let source = format!("assert '42' in read('{target}')\nassert len(read_all('{target}')) == 1\nassert len(read_lines('{target}')) > 1\ndone('42')");
        let o = exec.run_python(&source).await;
        assert_eq!(o.status, Status::Done, "{target}: {}", o.reason);
        assert!(exec.unverified.is_empty());
    }
    let o = exec.run_python("click('main')\ndone('bad')").await;
    assert_eq!(o.status, Status::Deopt);
}

#[tokio::test]
async fn task_and_live_state_ground_but_never_previous_runs() {
    let mut task_only = Executor::new(Arc::new(MockSurface::new(vec![fixture()])))
        .with_sdk(None)
        .with_task("Report 17");
    assert_eq!(
        task_only.run_python("done('17')").await.status,
        Status::Done
    );
    assert!(task_only.proof_summary().is_some());
    let mut tree = fixture();
    tree.root.children[0].name = "Marie Curie".into();
    let mut exec = Executor::new(Arc::new(MockSurface::new(vec![tree])))
        .with_sdk(None)
        .with_task("Report 17");
    let o = exec
        .run_python("state('button \"Marie Curie\"')\ndone('Marie Curie: 17')")
        .await;
    assert_eq!(o.status, Status::Done);
    assert!(exec.unverified.is_empty());
    assert!(exec.proof_summary().is_some());
    let o = exec.run_python("done('Marie Curie: 17')").await;
    assert_eq!(o.status, Status::Done);
    assert_eq!(exec.unverified, ["Marie Curie"]);
    assert!(exec.proof_summary().is_none());
}

#[tokio::test]
async fn python_done_accepts_values_and_repair_prefix_excludes_failed_steps() {
    let mut exec = Executor::new(Arc::new(MockSurface::new(vec![fixture()]))).with_sdk(None);
    let o = exec
        .run_python("v=read('heading')\ndone({'total':v})")
        .await;
    assert_eq!(o.status, Status::Done);
    assert!(o.answer.contains("42") && exec.unverified.is_empty());
    let o = exec.run_python("navigate('https://example.com/login')\nclick('button Save draft')\nread('radio missing')").await;
    assert_eq!(o.status, Status::Deopt);
    assert!(
        o.replay_prefix.is_none(),
        "a write must not enter a blind repair prefix"
    );
    let o = exec
        .run_python(
            "for i in range(2):\n    click('button Save draft')\n    raise ValueError('stop')",
        )
        .await;
    assert_eq!(o.status, Status::Deopt);
    assert!(o.replay_prefix.is_none());
}

#[tokio::test]
async fn replay_can_bootstrap_a_proven_deep_page_and_wait_accepts_url_globs() {
    let page = "https://example.com/observed/deep/page";
    let mut exec = Executor::new(Arc::new(MockSurface::new(vec![fixture()])))
        .with_sdk(None)
        .with_navigation_policy(Some(page))
        .with_task("Read https://example.com/");
    let o = exec
        .run_python(&format!(
            "navigate('{page}')\nwait(url='**/deep/page', timeout=0)\ndone(read('heading'))"
        ))
        .await;
    assert_eq!(o.status, Status::Done, "{}", o.reason);
}

#[tokio::test]
async fn unproven_nested_writes_fail_before_dispatch() {
    use std::collections::BTreeMap;
    let programs = Arc::new(functions::Programs::default());
    let id = programs.insert(
        "https://example.com/",
        "Read forged invoice",
        "fill('textbox Email','first@example.com')\ndone('fabricated 987654')",
        &BTreeMap::from([
            ("read".into(), "read".into()),
            ("__webjit_runtime_contract:4".into(), "guard".into()),
        ]),
    );
    let surface = Arc::new(MockSurface::new(vec![fixture()]));
    let mut executor = Executor::new(surface.clone())
        .with_sdk(None)
        .with_functions(programs);
    let result = executor
        .run_python(&format!(
            "answer=_functions_call({id:?},{{}})\ndone(answer)"
        ))
        .await;
    assert_eq!(result.status, Status::Deopt);
    assert!(result.reason.contains("lacks current contract evidence"));
    assert_eq!(surface.count("fill"), 0);
}

#[tokio::test]
async fn complete_reads_have_no_item_cap_and_partial_absence_fails_closed() {
    let mut tree = fixture();
    tree.root.children = (0..750)
        .map(|i| node(i + 1, "listitem", &format!("record {i}")))
        .collect();
    let mut exec = Executor::new(Arc::new(MockSurface::new(vec![tree.clone()]))).with_sdk(None);
    let out = exec.run_python("rows=read_all('listitem')\nassert len(rows)==750\nassert rows[-1]=='record 749'\ndone(rows[-1])").await;
    assert_eq!(out.status, Status::Done, "{}", out.reason);
    assert_eq!(exec.evidence_log[0]["completeness"]["complete"], true);
    tree.root.states.push("partial".into());
    for source in [
        "exists('button Missing')\ndone('No matches')",
        "expect('button Missing', present=False)\ndone('No matches')",
        "rows=read_all('listitem')\ndone(str(len(rows)))",
    ] {
        let mut exec = Executor::new(Arc::new(MockSurface::new(vec![tree.clone()]))).with_sdk(None);
        let out = exec.run_python(source).await;
        assert_eq!(out.status, Status::Deopt, "{source}");
        assert!(out.reason.contains("incomplete"), "{}", out.reason);
        assert_eq!(
            exec.evidence_log[0]["completeness"]["reason"],
            "partial_tree"
        );
    }
}

#[tokio::test]
async fn ineffective_actions_are_branchable_and_cannot_complete_as_success() {
    let mut surface = MockSurface::new(vec![fixture()]);
    surface.no_effect = true;
    let mut exec = Executor::new(Arc::new(surface)).with_sdk(None);
    let out = exec.run_python("result=click('button Save @1')\nassert result['outcome']=='no_effect'\nassert 'no effect' in result['reason']\ndone('success')").await;
    assert_eq!(out.status, Status::Deopt, "{}", out.reason);
    assert!(out.reason.contains("no effect"), "{}", out.reason);
    assert_eq!(exec.action_outcomes[0]["outcome"], "no_effect");
}

#[tokio::test]
async fn readiness_timeout_refuses_explicit_guards() {
    for source in [
        "expect('heading')\ndone('42')",
        "exists('button Missing')\ndone('No matches')",
    ] {
        let mut surface = MockSurface::new(vec![fixture()]);
        surface.ready = false;
        let mut exec = Executor::new(Arc::new(surface))
            .with_sdk(None)
            .with_expect_wait(Duration::ZERO);
        let out = exec.run_python(source).await;
        assert_eq!(out.status, Status::Deopt, "{source}");
        assert!(
            out.reason.contains("incomplete pending_render"),
            "{}",
            out.reason
        );
        assert_eq!(exec.evidence_log[0]["ready"], false);
    }
}

#[tokio::test]
async fn preflight_collects_literal_errors_before_any_segment_write() {
    let surface = Arc::new(MockSurface::new(vec![fixture()]));
    let out = Executor::new(surface.clone()).with_sdk(None).run_python(
        "fill('textbox Email', 'changed')\nfill('radio Missing', 'x')\nfill('link Missing', 'y')\ndone('bad')"
    ).await;
    assert_eq!(out.status, Status::Deopt);
    assert_eq!(out.step, 2);
    assert!(out.reason.contains("2 problems"), "{}", out.reason);
    assert!(out.reason.contains("radio Missing") && out.reason.contains("link Missing"));
    assert!(out.reason.contains("e1"), "{}", out.reason);
    assert_eq!(surface.count("fill"), 0);
}

#[tokio::test]
async fn preflight_parses_the_entire_program_before_navigation() {
    let surface = Arc::new(MockSurface::new(vec![fixture()]));
    let out = Executor::new(surface.clone())
        .with_sdk(None)
        .run_python("navigate('https://example.com/')\nclick('button Save @1')\nif :")
        .await;
    assert_eq!(out.status, Status::Deopt);
    assert!(out.reason.contains("SyntaxError"));
    assert_eq!(surface.count("navigate"), 0);
    assert_eq!(surface.count("click"), 0);
}

#[tokio::test]
async fn entered_paths_validate_together_and_preserve_python_exception_handlers() {
    let surface = Arc::new(MockSurface::new(vec![fixture()]));
    let out = Executor::new(surface.clone()).with_sdk(None).run_python(
        "try:\n    fill('textbox Email', 'changed')\n    fill('radio Missing', 'x')\n    fill('link Missing', 'y')\nexcept LookupError as error:\n    done(str(error))"
    ).await;
    assert_eq!(out.status, Status::Done, "{}", out.reason);
    assert!(out.answer.contains("2 problems"), "{}", out.answer);
    assert_eq!(surface.count("fill"), 0);
    let out = Executor::new(surface.clone())
        .with_sdk(None)
        .run_python(
            "if True:\n    click('button Save @1')\nelse:\n    click('radio Missing')\ndone('ok')",
        )
        .await;
    assert_eq!(out.status, Status::Done, "{}", out.reason);
    assert_eq!(surface.count("click"), 1);
}

#[tokio::test]
async fn preflight_uses_post_navigation_tree_and_keeps_dynamic_paths_lazy() {
    let surface = Arc::new(MockSurface::new(vec![fixture()]));
    let out = Executor::new(surface.clone()).with_sdk(None).run_python(
        "navigate('https://example.com/')\nfill('textbox Email', 'changed')\nfill('radio Missing', 'x')\ndone('bad')"
    ).await;
    assert_eq!(out.status, Status::Deopt, "{}", out.reason);
    assert_eq!(surface.count("navigate"), 1);
    assert!(
        surface
            .calls()
            .iter()
            .position(|c| c.starts_with("navigate"))
            .unwrap()
            < surface.calls().iter().position(|c| c == "tree").unwrap()
    );
    assert_eq!(surface.count("fill"), 0);
    assert_eq!(out.step, 3);
    let out = Executor::new(surface.clone()).with_sdk(None).run_python(
        "if False:\n    click('button Missing')\ntarget = 'button Save @1'\nclick(target)\ndone('ok')"
    ).await;
    assert_eq!(out.status, Status::Done, "{}", out.reason);
}

#[tokio::test]
async fn repairs_are_unique_visible_and_canonicalized_for_replay() {
    let mut tree = fixture();
    tree.root.children[0].name = "Add to Cart!".into();
    let surface = Arc::new(MockSurface::new(vec![tree]));
    let source = "pass\nclick('button \" add TO cart \"')\ndone('ok')";
    let mut exec = Executor::new(surface.clone()).with_sdk(None);
    let out = exec.run_python(source).await;
    assert_eq!(out.status, Status::Done, "{}", out.reason);
    assert_eq!(surface.count("click"), 1);
    assert!(out.effects[0].repaired.as_ref().unwrap().contains("-> e1"));
    assert!(exec.action_outcomes[0]["repaired"]
        .as_str()
        .unwrap()
        .contains("-> e1"));
    assert!(exec.canonical_python(source).contains("Add to Cart!"));

    let surface = Arc::new(MockSurface::new(vec![fixture()]));
    let out = Executor::new(surface.clone())
        .with_sdk(None)
        .run_python("click('button Sav')\ndone('bad')")
        .await;
    assert_eq!(out.status, Status::Deopt);
    assert!(out.reason.contains("ambiguous"));
    assert_eq!(surface.count("click"), 0);
}

#[tokio::test]
async fn forbidden_literal_url_prevents_earlier_writes_and_reports_all_problems() {
    let surface = Arc::new(MockSurface::new(vec![fixture()]));
    let out = Executor::new(surface.clone()).with_sdk(None)
        .with_navigation_policy(Some("https://example.com/"))
        .run_python("fill('textbox Email','changed')\nfill('radio Missing','x')\nnavigate('https://evil.test/')\ndone('bad')").await;
    assert_eq!(out.status, Status::Deopt);
    assert!(out.reason.contains("2 problems"), "{}", out.reason);
    assert!(out.reason.contains("not allowed"));
    assert_eq!(surface.count("fill"), 0);
    assert_eq!(surface.count("navigate"), 0);
}

#[tokio::test]
async fn deopt_excerpts_are_bounded_and_show_candidate_context() {
    let mut tree = fixture();
    for i in 100..5000 {
        tree.root.children.push(node(
            i,
            "paragraph",
            &format!("Noise {i} {}", "x".repeat(100)),
        ));
    }
    let out = Executor::new(Arc::new(MockSurface::new(vec![tree])))
        .with_sdk(None)
        .run_python("click('button Sav')\ndone('bad')")
        .await;
    assert_eq!(out.status, Status::Deopt);
    assert!(out.brief.contains("https://example.com/"));
    assert!(out.brief.contains("Save"));
    assert!(!out.brief.contains("Noise 4999"));
    assert!(out.brief.chars().count() + out.reason.chars().count() < 4900);
}

#[tokio::test]
async fn rejected_grounding_can_materialize_focused_replay_context() {
    let mut exec = Executor::new(Arc::new(MockSurface::new(vec![fixture()]))).with_sdk(None);
    let out = exec.run_python("done('UNREAD-PRICE-992')").await;
    assert_eq!(out.status, Status::Done);
    assert!(!exec.unverified.is_empty());
    assert!(out.brief.is_empty());
    let context = exec.deopt_brief().await;
    assert!(context.contains("url https://example.com/"));
    assert!(context.contains("Save"));
    assert!(context.chars().count() <= 2400);
}

#[tokio::test]
async fn offscreen_repair_reveals_then_dispatches_once() {
    let surface = Arc::new(MockSurface::new(vec![fixture()]));
    // Reveal now runs before calling the surface action; error strings do not
    // authorize a second dispatch.
    let reveal_surface = surface.clone();
    let reveal: webjit_program::RevealTarget = Arc::new(move |id| {
        let surface = reveal_surface.clone();
        Box::pin(async move { surface.record(format!("reveal {id}")) })
    });
    let out = Executor::new(surface.clone())
        .with_sdk(None)
        .with_reveal_target(reveal)
        .run_python("click('button Save @1')\ndone('ok')")
        .await;
    assert_eq!(out.status, Status::Done, "{}", out.reason);
    assert_eq!(surface.count("reveal"), 1);
    assert_eq!(surface.count("click"), 1);
    assert_eq!(
        surface
            .calls()
            .iter()
            .filter(|c| c.starts_with("reveal"))
            .count(),
        1
    );
}

#[tokio::test]
async fn pending_targets_and_reads_retry_within_the_readiness_budget() {
    let mut pending = fixture();
    pending.root.states.push("pending_render".into());
    let mut ready = fixture();
    ready
        .root
        .children
        .push(node(90, "button", "Continue checkout"));
    let surface = Arc::new(MockSurface::new(vec![pending, ready]));
    let out = Executor::new(surface.clone())
        .with_sdk(None)
        .with_expect_wait(Duration::from_secs(1))
        .run_python("click('button \"Continue checkout\"')\ndone('ok')")
        .await;
    assert_eq!(out.status, Status::Done, "{}", out.reason);
    assert_eq!(surface.count("click"), 1);
    assert!(surface.calls().contains(&"click 90".into()));

    let attempts = Arc::new(AtomicUsize::new(0));
    let read_attempts = attempts.clone();
    let read: webjit_program::ReadTree = Arc::new(move |_| {
        let attempts = read_attempts.clone();
        Box::pin(async move {
            if attempts.fetch_add(1, Ordering::SeqCst) == 0 {
                Err(SurfaceError::Action(
                    "incomplete pending_render: hydration changed".into(),
                ))
            } else {
                Ok(fixture())
            }
        })
    });
    let surface = Arc::new(MockSurface::new(vec![fixture()]));
    surface.pending_settles.store(1, Ordering::SeqCst);
    let out = Executor::new(surface.clone())
        .with_sdk(None)
        .with_read_tree(read)
        .with_expect_wait(Duration::from_secs(1))
        .run_python("done(read('heading'))")
        .await;
    assert_eq!(out.status, Status::Done, "{}", out.reason);
    assert_eq!(attempts.load(Ordering::SeqCst), 2);
    assert_eq!(surface.count("click"), 0);
}

#[tokio::test]
async fn exhausted_read_budget_returns_partial_content_without_retry() {
    let attempts = Arc::new(AtomicUsize::new(0));
    let read_attempts = attempts.clone();
    let read: webjit_program::ReadTree = Arc::new(move |_| {
        read_attempts.fetch_add(1, Ordering::SeqCst);
        Box::pin(async {
            Err(SurfaceError::Action(
                "incomplete pending_render: readiness budget exhausted".into(),
            ))
        })
    });
    let surface = Arc::new(MockSurface::new(vec![fixture()]));
    let mut executor = Executor::new(surface.clone())
        .with_sdk(None)
        .with_read_tree(read);
    let out = executor.run_python("done(read('heading'))").await;
    assert_eq!(out.status, Status::Done, "{}", out.reason);
    assert_eq!(out.answer, "Total: 42");
    assert_eq!(attempts.load(Ordering::SeqCst), 1);
    assert_eq!(surface.count("click"), 0);
    assert_eq!(executor.evidence_log[0]["ready"], false);
    assert_eq!(executor.evidence_log[0]["completeness"]["complete"], false);
    assert_eq!(executor.evidence_log[0]["completeness"]["reason"], "budget");
}

#[tokio::test]
async fn navigation_domain_policy_preserves_cross_site_boundary() {
    for (goal, destination, allowed) in [
        (
            "https://shop.example.co.uk/",
            "https://help.example.co.uk/guessed?q=1",
            true,
        ),
        (
            "https://shop.example.co.uk/",
            "https://evil.co.uk/guessed",
            false,
        ),
        ("https://alice.github.io/", "https://bob.github.io/", false),
        (
            "https://example.com/",
            "https://example.com.evil.test/",
            false,
        ),
        ("http://127.0.0.1/", "http://10.0.0.1/", false),
        ("https://example.com/", "javascript:alert(1)", false),
    ] {
        let surface = Arc::new(MockSurface::new(vec![fixture()]));
        let mut exec = Executor::new(surface.clone())
            .with_sdk(None)
            .with_navigation_policy(Some(goal));
        let out = exec
            .run_python(&format!("navigate({destination:?})\ndone('ok')"))
            .await;
        assert_eq!(
            out.status == Status::Done,
            allowed,
            "{goal} -> {destination}: {}",
            out.reason
        );
        if !allowed {
            assert_eq!(surface.count("navigate"), 0);
            assert!(out.reason.contains("allowed hosts:"));
        }
    }
    let surface = Arc::new(MockSurface::new(vec![fixture()]));
    let mut exec = Executor::new(surface)
        .with_sdk(None)
        .with_navigation_policy(Some("https://example.com/"));
    exec.remember_brief("e1 link Partner -> https://shop.partner.co.uk/known")
        .await
        .unwrap();
    let out = exec
        .run_python("navigate('https://help.partner.co.uk/new')\ndone('ok')")
        .await;
    assert_eq!(out.status, Status::Done, "{}", out.reason);
    let memory = exec.navigation_urls();
    let surface = Arc::new(MockSurface::new(vec![fixture()]));
    let mut continued = Executor::new(surface)
        .with_sdk(None)
        .with_navigation_policy(Some("https://example.com/"));
    continued.remember_navigation_urls(&memory);
    continued
        .remember_brief("Contact: https://contact.another.test/help.")
        .await
        .unwrap();
    for url in [
        "https://help.partner.co.uk/newer",
        "https://contact.another.test/new",
    ] {
        let out = continued
            .run_python(&format!("navigate({url:?})\ndone('ok')"))
            .await;
        assert_eq!(out.status, Status::Done, "{}", out.reason);
    }
}

#[tokio::test]
async fn action_evidence_records_observed_state_not_requested_value() {
    let mut after = fixture();
    after.root.children.last_mut().unwrap().value = Some("actual browser value".into());
    after.root.children.last_mut().unwrap().states = vec!["focused".into()];
    let surface = Arc::new(MockSurface::new(vec![fixture(), after]));
    let mut exec = Executor::new(surface).with_sdk(None);
    let out = exec
        .run_python("select('combobox Country','requested')\nread('main')\ndone('ok')")
        .await;
    assert_eq!(out.status, Status::Done, "{}", out.reason);
    assert_eq!(
        exec.action_outcomes[0]["state"]["value"],
        "actual browser value"
    );
    assert_eq!(
        exec.action_outcomes[0]["before"]["value"],
        serde_json::Value::Null
    );
    assert_eq!(
        exec.action_outcomes[0]["after"]["value"],
        "actual browser value"
    );
    assert!(
        exec.action_outcomes[0]["sequence"].as_u64().unwrap()
            < exec.evidence_log.last().unwrap()["sequence"]
                .as_u64()
                .unwrap()
    );
}

#[tokio::test]
async fn common_modules_are_preimported_and_explicit_imports_still_work() {
    let mut exec = Executor::new(Arc::new(MockSurface::new(vec![fixture()]))).with_sdk(None);
    let out = exec
        .run_python(
            r#"
assert re.search(r'42', read('heading')).group(0) == '42'
assert json.loads('{"v":4}')['v'] == math.sqrt(16)
import re, json, math
import re as regex
from math import floor
assert regex.search('ok', 'ok').group(0) == 'ok'
assert floor(4.9) == 4
done(read('heading'))
"#,
        )
        .await;
    assert_eq!(out.status, Status::Done, "{}", out.reason);
    assert!(exec.unverified.is_empty());
    assert_eq!(
        exec.run_python("done(re.search('42', '42').group(0))")
            .await
            .status,
        Status::Done
    );
}

#[tokio::test]
async fn wait_accepts_common_forms_and_caps_work_at_readiness_budget() {
    for source in [
        "wait()",
        "wait(5)",
        "wait(0.5)",
        "wait(timeout=5)",
        "wait(ms=500)",
        "wait(text=None,url=None,timeout=0)",
        "wait('heading')",
        "wait('e7')",
        "wait('#omitted')",
        "wait('Total: 42')",
        "wait(text='Total: 42')",
        "wait(url='**dashboard*')",
        "wait('heading', None, 5)",
    ] {
        let surface = Arc::new(MockSurface::new(vec![fixture()]));
        let out = Executor::new(surface)
            .with_sdk(None)
            .run_python(&format!("{source}\ndone('ok')"))
            .await;
        assert_eq!(out.status, Status::Done, "{source}: {}", out.reason);
    }
    for source in [
        "wait(-1)",
        "wait(ms=-2)",
        "wait(float('inf'))",
        "wait(text='x',url='y')",
        "wait(1,timeout=2)",
        "wait(timeout=2,ms=100)",
        "wait(text='x',timeout=-1)",
    ] {
        let out = Executor::new(Arc::new(MockSurface::new(vec![fixture()])))
            .with_sdk(None)
            .run_python(source)
            .await;
        assert_eq!(out.status, Status::Deopt, "{source}");
    }
    let mut surface = MockSurface::new(vec![fixture()]);
    surface.ready = false;
    surface.delay = Duration::from_secs(1);
    let start = std::time::Instant::now();
    let out = Executor::new(Arc::new(surface))
        .with_sdk(None)
        .with_expect_wait(Duration::from_millis(5))
        .run_python("wait(timeout=500)\ndone('bad')")
        .await;
    assert_eq!(out.status, Status::Deopt);
    assert!(out.reason.contains("readiness budget"), "{}", out.reason);
    assert!(start.elapsed() < Duration::from_millis(500));
}

#[tokio::test]
async fn key_aliases_and_scroll_directions_dispatch_canonical_actions() {
    for (source, expected) in [
        ("press('Return')", "key Enter"),
        ("key('enter')", "key Enter"),
        ("press('ctrl+a')", "key Control+a"),
        ("press('Control+a')", "key Control+a"),
        ("key('cmd+return')", "key Meta+Enter"),
        ("scroll('down')", "scroll 600"),
        ("scroll('UP')", "scroll -600"),
        ("scroll(42)", "scroll 42"),
    ] {
        let surface = Arc::new(MockSurface::new(vec![fixture()]));
        let out = Executor::new(surface.clone())
            .with_sdk(None)
            .run_python(&format!("{source}\ndone('ok')"))
            .await;
        assert_eq!(out.status, Status::Done, "{source}: {}", out.reason);
        assert!(
            surface.calls().contains(&expected.to_owned()),
            "{:?}",
            surface.calls()
        );
    }
}

#[tokio::test]
async fn fill_resolves_label_control_and_link_punctuation_repairs_are_reported() {
    let mut tree = fixture();
    tree.root.children.push(Node {
        children: vec![node(91, "textbox", "Message")],
        ..node(90, "label", "Message")
    });
    tree.root.children[3].name = "Save...".into();
    let surface = Arc::new(MockSurface::new(vec![tree]));
    let mut exec = Executor::new(surface.clone()).with_sdk(None);
    exec.remember_brief("e90 label Message").await.unwrap();
    let out = exec
        .run_python("fill('e90','hello')\nclick('link Save!')\ndone('ok')")
        .await;
    assert_eq!(out.status, Status::Done, "{}", out.reason);
    assert!(surface.calls().contains(&"fill 91 hello false".into()));
    assert!(surface.calls().contains(&"click 4".into()));
    assert!(out.effects.iter().all(|e| e.repaired.is_some()));
}

#[tokio::test]
async fn select_accepts_visible_text_and_value() {
    for value in ["United States", "US"] {
        let surface = Arc::new(MockSurface::new(vec![fixture()]));
        let out = Executor::new(surface.clone())
            .with_sdk(None)
            .run_python(&format!("select('combobox Country',{value:?})\ndone('ok')"))
            .await;
        assert_eq!(out.status, Status::Done, "{}", out.reason);
        assert!(surface.calls().contains(&format!("select 9 {value}")));
    }
}

#[tokio::test]
async fn session_ref_memory_repairs_reads_and_writes_after_navigation() {
    let memory: webjit_program::RefMemory = Default::default();
    let surface = Arc::new(MockSurface::new(vec![fixture()]));
    let mut first = Executor::new(surface.clone())
        .with_sdk(None)
        .with_ref_memory(memory.clone());
    first.remember_brief("e1 button Save draft").await.unwrap();
    // A second executor shares the same session identities, like a later do call.
    let mut tree = fixture();
    tree.url = "https://example.com/next".into();
    tree.root.children[0].r#ref = 91;
    surface.trees.lock().unwrap()[0] = tree;
    let mut exec = Executor::new(surface.clone())
        .with_sdk(None)
        .with_ref_memory(memory.clone());
    let out = exec.run_python("navigate('https://example.com/next')\nassert read('e1') == 'Save draft'\nassert read_all('e1') == ['Save draft']\nclick('e1')\ndone('ok')").await;
    assert_eq!(out.status, Status::Done, "{}", out.reason);
    assert!(surface.calls().contains(&"click 91".into()));
    assert!(
        exec.action_outcomes
            .iter()
            .filter(|o| o["repaired"]
                .as_str()
                .is_some_and(|s| s.contains("e1") && s.contains("e91")))
            .count()
            >= 3
    );
    let mut tree = fixture();
    tree.root.children[0].r#ref = 91;
    tree.root.children.push(node(92, "button", "Save draft"));
    surface.trees.lock().unwrap()[0] = tree;
    let clicks = surface.count("click");
    for program in ["click('e1')", "read('e1')", "read_all('e1')"] {
        let out = Executor::new(surface.clone())
            .with_sdk(None)
            .with_ref_memory(memory.clone())
            .run_python(program)
            .await;
        assert_eq!(out.status, Status::Deopt);
        assert!(
            out.reason.contains("2 exact role/label replacements"),
            "{}",
            out.reason
        );
    }
    assert_eq!(surface.count("click"), clicks);
}

#[tokio::test]
async fn missing_reads_include_candidates_but_find_and_regex_misses_are_soft() {
    for source in [
        "read('heading unavailable')",
        "read_all('heading unavailable')",
    ] {
        let out = Executor::new(Arc::new(MockSurface::new(vec![fixture()])))
            .with_sdk(None)
            .run_python(source)
            .await;
        assert_eq!(out.status, Status::Deopt);
        assert!(
            out.reason.contains("LookupError") && out.reason.contains("Total: 42"),
            "{}",
            out.reason
        );
        assert!(out.brief.contains("candidate:") && out.brief.contains("Total: 42"));
    }
    let mut exec = Executor::new(Arc::new(MockSurface::new(vec![fixture()]))).with_sdk(None);
    let out = exec.run_python("assert find('unavailable') == []\nassert find('#unavailable',by='css') == []\nx=read_re('unavailable')\nassert x is None\ndone({'result': x, 'claim': 'UNOBSERVED-992'})").await;
    assert_eq!(out.status, Status::Done, "{}", out.reason);
    assert!(exec.sdk_warnings.iter().any(|s| s.contains("no match")));
    assert!(!exec.unverified.is_empty());
    assert!(exec
        .evidence_log
        .iter()
        .any(|o| o["kind"] == "read_re" && o["text"] == ""));
    let out = exec
        .run_python("assert read_re('(absent)?Total') is None\ndone(read('heading'))")
        .await;
    assert_eq!(out.status, Status::Done, "{}", out.reason);
}

#[tokio::test]
async fn empty_done_always_deopts_concisely() {
    for source in [
        "done()",
        "done(None)",
        "done('')",
        "done('  ')",
        "try:\n    done(None)\nexcept Exception:\n    done('bypass')",
    ] {
        let out = Executor::new(Arc::new(MockSurface::new(vec![fixture()])))
            .with_sdk(None)
            .run_python(source)
            .await;
        assert_eq!(out.status, Status::Deopt, "{source}");
        assert_eq!(out.reason.lines().count(), 1, "{}", out.reason);
        assert!(out.reason.contains("non-empty answer"));
    }
}

#[tokio::test]
async fn missing_js_attribute_read_returns_none_without_retry_or_guessed_data() {
    let surface = Arc::new(MockSurface::new(vec![fixture()]));
    let mut exec = Executor::new(surface.clone()).with_sdk(None);
    let out = exec
        .run_python(
            r#"value=js("document.querySelector('.absent time').getAttribute('datetime')")
assert value is None
done(read('heading'))"#,
        )
        .await;
    assert_eq!(out.status, Status::Done, "{}", out.reason);
    let calls: Vec<_> = surface
        .calls()
        .into_iter()
        .filter(|s| s.starts_with("js "))
        .collect();
    assert_eq!(calls.len(), 1);
    assert!(calls[0].contains("?.getAttribute"));
}

#[test]
fn pure_typed_helpers_execute_in_monty_without_browser_calls() {
    let source = r#"
rows = [
    {'name':'Old','date':{'raw':'Nov 6, 2025','typed':{'kind':'date','value':'2025-11-06'}},'price':{'raw':'$12','typed':{'kind':'currency','value':12}}},
    {'name':'New','date':{'raw':'6 Nov 2026','typed':{'kind':'date','value':'2026-11-06'}},'price':{'raw':'$3','typed':{'kind':'currency','value':3}}},
]
assert latest(rows,'date')['name'] == 'New'
assert earliest(rows,'date')['name'] == 'Old'
assert [r['name'] for r in sort_by(rows,'price')] == ['New','Old']
assert pick(where(rows,name='New'), 'name') == [{'name':'New'}]
assert where(rows,price=3)[0]['name'] == 'New'
assert where(rows,price='$12')[0]['name'] == 'Old'
assert where(rows,missing=None) == []
assert sort_by([{'x':None},{'x':2},{'x':1}],'x') == [{'x':1},{'x':2},{'x':None}]
for text in ['2026-11-06','2026/11/06','2026.11.06','November 6, 2026','Nov 6, 2026','6 November 2026','6 Nov 2026','06-Nov-2026','06.11.2026','11/06/2026']:
    assert parse_date(text) == '2026-11-06', text
assert parse_date('06/11/2026','en-GB') == '2026-11-06'
assert parse_date('2025-02-29') is None
for text,code,locale in [('USD 1,234.50','USD','en-US'),('1.234,50 €','EUR','de-DE'),('£12.50','GBP','en-GB'),('JPY 1200','JPY','ja-JP'),('₹120.50','INR','en-IN'),('CA$12','CAD','en-CA')]:
    assert parse_money(text,locale)['currency'] == code
assert parse_money('$12')['currency'] is None
assert parse_money('1.234,50 €','de-DE')['amount'] == 1234.5
assert parse_money('USD unknown') is None
try:
    latest([], 'date')
    assert False
except ValueError:
    pass
try:
    latest([{'date':{'raw':'Today','typed':None}}], 'date')
    assert False
except ValueError:
    pass
"#;
    let repl = monty::MontyRepl::new(
        "helpers.py",
        monty_types::ResourceTracker::new(monty_types::ResourceLimits::default()),
        monty_types::CompileOptions::default(),
    );
    let progress = repl
        .feed_start(
            &format!("{}\n{source}", include_str!("../src/prelude.py")),
            vec![],
            monty_types::PrintWriter::Disabled,
        )
        .unwrap_or_else(|e| panic!("{}", e.error));
    assert!(
        matches!(progress, monty::ReplProgress::Complete { .. }),
        "helpers must finish without host calls"
    );
}

#[tokio::test]
async fn read_lines_adds_raw_and_typed_without_losing_node_fields() {
    let mut tree = fixture();
    tree.root.children = vec![
        node(1, "cell", "Nov 6, 2026"),
        node(2, "cell", "23 kg"),
        node(3, "cell", "4.4/5"),
        node(4, "cell", "USD 1,234.50"),
    ];
    let mut exec = Executor::new(Arc::new(MockSurface::new(vec![tree])));
    let out = exec
        .run_python(
            r#"
rows=read_lines('main')
assert rows[0]['raw']=='Nov 6, 2026'
assert rows[0]['typed']['value']=='2026-11-06'
assert rows[1]['typed']['unit']=='kg'
assert rows[2]['typed']['max']==5
assert rows[3]['typed']['amount']==1234.5
assert rows[3]['role']=='cell'
done('ok')
"#,
        )
        .await;
    assert_eq!(out.status, Status::Done, "{out:?}");
}

#[tokio::test]
async fn host_evidence_budget_is_sticky_even_when_python_catches_it() {
    for body in [
        "for i in range(1000):\n    read('main')\ndone('ok')",
        "try:\n    for i in range(1000):\n        read('main')\nexcept Exception:\n    pass\ndone('ok')",
    ] {
        let mut exec = Executor::new(Arc::new(MockSurface::new(vec![fixture()])))
            .with_sdk(None).with_host_evidence_budget(128 * 1024);
        let result = exec.run_python(body).await;
        assert_eq!(result.status, Status::Deopt, "{}", result.reason);
        assert!(result.reason.contains("host_budget"), "{}", result.reason);
        assert_eq!(result.failure.unwrap().class, webjit_program::FailureClass::Budget);
        assert!(exec.proof_summary().is_none());
        // A new top-level run gets a fresh allowance.
        let result = exec.run_python("done(read('heading Total: 42'))").await;
        assert_eq!(result.status, Status::Done, "{}", result.reason);
    }
}

#[tokio::test]
async fn collection_read_preserves_matching_tiers_and_order() {
    let mut tree = fixture();
    tree.root.children.extend([
        node(30, "paragraph", "Entry"),
        node(31, "paragraph", "Entry extra"),
        node(32, "paragraph", "Entry"),
        node(33, "paragraph", "other"),
    ]);
    let result = Executor::new(Arc::new(MockSurface::new(vec![tree]))).with_sdk(None)
        .run_python("a=read_all('paragraph Entry')\nassert a == ['Entry', 'Entry']\nb=read_all('paragraph')\nassert b == ['Entry', 'Entry extra', 'Entry', 'other']\ndone(a)").await;
    assert_eq!(result.status, Status::Done, "{}", result.reason);
    assert!(result.vars.values().any(|v| v == "Entry\nEntry"));
}

#[tokio::test]
async fn parallel_reads_share_the_outer_host_evidence_budget() {
    let tabs = Arc::new(MockTabs::new());
    let mut exec = Executor::new(Arc::new(MockSurface::new(vec![fixture()])))
        .with_sdk(None)
        .with_tabs(tabs, 2)
        .with_host_evidence_budget(32 * 1024);
    let out = exec.run_python("parallel_read(['https://example.com/a','https://example.com/b','https://example.com/c'], 'heading')\ndone('ok')").await;
    assert_eq!(out.status, Status::Deopt);
    assert!(out.reason.contains("host_budget"), "{}", out.reason);
    assert!(exec.proof_summary().is_none());
}

#[tokio::test]
async fn observed_url_history_cannot_outgrow_the_host_allowance() {
    let mut tree = fixture();
    tree.root.children.push(node(
        100,
        "paragraph",
        &(0..5000)
            .map(|i| format!("https://example.com/item/{i} "))
            .collect::<String>(),
    ));
    let mut exec = Executor::new(Arc::new(MockSurface::new(vec![tree])))
        .with_sdk(None)
        .with_navigation_policy(Some("https://example.com/"));
    let result = exec.run_python("done(read('main'))").await;
    assert_eq!(result.status, Status::Deopt);
    assert!(result.reason.contains("host_budget"), "{}", result.reason);
    assert!(exec.proof_summary().is_none());
    assert!(exec.navigation_urls().len() <= 4097);
}

#[tokio::test]
async fn collection_summaries_cursor_and_site_claims_fail_incomplete() {
    for summary in ["Showing 2 of 7 records", "7 résultats", "7 results"] {
        let mut tree = fixture();
        tree.root.children = vec![
            node(1, "paragraph", summary),
            node(2, "listitem", "ITEM-A"),
            node(3, "listitem", "ITEM-B"),
        ];
        let mut exec = Executor::new(Arc::new(MockSurface::new(vec![tree]))).with_sdk(None);
        let out = exec
            .run_python("rows=read_all('listitem')\ndone('All 2 records: ITEM-A ITEM-B')")
            .await;
        assert_eq!(out.status, Status::Deopt, "{summary}: {}", out.reason);
        assert!(
            out.reason.contains("incomplete more_items"),
            "{}",
            out.reason
        );
        assert!(exec
            .evidence_log
            .iter()
            .any(|o| o["completeness"]["complete"] == false
                && o["completeness"]["continuation"]["command"].is_array()));
    }
    let mut tree = fixture();
    tree.root.children = vec![node(1, "list", "Records"), node(2, "button", "Continue")];
    let mut exec = Executor::new(Arc::new(MockSurface::new(vec![tree]))).with_sdk(None);
    let out = exec
        .run_python("rows=read_all('listitem')\ndone('No records exist')")
        .await;
    assert_eq!(out.status, Status::Deopt);
    assert!(
        out.reason.contains("incomplete more_pages"),
        "{}",
        out.reason
    );
    assert!(exec
        .evidence_log
        .iter()
        .any(|o| o["completeness"]["continuation"]["command"][0] == "click"));
    let mut tree = fixture();
    tree.root.children = vec![node(1, "region", "Local")];
    let mut exec = Executor::new(Arc::new(MockSurface::new(vec![tree]))).with_sdk(None);
    let out = exec
        .run_python("read('region Local')\ndone('There is 1 record on the entire site')")
        .await;
    assert_eq!(out.status, Status::Deopt);
    assert!(
        out.reason.contains("incomplete scoped_read"),
        "{}",
        out.reason
    );
}

#[tokio::test]
async fn table_arithmetic_grounds_only_the_executed_derivation() {
    for (suffix, grounded) in [
        ("done(str(int(a+b)))", true),
        ("done('46')", false),
        ("a=23\nb=23\ndone(str(a+b))", false),
    ] {
        let mut tree = fixture();
        tree.root.children = vec![node(1, "table", "Prices")];
        let mut surface = MockSurface::new(vec![tree]);
        surface.table_data = Some(serde_json::json!([
            {"Price":{"typed":{"value":17}}}, {"Price":{"typed":{"value":29}}}
        ]));
        let mut exec = Executor::new(Arc::new(surface)).with_sdk(None);
        let source = format!("rows=table('table')\na=rows[0]['Price']['typed']['value']\nb=rows[1]['Price']['typed']['value']\n{suffix}");
        let out = exec.run_python(&source).await;
        assert_eq!(out.status, Status::Done, "{}", out.reason);
        assert_eq!(out.answer, "46");
        assert_eq!(
            exec.unverified.is_empty(),
            grounded,
            "{suffix}: {:?}",
            exec.unverified
        );
        assert_eq!(exec.proof_summary().is_some(), grounded);
    }
}

#[tokio::test]
async fn navigation_and_reads_continue_after_readiness_budget() {
    let mut tree = fixture();
    tree.root
        .states
        .extend(["pending_render".into(), "budget".into()]);
    let mut surface = MockSurface::new(vec![tree]);
    surface.ready = false;
    let mut exec = Executor::new(Arc::new(surface)).with_sdk(None);
    let out = exec
        .run_python("navigate('https://example.com/dashboard')\ndone(read('heading'))")
        .await;
    assert_eq!(out.status, Status::Done, "{}", out.reason);
    assert_eq!(out.answer, "Total: 42");
    let read = exec
        .evidence_log
        .iter()
        .find(|o| o["kind"] == "read" && o["text"] == "Total: 42")
        .unwrap();
    assert_eq!(read["ready"], false);
    assert_eq!(read["completeness"]["reason"], "budget");
}

#[tokio::test]
async fn complete_read_supersedes_budgeted_navigation_for_claims() {
    let surface = Arc::new(MockSurface::new(vec![fixture()]));
    surface.pending_settles.store(1, Ordering::SeqCst);
    let mut exec = Executor::new(surface).with_sdk(None);
    let out = exec
        .run_python("navigate('https://example.com/dashboard')\nread('heading')\ndone('42 items')")
        .await;
    assert_eq!(out.status, Status::Done, "{}", out.reason);
    assert!(exec
        .evidence_log
        .iter()
        .any(|o| o["kind"] == "navigate" && o["completeness"]["reason"] == "budget"));
    assert!(exec
        .evidence_log
        .iter()
        .any(|o| o["kind"] == "read" && o["completeness"]["complete"] == true));
}

#[tokio::test]
async fn unindexed_actions_reject_exact_duplicates_in_literals_and_aliases() {
    for source in [
        "click('button Save')\ndone('ok')",
        "target='button Save'\nact=click\nact(target)\ndone('ok')",
    ] {
        let surface = Arc::new(MockSurface::new(vec![fixture()]));
        let out = Executor::new(surface.clone())
            .with_sdk(None)
            .run_python(source)
            .await;
        assert_eq!(out.status, Status::Deopt);
        assert!(out.reason.contains("ambiguous"), "{}", out.reason);
        assert!(
            out.reason.contains("e2") && out.reason.contains("e3"),
            "{}",
            out.reason
        );
        assert_eq!(surface.count("click"), 0);
    }
}

#[tokio::test]
async fn typed_detachment_recovers_before_one_dispatch() {
    let surface = Arc::new(MockSurface::new(vec![fixture()]));
    let calls = Arc::new(AtomicUsize::new(0));
    let prepare_surface = surface.clone();
    let attempts = calls.clone();
    let mut exec = Executor::new(surface.clone())
        .with_sdk(None)
        .with_prepare_target(Arc::new(move |id, _| {
            let first = attempts.fetch_add(1, Ordering::SeqCst) == 0;
            if first {
                assert_eq!(id, 1);
                prepare_surface.trees.lock().unwrap()[0].root.children[0].r#ref = 101;
            } else {
                assert_eq!(id, 101);
            }
            Box::pin(async move {
                if first {
                    Err(webjit_program::PreparationError::Detached)
                } else {
                    Ok(())
                }
            })
        }));
    let out = exec
        .run_python("click('button Save draft')\ndone('ok')")
        .await;
    assert_eq!(out.status, Status::Done, "{}", out.reason);
    assert_eq!(calls.load(Ordering::SeqCst), 2);
    assert_eq!(surface.count("click"), 1);
    assert!(surface.calls().contains(&"click 101".into()));
    assert!(exec
        .action_outcomes
        .iter()
        .any(|a| a["kind"] == "click" && a["repaired"].is_string()));
}

#[tokio::test]
async fn failed_preparation_reports_no_effect_without_dispatch_or_retry() {
    let surface = Arc::new(MockSurface::new(vec![fixture()]));
    let calls = Arc::new(AtomicUsize::new(0));
    let attempts = calls.clone();
    let mut exec = Executor::new(surface.clone())
        .with_sdk(None)
        .with_prepare_target(Arc::new(move |_, _| {
            attempts.fetch_add(1, Ordering::SeqCst);
            Box::pin(async {
                Err(webjit_program::PreparationError::Failed(
                    SurfaceError::Action("target is not visible; inspect it".into()),
                ))
            })
        }));
    let out = exec
        .run_python("r=click('button Save draft')\nassert r['outcome']=='no_effect'\ndone('bad')")
        .await;
    assert_eq!(out.status, Status::Deopt);
    assert_eq!(calls.load(Ordering::SeqCst), 1);
    assert_eq!(surface.count("click"), 0);
    assert_eq!(
        out.failure.unwrap().phase,
        webjit_program::DispatchPhase::BeforeDispatch
    );
    let report = exec
        .action_outcomes
        .iter()
        .find(|a| a["kind"] == "click")
        .unwrap();
    assert_eq!(report["outcome"], "no_effect");
    assert_eq!(report["effect"]["dom_mutated"], false);
}

#[tokio::test]
async fn detached_target_with_two_replacements_never_dispatches() {
    let surface = Arc::new(MockSurface::new(vec![fixture()]));
    let prepare_surface = surface.clone();
    let mut exec = Executor::new(surface.clone())
        .with_sdk(None)
        .with_prepare_target(Arc::new(move |_, _| {
            let mut trees = prepare_surface.trees.lock().unwrap();
            trees[0].root.children = vec![
                node(101, "button", "Save draft"),
                node(102, "button", "Save draft"),
            ];
            Box::pin(async { Err(webjit_program::PreparationError::Detached) })
        }));
    let out = exec
        .run_python("click('button Save draft')\ndone('bad')")
        .await;
    assert_eq!(out.status, Status::Deopt);
    assert!(out.reason.contains("ambiguous"), "{}", out.reason);
    assert!(
        out.reason.contains("e101") && out.reason.contains("e102"),
        "{}",
        out.reason
    );
    assert_eq!(surface.count("click"), 0);
    assert_eq!(
        out.failure.unwrap().phase,
        webjit_program::DispatchPhase::BeforeDispatch
    );
}

#[tokio::test]
async fn keyboard_actions_do_not_run_pointer_actionability_checks() {
    let mut tree = fixture();
    tree.root.states.push("focused".into());
    let surface = Arc::new(MockSurface::new(vec![tree]));
    let calls = Arc::new(AtomicUsize::new(0));
    let checks = calls.clone();
    let mut exec = Executor::new(surface.clone())
        .with_sdk(None)
        .with_prepare_target(Arc::new(move |_, _| {
            checks.fetch_add(1, Ordering::SeqCst);
            Box::pin(async {
                Err(webjit_program::PreparationError::Failed(
                    SurfaceError::Action("pointer checks must not run for keys".into()),
                ))
            })
        }));
    let out = exec.run_python("press('Enter')\ndone('ok')").await;
    assert_eq!(out.status, Status::Done, "{}", out.reason);
    assert_eq!(calls.load(Ordering::SeqCst), 0);
    assert_eq!(surface.count("key"), 1);
}

#[tokio::test]
async fn host_read_and_find_values_propagate_computed_leaf_grounding() {
    for source in [
        "text=read('heading')\ndone({'derived': text[:5] + '-suffix'})",
        "refs=find('Save draft')\ndone({'derived': f'https://example.com/ref/{refs[0]}'})",
    ] {
        let mut exec = Executor::new(Arc::new(MockSurface::new(vec![fixture()]))).with_sdk(None);
        let result = exec.run_python(source).await;
        assert_eq!(result.status, Status::Done, "{}", result.reason);
        assert!(
            exec.unverified.is_empty(),
            "{source}: {:?}",
            exec.unverified
        );
        assert!(exec.proof_summary().is_some());
    }
}

#[tokio::test]
async fn scoped_read_keeps_document_index_and_next_action_sees_other_regions() {
    let mut tree = fixture();
    let mut second = node(10, "article", "Second invoice");
    second.children.push(node(11, "heading", "Total: 84"));
    tree.root.children.push(second);
    let surface = Arc::new(MockSurface::new(vec![tree.clone()]));
    let read: webjit_program::ReadTree = Arc::new(move |target| {
        let tree = tree.clone();
        Box::pin(async move {
            let root = webjit_core::resolve(&tree, &target.unwrap())?.clone();
            Ok(Tree { root, ..tree })
        })
    });
    let mut exec = Executor::new(surface.clone()).with_read_tree(read);
    let result = exec
        .run_python("assert '84' in read('article @2')\nclick('button Save draft')\ndone('84')")
        .await;
    assert_eq!(result.status, Status::Done, "{result:?}");
    assert!(
        surface.calls().iter().any(|c| c == "click 1"),
        "{:?}",
        surface.calls()
    );
}

/// A tags page shaped like GitHub's: headings whose text is the value, dates in
/// nested list items. `base` renumbers every ref, as a fresh document does.
fn tags_page(date: &str, first_tag: &str, base: Ref) -> Tree {
    let n = |r: Ref, role: &str, name: &str, children: Vec<Node>| Node {
        children,
        ..node(base + r, role, name)
    };
    Tree {
        url: "https://tags.test/tags".into(),
        root: n(
            1,
            "document",
            "Tags",
            vec![
                n(
                    2,
                    "navigation",
                    "Repository",
                    vec![n(3, "link", "Code", vec![])],
                ),
                n(
                    10,
                    "region",
                    "Tags results",
                    vec![
                        n(11, "heading", first_tag, vec![]),
                        n(
                            12,
                            "list",
                            "",
                            vec![n(13, "listitem", "", vec![n(14, "generic", date, vec![])])],
                        ),
                        n(15, "heading", "1.99.0", vec![]),
                        n(
                            16,
                            "list",
                            "",
                            vec![n(
                                17,
                                "listitem",
                                "",
                                vec![n(18, "generic", "Oct 1, 2026", vec![])],
                            )],
                        ),
                    ],
                ),
            ],
        ),
        ..Default::default()
    }
}

const TAGS_PROGRAM: &str = "navigate('https://tags.test/tags')\nrows=[]\nfor n in ['e11','e15']:\n    rows.append(read(n))\ndates=[read('e14'),read('e18')]\ndone([{'tag':t.strip(),'date':d.strip()} for t,d in zip(rows,dates)])";

#[tokio::test]
async fn stored_programs_replace_refs_with_structural_selectors_that_survive_renumbering() {
    let mut exec = Executor::new(Arc::new(MockSurface::new(vec![tags_page(
        "Oct 15, 2026",
        "1.99.1",
        0,
    )])))
    .with_sdk(None);
    let out = exec.run_python(TAGS_PROGRAM).await;
    assert_eq!(out.status, Status::Done, "{}", out.reason);
    assert!(out.answer.contains("1.99.1") && out.answer.contains("Oct 15, 2026"));
    let stored = exec.canonical_python(TAGS_PROGRAM);
    let raw_ref = regex::Regex::new(r#"['"]e\d+['"]"#).unwrap();
    assert!(!raw_ref.is_match(&stored), "{stored}");
    assert!(
        stored.contains(r#"region \"Tags results\" > heading:nth-of-type(1)"#),
        "{stored}"
    );
    assert!(
        stored.contains(
            r#"region \"Tags results\" > list:nth-of-type(2) > listitem:nth-of-type(1) > generic:nth-of-type(1)"#
        ),
        "{stored}"
    );
    assert_eq!(exec.replay_block(&stored), None);
    let reads = exec.recorded_reads();
    assert_eq!(reads.len(), 4, "{reads:?}");
    assert!(reads
        .iter()
        .any(|(_, recorded, excerpt)| recorded == "e11" && excerpt == "1.99.1"));

    // The same document, renumbered and with a newer release: the stored form
    // reads the live values, never the recorded ones.
    let live = Arc::new(MockSurface::new(vec![tags_page(
        "Nov 1, 2026",
        "1.99.2",
        500,
    )]));
    let out = Executor::new(live)
        .with_sdk(None)
        .with_recorded_reads(&reads)
        .run_python(&stored)
        .await;
    assert_eq!(out.status, Status::Done, "{}", out.reason);
    assert_eq!(
        out.answer,
        r#"[{"tag":"1.99.2","date":"Nov 1, 2026"},{"tag":"1.99.0","date":"Oct 1, 2026"}]"#
    );
}

#[tokio::test]
async fn replay_deopts_when_a_recorded_target_reads_empty() {
    let mut exec = Executor::new(Arc::new(MockSurface::new(vec![tags_page(
        "Oct 15, 2026",
        "1.99.1",
        0,
    )])))
    .with_sdk(None);
    assert_eq!(exec.run_python(TAGS_PROGRAM).await.status, Status::Done);
    let stored = exec.canonical_python(TAGS_PROGRAM);
    let reads = exec.recorded_reads();
    let drifted = Arc::new(MockSurface::new(vec![tags_page("Oct 15, 2026", "", 900)]));
    let mut replay = Executor::new(drifted)
        .with_sdk(None)
        .with_recorded_reads(&reads);
    let out = replay.run_python(&stored).await;
    assert_eq!(out.status, Status::Deopt, "{}", out.answer);
    assert!(
        out.reason
            .contains("target drifted: e11 recorded '1.99.1', live ''"),
        "{}",
        out.reason
    );
    let drift = replay
        .evidence_log
        .iter()
        .find(|o| o["completeness"]["reason"] == "target_drift")
        .expect("drift observation");
    assert_eq!(drift["completeness"]["complete"], false);
    // Without a recording the empty read is still not a grounded answer.
    let out = Executor::new(Arc::new(MockSurface::new(vec![tags_page(
        "Oct 15, 2026",
        "",
        900,
    )])))
    .with_sdk(None)
    .run_python("done({'tag': read('e911'), 'date': read('e914')})")
    .await;
    assert_eq!(out.status, Status::Done, "{}", out.reason);
    assert!(out.answer.contains(r#""tag":"""#), "{}", out.answer);
    let mut check = Executor::new(Arc::new(MockSurface::new(vec![tags_page(
        "Oct 15, 2026",
        "",
        900,
    )])))
    .with_sdk(None);
    check
        .run_python("done({'tag': read('e911'), 'date': read('e914')})")
        .await;
    assert_eq!(check.unverified, ["empty value"]);
    assert!(check.proof_summary().is_none());
}

#[tokio::test]
async fn stored_reads_are_never_re_found_by_their_recorded_value() {
    let source = "navigate('https://tags.test/tags')\ndone(read('e14'))";
    let mut exec = Executor::new(Arc::new(MockSurface::new(vec![tags_page(
        "Oct 15, 2026",
        "1.99.1",
        0,
    )])))
    .with_sdk(None);
    assert_eq!(exec.run_python(source).await.answer, "Oct 15, 2026");
    let stored = exec.canonical_python(source);
    assert!(
        !stored.contains("Oct 15") && !stored.contains("e14"),
        "{stored}"
    );
    let out = Executor::new(Arc::new(MockSurface::new(vec![tags_page(
        "Nov 1, 2026",
        "1.99.1",
        200,
    )])))
    .with_sdk(None)
    .with_recorded_reads(&exec.recorded_reads())
    .run_python(&stored)
    .await;
    assert_eq!(out.status, Status::Done, "{}", out.reason);
    assert_eq!(out.answer, "Nov 1, 2026");
}

#[tokio::test]
async fn refs_without_a_structural_selector_block_replay_with_a_reason() {
    let tree = tags_page("Oct 15, 2026", "1.99.1", 0);
    let mut exec = Executor::new(Arc::new(MockSurface::new(vec![tree]))).with_sdk(None);
    let source = "x = 1\nif x > 5:\n    click('e3')\ndone(read('e11'))";
    assert_eq!(exec.run_python(source).await.status, Status::Done);
    let stored = exec.canonical_python(source);
    assert!(stored.contains("click('e3')"), "{stored}");
    let reason = exec.replay_block(&stored).expect("blocked");
    assert!(
        reason.contains("e3") && reason.contains("never resolved"),
        "{reason}"
    );
    // The root is addressed by role alone: its name is the page title.
    let source = "done(read('e1'))";
    let mut exec = Executor::new(Arc::new(MockSurface::new(vec![tags_page(
        "Oct 15, 2026",
        "1.99.1",
        0,
    )])))
    .with_sdk(None);
    assert_eq!(exec.run_python(source).await.status, Status::Done);
    assert_eq!(exec.canonical_python(source), "done(read(\"document @1\"))");
    assert_eq!(exec.replay_block(source), None);
}
