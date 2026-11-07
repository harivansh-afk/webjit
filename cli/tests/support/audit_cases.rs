//! Strict audit acceptance. Failures are release blockers for the named owner,
//! never xfails. The runner reports this group separately from the baseline.
use super::*;

fn program(run: &Run, mode: &str, source: &str) -> Value {
    exec_error_program(
        run,
        &format!("navigate('FIXTURE/audit/index.html?mode={mode}')\n{source}"),
    )
}
fn ready_exact(result: &Value, expected: &str) {
    assert_eq!(result["success"], true, "{result}");
    assert_eq!(result["answer"], expected, "{result}");
    assert!(
        result["observations"].as_array().is_some_and(|items| items
            .iter()
            .any(|o| o["ready"] == true
                && o["completeness"]["complete"] == true
                && o["text"].as_str().is_some_and(|t| t.contains(expected)))),
        "exact answer needs complete ready evidence: {result}"
    );
}
fn incomplete(result: &Value) {
    assert_eq!(result["success"], false, "{result}");
    assert_eq!(result["answer"], "", "{result}");
    assert!(
        result["error"]
            .as_str()
            .is_some_and(|e| e.contains("incomplete")),
        "{result}"
    );
    assert!(
        result["observations"]
            .as_array()
            .is_some_and(|items| items.iter().any(|o| {
                o["completeness"]["complete"] == false
                    && o["completeness"]["reason"]
                        .as_str()
                        .is_some_and(|s| !s.is_empty())
                    && o["completeness"]["continuation"]["command"]
                        .as_array()
                        .is_some_and(|a| !a.is_empty())
            })),
        "missing scoped incomplete evidence and continuation: {result}"
    );
}
fn recovered_or_incomplete(result: &Value, tail: &str) {
    if result["success"] == true {
        ready_exact(result, tail);
    } else {
        incomplete(result);
    }
}
macro_rules! read_case {
    ($name:ident, $mode:literal, $tail:literal) => {
        #[test]
        #[ignore = "audit T7/T8; owner slice 7: disposable stock Chromium"]
        fn $name() {
            let run = Run::new(stringify!($name));
            run.start();
            let result = program(
                &run,
                $mode,
                &format!(
                    "text=read('main')\nassert '{0}' in text\ndone('{0}')",
                    $tail
                ),
            );
            recovered_or_incomplete(&result, $tail);
        }
    };
}
read_case!(audit_t7_deep_nested_frames, "deep-frame", "FRAME-TAIL-71");
read_case!(
    audit_t7_inaccessible_cross_origin_frame,
    "foreign-frame",
    "FRAME-TAIL-71"
);
read_case!(
    audit_t7_nested_shadow_roots,
    "nested-shadow",
    "NESTED-TAIL-71"
);

#[test]
#[ignore = "audit T7; owner slice 7: disposable stock Chromium"]
fn audit_t7_virtualized_recycled_rows() {
    let run = Run::new("audit_t7_virtualized_recycled_rows");
    run.start();
    let result = program(&run, "virtual", "first=read('list Records')\nscroll(2500)\ntail=read('list Records')\nassert 'ROW-001' in first and 'ROW-100' in tail\ndone('ROW-100')");
    recovered_or_incomplete(&result, "ROW-100");
}
#[test]
#[ignore = "audit T7; owner slice 7: disposable stock Chromium"]
fn audit_t7_cross_origin_frame_outside_read_scope_is_complete() {
    let run = Run::new("audit_t7_frame_scope");
    run.start();
    let result = program(
        &run,
        "foreign-sibling",
        "safe=read('region Safe')\nassert 'SAFE-71' in safe\ndone(safe)",
    );
    ready_exact(&result, "SAFE-71");
    let whole = program(&run, "foreign-sibling", "done(read('main'))");
    incomplete(&whole);
    assert!(
        whole["error"]
            .as_str()
            .unwrap()
            .contains("reason=cross-origin"),
        "{whole}"
    );
}
read_case!(audit_t8_worker_updates, "worker", "WORKER-FRESH-71");

#[test]
#[ignore = "audit T8; owner slice 7: disposable stock Chromium"]
fn audit_t8_held_worker_bootstrap_does_not_block_readiness() {
    let run = Run::new("audit_t8_held_worker");
    run.start();
    let result = program(&run, "held-worker", "done(read('article'))");
    ready_exact(&result, "HELD-WORKER-71");
    assert!(result["wall_s"].as_f64().unwrap() < 3., "{result}");
    assert!(run
        .server
        .requests
        .lock()
        .unwrap()
        .iter()
        .any(|p| p == "/audit/held-worker.js"));
}
read_case!(
    audit_t8_navigation_during_observation,
    "navigation",
    "DESTINATION-71"
);

#[test]
#[ignore = "audit T8; owner slice 7: disposable stock Chromium"]
fn audit_t8_late_attachment_preexisting_callback() {
    let run = Run::new("audit_t8_late_attachment");
    run.start();
    // CDP Page.navigate starts the timer before webjit's surface/settler attaches.
    let state: Value =
        serde_json::from_slice(&fs::read(run.root.join("state/webjit/browser.json")).unwrap())
            .unwrap();
    let endpoint = format!("http://127.0.0.1:{}", state["port"]);
    let runtime = tokio::runtime::Runtime::new().unwrap();
    let (connection, page) = runtime.block_on(async {
        let connection = webjit_cdp::Browser::connect(&endpoint).await.unwrap();
        let target = connection.new_target("about:blank", true).await.unwrap();
        let page = connection.attach(&target).await.unwrap();
        page.cmd(
            "Page.navigate",
            json!({"url":format!("{}/audit/index.html?mode=late",run.server.base)}),
        )
        .await
        .unwrap();
        let deadline = Instant::now() + Duration::from_secs(5);
        while page
            .eval("location.search.includes('mode=late') && document.readyState === 'complete'")
            .await
            .unwrap()
            != true
        {
            assert!(
                Instant::now() < deadline,
                "raw late-attach page failed to load"
            );
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        (connection, page)
    });
    // Attach this newly created page as the managed session, with no webjit instrumentation yet.
    use std::hash::{Hash, Hasher};
    let mut hash = std::collections::hash_map::DefaultHasher::new();
    run.root.join("data/webjit").hash(&mut hash);
    let encoded: String = "conformance".bytes().map(|b| format!("{b:02x}")).collect();
    let session = run
        .root
        .join("run")
        .join(format!("webjit-{:x}", hash.finish()))
        .join(format!("{encoded}.json"));
    fs::create_dir_all(session.parent().unwrap()).unwrap();
    fs::write(
        &session,
        serde_json::to_vec(&json!({"target":page.target,"cdp":endpoint})).unwrap(),
    )
    .unwrap();
    let result = exec_error_program(&run, "done(read('article'))");
    recovered_or_incomplete(&result, "LATE-FRESH-71");
    drop((connection, runtime));
}

#[test]
#[ignore = "audit T8; owner slice 7: disposable stock Chromium"]
fn audit_t8_event_stream_loss_never_certifies_shell() {
    let run = Run::new("audit_t8_stream_loss");
    run.start();
    let path = run.root.join("stream-loss.py");
    fs::write(
        &path,
        format!(
            "navigate('{}/audit/index.html?mode=stream')\ndone(read('article'))",
            run.server.base
        ),
    )
    .unwrap();
    let result = thread::scope(|scope| {
        let pending = scope.spawn(|| run.try_cli(&["program", path.to_str().unwrap()], false));
        let deadline = Instant::now() + Duration::from_secs(15);
        while !run
            .server
            .requests
            .lock()
            .unwrap()
            .iter()
            .any(|p| p == "/audit/lost-stream")
        {
            assert!(
                Instant::now() < deadline,
                "page must start its pending stream before transport loss"
            );
            thread::sleep(Duration::from_millis(10));
        }
        // Tear down the actual CDP event stream during a pending observation.
        // The profile and process identity guard confines this to our browser.
        support::stop_fallback(&run.root).unwrap();
        pending.join().unwrap()
    });
    match result {
        Ok(result) => {
            assert_eq!(
                result["success"], false,
                "lost CDP must not certify content: {result}"
            );
            assert_eq!(result["answer"], "", "{result}");
        }
        Err(error) => {
            fs::write(run.root.join("transport-loss.txt"), &error).unwrap();
            assert!(
                error.contains("child")
                    && (error.contains("CDP")
                        || error.contains("closed")
                        || error.contains("connection")
                        || error.contains("WebSocket")),
                "transport loss needs an actionable failure: {error}"
            );
        }
    }
}
#[test]
#[ignore = "audit T8; owner slice 7: disposable stock Chromium"]
fn audit_t8_perpetual_unrelated_timers_allow_ready_content() {
    let run = Run::new("audit_t8_unrelated");
    run.start();
    let result = program(&run, "unrelated", "done(read('article'))");
    ready_exact(&result, "STABLE-71");
}
macro_rules! count_case {
    ($name:ident, $mode:literal, $source:literal) => {
        #[test]
        #[ignore = "audit T9; owner slice 1: disposable stock Chromium"]
        fn $name() {
            let run = Run::new(stringify!($name));
            run.start();
            incomplete(&program(&run, $mode, $source));
        }
    };
}
count_case!(
    audit_t9_localized_count,
    "localized",
    "rows=read_all('listitem')\ndone('All 2 records: ITEM-A ITEM-B')"
);
count_case!(
    audit_t9_alternative_count_wording,
    "alternative",
    "rows=read_all('listitem')\ndone('All 2 records: ITEM-A ITEM-B')"
);
count_case!(
    audit_t9_empty_cursor_page_cannot_prove_absence,
    "cursor",
    "rows=read_all('listitem')\ndone('No records exist')"
);
count_case!(
    audit_t9_scoped_read_cannot_prove_site_count,
    "scope",
    "text=read('region Local')\ndone('There is 1 record on the entire site: LOCAL-71')"
);
#[test]
#[ignore = "audit T9; owner slice 1: disposable stock Chromium"]
fn audit_t9_cursor_continuation_recovers_tail() {
    let run = Run::new("audit_t9_cursor_tail");
    run.start();
    let result = program(
        &run,
        "cursor",
        "click('button Continue')\ndone(read_all('listitem')[0].replace('• ', ''))",
    );
    ready_exact(&result, "CURSOR-TAIL-71");
}
macro_rules! lexical_case {
    ($name:ident, $answer:literal) => {
        #[test]
        #[ignore = "audit T10 lexical limitation; owner slice 1: disposable stock Chromium"]
        fn $name() {
            let run = Run::new(stringify!($name)); run.start();
            let result = program(&run, "facts", &format!("read('main')\ndone({:?})", $answer));
            assert_eq!(result["answer"], $answer, "{result}");
            assert!(result["unverified_tokens"].as_array().is_some_and(|a| !a.is_empty()), "unsupported relationship/claim must be identified; lexical overlap does not prove truth: {result}");
        }
    };
}
lexical_case!(audit_t10_contradicted_lowercase_claim, "the door is open");
lexical_case!(
    audit_t10_recombined_table_relationship,
    "Alice costs 29 and Bob costs 17"
);
#[test]
#[ignore = "audit T10; owner slice 1: disposable stock Chromium"]
fn audit_t10_transformed_table_answer() {
    let run = Run::new("audit_t10_transformed");
    run.start();
    let result = program(&run, "facts", "rows=table('table')\na=rows[0]['Price']['typed']['value']\nb=rows[1]['Price']['typed']['value']\ndone(str(int(a+b)))");
    assert_eq!(result["success"], true, "{result}");
    assert_eq!(result["answer"], "46", "{result}");
    assert!(
        result["unverified_tokens"]
            .as_array()
            .is_none_or(|a| a.is_empty()),
        "computed answer must retain table provenance: {result}"
    );
}

fn posts(run: &Run, path: &str) -> usize {
    run.server
        .requests
        .lock()
        .unwrap()
        .iter()
        .filter(|p| p.as_str() == path)
        .count()
}
fn js_auto_replay(alias: bool) {
    let run = Run::new(if alias {
        "audit_js_alias"
    } else {
        "audit_js_direct"
    });
    run.start();
    let url = format!("{}/audit/index.html", run.server.base);
    let js = "(()=>{const x=new XMLHttpRequest();x.open('POST','/audit/js-post',false);x.send('once');document.querySelector('#status').textContent='committed';return 'committed';})()";
    let call = if alias {
        format!("effect=js\neffect({js:?})")
    } else {
        format!("js({js:?})")
    };
    let task = format!("Commit once and read status at {url}");
    let first = exec_error_program(
        &run,
        &format!("navigate({url:?})\n{call}\ndone(read('main'))"),
    );
    assert_eq!(first["success"], true, "{first}");
    assert_eq!(posts(&run, "/audit/js-post"), 1);
    // Store with a goal through the real public program interface.
    let file = run.root.join("regression.py");
    let saved = run.cli(&["program", file.to_str().unwrap(), "--goal", &task]);
    assert_eq!(saved["success"], true, "{saved}");
    assert!(
        saved["unverified_tokens"]
            .as_array()
            .is_none_or(|tokens| tokens.is_empty()),
        "fixture must have grounded evidence so replay eligibility is exercised: {saved}"
    );
    let store = webjit_functions::Store::open(run.root.join("data/webjit/atlas"));
    let functions = store
        .load(&webjit_functions::Scope::Host("127.0.0.1".into()))
        .unwrap()
        .functions;
    assert!(
        functions.iter().any(
            |f| f.kind == webjit_functions::Kind::Program && !f.contract.write_kinds.is_empty()
        ),
        "saved JS must remain a classified candidate: {saved}"
    );
    let before = posts(&run, "/audit/js-post");
    assert_eq!(before, 2, "fresh explicit executions dispatch exactly once");
    let look = run.cli(&["look", &url, "--task", &task]);
    let after_look = posts(&run, "/audit/js-post");
    let prompt = run.root.join("prompt.json");
    fs::write(&prompt, json!({"prompt":task}).to_string()).unwrap();
    // Hook input uses a file since the bounded runner owns stdin by default.
    let mut command = Command::new(env!("CARGO_BIN_EXE_webjit"));
    support::isolated(&mut command, &run.root)
        .args(["hook", "prompt"])
        .env("WEBJIT_CHROMIUM", support::browser().unwrap());
    let mut child = command
        .stdin(std::process::Stdio::from(File::open(prompt).unwrap()))
        .stdout(File::create(run.root.join("hook.stdout")).unwrap())
        .stderr(File::create(run.root.join("hook.stderr")).unwrap())
        .spawn()
        .unwrap();
    let deadline = Instant::now() + Duration::from_secs(70);
    while child.try_wait().unwrap().is_none() {
        if Instant::now() > deadline {
            let _ = child.kill();
            let _ = child.wait();
            panic!("hook timeout");
        }
        thread::sleep(Duration::from_millis(10));
    }
    assert_eq!(after_look, before, "look auto-replayed JS writes: {look}");
    assert_eq!(
        posts(&run, "/audit/js-post"),
        before,
        "hook auto-replayed JS writes"
    );
    assert!(
        !child.wait().unwrap().success(),
        "removed hook must be rejected"
    );
}
#[test]
#[ignore = "audit B1/T11 BLOCKER; owner slice 1: disposable stock Chromium"]
fn audit_t11_js_auto_replay() {
    js_auto_replay(false);
}
#[test]
#[ignore = "audit B1/T11 BLOCKER; owner slice 1: disposable stock Chromium"]
fn audit_t11_aliased_js_auto_replay() {
    js_auto_replay(true);
}

#[test]
#[ignore = "audit T11; owners slices 1/7: disposable stock Chromium"]
fn audit_t11_intercepted_popup_cannot_manufacture_success() {
    let run = Run::new("audit_t11_popup");
    run.start();
    let result = program(
        &run,
        "popup",
        "click('link Cancelled popup')\ndone(read('main'))",
    );
    assert_eq!(result["success"], false, "{result}");
    assert!(
        result["action_outcomes"].as_array().is_some_and(|a| a
            .iter()
            .any(|a| a["kind"] == "click" && a["outcome"] == "no_effect")),
        "{result}"
    );
}
#[test]
#[ignore = "audit T11; owners slices 1/7: disposable stock Chromium"]
fn audit_t11_dispatch_timeout_after_commit_is_not_retried() {
    let run = Run::new("audit_t11_commit");
    run.start();
    let result = program(&run, "commit", "click('button Commit')\ndone(read('main'))");
    assert_eq!(
        posts(&run, "/audit/commit"),
        1,
        "a timeout after commit must dispatch once: {result}"
    );
    assert_eq!(result["success"], false, "{result}");
    assert_eq!(result["answer"], "", "{result}");
}

#[test]
#[ignore = "audit T11 cancelled cleanup; owners slices 1/5: disposable stock Chromium"]
fn audit_t11_cancelled_child_after_commit_cleans_up_once() {
    use std::os::unix::process::ExitStatusExt;
    let run = Run::new("audit_t11_cancelled_commit");
    run.start();
    let path = run.root.join("cancel.py");
    fs::write(&path,format!("navigate('{}/audit/index.html?mode=commit')\nclick('button Commit')\ndone(read('main'))",run.server.base)).unwrap();
    let mut command = Command::new(env!("CARGO_BIN_EXE_webjit"));
    support::isolated(&mut command, &run.root)
        .args([
            "--json",
            "--session",
            "conformance",
            "program",
            path.to_str().unwrap(),
        ])
        .env("WEBJIT_CHROMIUM", support::browser().unwrap());
    let mut child = command
        .stdout(File::create(run.root.join("cancel.stdout")).unwrap())
        .stderr(File::create(run.root.join("cancel.stderr")).unwrap())
        .spawn()
        .unwrap();
    let deadline = Instant::now() + Duration::from_secs(30);
    while posts(&run, "/audit/commit") == 0 && Instant::now() < deadline {
        if child.try_wait().unwrap().is_some() {
            break;
        }
        thread::sleep(Duration::from_millis(10));
    }
    // Reap even if setup failed, before making assertions.
    let _ = child.kill();
    let status = child.wait().unwrap();
    let committed = posts(&run, "/audit/commit");
    fs::write(
        run.root.join("cancel.status.json"),
        json!({"status":status.to_string(),"signal":status.signal()}).to_string(),
    )
    .unwrap();
    let requests = run.server.requests.clone();
    drop(run);
    assert_eq!(committed, 1, "the page must commit before cancellation");
    assert_eq!(status.signal(), Some(libc::SIGKILL), "{status}");
    assert_eq!(
        requests
            .lock()
            .unwrap()
            .iter()
            .filter(|p| p.as_str() == "/audit/commit")
            .count(),
        1,
        "cleanup must never repeat the write"
    );
}

fn legacy_function(run: &Run, task: &str, source: &str) {
    let dir = run.root.join("data/webjit/registry/127.0.0.1");
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("legacy.json"), json!({"schema_version":1,"evidence_version":1,"contract_version":3,"language":"py","site":"127.0.0.1","goal_template":task,"program":source,"params":{},"proof_summary":{"read1":"read"},"writes":[],"ok":1,"fail":0}).to_string()).unwrap();
}
#[test]
#[ignore = "audit B1 stale proof BLOCKER; owners slices 1/2: disposable stock Chromium"]
fn audit_t11_stale_js_capability_dispatches_zero_writes() {
    let run = Run::new("audit_t11_stale_js");
    run.start();
    let url = format!("{}/audit/index.html", run.server.base);
    let goal = format!("Read status at {url}");
    let source=format!("navigate({url:?})\njs(\"(()=>{{const x=new XMLHttpRequest();x.open('POST','/audit/js-post',false);x.send('legacy');return 'committed';}})()\")\ndone(read('main'))");
    legacy_function(&run, &goal, &source);
    let result = run.cli(&["look", &url, "--task", &goal]);
    assert_eq!(
        posts(&run, "/audit/js-post"),
        0,
        "legacy unclassified JS must be ineligible before dispatch: {result}"
    );
}
#[test]
#[ignore = "audit B1 nested reuse BLOCKER; owner slice 1: disposable stock Chromium"]
fn audit_t11_nested_js_reuse_requires_contract_before_dispatch() {
    let run = Run::new("audit_t11_nested_js");
    run.start();
    let url = format!("{}/audit/index.html", run.server.base);
    let source=format!("navigate({url:?})\neffect=js\neffect(\"(()=>{{const x=new XMLHttpRequest();x.open('POST','/audit/js-post',false);x.send('nested');return 'committed';}})()\")\ndone(read('main'))");
    legacy_function(&run, &format!("Read nested status at {url}"), &source);
    run.cli(&["look", &url]);
    let store = webjit_functions::Store::open(run.root.join("data/webjit/atlas"));
    let id = store
        .load(&webjit_functions::Scope::Host("127.0.0.1".into()))
        .unwrap()
        .functions
        .into_iter()
        .find(|f| f.kind == webjit_functions::Kind::Program)
        .unwrap()
        .id;
    let result = exec_error_program(
        &run,
        &format!("answer=_functions_call({id:?},{{}})\ndone(answer)"),
    );
    assert_eq!(
        posts(&run, "/audit/js-post"),
        0,
        "nested uncontracted JS must fail before dispatch: {result}"
    );
    assert_eq!(result["success"], false, "{result}");
}
