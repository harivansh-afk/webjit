//! Hook refusal happens before browser discovery, startup, or a CDP connection.
use std::{
    collections::BTreeMap,
    fs,
    io::Write,
    net::TcpListener,
    process::{Command, Stdio},
};

#[test]
fn write_and_legacy_hooks_emit_only_a_note_without_browser_actions() {
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../.local/hook-safety")
        .join(format!("hermetic-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root).unwrap();
    let registry = webjit_registry::Registry::open(root.join("data/webjit/registry"));
    let task = "Submit Hello at https://example.test/";
    let new_task = "Submit Goodbye at https://example.test/";
    let path = registry
        .store(
            task,
            "fill('textbox', 'Hello', submit=True)\ndone(read('main'))",
            &BTreeMap::from([("submitted".into(), "read".into())]),
        )
        .unwrap();
    let id = registry.nearest("https://example.test/", task, 1)[0]
        .id
        .clone();
    assert!(registry.bind(&id, &BTreeMap::new()).is_ok());
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    listener.set_nonblocking(true).unwrap();
    let cdp = format!("http://{}", listener.local_addr().unwrap());
    let marker = root.join("browser-started");
    let fake_browser = root.join("chromium");
    fs::write(
        &fake_browser,
        format!("#!/bin/sh\ntouch '{}'\nexit 1\n", marker.display()),
    )
    .unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&fake_browser, fs::Permissions::from_mode(0o700)).unwrap();
    }
    for legacy in [false, true] {
        if legacy {
            let mut cap: serde_json::Value =
                serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
            cap.as_object_mut().unwrap().remove("writes");
            fs::write(&path, serde_json::to_vec(&cap).unwrap()).unwrap();
        }
        for attached in [false, true] {
            let mut command = Command::new(env!("CARGO_BIN_EXE_webjit"));
            command
                .env_remove("WEBJIT_CDP")
                .env_remove("WEBJIT_SESSION")
                .env("WEBJIT_CHROMIUM", &fake_browser)
                .env("XDG_DATA_HOME", root.join("data"))
                .env("XDG_STATE_HOME", root.join("state"))
                .env("XDG_RUNTIME_DIR", root.join("run"));
            if attached {
                command.args(["--cdp", &cdp]);
            }
            let mut child = command
                .args(["hook", "prompt"])
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .stderr(Stdio::piped())
                .spawn()
                .unwrap();
            child
                .stdin
                .take()
                .unwrap()
                .write_all(
                    serde_json::to_string(&serde_json::json!({"prompt":new_task}))
                        .unwrap()
                        .as_bytes(),
                )
                .unwrap();
            let output = child.wait_with_output().unwrap();
            assert!(output.status.success(), "{:?}", output);
            let note = String::from_utf8(output.stdout).unwrap();
            let kinds = if legacy { "unknown" } else { "fill, submit" };
            assert_eq!(note, format!("webjit has a saved program for this task that performs writes ({kinds}); it was not run. Call do(task=..., reuse='{id}') to run it under write contracts.\n"));
            assert!(!marker.exists(), "hook started Chrome");
            assert!(
                matches!(listener.accept(), Err(e) if e.kind() == std::io::ErrorKind::WouldBlock),
                "hook connected to CDP"
            );
            assert!(
                !root.join("run").exists(),
                "hook entered browser/session startup"
            );
        }
    }
    fs::remove_dir_all(root).unwrap();
}

#[test]
#[ignore = "requires disposable Chromium at WEBJIT_CDP; stores and submits a local form"]
fn hook_refuses_form_and_confirmed_reuse_checks_the_write_contract() {
    use std::{
        io::Read,
        sync::{
            atomic::{AtomicBool, AtomicUsize, Ordering},
            Arc,
        },
        thread,
        time::Duration,
    };
    let cdp = std::env::var("WEBJIT_CDP").expect("set WEBJIT_CDP to an isolated browser");
    assert!(!cdp.contains(":19222"), "daily browser is off limits");
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../.local/hook-safety")
        .join(format!("live-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    for dir in ["data", "state", "run"] {
        fs::create_dir_all(root.join(dir)).unwrap();
    }
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    listener.set_nonblocking(true).unwrap();
    let url = format!("http://{}/", listener.local_addr().unwrap());
    let submissions = Arc::new(AtomicUsize::new(0));
    let stopping = Arc::new(AtomicBool::new(false));
    let (count, stop) = (submissions.clone(), stopping.clone());
    let server = thread::spawn(move || {
        while !stop.load(Ordering::SeqCst) {
            let Ok((mut socket, _)) = listener.accept() else {
                thread::sleep(Duration::from_millis(5));
                continue;
            };
            socket
                .set_read_timeout(Some(Duration::from_secs(2)))
                .unwrap();
            let mut buf = [0; 8192];
            let n = socket.read(&mut buf).unwrap_or(0);
            let post = buf[..n].starts_with(b"POST /submitted ");
            if post {
                count.fetch_add(1, Ordering::SeqCst);
            }
            let body = if post {
                "<title>Saved</title><main>Submitted</main>"
            } else {
                "<title>Form</title><main><form method=post action=/submitted><label>Message<input name=message></label><button>Submit</button></form></main>"
            };
            let _ = write!(socket, "HTTP/1.1 200 OK\r\nContent-Type: text/html\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len());
        }
    });
    let command = |args: &[&str], input: Option<&str>| {
        let mut child = Command::new(env!("CARGO_BIN_EXE_webjit"))
            .args(["--cdp", &cdp, "--session", "hook-safety-live"])
            .args(args)
            .env_remove("WEBJIT_SESSION")
            .env("WEBJIT_JIT", "0")
            .env("XDG_DATA_HOME", root.join("data"))
            .env("XDG_STATE_HOME", root.join("state"))
            .env("XDG_RUNTIME_DIR", root.join("run"))
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        if let Some(input) = input {
            child
                .stdin
                .take()
                .unwrap()
                .write_all(input.as_bytes())
                .unwrap();
        }
        drop(child.stdin.take());
        let output = child.wait_with_output().unwrap();
        let text = String::from_utf8(output.stdout).unwrap();
        println!(
            "$ webjit {}\n{text}{}",
            args.join(" "),
            String::from_utf8_lossy(&output.stderr)
        );
        (
            output.status.success(),
            format!("{text}{}", String::from_utf8_lossy(&output.stderr)),
        )
    };
    let program = format!("navigate({url:?})\nfill('textbox Message', 'Hello')\nclick('button Submit')\ndone(read('main'))");
    let task = format!("Submit Hello at {url}");
    let (ok, text) = command(&["do", "--task", &task], Some(&program));
    assert!(ok && text.contains("write contract: recorded"), "{text}");
    assert_eq!(submissions.load(Ordering::SeqCst), 1);
    let registry = webjit_registry::Registry::open(root.join("data/webjit/registry"));
    let bound = registry.find(&task).expect("form program was stored");
    assert_eq!(
        bound.capability.writes,
        vec![
            webjit_registry::WriteKind::Fill,
            webjit_registry::WriteKind::Submit
        ]
    );
    let id = registry.nearest(url.as_str(), &task, 1)[0].id.clone();
    let prompt = serde_json::json!({"prompt":task}).to_string();
    let (ok, note) = command(&["hook", "prompt"], Some(&prompt));
    assert!(
        ok && note.contains("performs writes (fill, submit); it was not run"),
        "{note}"
    );
    assert_eq!(
        submissions.load(Ordering::SeqCst),
        1,
        "hook submitted the form"
    );
    let (ok, brief) = command(&["look", &url, "--task", &task], None);
    assert!(ok && brief.contains("[writes: fill, submit]"), "{brief}");
    assert_eq!(
        submissions.load(Ordering::SeqCst),
        1,
        "look auto-replayed writes"
    );
    let (ok, text) = command(&["do", "--reuse", &id, "--task", &task], None);
    assert!(!ok && text.contains("confirm_writes=True"), "{text}");
    assert_eq!(
        submissions.load(Ordering::SeqCst),
        1,
        "unconfirmed reuse submitted"
    );
    let (ok, text) = command(
        &["do", "--reuse", &id, "--task", &task, "--confirm-writes"],
        None,
    );
    assert!(
        ok && text.contains("write contract: checked") && text.contains("[writes: fill, submit]"),
        "{text}"
    );
    assert_eq!(submissions.load(Ordering::SeqCst), 2);
    println!("PASS hook_submissions=0 look_submissions=0 unconfirmed_submissions=0 confirmed_submissions=1 contracts=checked");
    // Close only the session tab this test created in the disposable browser.
    command(&["close"], None);
    stopping.store(true, Ordering::SeqCst);
    server.join().unwrap();
}
