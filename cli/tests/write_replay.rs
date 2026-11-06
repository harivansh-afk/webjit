//! Real form submission, stored and then replayed through the CLI registry.
use serde_json::Value;
use std::{
    fs,
    io::{Read, Write},
    net::TcpListener,
    path::PathBuf,
    process::{Command, Stdio},
    sync::{
        atomic::{AtomicUsize, Ordering},
        Arc,
    },
    thread,
    time::{Duration, Instant},
};

struct Browser {
    root: PathBuf,
}
impl Browser {
    fn command(&self, args: &[&str]) -> Value {
        let mut child = Command::new(env!("CARGO_BIN_EXE_webjit"))
            .args(["--json", "--session", "write-contract"])
            .args(args)
            .env_remove("WEBJIT_CDP")
            .env_remove("WEBJIT_SESSION")
            .env("WEBJIT_CHROMIUM", "chromium")
            .env("WEBJIT_JIT", "0")
            .env("XDG_DATA_HOME", self.root.join("data"))
            .env("XDG_STATE_HOME", self.root.join("state"))
            .env("XDG_RUNTIME_DIR", self.root.join("run"))
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        let start = Instant::now();
        while child.try_wait().unwrap().is_none() {
            if start.elapsed() > Duration::from_secs(45) {
                child.kill().unwrap();
                panic!("CLI timeout: {args:?}");
            }
            thread::sleep(Duration::from_millis(10));
        }
        let output = child.wait_with_output().unwrap();
        if args.first() == Some(&"do") {
            return serde_json::json!({"success":output.status.success(),"text":String::from_utf8_lossy(&output.stdout)});
        }
        serde_json::from_slice(&output.stdout).unwrap_or_else(|_| {
            panic!(
                "{} {}",
                String::from_utf8_lossy(&output.stdout),
                String::from_utf8_lossy(&output.stderr)
            )
        })
    }
}
impl Drop for Browser {
    fn drop(&mut self) {
        let _ = self.command(&["browser", "stop"]);
    }
}
#[test]
#[ignore = "starts isolated stock Chromium and a local form server"]
fn local_form_submission_replays_from_registry_with_live_effect_check() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    listener.set_nonblocking(true).unwrap();
    let url = format!("http://{}/", listener.local_addr().unwrap());
    let submissions = Arc::new(AtomicUsize::new(0));
    let stopped = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let changed = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let changed_form = changed.clone();
    let (count, stop) = (submissions.clone(), stopped.clone());
    let server = thread::spawn(move || {
        while !stop.load(Ordering::SeqCst) {
            let Ok((mut stream, _)) = listener.accept() else {
                thread::sleep(Duration::from_millis(5));
                continue;
            };
            stream
                .set_read_timeout(Some(Duration::from_secs(2)))
                .unwrap();
            let mut request = [0; 8192];
            let n = stream.read(&mut request).unwrap_or(0);
            let post = request[..n].starts_with(b"POST /submitted ");
            if post {
                count.fetch_add(1, Ordering::SeqCst);
            }
            let body = if post {
                "<!doctype html><title>Saved</title><main>Submitted</main>"
            } else if changed_form.load(Ordering::SeqCst) {
                "<!doctype html><title>Form</title><main><p>Revised form</p><form method=post action=/submitted><label>Message<input name=message></label><button>Submit</button></form></main>"
            } else {
                "<!doctype html><title>Form</title><main><form method=post action=/submitted><label>Message<input name=message></label><button>Submit</button></form></main>"
            };
            let response=format!("HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",body.len());
            let _ = stream.write_all(response.as_bytes());
        }
    });
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../.local/write-replay")
        .join(format!(
            "{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
    for dir in ["data", "state", "run"] {
        fs::create_dir_all(root.join(dir)).unwrap();
    }
    let browser = Browser { root };
    let preferred = TcpListener::bind("127.0.0.1:19223").ok();
    assert_eq!(
        browser.command(&["browser", "start", "--headless"])["running"],
        true
    );
    drop(preferred);
    let program=format!("navigate({url:?})\nexpect_url({url:?})\nexpect('button \"Submit\"')\nfill('textbox Message', 'Hello')\nclick('button \"Submit\"')\ndone(read('main'))\n");
    let file = browser.root.join("submit.py");
    fs::write(&file, &program).unwrap();
    let task = format!("Submit the form at {url}");
    let first = browser.command(&["do", file.to_str().unwrap(), "--task", &task]);
    println!(
        "PROGRAM\n{program}\nFIRST {}",
        serde_json::to_string_pretty(&first).unwrap()
    );
    assert_eq!(first["success"], true, "{first}");
    assert!(first["text"]
        .as_str()
        .unwrap()
        .contains("write contract: recorded"));
    assert_eq!(submissions.load(Ordering::SeqCst), 1);
    let second = browser.command(&["do", file.to_str().unwrap(), "--task", &task]);
    println!(
        "REGISTRY_REPLAY {}",
        serde_json::to_string_pretty(&second).unwrap()
    );
    assert_eq!(second["success"], true, "{second}");
    let text = second["text"].as_str().unwrap();
    assert!(
        text.lines().any(|line| line.starts_with("replayed (")),
        "{text}"
    );
    assert!(text.contains("write contract: checked"), "{text}");
    assert_eq!(submissions.load(Ordering::SeqCst), 2);
    changed.store(true, Ordering::SeqCst);
    let third = browser.command(&["do", file.to_str().unwrap(), "--task", &task]);
    println!(
        "CHANGED_FORM {}",
        serde_json::to_string_pretty(&third).unwrap()
    );
    assert_eq!(third["success"], false, "{third}");
    let text = third["text"].as_str().unwrap();
    assert!(
        text.contains("DEOPT at step") && text.contains("write contract missing or target changed"),
        "{text}"
    );
    assert_eq!(
        submissions.load(Ordering::SeqCst),
        2,
        "changed form must deopt before submitting"
    );
    println!("PASS first_visit_submitted=true submissions=2 registry_replayed=true live_contract_checked=true changed_form_deopt=true");
    drop(browser);
    stopped.store(true, Ordering::SeqCst);
    server.join().unwrap();
}
