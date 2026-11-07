//! Subprocess coverage keeps fake first-run paths and CDP preferences isolated.
use super::*;
use std::{path::Path, process::Output};

fn cli(root: &Path, args: &[&str]) -> Output {
    let binary = std::env::current_exe()
        .unwrap()
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .join("webjit");
    let mut command = Command::new(binary);
    command
        .env_clear()
        .env("PATH", std::env::var_os("PATH").unwrap_or_default())
        .env("HOME", root.join("home"))
        .env("XDG_CONFIG_HOME", root.join("config"))
        .env("XDG_CACHE_HOME", root.join("cache"))
        .env("XDG_DATA_HOME", root.join("data"))
        .env("XDG_STATE_HOME", root.join("state"))
        .env("XDG_RUNTIME_DIR", root.join("run"))
        .env(
            "WEBJIT_CHROMIUM",
            root.join("missing Chrome.app/Contents/MacOS/Chrome"),
        )
        .env("WEBJIT_JIT", "0")
        .args(["--json"])
        .args(args);
    command.output().unwrap()
}
fn value(output: Output) -> Value {
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    serde_json::from_slice(&output.stdout).unwrap()
}

#[test]
fn first_tool_surfaces_prewarm_failure_and_removed_foreground_is_rejected() {
    let root = tempfile::tempdir().unwrap();
    let started = cli(root.path(), &["browser", "start", "--headless"]);
    assert!(!started.status.success());
    let error = String::from_utf8_lossy(&started.stdout);
    assert!(
        error.contains("WEBJIT_CHROMIUM") && error.contains("set it to a Chrome binary"),
        "{error}"
    );
    let tool = cli(root.path(), &["look", "data:text/html,hello"]);
    assert!(!tool.status.success());
    let error = String::from_utf8_lossy(&tool.stdout);
    assert!(
        error.contains("Previous browser startup failed") && error.contains("browser start"),
        "{error}"
    );
    assert!(!root.path().join("state/webjit/start-error.json").exists());
    assert!(!cli(root.path(), &["browser", "foreground", "on"])
        .status
        .success());
}

#[test]
fn browser_cleanup_is_explicit_confined_and_refuses_a_live_owner() {
    let root = tempfile::tempdir().unwrap();
    for directory in [
        "data/webjit/profile",
        "data/webjit/chrome/v1",
        "data/webjit/browser/v1",
        "system",
    ] {
        fs::create_dir_all(root.path().join(directory)).unwrap();
        fs::write(
            root.path().join(directory).join("sentinel"),
            b"retained data",
        )
        .unwrap();
    }
    let doctor = value(cli(root.path(), &["doctor"]));
    let categories = &doctor["storage"]["categories_bytes"];
    assert_eq!(categories["browser profile (cookies/storage)"], 13);
    assert_eq!(
        categories["browser downloads (installed Chrome builds)"],
        26
    );
    let state = root.path().join("state/webjit");
    fs::create_dir_all(&state).unwrap();
    let pid = std::process::id();
    fs::write(
        state.join("browser.json"),
        serde_json::to_vec(&State {
            pid,
            port: 39999,
            profile: root.path().join("data/webjit/profile"),
            start_ticks: birth(pid).unwrap(),
            headless: true,
            browser_kind: Some(Kind::Stock),
        })
        .unwrap(),
    )
    .unwrap();
    let refused = cli(
        root.path(),
        &["browser", "clean", "--profile", "--downloads"],
    );
    assert!(!refused.status.success());
    assert!(String::from_utf8_lossy(&refused.stdout).contains("browser stop"));
    fs::remove_file(state.join("browser.json")).unwrap();
    assert!(!cli(root.path(), &["browser", "clean"]).status.success());
    value(cli(root.path(), &["browser", "clean", "--downloads"]));
    assert!(!root.path().join("data/webjit/chrome").exists());
    assert!(!root.path().join("data/webjit/browser").exists());
    assert!(root.path().join("data/webjit/profile/sentinel").exists());
    value(cli(root.path(), &["browser", "clean", "--profile"]));
    assert!(!root.path().join("data/webjit/profile").exists());
    assert!(root.path().join("system/sentinel").exists());
}

#[tokio::test]
#[ignore = "requires disposable stock Chromium at WEBJIT_CDP"]
async fn attach_stop_detach_and_doctor_preserve_external_browser_and_tabs() -> Result<()> {
    let endpoint = std::env::var("WEBJIT_CDP")?;
    let browser = webjit_cdp::Browser::connect(&endpoint).await?;
    let anchor = browser.new_target("about:blank", false).await?;
    let result = async {
        let page = browser.attach(&anchor).await?;
        page.eval("document.title='External anchor';window.proof=73")
            .await?;
        let before = browser
            .targets()
            .await?
            .into_iter()
            .map(|t| t.id)
            .collect::<std::collections::BTreeSet<_>>();
        let root = tempfile::tempdir()?;
        let attached = value(cli(root.path(), &["browser", "attach", &endpoint]));
        assert!(attached["authority"]
            .as_str()
            .unwrap()
            .contains("signed-in accounts"));
        let doctor = value(cli(root.path(), &["doctor"]));
        assert_eq!(doctor["mode"], "attached");
        assert!(doctor["authority"]
            .as_str()
            .unwrap()
            .contains("Remote endpoints"));
        assert!(!cli(root.path(), &["browser", "start"]).status.success());
        value(cli(root.path(), &["browser", "stop"]));
        value(cli(root.path(), &["browser", "detach"]));
        let after = browser
            .targets()
            .await?
            .into_iter()
            .map(|t| t.id)
            .collect::<std::collections::BTreeSet<_>>();
        assert_eq!(before, after);
        assert_eq!(page.eval("window.proof").await?, 73);
        assert_eq!(page.eval("document.title").await?, "External anchor");
        Ok(())
    }
    .await;
    browser.close_target(&anchor).await?;
    result
}

#[tokio::test]
#[ignore = "requires disposable stock Chromium at WEBJIT_CDP; loopback-only prefetch"]
async fn unsettled_prefetch_does_not_publish_session_or_keep_its_target() -> Result<()> {
    use std::{
        io::{Read, Write},
        sync::{
            atomic::{AtomicBool, Ordering},
            Arc,
        },
    };
    let endpoint = std::env::var("WEBJIT_CDP")?;
    let browser = webjit_cdp::Browser::connect(&endpoint).await?;
    let before = browser
        .targets()
        .await?
        .into_iter()
        .map(|t| t.id)
        .collect::<std::collections::BTreeSet<_>>();
    let listener = std::net::TcpListener::bind("127.0.0.1:0")?;
    listener.set_nonblocking(true)?;
    let url = format!("http://{}/", listener.local_addr()?);
    let stop = Arc::new(AtomicBool::new(false));
    let stopped = stop.clone();
    let worker = std::thread::spawn(move || {
        while !stopped.load(Ordering::Relaxed) {
            if let Ok((mut stream, _)) = listener.accept() {
                let _ = stream.set_read_timeout(Some(Duration::from_secs(1)));
                let _ = stream.read(&mut [0; 8192]);
                // Force settle's explicit false path independently of load-scaled
                // budgets or the helper's outer timeout.
                let body = "<script>Object.defineProperty(window,'__webjitQuiet',{value:null,writable:false,configurable:false})</script><title>Never ready</title><main aria-busy=true>Loading</main>";
                let _ = write!(
                    stream,
                    "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                    body.len()
                );
            } else {
                std::thread::sleep(Duration::from_millis(5));
            }
        }
    });
    let root = tempfile::tempdir()?;
    let output = cli(root.path(), &["--cdp", &endpoint, "prefetch", &url]);
    stop.store(true, Ordering::Relaxed);
    worker.join().unwrap();
    assert!(output.status.success());
    let record: Value = serde_json::from_slice(&fs::read(
        root.path().join("state/webjit/prefetch/latest.json"),
    )?)?;
    assert_eq!(record["outcome"], "error", "{record}");
    assert!(
        record["error"].as_str().unwrap().contains("did not settle"),
        "{record}"
    );
    for entry in fs::read_dir(root.path().join("run"))?.flatten() {
        for state in fs::read_dir(entry.path())?.flatten() {
            assert_ne!(
                state.file_name(),
                "64656661756c74.json",
                "unsettled session published"
            );
        }
    }
    let after = browser
        .targets()
        .await?
        .into_iter()
        .map(|t| t.id)
        .collect::<std::collections::BTreeSet<_>>();
    assert_eq!(
        before, after,
        "speculative target leaked or existing tabs changed"
    );
    Ok(())
}
