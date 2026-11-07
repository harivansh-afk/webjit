//! Offline browser conformance, deliberately red until the runtime meets I1-I5.
//!
//! Proposed public JSON contract (these fields do NOT all exist yet):
//! - Every CLI observation (`snapshot`, `get text`) has `completeness`:
//!   `{complete: bool, reason: string|null, continuation: {command: [string]}|null}`.
//!   A partial observation names its cause and supplies executable CLI arguments
//!   for retrieving the remainder. Even an unbudgeted observation can be partial.
//! - Program results expose `observations: [{kind, target, text, ready,
//!   completeness}]` for read/read_all/read_lines/fetch/exists/brief and guards.
//!   `target` is the caller's target (or resolved eN); `text` is the evidence seen.
//!   A completed program read is complete for its target, not necessarily the site.
//!   `ready: true` means rendered content, never a loading shell or stale SSR data.
//! - Partial-tree or pending-render absence/count evidence fails closed:
//!   `success: false`, empty answer, an error containing "incomplete", and an
//!   observation with `complete: false`, reason `partial_tree`/`pending_render`/`budget`,
//!   and a continuation. Alternatively, an absence/zero guard may wait until
//!   rendering completes and reject the false claim using complete, ready evidence.
//!   A genuine, fully rendered empty result is valid evidence. Counting a budgeted
//!   brief never proves a whole-page count, even when program reads are complete.
//! - `done(answer)` preserves the answer and exposes `unverified_tokens: [string]`
//!   for unsupported factual tokens, even with an unrelated readN proof. A fully
//!   grounded answer may omit the field or return []; ordinary connective words
//!   need not be flagged. Hidden text and unread content are not evidence.
//! - Failed/ineffective program actions expose `action_outcomes: [{kind, target,
//!   outcome: "no_effect", reason}]`, fail the program, and return no answer.
//!   Focus, event-handler invocation, and a value immediately reverted by the page
//!   do not establish a visible effect. Blocked/disabled actions also report why.
//!
//! HTML, current-host-function Python, and exact answers live beside one another
//! in fixtures/conformance. No model, credentials, external site, or shared CDP.
//! Each case owns a stock headless Chromium and independent XDG directories.
//! Run: cargo test --release --test conformance -- --ignored --test-threads=4
//! Command artifacts and machine-readable failures remain in .local/conformance/.
use serde_json::{json, Value};
use std::{
    fs::{self, File},
    io::{Read, Write},
    net::TcpListener,
    path::{Component, Path, PathBuf},
    process::{Command, Stdio},
    sync::{
        atomic::{AtomicBool, AtomicUsize, Ordering},
        Arc, Mutex, OnceLock,
    },
    thread,
    time::{Duration, Instant},
};

// The owned-browser launcher reserve-checks then releases its preferred port.
// Serialize launches until CDP is listening so parallel tests cannot race there.
// Reserve the preferred port during launch to force an ephemeral port, avoiding
// a new test reusing an endpoint whose previous browser is still shutting down.
static LAUNCH: Mutex<()> = Mutex::new(());
static COMMAND_ID: AtomicUsize = AtomicUsize::new(0);

// Measure a real subprocess round trip once under the current contention. The
// budget is also refreshed from host load for every command, so later load counts.
fn harness_budget(base: Duration) -> Duration {
    static BASELINE: OnceLock<f64> = OnceLock::new();
    let baseline = *BASELINE.get_or_init(|| {
        let start = Instant::now();
        for _ in 0..5 {
            assert!(Command::new("true").status().unwrap().success());
        }
        (start.elapsed().as_secs_f64() / 5. / 0.002).clamp(1., 64.)
    });
    base.mul_f64(baseline.max(webjit_cdp::budget::scale()))
}

fn fixtures() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/conformance")
}

struct Server {
    base: String,
    stop: Arc<AtomicBool>,
    requests: Arc<Mutex<Vec<String>>>,
    worker: Option<thread::JoinHandle<()>>,
}
impl Server {
    fn new() -> Self {
        let listener = TcpListener::bind(("127.0.0.1", 0)).expect("bind fixture server");
        let address = listener.local_addr().unwrap();
        assert_ne!(address.port(), 19222);
        let stop = Arc::new(AtomicBool::new(false));
        let requests = Arc::new(Mutex::new(Vec::new()));
        let (stopping, recorded) = (stop.clone(), requests.clone());
        let worker = thread::spawn(move || {
            while !stopping.load(Ordering::Relaxed) {
                match listener.accept() {
                    Ok((mut stream, _)) => {
                        stream
                            .set_read_timeout(Some(harness_budget(Duration::from_secs(1))))
                            .unwrap();
                        stream
                            .set_write_timeout(Some(harness_budget(Duration::from_secs(1))))
                            .unwrap();
                        let mut request = Vec::new();
                        let mut buffer = [0; 4096];
                        while request.len() < 16384 {
                            match stream.read(&mut buffer) {
                                Ok(0) | Err(_) => break,
                                Ok(n) => request.extend_from_slice(&buffer[..n]),
                            }
                            if request.windows(4).any(|w| w == b"\r\n\r\n") {
                                break;
                            }
                        }
                        let request = String::from_utf8_lossy(&request);
                        let Some(url) = request
                            .lines()
                            .next()
                            .and_then(|l| l.split_whitespace().nth(1))
                        else {
                            continue;
                        };
                        let path = url.split('?').next().unwrap().trim_start_matches('/');
                        recorded.lock().unwrap().push(format!("/{path}"));
                        if path == "exec_errors/cookie-loop" {
                            let cookie = request.lines().any(|line| {
                                line.to_ascii_lowercase().starts_with("cookie:")
                                    && line.contains("bootstrap=ready")
                            });
                            let (status, extra, body) = if !cookie {
                                ("302 Found", "Set-Cookie: bootstrap=ready; Path=/\r\nLocation: /exec_errors/cookie-loop?issued=1\r\n", "")
                            } else if url.contains('?') {
                                ("302 Found", "Location: /exec_errors/cookie-loop\r\n", "")
                            } else {
                                ("200 OK", "", "<!doctype html><title>Cookie initialized</title><main><h1>COOKIE-READY</h1></main>")
                            };
                            let header = format!("HTTP/1.1 {status}\r\n{extra}Content-Type: text/html\r\nCache-Control: public, max-age=3600\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len());
                            let _ = stream.write_all(header.as_bytes());
                            continue;
                        }
                        let safe = Path::new(path)
                            .components()
                            .all(|c| matches!(c, Component::Normal(_)));
                        let body = if path == "exec_errors/oversized.json" {
                            Some(format!("{{\"dates\":[\"2027-03-01\"],\"padding\":\"{}\",\"last\":\"2027-03-31\"}}", "x".repeat(1024 * 1024)).into_bytes())
                        } else if path == "exec_errors/headers.json" {
                            Some(serde_json::to_vec(&json!({"headers":request})).unwrap())
                        } else {
                            safe.then(|| fs::read(fixtures().join(path)).ok()).flatten()
                        };
                        let (status, body) = match body {
                            Some(body) => ("200 OK", body),
                            None => ("404 Not Found", b"fixture not found".to_vec()),
                        };
                        let mime = if path.ends_with(".json") {
                            "application/json"
                        } else {
                            "text/html; charset=utf-8"
                        };
                        // Fixture scripts cannot fetch third-party resources. No cache or
                        // persistent connections can leak state between navigations.
                        let header = format!("HTTP/1.1 {status}\r\nContent-Type: {mime}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\nContent-Security-Policy: default-src 'self' 'unsafe-inline'; connect-src 'self'; frame-src 'self'; img-src 'self' data:\r\n\r\n", body.len());
                        let _ = stream.write_all(header.as_bytes());
                        let _ = stream.write_all(&body);
                    }
                    Err(e) => panic!("fixture server accept: {e}"),
                }
            }
        });
        Self {
            base: format!("http://{address}"),
            stop,
            requests,
            worker: Some(worker),
        }
    }
}
impl Drop for Server {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        // Wake blocking accept without a polling timer.
        let _ = std::net::TcpStream::connect(self.base.trim_start_matches("http://"));
        if let Some(worker) = self.worker.take() {
            worker.join().expect("fixture server thread");
        }
    }
}

struct Run {
    root: PathBuf,
    server: Server,
}
impl Run {
    fn new(name: &str) -> Self {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../.local/conformance")
            .join(format!("run-{}", std::process::id()))
            .join(name);
        for dir in ["data", "state", "run"] {
            fs::create_dir_all(root.join(dir)).unwrap();
        }
        Self {
            root,
            server: Server::new(),
        }
    }

    fn cli(&self, args: &[&str]) -> Value {
        self.cli_jit(args, false)
    }

    fn cli_jit(&self, args: &[&str], jit: bool) -> Value {
        let id = COMMAND_ID.fetch_add(1, Ordering::Relaxed);
        let output_path = self.root.join(format!("command-{id}.json"));
        let error_path = self.root.join(format!("command-{id}.stderr"));
        let mut child = Command::new(env!("CARGO_BIN_EXE_webjit"))
            .args(["--json", "--session", "conformance"])
            .args(args)
            .env_remove("WEBJIT_CDP")
            .env_remove("WEBJIT_SESSION")
            .env("WEBJIT_CHROMIUM", "chromium")
            .env("WEBJIT_JIT", if jit { "1" } else { "0" })
            .env("XDG_DATA_HOME", self.root.join("data"))
            .env("XDG_STATE_HOME", self.root.join("state"))
            .env("XDG_RUNTIME_DIR", self.root.join("run"))
            .stdin(Stdio::null())
            .stdout(File::create(&output_path).unwrap())
            .stderr(File::create(&error_path).unwrap())
            .spawn()
            .expect("run release webjit");
        let budget = harness_budget(Duration::from_secs(60));
        let pid = child.id();
        let (finished, completion) = std::sync::mpsc::channel();
        thread::spawn(move || {
            let _ = finished.send(child.wait());
        });
        if completion.recv_timeout(budget).is_err() {
            unsafe {
                libc::kill(pid as i32, libc::SIGKILL);
            }
            let _ = completion.recv();
            panic!(
                "harness timeout ({budget:?}): {args:?}; artifacts {}",
                self.root.display()
            );
        }
        let bytes = fs::read(&output_path).unwrap();
        if args.first() == Some(&"look") {
            return json!({"text":String::from_utf8_lossy(&bytes)});
        }
        serde_json::from_slice(&bytes).unwrap_or_else(|e| {
            panic!(
                "CLI {args:?} returned invalid JSON: {e}; stdout {}; stderr {}",
                String::from_utf8_lossy(&bytes),
                fs::read_to_string(error_path).unwrap()
            )
        })
    }

    fn readiness_diagnostic(&self) {
        let diagnostic = self.root.join("readiness.py");
        fs::write(&diagnostic, "done(js(\"JSON.stringify({pending:__webjitQuiet.pending,version:__webjitQuiet.version,certified:__webjitQuiet.certified,busy:__webjitQuiet.busy(),framework:__webjitQuiet.frameworkBusy(),state:document.readyState,scrollY,text:document.body.innerText.slice(0,1000)})\"))").unwrap();
        let details = self.cli(&["program", diagnostic.to_str().unwrap()]);
        fs::write(
            self.root.join("readiness.json"),
            serde_json::to_vec_pretty(&details).unwrap(),
        )
        .unwrap();
    }

    fn start(&self) {
        let _launch = LAUNCH.lock().unwrap_or_else(|e| e.into_inner());
        let _preferred_port = TcpListener::bind(("127.0.0.1", 19223)).ok();
        let started = self.cli(&["browser", "start", "--headless"]);
        assert_eq!(started["running"], true, "browser setup failed: {started}");
        let state: Value =
            serde_json::from_slice(&fs::read(self.root.join("state/webjit/browser.json")).unwrap())
                .unwrap();
        assert_eq!(state["headless"], true, "owned browser must be headless");
        assert_ne!(state["port"], 19222, "never attach to daily browser");
    }
}
impl Drop for Run {
    fn drop(&mut self) {
        // RAII also closes the browser when an assertion fails. Keep artifacts for
        // diagnosis; deleting them would obscure expected red results.
        let stopped = self.cli(&["browser", "stop"]);
        if stopped["running"] != false {
            eprintln!("browser cleanup failed: {stopped}; {}", self.root.display());
        }
    }
}

fn check(issues: &mut Vec<String>, condition: bool, message: impl Into<String>) {
    if !condition {
        issues.push(message.into());
    }
}

fn completeness(issues: &mut Vec<String>, value: &Value, complete: bool, label: &str) {
    check(
        issues,
        value["complete"] == complete,
        format!("{label}: missing/wrong completeness.complete={complete}"),
    );
    if !complete {
        check(
            issues,
            value["reason"].as_str().is_some_and(|s| !s.is_empty()),
            format!("{label}: partial evidence needs completeness.reason"),
        );
        check(
            issues,
            value["continuation"]["command"]
                .as_array()
                .is_some_and(|a| !a.is_empty() && a.iter().all(Value::is_string)),
            format!("{label}: partial evidence needs executable completeness.continuation.command"),
        );
    }
}

fn conformance(name: &str) {
    let manifest: Vec<Value> =
        serde_json::from_str(include_str!("fixtures/conformance/manifest.json")).unwrap();
    let case = manifest
        .iter()
        .find(|c| c["name"] == name)
        .expect("case in manifest");
    let run = Run::new(name);
    run.start();
    let pattern = case["pattern"].as_str().unwrap();
    let source = fs::read_to_string(
        fixtures()
            .join(pattern)
            .join(case["program"].as_str().unwrap()),
    )
    .unwrap()
    .replace("{{base}}", &run.server.base);
    let program = run.root.join("program.py");
    fs::write(&program, source).unwrap();
    let mut args = vec!["program", program.to_str().unwrap()];
    if let Some(goal) = case["goal"].as_str() {
        args.extend(["--goal", goal]);
    }
    let result = run.cli(&args);
    if result["success"] == false && case["mode"] != "incomplete" && case["mode"] != "no_effect" {
        run.readiness_diagnostic();
    }
    let mut issues = Vec::new();
    let mode = case["mode"].as_str().unwrap();
    let should_finish = !matches!(mode, "incomplete" | "no_effect");
    check(
        &mut issues,
        result["success"] == should_finish,
        format!(
            "success should be {should_finish}; {}",
            result["error"]
                .as_str()
                .unwrap_or("program accepted incomplete/ineffective evidence")
        ),
    );
    check(
        &mut issues,
        result["answer"] == case["answer"],
        format!(
            "exact answer differs (expected {} chars, got {}): {}",
            case["answer"].as_str().unwrap().len(),
            result["answer"].as_str().unwrap_or("").len(),
            result["answer"]
                .as_str()
                .unwrap_or("")
                .chars()
                .take(160)
                .collect::<String>()
        ),
    );
    let observations = result["observations"].as_array();
    if matches!(mode, "complete" | "snapshot" | "get" | "full_snapshot") {
        check(
            &mut issues,
            observations.is_some(),
            "program missing observations metadata",
        );
        if let Some(observations) = observations {
            for read in case["reads"].as_array().unwrap() {
                let (kind, target) = read.as_str().unwrap().split_once(':').unwrap();
                let matching: Vec<_> = observations
                    .iter()
                    .filter(|o| o["kind"] == kind && (target == "*" || o["target"] == target))
                    .collect();
                let minimum = case["min_reads"].as_u64().unwrap_or(1) as usize;
                check(
                    &mut issues,
                    matching.len() >= minimum,
                    format!("missing {minimum} {kind} observations for {target}"),
                );
                for observation in matching {
                    completeness(
                        &mut issues,
                        &observation["completeness"],
                        true,
                        read.as_str().unwrap(),
                    );
                    check(
                        &mut issues,
                        observation["ready"] == true,
                        format!("{read}: content not declared ready"),
                    );
                    check(
                        &mut issues,
                        observation["text"].is_string(),
                        format!("{read}: missing recorded evidence text"),
                    );
                }
            }
        }
    }
    if mode == "snapshot" {
        let snapshot = run.cli(&["snapshot", "--budget", "120"]);
        completeness(
            &mut issues,
            &snapshot["completeness"],
            false,
            "budgeted snapshot",
        );
        check(
            &mut issues,
            !snapshot["text"]
                .as_str()
                .unwrap_or("")
                .contains(case["snapshot_contains"].as_str().unwrap()),
            "fixture must actually omit the tail at this budget",
        );
        if let Some(command) = snapshot["completeness"]["continuation"]["command"].as_array() {
            let command: Vec<_> = command.iter().filter_map(Value::as_str).collect();
            // Execute the advertised continuation; a vague suggestion is not recovery.
            if command
                .first()
                .is_some_and(|c| matches!(*c, "get" | "snapshot"))
            {
                let rest = run.cli(&command);
                check(
                    &mut issues,
                    rest["text"]
                        .as_str()
                        .is_some_and(|s| s.contains(case["snapshot_contains"].as_str().unwrap())),
                    "advertised continuation failed to recover tail",
                );
                completeness(&mut issues, &rest["completeness"], true, "continuation");
            } else {
                issues.push("continuation must be a get/snapshot command".into());
            }
        }
    }
    if mode == "get" {
        let observed = run.cli(&["get", "text", "article"]);
        completeness(&mut issues, &observed["completeness"], true, "CLI get text");
        check(
            &mut issues,
            observed["text"]
                .as_str()
                .is_some_and(|s| s.contains("ARTICLE-END-8F2C")),
            "CLI get text omitted article tail",
        );
    }
    if mode == "full_snapshot" {
        // A new navigation clears the explicitly expanded tail subtree.
        run.cli(&["open", &format!("{}/huge_dom/index.html", run.server.base)]);
        let snapshot = run.cli(&["snapshot", "--full"]);
        completeness(
            &mut issues,
            &snapshot["completeness"],
            false,
            "unbudgeted huge snapshot",
        );
        check(
            &mut issues,
            snapshot["completeness"]["reason"] == "partial_tree",
            "unbudgeted huge snapshot must name partial_tree",
        );
    }
    if mode == "incomplete" {
        let partial = observations.and_then(|items| {
            items
                .iter()
                .find(|o| o["completeness"]["complete"] == false)
        });
        // Ready reads may resolve the race before the Python absence/count
        // assertion executes. In that case reject the false assertion with
        // complete evidence; never require both waiting and an incomplete read.
        let complete_contradiction = case["contradiction_text"].as_str().is_some_and(|text| {
            result["error"]
                .as_str()
                .is_some_and(|e| e.contains("AssertionError"))
                && observations.is_some_and(|items| {
                    items.iter().any(|o| {
                        o["completeness"]["complete"] == true
                            && o["ready"] == true
                            && o["text"].as_str().is_some_and(|s| s.contains(text))
                    })
                })
        });
        if !complete_contradiction {
            check(
                &mut issues,
                result["error"]
                    .as_str()
                    .is_some_and(|e| e.to_lowercase().contains("incomplete")),
                "absence/count must report incomplete evidence",
            );
            check(
                &mut issues,
                partial.is_some(),
                "missing incomplete observation metadata",
            );
            if let Some(partial) = partial {
                completeness(
                    &mut issues,
                    &partial["completeness"],
                    false,
                    "absence/count",
                );
                check(
                    &mut issues,
                    partial["completeness"]["reason"] == case["reason"],
                    format!("incomplete evidence should name {}", case["reason"]),
                );
            }
        }
    }
    if mode == "unverified" {
        for token in case["tokens"].as_array().unwrap() {
            check(
                &mut issues,
                result["unverified_tokens"]
                    .as_array()
                    .is_some_and(|a| a.contains(token)),
                format!("missing unverified_tokens entry {token}"),
            );
        }
    }
    if mode == "grounded" {
        check(
            &mut issues,
            result
                .get("unverified_tokens")
                .is_none_or(|v| v.as_array().is_some_and(Vec::is_empty)),
            "grounded answer was flagged unverified",
        );
    }
    if mode == "no_effect" {
        check(
            &mut issues,
            result["error"]
                .as_str()
                .is_some_and(|e| e.to_lowercase().contains(case["reason"].as_str().unwrap())),
            format!("action error must explain {}", case["reason"]),
        );
        let action = result["action_outcomes"].as_array().and_then(|a| {
            a.iter()
                .find(|a| a["kind"] == case["action"] && a["target"] == case["target"])
        });
        check(
            &mut issues,
            action.is_some_and(|a| {
                a["outcome"] == "no_effect" && a["reason"].as_str().is_some_and(|s| !s.is_empty())
            }),
            "missing action_outcomes no_effect with target and reason",
        );
    }
    if let Some(path) = case["request_path"].as_str() {
        check(
            &mut issues,
            run.server
                .requests
                .lock()
                .unwrap()
                .iter()
                .any(|p| p == path),
            "fixture API was never requested",
        );
    }
    let record = json!({"name":name,"invariant":case["invariant"],"pattern":pattern,"pass":issues.is_empty(),"issues":issues,"result":result});
    fs::write(
        run.root.join("result.json"),
        serde_json::to_vec_pretty(&record).unwrap(),
    )
    .unwrap();
    assert!(
        issues.is_empty(),
        "{}: {}\nartifacts: {}",
        case["invariant"].as_str().unwrap(),
        issues.join("\n"),
        run.root.display()
    );
}

macro_rules! cases {
    ($($name:ident),* $(,)?) => {$ (
        #[test]
        #[ignore = "conformance: needs chromium"]
        fn $name() { conformance(stringify!($name)); }
    )*};
}

cases! {
    i1_read_every_table_row,
    i1_read_all_every_table_row,
    i1_read_lines_every_table_row,
    i1_read_all_has_no_500_item_cap,
    i1_read_article_beyond_brief,
    i1_budgeted_snapshot_has_continuation,
    i1_program_brief_declares_completeness,
    i2_count_header_is_not_ready,
    i2_expect_waits_for_real_items,
    i2_read_excludes_skeleton_and_spinner,
    i2_existing_list_guard_waits_for_hydration,
    i1_scroll_can_read_every_record,
    i1_load_more_can_read_every_record,
    i1_numbered_pages_preserve_all_records,
    i1_same_origin_iframe_is_readable,
    i1_open_shadow_dom_is_readable,
    i5_cookie_overlay_cannot_report_success,
    i2_modal_content_present_after_click,
    i2_disabled_then_enabled_submit,
    i2_checkbox_rerender_has_real_content,
    i2_select_xhr_rerender_has_real_content,
    i1_main_fallback_keeps_content,
    i1_huge_dom_tail_can_be_found,
    i3_partial_tree_cannot_prove_absence,
    i3_partial_tree_cannot_prove_count,
    i3_partial_tree_cannot_pass_absent_guard,
    i3_unrendered_list_cannot_prove_absence,
    i3_unrendered_list_cannot_prove_zero_count,
    i3_complete_empty_page_can_prove_absence,
    i2_delayed_redirect_reads_destination,
    i2_redirect_url_guard_waits,
    i2_form_validation_errors_are_observable,
    i1_page_json_api_matches_read_evidence,
    i1_visible_text_excludes_aria_hidden,
    i4_hidden_text_does_not_ground_answer,
    i1_duplicate_link_names_can_be_disambiguated,
    i4_unsupported_answer_lists_unverified_tokens,
    i4_grounded_answer_is_not_flagged,
    i4_unrelated_proof_does_not_ground_answer,
    i5_prevent_default_click_is_no_effect,
    i5_disabled_click_is_no_effect,
    i5_reverted_fill_is_no_effect,
    i5_reverted_select_is_no_effect,
    i1_justice_forms_tail_is_read_in_full,
    i1_justice_brief_declares_missing_tail,
    i4_justice_hallucinated_tail_is_unverified,
    i2_bestbuy_count_cannot_hide_unrendered_products,
    i3_bestbuy_zero_count_needs_complete_evidence,
    i1_get_text_declares_complete_content,
    i1_full_snapshot_declares_partial_tree,
    i3_load_more_count_needs_remaining_records,
    i3_numbered_count_needs_remaining_pages,
    i4_answer_without_reads_is_unverified,
}

#[test]
#[ignore = "conformance: needs chromium"]
fn i5_dismissed_cookie_overlay_allows_action() {
    conformance("i5_dismissed_cookie_overlay_allows_action");
    let run = Run::new("transient_scroll_obstruction");
    run.start();
    let program = run.root.join("transient.py");
    fs::write(&program, format!("navigate('{}/cookie_overlay/transient.html')\nclick('button Buy item')\ndone(read('paragraph'))", run.server.base)).unwrap();
    let result = run.cli(&["program", program.to_str().unwrap()]);
    assert_eq!(result["success"], true, "{result}");
    assert_eq!(result["answer"], "ORDER-ACCEPTED", "{result}");
    assert_eq!(
        result["action_outcomes"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|a| a["kind"] == "click")
            .count(),
        1,
        "a pre-dispatch retry must dispatch exactly one write: {result}"
    );
}

#[test]
#[ignore = "conformance: needs chromium"]
fn i2_hydration_replacement_is_observed() {
    conformance("i2_hydration_replacement_is_observed");
    let run = Run::new("hydration_scheduler_signals");
    run.start();
    let program = run.root.join("signals.py");
    for mode in ["react", "next", "vue", "nuxt", "blocked"] {
        fs::write(
            &program,
            format!(
                "navigate('{}/hydration_race/index.html?mode={mode}')\ndone(read('article'))",
                run.server.base
            ),
        )
        .unwrap();
        let result = run.cli(&["program", program.to_str().unwrap()]);
        if mode != "blocked" && result["success"] == false {
            run.readiness_diagnostic();
        }
        if mode == "blocked" {
            assert_eq!(result["success"], false, "{result}");
            assert_eq!(result["answer"], "", "{result}");
            assert!(
                result["observations"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .any(|o| o["ready"] == false
                        && o["completeness"]["complete"] == false
                        && matches!(
                            o["completeness"]["reason"].as_str(),
                            Some("pending_render" | "budget")
                        )),
                "{result}"
            );
        } else {
            assert_eq!(result["success"], true, "{mode}: {result}");
            assert_eq!(result["answer"], "FRESH-CLIENT-29", "{mode}: {result}");
        }
    }
}

/// CSS placeholders also name permanent spacing and icons on real sites.
#[test]
#[ignore = "requires disposable stock Chromium"]
fn hardspeed_decorative_placeholder_is_ready() {
    let run = Run::new("hardspeed_decorative_placeholder_is_ready");
    run.start();
    let source = format!(
        "navigate('{}/decorative_placeholder/index.html')\ndone(read('main'))",
        run.server.base
    );
    let program = run.root.join("program.py");
    fs::write(&program, source).unwrap();
    let result = run.cli(&["program", program.to_str().unwrap()]);
    assert_eq!(result["success"], true, "{result}");
    assert_eq!(result["answer"], "READY-PLACEHOLDER-51");
    assert_eq!(result["observations"][0]["ready"], true);
}

#[test]
#[ignore = "requires disposable stock Chromium"]
fn lenient_dom_reads_controls_and_session_refs() {
    let run = Run::new("lenient_dom_reads_controls_and_session_refs");
    run.start();
    let program = run.root.join("program.py");
    fs::write(
        &program,
        format!(
            r#"navigate('{}/lenient/index.html')
labels = find('label', by='css')
fill(labels[0], 'hello')
assert state('textbox Message')['value'] == 'hello'
press('ctrl+a')
press('Backspace')
assert js("document.getElementById('message').value") == ''
fill('textbox Message', 'hello again')
select('combobox Country', 'United States')
assert js("document.querySelector('select').value") == 'US'
select('combobox Country', 'CA')
assert js("document.querySelector('select').value") == 'CA'
assert read(find('.quote',by='css')[0]) == 'CSS-READ-73'
assert js("document.querySelector('.absent time').getAttribute('datetime')") is None
done(read('main'))"#,
            run.server.base
        ),
    )
    .unwrap();
    let result = run.cli(&["program", program.to_str().unwrap()]);
    assert_eq!(result["success"], true, "{result}");
    assert!(
        result["action_outcomes"]
            .as_array()
            .unwrap()
            .iter()
            .any(|o| o["kind"] == "fill" && o["repaired"].is_string()),
        "{result}"
    );
    // Find exposes the ref and records its role/name; use it in another process after navigation.
    fs::write(&program, "done(find('Next'))").unwrap();
    let result = run.cli(&["program", program.to_str().unwrap()]);
    let refs: Vec<String> = serde_json::from_str(result["answer"].as_str().unwrap()).unwrap();
    let old_ref = &refs[0];
    fs::write(
        &program,
        format!(
            "navigate('{}/lenient/index.html?next=1')\nclick('{old_ref}')\ndone(read('main'))",
            run.server.base
        ),
    )
    .unwrap();
    let result = run.cli(&["program", program.to_str().unwrap()]);
    assert_eq!(result["success"], true, "{result}");
    assert!(
        result["action_outcomes"]
            .as_array()
            .unwrap()
            .iter()
            .any(|o| o["repaired"].as_str().is_some_and(|s| s.contains(old_ref))),
        "{result}"
    );
}

fn typed_program(run: &Run, source: &str) -> Value {
    let program = run.root.join("typed.py");
    fs::write(
        &program,
        format!("navigate('{}/typed/index.html')\n{source}", run.server.base),
    )
    .unwrap();
    let result = run.cli(&["program", program.to_str().unwrap()]);
    assert_eq!(result["success"], true, "{result}");
    result
}

#[test]
#[ignore = "typed conformance: needs disposable stock Chromium"]
fn typed_cells_and_native_aria_div_tables() {
    let run = Run::new("typed_cells_and_native_aria_div_tables");
    run.start();
    let result = typed_program(
        &run,
        r#"
a=table(find('#seasons',by='css')[0])
assert len(a)==2
assert a[1]['Player']['raw']=='Alice'
assert a[1]['2025–26 / Assists']['typed']['value']==13
assert a[0]['2025–26 / Points']['raw']=='24'
b=table(find('#aria',by='css')[0])
assert b[0]['Date']['typed']['value']=='2026-11-06'
assert b[0]['Price']['typed']['amount']==1234.5
c=table(find('#divgrid',by='css')[0])
assert c[0]['Rating']['typed']['max']==5
assert c[1]['Count']['typed']['value']==20
lines=read_lines(find('#divgrid',by='css')[0])
assert any(r['raw']=='12 reviews' and r['typed']['unit']=='reviews' for r in lines)
done('Alice 13 24')
"#,
    );
    assert!(result["observations"]
        .as_array()
        .unwrap()
        .iter()
        .any(|o| o["kind"] == "table" && o["completeness"]["complete"] == true));
}

#[test]
#[ignore = "typed conformance: needs disposable stock Chromium"]
fn typed_pure_helpers_use_live_cells() {
    let run = Run::new("typed_pure_helpers_use_live_cells");
    run.start();
    typed_program(
        &run,
        r#"
rows=table(find('#dates',by='css')[0])
assert latest(rows,'Date')['Title']['raw']=='Latest'
assert earliest(rows,'Date')['Title']['raw']=='First'
assert sort_by(rows,'Price')[0]['Price']['typed']['amount']==3
assert pick(where(rows,Title='Latest'),'Title')==[{'Title':rows[1]['Title']}]
assert parse_date('06/11/2026','en-GB')=='2026-11-06'
assert parse_money('1.234,50 €','de-DE')['amount']==1234.5
done(latest(rows,'Date')['Title']['raw'])
"#,
    );
}

#[test]
#[ignore = "typed conformance: needs disposable stock Chromium"]
fn typed_control_brief_state_and_effect_evidence() {
    let run = Run::new("typed_control_brief_state_and_effect_evidence");
    run.start();
    let result = typed_program(
        &run,
        r#"
b=brief()
assert 'checked=false' in b and 'pressed=false' in b and 'expanded=false' in b
assert 'checked=false' in state('checkbox Pink')['states']
click('checkbox Pink')
assert 'checked' in state('checkbox Pink')['states']
click('button Theatre')
assert 'pressed' in state('button Theatre')['states']
assert 'expanded' in state('button Theatre')['states']
select('combobox Season','2025–26')
assert state('combobox Season')['value']=='2025–26'
done(read('paragraph'))
"#,
    );
    let actions = result["action_outcomes"].as_array().unwrap();
    let checkbox = actions
        .iter()
        .find(|a| a["target"].as_str().is_some_and(|t| t.contains("Pink")))
        .unwrap();
    assert!(
        checkbox["before"]["states"]
            .as_array()
            .unwrap()
            .contains(&json!("checked=false")),
        "{checkbox}"
    );
    assert!(
        checkbox["after"]["states"]
            .as_array()
            .unwrap()
            .contains(&json!("checked")),
        "{checkbox}"
    );
    assert_eq!(checkbox["state"], checkbox["after"]);
}

#[test]
#[ignore = "typed conformance: needs disposable stock Chromium"]
fn typed_platform_functions_on_first_look() {
    let run = Run::new("typed_platform_functions_on_first_look");
    run.start();
    let atlas = run.root.join("data/webjit/atlas");
    let record = json!({"origin":"https://seed.test","request":{"url":"https://seed.test/wp-json/wp/v2/posts?search=book","method":"GET","headers":{}},"response":{"status":200,"mime":"application/json","headers":{"X-Powered-By":"WordPress"},"body":"[{\"id\":1,\"title\":\"Book\"}]"}});
    tokio::runtime::Runtime::new()
        .unwrap()
        .block_on(webjit_jit::ingest::compile_host(
            &[record],
            &atlas.join("seed.test"),
        ))
        .unwrap();
    let shared = fs::read(atlas.join(".platforms/wordpress/endpoints.json")).unwrap();
    let url = format!("{}/typed/index.html", run.server.base);
    assert!(!atlas.join("127.0.0.1").exists());
    let brief = run.cli_jit(&["look", &url], true);
    let text = brief["text"].as_str().unwrap();
    assert!(text.contains("sdk:") && text.contains("site."), "{text}");
    let section = text
        .split("sdk:")
        .nth(1)
        .unwrap()
        .split("sources:")
        .next()
        .unwrap();
    assert!(section.chars().count() <= 500, "{section}");
    assert_eq!(
        fs::read(atlas.join(".platforms/wordpress/endpoints.json")).unwrap(),
        shared
    );
    let identities: Value =
        serde_json::from_slice(&fs::read(atlas.join("127.0.0.1/platform.json")).unwrap()).unwrap();
    assert_eq!(identities[&run.server.base]["id"], "wordpress");
}

fn exec_error_program(run: &Run, source: &str) -> Value {
    let path = run.root.join("regression.py");
    fs::write(&path, source.replace("FIXTURE", &run.server.base)).unwrap();
    run.cli(&["program", path.to_str().unwrap()])
}

#[test]
#[ignore = "conformance: needs disposable stock Chromium"]
fn exec_errors_continuous_activity_has_absolute_ceiling() {
    let run = Run::new("exec_errors_continuous_activity");
    run.start();
    let started = Instant::now();
    let look = run.cli(&[
        "look",
        &format!("{}/exec_errors/never_quiet.html", run.server.base),
    ]);
    assert!(
        started.elapsed() < Duration::from_secs(17),
        "look exceeded its absolute wall: {look}"
    );
    let text = look["text"].as_str().unwrap();
    assert!(
        text.contains("completeness=incomplete") && text.contains("reason=budget"),
        "{look}"
    );
    let started = Instant::now();
    let result = exec_error_program(&run, "wait(timeout=100000)\ndone('ready')");
    assert!(
        started.elapsed() < Duration::from_secs(63),
        "program exceeded its absolute wall: {result}"
    );
    assert_eq!(result["success"], false, "{result}");
    assert!(
        result["error"].as_str().unwrap().contains("budget"),
        "{result}"
    );
}

#[test]
#[ignore = "conformance: needs disposable stock Chromium"]
fn exec_errors_tabs_custom_buttons_and_js_navigation() {
    let run = Run::new("exec_errors_controls");
    run.start();
    let result = exec_error_program(
        &run,
        r#"navigate('FIXTURE/exec_errors/controls.html')
click('tab "Rules & Cancellations"')
wait(timeout=3)
assert 'selected' in state('tab "Rules & Cancellations"')['states']
assert read('tabpanel') == 'Rules and cancellation policy'
click('tab "Ratings & Reviews"')
wait(ms=3000)
assert 'selected' in state('tab "Ratings & Reviews"')['states']
assert read('tabpanel') == 'Five star reviews sorted by helpfulness'
click('button "1Y"')
wait(3)
assert 'pressed' in state('button "1Y"')['states']
assert 'Yearly chart selected' in read('main')
click('link "First top news"')
wait(url='*destination.html')
done(read('heading'))"#,
    );
    assert_eq!(result["success"], true, "{result}");
    assert_eq!(result["answer"], "NEWS-OPENED", "{result}");
}

#[test]
#[ignore = "conformance: needs disposable stock Chromium"]
fn exec_errors_oversized_atlas_never_blocks_actions() {
    let run = Run::new("exec_errors_oversized_atlas");
    run.start();
    let atlas = run.root.join("data/webjit/atlas/127.0.0.1");
    fs::create_dir_all(&atlas).unwrap();
    fs::write(atlas.join("sdk.py"), "# legacy SDK").unwrap();
    fs::write(atlas.join("sdk.monty.py"), "# legacy SDK").unwrap();
    File::create(atlas.join("endpoints.json"))
        .unwrap()
        .set_len((webjit_program::sdk::ATLAS_BYTES + 1) as u64)
        .unwrap();
    let result = exec_error_program(&run, "navigate('FIXTURE/exec_errors/controls.html')\nclick('tab Ratings & Reviews')\ndone(read('tabpanel'))");
    assert_eq!(result["success"], true, "{result}");
    assert_eq!(
        result["answer"], "Five star reviews sorted by helpfulness",
        "{result}"
    );
}

#[test]
#[ignore = "conformance: needs disposable stock Chromium"]
fn exec_errors_truncated_fetch_cannot_prove_date_range() {
    let run = Run::new("exec_errors_truncated_range");
    run.start();
    let result = exec_error_program(&run, "navigate('FIXTURE/exec_errors/controls.html')\nr=fetch('FIXTURE/exec_errors/oversized.json')\nassert r['completeness']['complete'] == False\nread('tabpanel')\ndone('Availability from March 1 through March 31, 2027')");
    assert_eq!(result["success"], false, "{result}");
    assert!(
        result["error"].as_str().unwrap().contains("incomplete"),
        "{result}"
    );
    assert!(
        result["observations"]
            .as_array()
            .unwrap()
            .iter()
            .any(|o| o["kind"] == "fetch"
                && o["completeness"]["complete"] == false
                && o["completeness"]["reason"] == "budget"),
        "{result}"
    );
}

#[test]
#[ignore = "conformance: needs disposable stock Chromium"]
fn exec_errors_partial_brief_cannot_prove_date_range() {
    let run = Run::new("exec_errors_brief_range");
    run.start();
    let result = exec_error_program(&run, "navigate('FIXTURE/long_article/index.html')\nt=brief()\nassert 'completeness=partial' in t\ndone('Availability through March 31, 2027')");
    assert_eq!(result["success"], false, "{result}");
    assert!(
        result["error"]
            .as_str()
            .unwrap()
            .contains("incomplete brief"),
        "{result}"
    );
}

#[test]
#[ignore = "conformance: needs disposable stock Chromium"]
fn exec_errors_next_page_requires_observed_end() {
    let run = Run::new("exec_errors_pagination");
    run.start();
    for answer in ["1 program: PROGRAM-A", "All programs: PROGRAM-A"] {
        let result = exec_error_program(
            &run,
            &format!(
                "navigate('FIXTURE/exec_errors/pagination.html')\nt=read('main')\ndone('{answer}')"
            ),
        );
        assert_eq!(result["success"], false, "{result}");
        assert!(
            result["error"]
                .as_str()
                .unwrap()
                .contains("incomplete more_pages"),
            "{result}"
        );
    }
    let result = exec_error_program(
        &run,
        "click('button Next Page')\nt=read('main')\ndone('All programs on final page: PROGRAM-B')",
    );
    assert_eq!(result["success"], true, "{result}");
}

#[test]
#[ignore = "conformance: needs disposable stock Chromium"]
fn exec_errors_cookie_bootstrap_redirect_is_not_cached() {
    let run = Run::new("exec_errors_cookie_redirect");
    run.start();
    let result = exec_error_program(
        &run,
        "navigate('FIXTURE/exec_errors/cookie-loop')\ndone(read('heading'))",
    );
    assert_eq!(result["success"], true, "{result}");
    assert_eq!(result["answer"], "COOKIE-READY", "{result}");
}

#[test]
#[ignore = "conformance: needs disposable stock Chromium"]
fn exec_errors_new_tab_link_follows_in_managed_tab() {
    let run = Run::new("exec_errors_new_tab");
    run.start();
    let result = exec_error_program(&run, "navigate('FIXTURE/exec_errors/new_tab.html')\nclick('link Open article')\nwait(timeout=3)\nassert js('window.opener === null')\ndone(read('heading'))");
    assert_eq!(result["success"], true, "{result}");
    assert_eq!(result["answer"], "NEWS-OPENED", "{result}");
    let result = exec_error_program(&run, "navigate('FIXTURE/exec_errors/new_tab.html')\nclick('link Cancelled article')\ndone(read('paragraph'))");
    assert_eq!(result["success"], false, "{result}");
    assert!(
        result["action_outcomes"]
            .as_array()
            .unwrap()
            .iter()
            .any(|a| a["kind"] == "click" && a["outcome"] == "no_effect"),
        "a temporary target rewrite cannot manufacture an effect: {result}"
    );
}
