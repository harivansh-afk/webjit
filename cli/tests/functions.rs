//! Offline browser acceptance for evidence-linked endpoint publication and tier memory.
mod support;
use serde_json::{json, Value};
use std::{
    fs,
    io::{Read, Write},
    net::TcpListener,
    path::PathBuf,
    process::Command,
    sync::{
        atomic::{AtomicBool, AtomicUsize, Ordering},
        Arc,
    },
    time::Duration,
};
struct Run {
    root: PathBuf,
    next: AtomicUsize,
}
impl Run {
    fn cli(&self, args: &[&str]) -> Value {
        let value = self.try_cli(args);
        assert_eq!(value["ok"], true, "{value}");
        value
    }
    fn try_cli(&self, args: &[&str]) -> Value {
        let mut command = Command::new(env!("CARGO_BIN_EXE_webjit"));
        support::isolated(&mut command, &self.root)
            .args(["--json"])
            .args(args)
            .env("WEBJIT_CHROMIUM", support::browser().unwrap())
            .env("WEBJIT_JIT", "1");
        let label = format!("command-{}", self.next.fetch_add(1, Ordering::Relaxed));
        let output =
            support::capture(&mut command, &self.root, &label, Duration::from_secs(80)).unwrap();
        let value: Value = serde_json::from_slice(&output.stdout)
            .unwrap_or_else(|e| panic!("{e}: {}", output.diagnostic()));
        value
    }
}
impl Drop for Run {
    fn drop(&mut self) {
        let mut command = Command::new(env!("CARGO_BIN_EXE_webjit"));
        support::isolated(&mut command, &self.root).args(["browser", "stop"]);
        let _ = support::capture(&mut command, &self.root, "stop", Duration::from_secs(15));
        let _ = support::stop_fallback(&self.root);
    }
}
#[test]
#[ignore = "starts isolated stock Chromium and ephemeral local HTTP fixture"]
fn endpoint_rows_must_contribute_and_working_page_tier_is_remembered() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    listener.set_nonblocking(true).unwrap();
    let url = format!(
        "http://127.0.0.1:{}/",
        listener.local_addr().unwrap().port()
    );
    let direct = Arc::new(AtomicUsize::new(0));
    let direct_requests = direct.clone();
    let stop = Arc::new(AtomicBool::new(false));
    let stopping = stop.clone();
    let server = std::thread::spawn(move || {
        let mut workers = Vec::new();
        while !stopping.load(Ordering::Relaxed) {
            let Ok((mut stream, _)) = listener.accept() else {
                std::thread::sleep(Duration::from_millis(5));
                continue;
            };
            let direct_requests = direct_requests.clone();
            workers.push(std::thread::spawn(move || {
            stream
                .set_read_timeout(Some(Duration::from_secs(2)))
                .unwrap();
            let mut bytes = Vec::new();
            let mut buffer = [0; 4096];
            while bytes.len() < 16384 {
                match stream.read(&mut buffer) {
                    Ok(0) | Err(_) => break,
                    Ok(n) => bytes.extend_from_slice(&buffer[..n]),
                }
                if bytes.windows(4).any(|w| w == b"\r\n\r\n") { break; }
            }
            if bytes.is_empty() { return; }
            let request = String::from_utf8_lossy(&bytes).to_lowercase();
            let (mime, body) = if request.starts_with("get /api ") {
                if request.contains("sec-ch-ua:") {
                    (
                        "application/json",
                        "[{\"title\":\"FUNCTION-ROW-17\",\"price\":42}]",
                    )
                } else {
                    direct_requests.fetch_add(1, Ordering::Relaxed);
                    ("application/json", "{\"drift\":true}")
                }
            } else {
                ("text/html", "<title>Functions</title><main><h1>DOM-ONLY-23</h1><a href='/details'>Next</a></main><script id=fixture-data type=application/json>{\"items\":[{\"label\":\"PUBLISHED-ROW-19\"}]}</script><script>fetch('/api').then(r=>r.json())</script>")
            };
            let response = format!("HTTP/1.1 200 OK\r\nContent-Type: {mime}\r\nCache-Control: no-store\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",body.len());
            let _ = stream.write_all(response.as_bytes());
            }));
        }
        for worker in workers {
            worker.join().unwrap();
        }
    });
    let run = Run {
        root: support::unique_root("function-tiers"),
        next: AtomicUsize::new(0),
    };
    for dir in ["home", "data", "state", "run", "config", "cache"] {
        fs::create_dir_all(run.root.join(dir)).unwrap();
    }
    run.cli(&["browser", "start", "--headless"]);
    let file = run.root.join("program.py");
    let task = format!("Read data at {url}");
    fs::write(
        &file,
        format!("navigate({url:?})\nrequests('/api')\ndone(read('main'))"),
    )
    .unwrap();
    run.cli(&["do", file.to_str().unwrap(), "--task", &task]);
    let cold = run.cli(&["look", &url]);
    // The program itself is a saved capability; the recorded endpoint is not yet.
    assert!(
        !cold["text"].as_str().unwrap().contains("get_price_title("),
        "{cold}"
    );
    fs::write(
        &file,
        format!("navigate({url:?})\nr=requests('/api')\ndone(r[0]['body'])"),
    )
    .unwrap();
    let answered = run.cli(&["do", file.to_str().unwrap(), "--task", &task]);
    assert!(
        answered["answer"]
            .as_str()
            .unwrap()
            .contains("FUNCTION-ROW-17"),
        "{answered}"
    );
    let hint = run.cli(&["look", &url]);
    assert!(
        hint["text"].as_str().unwrap().contains("get_price_title("),
        "{hint}"
    );
    let first = run.cli(&["run", "get_price_title"]);
    assert!(
        first["answer"]
            .as_str()
            .unwrap()
            .contains("FUNCTION-ROW-17"),
        "{first}"
    );
    assert_eq!(
        first["function_events"][0]["tier"],
        json!("page"),
        "{first}"
    );
    let count = direct.load(Ordering::Relaxed);
    assert_eq!(count, 1);
    let second = run.cli(&["run", "get_price_title"]);
    assert_eq!(second["function_events"][0]["tier"], "page", "{second}");
    assert_eq!(
        direct.load(Ordering::Relaxed),
        count,
        "working page tier must skip failed process HTTP"
    );
    let stats = run.cli(&["functions", "--site", &url]);
    assert!(stats["functions"]
        .as_array()
        .unwrap()
        .iter()
        .any(|f| f["name"] == "get_price_title"
            && f["stats"]["tier"] == "page"
            && f["stats"]["uses"] == 2));
    fs::write(&file, "matches=functions('label')\nassert len(matches)>0\ndone(site.read_hydration_items_label())").unwrap();
    let published = run.cli(&["do", file.to_str().unwrap(), "--task", &task]);
    assert!(
        published["answer"]
            .as_str()
            .unwrap()
            .contains("PUBLISHED-ROW-19"),
        "{published}"
    );
    fs::write(
        &file,
        format!("navigate({url:?})\nclick('link \"Next\"')\nraise ValueError('repair')"),
    )
    .unwrap();
    let failed = run.try_cli(&["do", file.to_str().unwrap(), "--task", &task]);
    assert_eq!(failed["success"], false, "{failed}");
    fs::write(&file, "done(read('heading'),save='after_repair')").unwrap();
    let repaired = run.cli(&["do", file.to_str().unwrap(), "--task", &task]);
    assert_eq!(repaired["saved"], "after_repair", "{repaired}");
    assert_eq!(run.cli(&["run", "after_repair"])["answer"], "DOM-ONLY-23");
    fs::write(&file, "done(read('heading'),save='dom_heading')").unwrap();
    let saved = run.cli(&["do", file.to_str().unwrap(), "--task", &task]);
    assert_eq!(saved["saved"], "dom_heading", "{saved}");
    let fresh = run.cli(&["--session", "fresh", "run", "dom_heading"]);
    assert_eq!(fresh["answer"], "DOM-ONLY-23", "{fresh}");
    drop(run);
    stop.store(true, Ordering::Relaxed);
    server.join().unwrap();
}
