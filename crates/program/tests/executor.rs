use async_trait::async_trait;
use webjit_core::{Node, Ref, Surface, SurfaceError, Tabs, Tree};
use webjit_program::{parallel_groups, parse, Executor, Outcome, Status};
use std::{
    collections::{HashMap, VecDeque},
    sync::{
        atomic::{AtomicUsize, Ordering},
        Arc, Mutex,
    },
    time::Duration,
};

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
struct MockSurface {
    no_effect: bool,
    trees: Mutex<VecDeque<Tree>>,
    url: Mutex<String>,
    calls: Mutex<Vec<String>>,
    failure: Mutex<Option<&'static str>>,
    click_url: Mutex<Option<String>>,
    no_box: bool,
    delay: Duration,
    active: Arc<AtomicUsize>,
    peak: Arc<AtomicUsize>,
}
impl MockSurface {
    fn new(trees: Vec<Tree>) -> Self {
        Self {
            no_effect: false,
            url: Mutex::new(trees[0].url.clone()),
            trees: Mutex::new(trees.into()),
            calls: Mutex::new(vec![]),
            failure: Mutex::new(None),
            click_url: Mutex::new(None),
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
        if query == "#omitted" { Ok(vec![999]) } else { Ok(vec![]) }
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
        if self.no_box {
            return Err(SurfaceError::Action(format!(
                "e{r} has no box (not rendered?)"
            )));
        }
        self.record(format!("click {r}"))?;
        if let Some(url) = self.click_url.lock().unwrap().clone() {
            *self.url.lock().unwrap() = url;
        }
        Ok(webjit_core::Effect {
            dom_mutated: !self.no_effect,
            ..Default::default()
        })
    }
    async fn fill(
        &self,
        r: Ref,
        text: &str,
        submit: bool,
    ) -> Result<webjit_core::Effect, SurfaceError> {
        self.record(format!("fill {r} {text} {submit}"))
            .map(|_| webjit_core::Effect {
                value_changed: true,
                ..Default::default()
            })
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
        Ok(false) // A timeout is deliberately nonfatal.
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
    async fn js(&self, _expr: &str) -> Result<serde_json::Value, SurfaceError> {
        Ok(serde_json::json!({"items":[{"name":"Observed","url":"https://example.com/detail"}]}))
    }
    async fn url(&self) -> Result<String, SurfaceError> {
        self.record("url".into())?;
        Ok(self.url.lock().unwrap().clone())
    }
}
async fn execute(source: &str) -> (Outcome, Arc<MockSurface>) {
    let s = Arc::new(MockSurface::new(vec![fixture()]));
    let o = Executor::new(s.clone())
        .with_expect_wait(std::time::Duration::ZERO)
        .run(&parse(source).unwrap(), HashMap::new())
        .await;
    (o, s)
}
#[tokio::test]
async fn guards_and_actions_include_candidate_names() {
    for (program, hint) in [
        (
            "expect button \"Missing\"",
            "button on page: \"Save draft\", \"Save\"",
        ),
        (
            "click button \"Missing\"",
            "button on page: \"Save draft\", \"Save\"",
        ),
        (
            "fill textbox \"Search\" = \"query\"",
            "textbox on page: \"Email\"",
        ),
    ] {
        let (outcome, _) = execute(program).await;
        assert_eq!(outcome.status, Status::Deopt);
        assert!(outcome.reason.contains(hint), "{}", outcome.reason);
    }
}

#[tokio::test]
async fn batches_fills_and_click_refreshes_refs() {
    let mut updated = fixture();
    updated.root.children[1].r#ref = 20;
    let s = Arc::new(MockSurface::new(vec![fixture(), updated]));
    let o = Executor::new(s.clone()).with_expect_wait(std::time::Duration::ZERO).run(&parse("fill textbox \"Email\" = \"first\"\nfill textbox \"Email\" = \"second\"\nclick button \"Save\"\nclick button \"Save\"\nreturn saved").unwrap(), HashMap::new()).await;
    assert_eq!(o.status, Status::Done);
    assert_eq!(
        s.calls(),
        [
            "tree",
            "fill 5 first false",
            "fill 5 second false",
            "click 2",
            "settle",
            "url",
            "tree",
            "click 20",
            "settle",
            "url"
        ]
    );
    assert_eq!(o.observations, 2);
}
#[tokio::test]
async fn submit_ends_batch_and_all_action_forms() {
    let (o,s)=execute("fill textbox \"Email\" = \"new\" submit\nselect combobox \"Country\" = \"US\"\nkey Enter\nscroll -200\nclick button \"Save\"\nreturn done").await;
    assert_eq!(o.status, Status::Done);
    assert_eq!(
        s.calls(),
        [
            "tree",
            "fill 5 new true",
            "settle",
            "tree",
            "select 9 US",
            "key Enter",
            "scroll -200",
            "click 2",
            "settle",
            "url"
        ]
    );
}
#[tokio::test]
async fn navigate_settles_and_checks_live_url() {
    let (o, s) =
        execute("navigate https://example.com/secure/home\nexpect url **/secure/*\nreturn arrived")
            .await;
    assert_eq!(o.answer, "arrived");
    assert_eq!(o.observations, 1);
    assert_eq!(
        s.calls(),
        [
            "url",
            "navigate https://example.com/secure/home",
            "settle",
            "tree",
            "url"
        ]
    );
}
macro_rules! guards { ($($name:ident: $src:expr, $pass:expr, $reason:expr;)*) => { $(#[tokio::test] async fn $name() {
    let (o,s)=execute(concat!($src,"\nreturn accepted")).await;
    assert_eq!(o.status,if $pass {Status::Done} else {Status::Deopt});
    assert_eq!(s.count("settle"),0);
    if $pass {assert_eq!(o.answer,"accepted");} else {assert_eq!(o.step,0); assert!(o.reason.starts_with("AssertionError: expect failed:")); assert!(o.reason.contains($reason),"{}",o.reason); assert_eq!(o.brief,fixture().render());}
})* }; }
guards! {
    url_pass: "expect url **/dashboard*",true,"";
    url_fail: "expect url **/login",false,"does not match '**/login'";
    text_pass: "expect text \"TOTAL: 42\"",true,"";
    text_fail: "expect text \"Unknown\"",false,"text 'Unknown' absent";
    absent_pass: "expect !text \"Unknown\"",true,"";
    absent_fail: "expect !text \"paid\"",false,"text 'paid' present";
    target_pass: "expect button \"Save\"",true,"";
    target_fail: "expect button \"Missing\"",false,"target button 'Missing' absent";
    missing_target_absent: "expect !button \"Missing\"",true,"";
    present_target_absent: "expect !button \"Save\"",false,"target button 'Save' present";
    url_single_star_crosses_slash: "expect url */dashboard*",true,"";
    url_absent_ignored_like_python: "expect !url **/dashboard*",true,"";
    normalized_text: "expect text \" total:   42 \"",true,"";
}
#[tokio::test]
async fn read_lines_and_substitution() {
    let (o, _) = execute(
        "read lines invoice = article \"Invoice\"\nreturn Result:\n{invoice}\nUnknown: {unknown}",
    )
    .await;
    let expected="article \"Invoice\"\nheading \"Total: 42\"\nlink \"Receipt\" = \"paid\" -> https://example.com/receipts/42";
    assert_eq!(o.status, Status::Done);
    assert_eq!(o.vars["invoice"], expected);
    assert_eq!(
        o.answer,
        format!("Result:\n{expected}\nUnknown: {{unknown}}")
    );
}
#[tokio::test]
async fn read_all_tree_order() {
    let (o, _) = execute("read all buttons = button\nreturn {buttons}").await;
    assert_eq!(o.answer, "Save draft\nSave\nSave");
}
#[tokio::test]
async fn regex_first_group() {
    let (o, _) = execute(
        r"read total = /total: (\d+)/
return Total={total}",
    )
    .await;
    assert_eq!(o.answer, "Total=42");
}
#[tokio::test]
async fn regex_whole_match() {
    let (o, _) = execute(
        r"read total = /total: \d+/
return Total={total}",
    )
    .await;
    assert_eq!(o.answer, "Total=Total: 42");
}
#[tokio::test]
async fn regex_dot_all() {
    let mut t = fixture();
    t.root.children.push(node(10, "text", "First\nSecond"));
    let o = Executor::new(Arc::new(MockSurface::new(vec![t])))
        .with_expect_wait(std::time::Duration::ZERO)
        .run(
            &parse("read x = /first.second/\nreturn {x}").unwrap(),
            HashMap::new(),
        )
        .await;
    assert_eq!(o.answer, "First\nSecond");
}
macro_rules! lookup { ($($name:ident: $src:expr => $reason:expr;)*) => { $(#[tokio::test] async fn $name() {
    let(o,s)=execute(concat!("read total = /Total: (\\d+)/\n",$src,"\nreturn unreachable")).await;
    assert_eq!(o.status,Status::Deopt); assert_eq!(o.step,1); assert!(o.reason.starts_with("LookupError:")); assert!(o.reason.contains($reason),"{}",o.reason);
    assert_eq!(o.vars["total"],"42"); assert_eq!(o.brief,fixture().render()); assert_eq!(s.count("settle"),0);
})* }; }
lookup! {
    missing_click: "click button \"Missing\"" => "no element matches button";
    stale_ref: "click e404" => "ref e404 is no longer on the page";
    missing_pattern: "read missing = /does not exist/" => "pattern 'does not exist' not found in page text";
}
#[tokio::test]
async fn vars_and_counters_carried_across_runs() {
    let s = Arc::new(MockSurface::new(vec![fixture()]));
    let mut e = Executor::new(s.clone()).with_expect_wait(std::time::Duration::ZERO);
    let initial = HashMap::from([("existing".into(), "kept".into())]);
    let first = e
        .run(
            &parse(r"read total = /Total: (\d+)/").unwrap(),
            initial.clone(),
        )
        .await;
    assert_eq!(first.status, Status::Deopt);
    assert_eq!(first.step, 1);
    assert_eq!(first.reason, "program ended without return");
    assert_eq!(first.vars.len(), 2);
    assert_eq!(initial.len(), 1);
    let second = e
        .run(
            &parse("return {existing}: {total}").unwrap(),
            first.vars.clone(),
        )
        .await;
    assert_eq!(second.answer, "kept: 42");
    assert_eq!(second.vars, first.vars);
    assert_eq!(second.observations, first.observations);
    assert_eq!(second.env_ms, first.env_ms);
}
#[tokio::test]
async fn observations_cached_until_action() {
    let (o,s)=execute("expect text paid\nread lines a = article\nexpect button\nclick button\nread lines b = article\nreturn {a}").await;
    assert_eq!(o.status, Status::Done);
    assert_eq!(s.count("tree"), 2);
    assert_eq!(s.count("settle"), 1);
}
#[tokio::test]
async fn batch_resolved_before_any_action() {
    let (o, s) = execute("fill textbox = changed\nclick button Missing\nreturn done").await;
    assert_eq!(o.step, 0);
    assert_eq!(o.status, Status::Deopt);
    assert_eq!(s.count("fill"), 0);
}
#[tokio::test]
async fn action_error_deopts_with_brief() {
    let s = Arc::new(MockSurface::new(vec![fixture()]));
    *s.failure.lock().unwrap() = Some("click");
    let o = Executor::new(s.clone())
        .with_expect_wait(std::time::Duration::ZERO)
        .run(&parse("click button\nreturn done").unwrap(), HashMap::new())
        .await;
    assert_eq!(o.status, Status::Deopt);
    assert_eq!(o.reason, "RuntimeError: action failed: scripted failure");
    assert_eq!(o.step, 0);
    assert!(!o.brief.is_empty());
}
#[tokio::test]
async fn failed_brief_is_reported() {
    let s = Arc::new(MockSurface::new(vec![fixture()]));
    *s.failure.lock().unwrap() = Some("brief");
    let o = Executor::new(s)
        .with_expect_wait(std::time::Duration::ZERO)
        .run(&parse("click e404").unwrap(), HashMap::new())
        .await;
    assert!(o.brief.starts_with("(brief unavailable:"));
    assert!(o.reason.contains("LookupError"));
}
#[tokio::test]
async fn regex_error_deopts() {
    let (o, _) = execute("read x = /[/\nreturn done").await;
    assert_eq!(o.status, Status::Deopt);
    assert!(o.reason.starts_with("RegexError:"));
}
#[tokio::test]
async fn read_all_missing_is_empty() {
    let (o, _) = execute("read all x = heading Missing\nreturn [{x}]").await;
    assert_eq!(o.answer, "[]");
}
#[tokio::test]
async fn read_all_cap() {
    let mut t = fixture();
    t.root.children = (1..=510)
        .map(|r| node(r, "button", &r.to_string()))
        .collect();
    let o = Executor::new(Arc::new(MockSurface::new(vec![t])))
        .with_expect_wait(std::time::Duration::ZERO)
        .run(
            &parse("read all x = button @5\nreturn {x}").unwrap(),
            HashMap::new(),
        )
        .await;
    assert_eq!(o.answer.lines().count(), 500);
    assert_eq!(o.answer.lines().next(), Some("1"));
}
#[tokio::test]
async fn click_url_change_seen() {
    let s = Arc::new(MockSurface::new(vec![fixture()]));
    *s.click_url.lock().unwrap() = Some("https://example.com/next".into());
    let o = Executor::new(s)
        .with_expect_wait(std::time::Duration::ZERO)
        .run(
            &parse("click button\nexpect url **/next\nreturn done").unwrap(),
            HashMap::new(),
        )
        .await;
    assert_eq!(o.status, Status::Done);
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
macro_rules! groups { ($($name:ident: $src:expr => $expected:expr;)*) => { $(#[test] fn $name() { assert_eq!(parallel_groups(&parse($src).unwrap().steps),$expected); })* }; }
groups! {
    two_pure: "navigate a\nread lines a = button\nnavigate b\nexpect text paid\nreturn done" => vec![(0,vec![(0,2),(2,4)])];
    single_pure: "navigate a\nread lines a = button\nreturn done" => vec![];
    action_blocks: "navigate a\nclick button\nnavigate b\nread lines b = button\nreturn done" => vec![];
    unsafe_tail: "navigate a\nread lines a = button\nnavigate b\nread lines b = button\nclick button\nreturn done" => vec![];
    empty_segments: "navigate a\nnavigate b" => vec![(0,vec![(0,1),(1,2)])];
    group_after_action: "click button\nnavigate a\nread lines a = button\nnavigate b\nread lines b = button" => vec![(1,vec![(1,3),(3,5)])];
    two_groups: "navigate a\nnavigate b\nnavigate c\nclick button\nnavigate d\nnavigate e\nreturn done" => vec![(0,vec![(0,1),(1,2)]),(4,vec![(4,5),(5,6)])];
    disconnected: "navigate a\nreturn done\nnavigate b" => vec![];
}
#[tokio::test]
async fn parallel_execution_merges_reuses_and_limits() {
    let main = Arc::new(MockSurface::new(vec![fixture()]));
    let tabs = Arc::new(MockTabs::new());
    let mut e = Executor::new(main.clone())
        .with_expect_wait(std::time::Duration::ZERO)
        .with_tabs(tabs.clone(), 2);
    let p=parse("navigate a\nread a = /Total: (\\d+)/\nnavigate b\nread lines b = article\nnavigate c\nread lines c = button\nreturn {a}:{b}:{c}").unwrap();
    let o = e
        .run(&p, HashMap::from([("existing".into(), "kept".into())]))
        .await;
    assert_eq!(o.status, Status::Done);
    assert_eq!(o.parallel_segments, 3);
    assert_eq!(o.observations, 3);
    assert_eq!(o.vars.len(), 4);
    assert_eq!(o.vars["a"], "42");
    assert!(o.answer.starts_with("42:article"));
    assert_eq!(tabs.opened.load(Ordering::SeqCst), 2);
    assert_eq!(tabs.peak.load(Ordering::SeqCst), 2);
    assert!(main.calls().is_empty());
    let o2 = e.run(&p, HashMap::new()).await;
    assert_eq!(o2.parallel_segments, 6);
    assert_eq!(tabs.opened.load(Ordering::SeqCst), 2);
}
#[tokio::test]
async fn parallel_failure_absolute_step_and_atomic_merge() {
    let tabs = Arc::new(MockTabs::new());
    let mut e = Executor::new(Arc::new(MockSurface::new(vec![fixture()])))
        .with_expect_wait(std::time::Duration::ZERO)
        .with_tabs(tabs, 2);
    let p=parse("read existing = button\nnavigate a\nread lines a = button\nnavigate b\nexpect text missing\nreturn done").unwrap();
    let o = e.run(&p, HashMap::new()).await;
    assert_eq!(o.status, Status::Deopt);
    assert_eq!(o.step, 1);
    assert!(o
        .reason
        .starts_with("RuntimeError: parallel segment at step 4 failed: AssertionError:"));
    assert_eq!(o.vars.len(), 1);
    assert!(o.vars.contains_key("existing"));
    assert_eq!(o.parallel_segments, 2);
    // One extra observation: the failing segment looked for a dialog to dismiss.
    assert_eq!(o.observations, 6);
}
#[tokio::test]
async fn parallel_duplicate_variable_last_segment_wins() {
    let mut e = Executor::new(Arc::new(MockSurface::new(vec![fixture()])))
        .with_expect_wait(std::time::Duration::ZERO)
        .with_tabs(Arc::new(MockTabs::new()), 2);
    let o = e
        .run(
            &parse(
                "navigate a\nread lines x = button\nnavigate b\nread lines x = article\nreturn {x}",
            )
            .unwrap(),
            HashMap::new(),
        )
        .await;
    assert!(o.answer.starts_with("article"));
}
#[tokio::test]
async fn no_tabs_executes_sequentially() {
    let (o, s) = execute(
        "navigate a\nread lines a = button\nnavigate b\nread lines b = article\nreturn {a}",
    )
    .await;
    assert_eq!(o.status, Status::Done);
    assert_eq!(o.parallel_segments, 0);
    assert_eq!(s.count("navigate"), 2);
}
#[tokio::test]
async fn zero_parallel_limit_is_one() {
    let tabs = Arc::new(MockTabs::new());
    let mut e = Executor::new(Arc::new(MockSurface::new(vec![fixture()])))
        .with_expect_wait(std::time::Duration::ZERO)
        .with_tabs(tabs.clone(), 0);
    let o = e
        .run(
            &parse("navigate a\nnavigate b\nreturn done").unwrap(),
            HashMap::new(),
        )
        .await;
    assert_eq!(o.status, Status::Done);
    assert_eq!(tabs.opened.load(Ordering::SeqCst), 1);
    assert_eq!(tabs.peak.load(Ordering::SeqCst), 1);
}
#[tokio::test]
async fn open_error_deopts() {
    let mut tabs = MockTabs::new();
    tabs.fail_open = true;
    let mut e = Executor::new(Arc::new(MockSurface::new(vec![fixture()])))
        .with_expect_wait(std::time::Duration::ZERO)
        .with_tabs(Arc::new(tabs), 2);
    let o = e
        .run(
            &parse("navigate a\nnavigate b\nreturn done").unwrap(),
            HashMap::new(),
        )
        .await;
    assert_eq!(o.status, Status::Deopt);
    assert_eq!(o.step, 0);
    assert!(o.reason.contains("open failed"));
}

macro_rules! resolution { ($($name:ident: $target:expr => $r:expr;)*) => { $(#[tokio::test] async fn $name() {
    let(o,s)=execute(concat!("click ",$target,"\nreturn done")).await;
    assert_eq!(o.status,Status::Done); assert!(s.calls().contains(&format!("click {}",$r)));
})* }; }
resolution! {
    resolve_exact_before_substring: "button \"Save\"" => 2;
    resolve_case_and_whitespace: "BUTTON \"  SAVE  \"" => 2;
    resolve_substring: "button \"DRAFT\"" => 1;
    resolve_reverse_substring: "button \"Please Save draft now\"" => 1;
    resolve_role: "textbox" => 5;
    resolve_name: "\"Receipt\"" => 8;
    resolve_named_index: "button \"Save\" @2" => 3;
    resolve_role_index: "button @3" => 3;
    resolve_ref_priority: "e4 button \"missing\" @99" => 4;
}
#[tokio::test]
async fn core_stale_ref_does_not_fall_back() {
    let (o, s) = execute("click e404 textbox \"Email\"\nreturn done").await;
    assert_eq!(o.status, Status::Deopt);
    assert!(o.reason.contains("ref e404"));
    assert_eq!(s.count("click"), 0);
}
#[tokio::test]
async fn resolve_out_of_range_deopts() {
    let (o, _) = execute("click button \"Save\" @3\nreturn done").await;
    assert_eq!(o.status, Status::Deopt);
    assert!(o.reason.contains("only 2 matches for button"));
}
#[tokio::test]
async fn missing_name_deopts() {
    let (o, _) = execute("click \"Missing\"\nreturn done").await;
    assert_eq!(o.status, Status::Deopt);
    assert!(o.reason.starts_with("LookupError: no element matches any"));
}
#[tokio::test]
async fn tree_error_deopts() {
    let s = Arc::new(MockSurface::new(vec![fixture()]));
    *s.failure.lock().unwrap() = Some("tree");
    let o = Executor::new(s)
        .with_expect_wait(std::time::Duration::ZERO)
        .run(
            &parse("expect button\nreturn done").unwrap(),
            HashMap::new(),
        )
        .await;
    assert_eq!(o.status, Status::Deopt);
    assert!(o.reason.contains("scripted failure"));
    assert_eq!(o.observations, 1);
}
#[tokio::test]
async fn settle_error_deopts() {
    let s = Arc::new(MockSurface::new(vec![fixture()]));
    *s.failure.lock().unwrap() = Some("settle");
    let o = Executor::new(s)
        .with_expect_wait(std::time::Duration::ZERO)
        .run(&parse("navigate a\nreturn done").unwrap(), HashMap::new())
        .await;
    assert_eq!(o.status, Status::Deopt);
    assert_eq!(o.step, 0);
    assert!(o.reason.contains("scripted failure"));
}
#[tokio::test]
async fn executor_future_is_send() {
    let o = tokio::spawn(async {
        Executor::new(Arc::new(MockSurface::new(vec![fixture()])))
            .with_expect_wait(std::time::Duration::ZERO)
            .run(&parse("return done").unwrap(), HashMap::new())
            .await
    })
    .await
    .unwrap();
    assert_eq!(o.status, Status::Done);
}

#[tokio::test]
async fn stream_executes_before_later_lines_and_batches() {
    let s = Arc::new(MockSurface::new(vec![fixture()]));
    let observed = s.clone();
    let (tx, rx) = tokio::sync::mpsc::channel(8);
    let task = tokio::spawn(async move { Executor::new(s).run_stream(rx, HashMap::new()).await });
    tx.send("navigate https://example.com".into())
        .await
        .unwrap();
    tokio::time::sleep(Duration::from_millis(30)).await;
    assert_eq!(observed.count("navigate"), 1);
    tx.send("fill textbox = first".into()).await.unwrap();
    tx.send("key Tab".into()).await.unwrap();
    tokio::time::sleep(Duration::from_millis(20)).await;
    assert_eq!(observed.count("fill"), 0);
    tx.send("click button Save".into()).await.unwrap();
    tokio::time::sleep(Duration::from_millis(30)).await;
    assert_eq!(observed.count("fill"), 1);
    assert_eq!(observed.count("click"), 1);
    assert_eq!(observed.count("settle"), 2);
    tx.send("return yes".into()).await.unwrap();
    tx.send("# answer, not comment".into()).await.unwrap();
    tx.send("".into()).await.unwrap();
    tx.send("next".into()).await.unwrap();
    drop(tx);
    let o = task.await.unwrap();
    assert_eq!(o.status, Status::Done);
    assert_eq!(o.answer, "yes\n# answer, not comment\n\nnext");
}

#[tokio::test]
async fn stream_parallel_starts_on_next_navigate() {
    let tabs = Arc::new(MockTabs::new());
    let observed = tabs.clone();
    let (tx, rx) = tokio::sync::mpsc::channel(8);
    let task = tokio::spawn(async move {
        Executor::new(Arc::new(MockSurface::new(vec![fixture()])))
            .with_tabs(tabs, 2)
            .run_stream(rx, HashMap::new())
            .await
    });
    for line in ["navigate a", "read x = /Total: (\\d+)/", "navigate b"] {
        tx.send(line.into()).await.unwrap();
    }
    tokio::time::sleep(Duration::from_millis(60)).await;
    assert_eq!(observed.opened.load(Ordering::SeqCst), 1);
    assert_eq!(observed.surfaces.lock().unwrap()[0].count("navigate"), 1);
    tx.send("read x = button".into()).await.unwrap();
    tx.send("return {x}".into()).await.unwrap();
    drop(tx);
    let o = task.await.unwrap();
    assert_eq!(o.status, Status::Done);
    assert_eq!(o.parallel_segments, 1);
    assert_eq!(o.answer, "Save draft"); // later main-tab read wins
}

#[tokio::test]
async fn stream_parse_error_has_absolute_step_and_brief() {
    let (tx, rx) = tokio::sync::mpsc::channel(8);
    for line in ["# comment", "read x = button", "scroll bad"] {
        tx.send(line.into()).await.unwrap();
    }
    drop(tx);
    let o = Executor::new(Arc::new(MockSurface::new(vec![fixture()])))
        .run_stream(rx, HashMap::new())
        .await;
    assert_eq!(o.status, Status::Deopt);
    assert_eq!(o.step, 1);
    assert!(o.reason.starts_with("ParseError: invalid scroll amount"));
    assert_eq!(o.vars["x"], "Save draft");
    assert_eq!(o.brief, fixture().render());
}

#[tokio::test]
async fn stream_close_flushes_actions_and_preserves_atomic_lookup() {
    for (src, fills) in [
        ("fill textbox = value", 1),
        ("fill textbox = value\nclick e404", 0),
    ] {
        let (tx, rx) = tokio::sync::mpsc::channel(8);
        for line in src.lines() {
            tx.send(line.into()).await.unwrap();
        }
        drop(tx);
        let s = Arc::new(MockSurface::new(vec![fixture()]));
        let o = Executor::new(s.clone())
            .run_stream(rx, HashMap::new())
            .await;
        assert_eq!(o.status, Status::Deopt);
        assert_eq!(s.count("fill"), fills);
    }
}

#[tokio::test]
async fn stream_parallel_error_reports_absolute_step_and_awaits_cleanup() {
    let tabs = Arc::new(MockTabs::new());
    let observed = tabs.clone();
    let (tx, rx) = tokio::sync::mpsc::channel(16);
    for line in [
        "read initial = button",
        "navigate a",
        "expect text missing",
        "navigate b",
        "read b = button",
        "return done",
    ] {
        tx.send(line.into()).await.unwrap();
    }
    drop(tx);
    let o = Executor::new(Arc::new(MockSurface::new(vec![fixture()])))
        .with_expect_wait(Duration::ZERO)
        .with_tabs(tabs, 2)
        .run_stream(rx, HashMap::new())
        .await;
    assert_eq!(o.step, 2);
    assert!(o
        .reason
        .starts_with("RuntimeError: parallel segment at step 2 failed: AssertionError:"));
    assert_eq!(o.vars.len(), 1);
    assert_eq!(observed.active.load(Ordering::SeqCst), 0);
    assert!(!o.brief.is_empty());
}

#[tokio::test]
async fn stream_parallel_limits_reuses_and_merges_in_order() {
    let tabs = Arc::new(MockTabs::new());
    let mut e =
        Executor::new(Arc::new(MockSurface::new(vec![fixture()]))).with_tabs(tabs.clone(), 2);
    for _ in 0..2 {
        let (tx, rx) = tokio::sync::mpsc::channel(16);
        for line in [
            "navigate a",
            "read x = button",
            "navigate b",
            "read x = article",
            "navigate c",
            "navigate d",
            "return {x}",
        ] {
            tx.send(line.into()).await.unwrap();
        }
        drop(tx);
        let o = e.run_stream(rx, HashMap::new()).await;
        assert_eq!(o.status, Status::Done);
        assert!(o.answer.starts_with("Total: 42"));
    }
    assert_eq!(tabs.opened.load(Ordering::SeqCst), 2);
    assert_eq!(tabs.peak.load(Ordering::SeqCst), 2);
}

#[tokio::test]
async fn stream_expect_waits_and_read_uses_refreshed_tree() {
    let mut early = fixture();
    early.root.children.clear();
    let s = Arc::new(MockSurface::new(vec![early, fixture()]));
    let (tx, rx) = tokio::sync::mpsc::channel(8);
    for line in ["expect text paid", "read x = button", "return {x}"] {
        tx.send(line.into()).await.unwrap();
    }
    drop(tx);
    let o = Executor::new(s.clone())
        .with_expect_wait(Duration::from_secs(1))
        .run_stream(rx, HashMap::new())
        .await;
    assert_eq!(o.status, Status::Done);
    assert_eq!(o.answer, "Save draft");
    assert_eq!(s.count("settle"), 1);
}

#[tokio::test]
async fn stream_progress_uses_absolute_steps_without_synthetic_returns() {
    let progress = Arc::new(Mutex::new(Vec::new()));
    let captured = progress.clone();
    let (tx, rx) = tokio::sync::mpsc::channel(8);
    for line in [
        "navigate a",
        "read x = button",
        "fill textbox = value",
        "click button",
        "return {x}",
    ] {
        tx.send(line.into()).await.unwrap();
    }
    drop(tx);
    let o = Executor::new(Arc::new(MockSurface::new(vec![fixture()])))
        .with_progress(move |i, s| captured.lock().unwrap().push((i, s.op())))
        .run_stream(rx, HashMap::new())
        .await;
    assert_eq!(o.status, Status::Done);
    assert_eq!(
        *progress.lock().unwrap(),
        [
            (0, "navigate"),
            (1, "read"),
            (2, "fill"),
            (3, "click"),
            (4, "return")
        ]
    );
}

#[tokio::test]
async fn stream_earlier_parallel_failure_wins_over_later_parse_error() {
    let (tx, rx) = tokio::sync::mpsc::channel(8);
    for line in ["navigate a", "expect text missing", "navigate b", "invalid"] {
        tx.send(line.into()).await.unwrap();
    }
    drop(tx);
    let o = Executor::new(Arc::new(MockSurface::new(vec![fixture()])))
        .with_expect_wait(Duration::ZERO)
        .with_tabs(Arc::new(MockTabs::new()), 2)
        .run_stream(rx, HashMap::new())
        .await;
    assert_eq!(o.status, Status::Deopt);
    assert_eq!(o.step, 1);
    assert!(o
        .reason
        .starts_with("RuntimeError: parallel segment at step 1 failed:"));
}

#[tokio::test]
async fn strict_click_effects_are_recorded_and_configurable() {
    for strict in [true, false] {
        let mut surface = MockSurface::new(vec![fixture()]);
        surface.no_effect = true;
        let result = Executor::new(Arc::new(surface))
            .with_strict_effects(strict)
            .run(
                &parse("fill textbox \"Email\" = \"hello\"\nclick button \"Save\"\nreturn done")
                    .unwrap(),
                HashMap::new(),
            )
            .await;
        assert_eq!(
            result.status,
            if strict { Status::Deopt } else { Status::Done }
        );
        assert_eq!(result.effects.len(), 2);
        assert_eq!(result.effects[1].step, 1);
        assert!(!result.effects[1].effect.any());
        if strict {
            assert_eq!(result.step, 1);
            assert!(result
                .reason
                .contains("click had no effect on button \"Save\""));
        }
    }
}

#[tokio::test]
async fn variable_targets_use_names_and_line_refs() {
    let (o, s) = execute("read next_button = link \"Save\"\nclick {next_button}\nread lines chosen = button \"Save\" @2\nclick {chosen}\nreturn clicked").await;
    assert_eq!(o.status, Status::Done, "{}", o.reason);
    assert!(s.calls().contains(&"click 2".into()));
    assert!(s.calls().contains(&"click 3".into()));
}

#[tokio::test]
async fn missing_target_variable_deopts_before_actions_even_when_absent_expected() {
    for src in [
        "click {missing}",
        "expect !{missing}",
        "read x = {missing}",
        "fill {missing} = value",
        "select {missing} = value",
    ] {
        let (o, s) = execute(src).await;
        assert_eq!(o.status, Status::Deopt);
        assert!(
            o.reason
                .contains("variable {missing} is unset; read missing"),
            "{}",
            o.reason
        );
        assert_eq!(s.count("click"), 0);
    }
}

#[tokio::test]
async fn direct_link_reads_include_href_but_containers_do_not() {
    let (o, _) =
        execute("read url = link \"Receipt\"\nread article = article\nreturn {url}\n{article}")
            .await;
    assert_eq!(o.status, Status::Done);
    assert!(o
        .answer
        .starts_with("Receipt -> https://example.com/receipts/42\n"));
    assert!(!o.vars["article"].contains("https://"));
    let (o, _) = execute("read all urls = link\nreturn {urls}").await;
    assert!(o.answer.contains("Save -> https://example.com/save"));
}

#[tokio::test]
async fn native_select_clicks_rewrite_to_select_including_ref_targets() {
    let mut tree = fixture();
    let combo = tree.root.children.last_mut().unwrap();
    let mut placeholder = node(10, "option", "Please select an option");
    placeholder.states.push("selected".into());
    combo.children = vec![Node {
        children: vec![placeholder, node(11, "option", "Option 1")],
        ..node(12, "generic", "")
    }];
    let s = Arc::new(MockSurface::new(vec![tree]));
    let o = Executor::new(s.clone())
        .run(
            &parse("click combobox\nclick option \"Option 1\"\nclick e11\nreturn selected")
                .unwrap(),
            HashMap::new(),
        )
        .await;
    assert_eq!(o.status, Status::Done, "{}", o.reason);
    assert_eq!(s.count("click"), 0);
    assert_eq!(
        s.calls()
            .iter()
            .filter(|c| c.starts_with("select"))
            .cloned()
            .collect::<Vec<_>>(),
        [
            "select 9 Please select an option",
            "select 9 Option 1",
            "select 9 Option 1"
        ]
    );
}

#[tokio::test]
async fn custom_combobox_still_clicks() {
    let (o, s) = execute("click combobox\nreturn clicked").await;
    assert_eq!(o.status, Status::Done);
    assert!(s.calls().contains(&"click 9".into()));
}

#[tokio::test]
async fn unrenderable_option_explains_select_syntax() {
    let mut tree = fixture();
    tree.root.children.push(node(10, "option", "Option 1"));
    let mut surface = MockSurface::new(vec![tree]);
    surface.no_box = true;
    let o = Executor::new(Arc::new(surface))
        .run(&parse("click option\nreturn done").unwrap(), HashMap::new())
        .await;
    assert_eq!(o.status, Status::Deopt);
    assert!(
        o.reason.ends_with(
            "options of a native select are not clickable; use select <combobox> = \"<option>\""
        ),
        "{}",
        o.reason
    );
}

#[tokio::test]
async fn variable_targets_bind_in_guards_reads_fills_and_selects() {
    let src = "read label = /Email/\nexpect {label}\nfill {label} = new\nread field = {label}\nread menu = /Country/\nselect {menu} = US\nreturn {field}";
    let (o, s) = execute(src).await;
    assert_eq!(o.status, Status::Done, "{}", o.reason);
    assert!(s.calls().contains(&"fill 5 new false".into()));
    assert!(s.calls().contains(&"select 9 US".into()));
}

#[tokio::test]
async fn streamed_variable_target_keeps_line_ref_between_chunks() {
    let surface = Arc::new(MockSurface::new(vec![fixture()]));
    let (tx, rx) = tokio::sync::mpsc::channel(8);
    for line in [
        "read lines choice = button \"Save\" @2",
        "click {choice}",
        "return clicked",
    ] {
        tx.send(line.into()).await.unwrap();
    }
    drop(tx);
    let o = Executor::new(surface.clone())
        .run_stream(rx, HashMap::new())
        .await;
    assert_eq!(o.status, Status::Done, "{}", o.reason);
    assert!(surface.calls().contains(&"click 3".into()));
}

#[tokio::test]
async fn variable_target_dependencies_are_sequential_across_navigations() {
    let src = "navigate https://example.com/a\nread label = /Email/\nnavigate https://example.com/b\nread field = {label}\nreturn {field}";
    let program = parse(src).unwrap();
    assert!(parallel_groups(&program.steps).is_empty());
    let (o, _) = execute(src).await;
    assert_eq!(o.status, Status::Done, "{}", o.reason);
    let surface = Arc::new(MockSurface::new(vec![fixture()]));
    let tabs = Arc::new(MockTabs::new());
    let (tx, rx) = tokio::sync::mpsc::channel(16);
    for line in src.lines() {
        tx.send(line.into()).await.unwrap();
    }
    drop(tx);
    let o = Executor::new(surface)
        .with_tabs(tabs, 2)
        .run_stream(rx, HashMap::new())
        .await;
    assert_eq!(o.status, Status::Done, "{}", o.reason);
    assert!(o.answer.contains("Email"));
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
    let o = exec.run_python("assert len(read_all('button')) == 3\nassert read_all('button missing') == []\nassert '42' in read_re('Total: (\\\\d+)')\ndone(read('heading'))").await;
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
async fn python_executes_before_stream_closes_without_replaying_effects() {
    let surface = Arc::new(MockSurface::new(vec![fixture()]));
    let (tx, rx) = tokio::sync::mpsc::channel(8);
    let observed = surface.clone();
    let running = tokio::spawn(async move { Executor::new(surface).run_python_stream(rx).await });
    tx.send("click('button Save')".into()).await.unwrap();
    tx.send("x = 41".into()).await.unwrap();
    tokio::time::timeout(Duration::from_secs(2), async {
        while observed.count("click") == 0 {
            tokio::task::yield_now().await;
        }
    })
    .await
    .expect("click must run before EOF");
    tx.send("done(f'{x + 1}')".into()).await.unwrap();
    drop(tx);
    let o = running.await.unwrap();
    assert_eq!(o.status, Status::Done, "{}", o.reason);
    assert_eq!(o.answer, "42");
    assert_eq!(observed.count("click"), 1);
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
click('button Save')"#,
        )
        .await;
    assert_eq!(o.status, Status::Done, "{}", o.reason);
    assert_eq!(o.answer, "2 rows");
    assert_eq!(surface.count("click"), 0);
}

#[tokio::test]
async fn recycled_brief_ref_deopts_before_clicking() {
    let before = fixture();
    let mut after = before.clone();
    after.root.children[0].name = "Handbag Style".into();
    let surface = Arc::new(MockSurface::new(vec![before, after]));
    let mut exec = Executor::new(surface.clone());
    exec.remember_brief("e1 button \"Save draft\"")
        .await
        .unwrap();
    let outcome = exec
        .run(&parse("click e1\nreturn done").unwrap(), HashMap::new())
        .await;
    assert_eq!(outcome.status, Status::Deopt);
    assert!(
        outcome
            .reason
.contains("stale ref"),
        "{}",
        outcome.reason
    );
    assert_eq!(surface.count("click"), 0);
}

#[tokio::test]
async fn screenshot_captures_in_place_in_both_languages_and_streaming() {
    for language in ["dsl", "py", "stream"] {
        let surface = Arc::new(MockSurface::new(vec![fixture()]));
        let observed = Arc::new(Mutex::new(Vec::new()));
        let capture_surface = surface.clone();
        let capture_observed = observed.clone();
        let mut exec = Executor::new(surface.clone()).with_capture(Arc::new(move || {
            let calls = capture_surface.calls();
            let observed = capture_observed.clone();
            Box::pin(async move {
                observed.lock().unwrap().push(calls);
                Ok(())
            })
        }));
        let o = match language {
            "py" => {
                exec.run_python(
                    "navigate('https://example.com/chart')\nscreenshot()\nt = read('heading')",
                )
                .await
            }
            "stream" => {
                let (tx, rx) = tokio::sync::mpsc::channel(8);
                for line in [
                    "navigate https://example.com/chart",
                    "screenshot",
                    "read t = heading",
                ] {
                    tx.send(line.to_owned()).await.unwrap();
                }
                drop(tx);
                exec.run_stream(rx, HashMap::new()).await
            }
            _ => {
                exec.run(
                    &parse("navigate https://example.com/chart\nscreenshot\nread t = heading")
                        .unwrap(),
                    HashMap::new(),
                )
                .await
            }
        };
        assert_eq!(o.status, Status::Deopt, "{language}: {o:?}");
        assert!(o.reason.contains("without"), "{language}: {}", o.reason);
        let observed = observed.lock().unwrap();
        assert_eq!(observed.len(), 1);
        assert!(
            observed[0]
                .iter()
                .any(|c| c.contains("https://example.com/chart")),
            "{observed:?}"
        );
        assert_eq!(
            o.vars.get("t").map(String::as_str),
            if language == "py" {
                None
            } else {
                Some("Total: 42")
            }
        );
    }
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
    assert_eq!(surface.count("tree"), 4);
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
async fn navigation_policy_survives_parallel_and_streamed_execution() {
    for streamed in [false, true] {
        let tabs = Arc::new(MockTabs::new());
        let mut exec = Executor::new(Arc::new(MockSurface::new(vec![fixture()])))
            .with_tabs(tabs.clone(), 2)
            .with_navigation_policy(Some("https://example.com/"));
        exec.remember_brief("e4 link Save -> https://example.com/save")
            .await
            .unwrap();
        let src = "navigate https://example.com/save\nread a = main\nnavigate https://example.com/guessed\nread b = main\nreturn bad";
        let outcome = if streamed {
            let (tx, rx) = tokio::sync::mpsc::channel(64);
            for line in src.lines() {
                tx.send(line.to_string()).await.unwrap();
            }
            drop(tx);
            exec.run_stream(rx, HashMap::new()).await
        } else {
            exec.run(&parse(src).unwrap(), HashMap::new()).await
        };
        assert_eq!(outcome.status, Status::Deopt);
        assert!(
            outcome
                .reason
                .contains("that address was not seen on the site"),
            "{}",
            outcome.reason
        );
        for surface in tabs.surfaces.lock().unwrap().iter() {
            assert!(!surface
                .calls()
                .iter()
                .any(|c| c.contains("navigate https://example.com/guessed")));
        }
    }
}

#[tokio::test]
async fn evidence_return_checks_reads_guards_and_reentry() {
    let surface = Arc::new(MockSurface::new(vec![fixture()]));
    let mut exec = Executor::new(surface)
        .with_evidence_required(true)
        .with_expect_wait(Duration::ZERO);
    let p = parse("require title\nrequire filter\nread title = heading\nexpect text \"Total: 42\"\nreturn Result: {title}. proved r1=title, r2=g1").unwrap();
    let out = exec.run(&p, HashMap::new()).await;
    assert_eq!(out.status, Status::Done, "{}", out.reason);
    assert_eq!(out.answer, "Result: Total: 42.");
    let out = exec
        .run(
            &parse("return {title} proved r1=title, r2=g1").unwrap(),
            out.vars,
        )
        .await;
    assert_eq!(out.status, Status::Deopt);
    assert!(out
        .reason
        .contains("Unproven requirements:\nr1: title\nr2: filter"));
    assert!(!out.brief.is_empty());
    assert_eq!(out.vars["title"], "Total: 42");
    let out = exec.run(&p, out.vars).await;
    assert_eq!(out.status, Status::Done, "{}", out.reason);
    assert!(exec.evidence_brief().contains("r2: filter"));
    assert!(!exec.evidence_brief().contains("r3:"));
}

#[tokio::test]
async fn evidence_return_rejects_missing_empty_and_invalid_proofs() {
    let mut exec =
        Executor::new(Arc::new(MockSurface::new(vec![fixture()]))).with_evidence_required(true);
    for (src, error) in [
        ("return plausible answer", "No requirements declared"),
        ("require title\nread x = heading\nreturn {x}", "Unproven requirements"),
        ("read x = heading\nreturn {missing} proved r1=x", "ungrounded answer placeholder"),
        ("read x = heading\nreturn {x} proved r1=x, r1=g1", "duplicate proof"),
        ("read x = heading\nreturn {x} proved r1=x, r99=x", "unknown requirement"),
    ] {
        let out = exec.run(&parse(src).unwrap(), HashMap::new()).await;
        assert_eq!(out.status, Status::Deopt, "{src}");
        assert!(out.reason.contains(error), "{}", out.reason);
    }
    // An empty successful regex read is not evidence.
    let out = exec
        .run(
            &parse("read empty = /(Total: 42){0}/\nreturn {empty} proved r1=empty").unwrap(),
            HashMap::new(),
        )
        .await;
    assert_eq!(out.status, Status::Deopt);
    assert!(out.reason.contains("Unproven requirements"));
}

#[tokio::test]
async fn evidence_stream_matches_replay_and_preserves_program() {
    let src = "require report title\nexpect text \"Total: 42\"\nread title = heading\nreturn Title: {title} proved r1=g1";
    let p = parse(src).unwrap();
    let mut exec = Executor::new(Arc::new(MockSurface::new(vec![fixture()])));
    let (tx, rx) = tokio::sync::mpsc::channel(32);
    for line in src.lines() {
        tx.send(line.to_string()).await.unwrap();
    }
    drop(tx);
    let out = exec.run_stream(rx, HashMap::new()).await;
    assert_eq!(out.status, Status::Done, "{}", out.reason);
    let stored = webjit_program::unparse(&exec.canonical_program(&p));
    assert_eq!(stored, src);
    let mut replay = Executor::new(Arc::new(MockSurface::new(vec![fixture()])));
    let again = replay.run(&parse(&stored).unwrap(), HashMap::new()).await;
    assert_eq!(again.status, Status::Done, "{}", again.reason);
    assert_eq!(out.answer, again.answer);
}

#[tokio::test]
async fn registry_proof_is_only_emitted_by_grounded_return_and_rechecked_on_replay() {
    let program = parse("require title\nexpect text \"Total: 42\"\nread title = heading\nreturn Observed {title} proved r1=g1").unwrap();
    let surface = Arc::new(MockSurface::new(vec![fixture()]));
    let mut exec = Executor::new(surface).with_evidence_required(true);
    let outcome = exec.run(&program, HashMap::new()).await;
    assert_eq!(outcome.status, Status::Done, "{}", outcome.reason);
    assert_eq!(exec.proof_summary().unwrap()["title"], "guard");

    let program =
        parse("require title\nread title = heading\nreturn Observed {title} proved r1=title")
            .unwrap();
    let outcome = exec.run(&program, HashMap::new()).await;
    assert_eq!(outcome.status, Status::Done, "{}", outcome.reason);
    assert_eq!(exec.proof_summary().unwrap()["title"], "read");
    // A changed replay page has no heading: no old summary or values can authorize it.
    let mut changed = fixture();
    changed.root.children.clear();
    let mut replay =
        Executor::new(Arc::new(MockSurface::new(vec![changed]))).with_evidence_required(true);
    let outcome = replay.run(&program, outcome.vars).await;
    assert_eq!(outcome.status, Status::Deopt);
    assert!(replay.proof_summary().is_none());
    for source in [
        "require title\nread title = heading",
        "require title\nread title = heading\nreturn invented answer proved r1=missing",
        "return legacy answer",
    ] {
        let outcome = exec.run(&parse(source).unwrap(), HashMap::new()).await;
        assert_eq!(outcome.status, Status::Deopt);
        assert!(exec.proof_summary().is_none());
    }
}

#[tokio::test]
async fn streamed_registry_proof_requires_a_terminal_checked_return() {
    let mut exec =
        Executor::new(Arc::new(MockSurface::new(vec![fixture()]))).with_evidence_required(true);
    for (source, proven) in [
        (
            "require title\nread title = heading\nreturn Observed {title} proved r1=title",
            true,
        ),
        ("require title\nread title = heading", false),
        (
            "require title\nread title = heading\nreturn invented answer proved r1=missing",
            false,
        ),
    ] {
        let (tx, rx) = tokio::sync::mpsc::channel(8);
        for line in source.lines() {
            tx.send(line.to_string()).await.unwrap();
        }
        drop(tx);
        let outcome = exec.run_stream(rx, HashMap::new()).await;
        assert_eq!(outcome.status == Status::Done, proven, "{}", outcome.reason);
        assert_eq!(exec.proof_summary().is_some(), proven);
    }
}

// Kept runnable unchanged against main for a byte-for-byte differential trace.
#[tokio::test]
async fn default_program_equivalence_trace() {
    let (dsl, surface) = execute("fill textbox \"Email\" = \"test@example.com\"\nclick button \"Save\"\nread answer = article \"Invoice\"\nreturn {answer}").await;
    let dsl_trace = serde_json::json!({"calls": surface.calls(), "status": format!("{:?}", dsl.status), "answer": dsl.answer, "reason": dsl.reason});
    let surface = Arc::new(MockSurface::new(vec![fixture()]));
    let py = Executor::new(surface.clone()).run_python("fill('textbox Email', 'test@example.com')\nclick('button Save')\ndone(read('article Invoice'))").await;
    let py_trace = serde_json::json!({"calls": surface.calls(), "status": format!("{:?}", py.status), "answer": py.answer, "reason": py.reason});
    assert_eq!(dsl.status, Status::Done);
    assert_eq!(py.status, Status::Done);
    println!(
        "DEFAULT_EQUIVALENCE {}",
        serde_json::json!({"dsl": dsl_trace, "python": py_trace})
    );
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

#[tokio::test]
async fn python_evidence_is_current_nonempty_and_covers_requirements() {
    let mut exec = Executor::new(Arc::new(MockSurface::new(vec![fixture()])))
        .with_sdk(None)
        .with_evidence_required(true);
    let o = exec
        .run_python("require('total')\nx=read('heading')\ndone(x, proved={'r1':'read1'})")
        .await;
    assert_eq!(o.status, Status::Done, "{}", o.reason);
    assert!(exec.proof_summary().is_some());
    let (_, reads, _) = exec.verification_evidence(&o.vars);
    assert_eq!(reads, vec![("read1".into(), "Total: 42".into())]);
    let o = exec
        .run_python("require('total')\ndone('invented', proved={'r1':'read1'})")
        .await;
    assert_eq!(o.status, Status::Deopt);
    assert!(o.reason.contains("Unproven requirements"), "{}", o.reason);
    let o = exec
        .run_python(
            "require('total')\nx=read_all('button missing')\ndone('empty', proved={'r1':'read1'})",
        )
        .await;
    assert_eq!(o.status, Status::Deopt);
    let o = exec
        .run_python("require('total')\nexpect_text('Total: 42')\ndone('42', proved={'r1':'g1'})")
        .await;
    assert_eq!(o.status, Status::Done, "{}", o.reason);
}

#[tokio::test]
async fn python_navigation_rejects_guesses_before_browser_and_accepts_read_links() {
    let surface = Arc::new(MockSurface::new(vec![fixture()]));
    let mut exec = Executor::new(surface.clone())
        .with_sdk(None)
        .with_navigation_policy(Some("https://example.com/"));
    let o = exec
        .run_python("navigate('https://example.com/guessed')\ndone('bad')")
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
    let o=exec.run_python("require('observed name')\nrows=site.search_e_test()\nnavigate(rows[0]['url'])\ndone(rows[0]['name'], proved={'r1':'sdk1'})").await;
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
async fn evidence_citations_allow_exact_format_and_normalized_values() {
    for answer in ["42", "42.0", "TOTAL:   42", "The observed total is forty-two, formatted as requested rather than copied from the page."] {
        let mut exec = Executor::new(Arc::new(MockSurface::new(vec![fixture()])));
        let src = format!("require total\nread total = heading\nreturn {answer} proved r1=total");
        let out = exec.run(&parse(&src).unwrap(), HashMap::new()).await;
        assert_eq!(out.status, Status::Done, "{}", out.reason);
        assert_eq!(out.answer, answer);
        assert!(exec.proof_summary().is_some());
        // Equivalent formatting never permits stale citations on re-entry.
        let src = format!("return {answer} proved r1=total");
        let stale = exec.run(&parse(&src).unwrap(), out.vars).await;
        assert_eq!(stale.status, Status::Deopt);
        assert!(stale.reason.contains("Unproven requirements"));
    }
}

#[tokio::test]
async fn trajectory_captures_overwritten_reads_and_streamed_return_without_extra_actions() {
    let source = "read x = heading\nread x = textbox \"Email\"\nreturn {x}";
    let events = Arc::new(Mutex::new(vec![]));
    let surface = Arc::new(MockSurface::new(vec![fixture()]));
    let mut exec = Executor::new(surface.clone());
    exec.audit = Some(events.clone());
    let (tx, rx) = tokio::sync::mpsc::channel(16);
    for line in source.lines() { tx.send(line.to_owned()).await.unwrap(); }
    drop(tx);
    let result = exec.run_stream(rx, HashMap::new()).await;
    assert_eq!(result.status, Status::Done, "{}", result.reason);
    let recorded = events.lock().unwrap().clone();
    assert!(recorded.iter().any(|e| e["reads"]["x"].as_str().is_some_and(|s|s.contains("42"))));
    assert!(recorded.iter().any(|e| e["reads"]["x"].as_str().is_some_and(|s|s.contains("a@b.c"))));
    assert!(recorded.iter().any(|e| e["statement"] == "return {x}" && e["evidence_contract_verdict"] == "accepted"));
    let plain = Arc::new(MockSurface::new(vec![fixture()]));
    let (tx,rx) = tokio::sync::mpsc::channel(16);
    for line in source.lines() { tx.send(line.to_owned()).await.unwrap(); }
    drop(tx);
    let baseline = Executor::new(plain.clone()).run_stream(rx,HashMap::new()).await;
    assert_eq!(baseline.answer,result.answer);
    assert_eq!(plain.calls(),surface.calls());
}

#[tokio::test]
async fn trajectory_python_captures_failed_targets_reads_and_proofs() {
    let events = Arc::new(Mutex::new(vec![]));
    let mut exec = Executor::new(Arc::new(MockSurface::new(vec![fixture()])));
    exec.audit = Some(events.clone());
    let result = exec.run_python("try:\n    click('button missing')\nexcept LookupError:\n    pass\nx = read('heading')\ndone(x)").await;
    assert_eq!(result.status,Status::Done,"{}",result.reason);
    let events = events.lock().unwrap();
    assert!(events.iter().any(|e| e["action"] == "click" && e["deopt_reason"].is_string()));
    assert!(events.iter().any(|e| e["action"] == "read" && e["result"].as_str().is_some_and(|s|s.contains("42"))));
    assert!(events.iter().any(|e| e["action"] == "done" && e["statement"] == "done(x)"));
}

#[tokio::test]
async fn best_effort_is_host_gated_and_lists_missing_requirements() {
    let mut exec = Executor::new(Arc::new(MockSurface::new(vec![fixture()])))
        .with_evidence_required(true);
    let src = "require Find total\nrequire Find shipping date\nread total = heading \"Total: 42\"\nreturn Observed {total}; shipping date not established. proved r1=total";
    let p = parse(src).unwrap();
    let normal = exec.run(&p, HashMap::new()).await;
    assert_eq!(normal.status, Status::Deopt);
    assert!(normal.reason.contains("Unproven requirements"));
    exec.require_best_effort("Find total and shipping date");
    let partial = exec.run(&p, HashMap::new()).await;
    assert_eq!(partial.status, Status::Done);
    assert!(partial.answer.contains("Total: 42"));
    assert!(partial.answer.contains("r2: Find shipping date"));
    assert!(!partial.answer.contains("- r1:"));
    assert!(exec.proof_summary().is_none());
    assert_eq!(exec.unproven_requirements.len(), 1);
}

#[tokio::test]
async fn best_effort_rejects_invented_placeholders_and_stale_proofs() {
    let mut exec = Executor::new(Arc::new(MockSurface::new(vec![fixture()])))
        .with_evidence_required(true);
    exec.require_best_effort("Find total");
    let outcome = exec.run(&parse("return Total {invented} proved r1=invented").unwrap(), HashMap::new()).await;
    assert_eq!(outcome.status, Status::Deopt);
    assert!(outcome.reason.contains("ungrounded answer placeholder"));
    let outcome = exec.run(&parse("return No current evidence. proved r1=old").unwrap(), HashMap::from([("old".into(), "42".into())])).await;
    assert_eq!(outcome.status, Status::Done);
    assert!(outcome.answer.contains("r1: Find total"));
    assert!(exec.proof_summary().is_none());
}

#[tokio::test]
async fn stale_named_ref_recovers_only_unique_compatible_label() {
    for ambiguous in [false, true] {
        let before = fixture();
        let mut after = before.clone();
        after.root.children[0].r#ref = 88;
        after.root.children[0].role = "link".into();
        if ambiguous { after.root.children.push(node(89, "button", "Save draft")); }
        let surface = Arc::new(MockSurface::new(vec![before, after]));
        let mut exec = Executor::new(surface.clone());
        exec.remember_brief("e1 button \"Save draft\"").await.unwrap();
        let result = exec.run(&parse("click e1\nreturn done").unwrap(), HashMap::new()).await;
        assert_eq!(result.status, if ambiguous {Status::Deopt} else {Status::Done}, "{}", result.reason);
        assert_eq!(surface.count("click"), usize::from(!ambiguous));
        if !ambiguous { assert!(surface.calls().contains(&"click 88".into())); }
    }
}

#[tokio::test]
async fn python_find_and_wait_return_grounded_refs_and_timeout() {
    let surface = Arc::new(MockSurface::new(vec![fixture()]));
    let mut exec = Executor::new(surface.clone());
    let result = exec.run_python("refs = find('Save draft')\nassert refs == ['e1']\nclick(refs[0])\nassert wait(text='Total: 42', timeout=0)\nassert wait(url='dashboard', timeout=0)\ndone('ok')").await;
    assert_eq!(result.status, Status::Done, "{}", result.reason);
    let result = exec.run_python("wait(text='not here', timeout=0)\ndone('bad')").await;
    assert_eq!(result.status, Status::Deopt);
    assert!(result.reason.contains("wait timeout"), "{}", result.reason);
}

#[test]
fn compatible_roles_keep_exact_labels_and_prefer_them_to_substrings() {
    let mut tree = fixture();
    tree.root.children.push(node(50, "textbox", "Search other things"));
    tree.root.children.push(node(51, "searchbox", "Search"));
    let target = webjit_core::Target {role:"textbox".into(), name:"Search".into(), ..Default::default()};
    assert_eq!(webjit_core::resolve(&tree, &target).unwrap().r#ref, 51);
    let target = webjit_core::Target {role:"textbox".into(), name:"Country".into(), ..Default::default()};
    assert_eq!(webjit_core::resolve(&tree, &target).unwrap().r#ref, 9);
    let target = webjit_core::Target {role:"h2".into(), name:"Total: 42".into(), ..Default::default()};
    assert_eq!(webjit_core::resolve(&tree, &target).unwrap().r#ref, 7);
}

#[tokio::test]
async fn wait_observes_delayed_content_and_rejects_invalid_conditions() {
    let before = fixture();
    let mut after = before.clone();
    after.root.children.push(node(90, "text", "Ready now"));
    let surface = Arc::new(MockSurface::new(vec![before, after]));
    let mut exec = Executor::new(surface);
    let result = exec.run_python("wait(text='Ready now', timeout=1)\ndone('ready')").await;
    assert_eq!(result.status, Status::Done, "{}", result.reason);
    for program in ["wait(timeout=0)", "wait(text='x', url='y')", "wait(text='x', timeout=-1)"] {
        assert_eq!(exec.run_python(program).await.status, Status::Deopt);
    }
}

#[tokio::test]
async fn dsl_find_returns_refs_and_waits_for_observed_text() {
    let surface = Arc::new(MockSurface::new(vec![fixture()]));
    let result = Executor::new(surface.clone()).run(
        &parse("find matches = text \"Save draft\"\nclick {matches}\nwait text \"Total: 42\"\nreturn {matches}").unwrap(), HashMap::new()).await;
    assert_eq!(result.status, Status::Done, "{}", result.reason);
    assert!(result.answer.contains("e1 button"));
    assert!(surface.calls().contains(&"click 1".into()));
}

#[tokio::test]
async fn css_find_can_act_on_a_grounded_node_omitted_from_the_lift() {
    let surface = Arc::new(MockSurface::new(vec![fixture()]));
    let mut exec = Executor::new(surface.clone());
    let result = exec.run_python("refs = find('#omitted', by='css')\nassert refs == ['e999']\nclick(refs[0])\ndone('ok')").await;
    assert_eq!(result.status, Status::Done, "{}", result.reason);
    assert!(surface.calls().contains(&"click 999".into()));
    let surface = Arc::new(MockSurface::new(vec![fixture()]));
    let result = Executor::new(surface).run_python("click('e999')\ndone('bad')").await;
    assert_eq!(result.status, Status::Deopt);
}

#[tokio::test]
async fn role_substitutions_are_host_audited_for_reads_and_actions() {
    let surface = Arc::new(MockSurface::new(vec![fixture()]));
    let events = Arc::new(Mutex::new(Vec::new()));
    let mut exec = Executor::new(surface);
    exec.audit = Some(events.clone());
    let result = exec.run(&parse("read country = textbox \"Country\"\nselect textbox \"Country\" = \"US\"\nreturn {country}").unwrap(), HashMap::new()).await;
    assert_eq!(result.status, Status::Done, "{}", result.reason);
    let events = events.lock().unwrap();
    assert!(events.iter().filter(|event| event["kind"] == "role_substitution" && event["requested_role"] == "textbox" && event["substituted_role"] == "combobox").count() >= 2);
}
