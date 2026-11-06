//! Speculative tabs are published only after successful navigation and settle.
use anyhow::Result;
use serde_json::{json, Value};
use std::{
    io::{Read, Write},
    os::fd::{AsRawFd, FromRawFd},
    path::{Path, PathBuf},
    time::{Duration, Instant},
};
use webjit_core::Surface;

fn pending(name: &str) -> PathBuf {
    crate::session::path(name).with_extension("prefetch.json")
}
fn read(path: &Path) -> Option<Value> {
    serde_json::from_slice(&std::fs::read(path).ok()?).ok()
}
fn write(path: &Path, value: &Value) -> Result<()> {
    let tmp = path.with_extension(format!("{}.tmp", std::process::id()));
    std::fs::write(&tmp, serde_json::to_vec(value)?)?;
    std::fs::rename(tmp, path)?;
    Ok(())
}
fn root() -> PathBuf {
    crate::browser::state_dir().join("prefetch")
}
pub fn diagnostic() -> Value {
    read(&root().join("latest.json")).unwrap_or(json!({"outcome":"none"}))
}
pub fn note() -> String {
    let d = diagnostic();
    format!(
        "{} / {} ms",
        d["outcome"].as_str().unwrap_or("none"),
        d["ms"].as_u64().unwrap_or(0)
    )
}

/// Poll without owning a lock. After two seconds claim the URL for normal Ops.
/// Publication and claiming use the same short session critical section.
pub async fn handoff(name: &str) -> Result<(std::fs::File, Option<String>)> {
    let start = Instant::now();
    loop {
        let lock = crate::session::lock(name).await?;
        let Some(p) = read(&pending(name)) else {
            return Ok((lock, None));
        };
        if p["outcome"] == "running" && start.elapsed() < Duration::from_secs(2) {
            drop(lock);
            tokio::time::sleep(Duration::from_millis(10)).await;
            continue;
        }
        std::fs::remove_file(pending(name))?;
        let fallback =
            (p["outcome"] != "ok").then(|| p["url"].as_str().unwrap_or_default().to_owned());
        if fallback.is_some() {
            // Abort the speculative network request too: Chrome can serialize
            // same-URL cache requests across tabs. Never wait for helper cleanup.
            if let (Some(endpoint), Some(target)) = (p["cdp"].as_str(), p["target"].as_str()) {
                let _ = tokio::time::timeout(Duration::from_millis(100), async {
                    webjit_cdp::Browser::connect(endpoint)
                        .await?
                        .close_target(target)
                        .await
                })
                .await;
            }
        }
        // Removing the token revokes publication permission. Even a CDP command
        // that completes after cancellation can only affect the speculative tab.
        return Ok((lock, fallback));
    }
}

/// Capture both inherited streams, retaining at most 64 KiB per run, eight runs.
fn capture(path: &Path) -> Result<std::thread::JoinHandle<()>> {
    let mut file = std::fs::File::create(path)?;
    let mut fds = [0; 2];
    anyhow::ensure!(
        unsafe { libc::pipe(fds.as_mut_ptr()) } == 0,
        "cannot create prefetch log pipe"
    );
    for fd in fds {
        unsafe {
            libc::fcntl(fd, libc::F_SETFD, libc::FD_CLOEXEC);
        }
    }
    let mut input = unsafe { std::fs::File::from_raw_fd(fds[0]) };
    let output = unsafe { std::fs::File::from_raw_fd(fds[1]) };
    for fd in [libc::STDOUT_FILENO, libc::STDERR_FILENO] {
        anyhow::ensure!(
            unsafe { libc::dup2(output.as_raw_fd(), fd) } >= 0,
            "cannot redirect prefetch log"
        );
    }
    let reader = std::thread::spawn(move || {
        let mut left = 64 * 1024;
        let mut buf = [0; 4096];
        while let Ok(n) = input.read(&mut buf) {
            if n == 0 {
                break;
            }
            let keep = n.min(left);
            let _ = file.write_all(&buf[..keep]);
            left -= keep;
        }
    });
    Ok(reader)
}

pub async fn run(cdp: Option<&str>, name: &str, raw: &str, notify: bool) -> Result<()> {
    let start = Instant::now();
    let url = reqwest::Url::parse(&if raw.contains("://") {
        raw.to_owned()
    } else {
        format!("https://{raw}")
    })?;
    anyhow::ensure!(
        matches!(url.scheme(), "http" | "https"),
        "Prefetch requires an HTTP(S) URL"
    );
    std::fs::create_dir_all(root())?;
    let id = format!(
        "{}-{}",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)?
            .as_nanos(),
        std::process::id()
    );
    let log = root().join(format!("{id}.log"));
    let mut record =
        json!({"id":id,"url":url.as_str(),"session":name,"outcome":"running","ms":0,"log":log});
    // A process watchdog also covers spawn_blocking browser locks/runtime shutdown.
    // Tokio cancellation alone cannot terminate a blocked flock worker.
    let (done, watchdog) = std::sync::mpsc::channel::<()>();
    let mut expired = record.clone();
    std::thread::spawn(move || {
        if watchdog
            .recv_timeout(Duration::from_secs(8).saturating_sub(start.elapsed()))
            .is_err()
        {
            expired["outcome"] = json!("timeout");
            expired["ms"] = json!(start.elapsed().as_millis() as u64);
            expired["error"] = json!("hard eight-second prefetch deadline");
            let _ = write(&root().join("latest.json"), &expired);
            eprintln!("prefetch timeout: hard eight-second deadline");
            std::process::exit(0);
        }
    });
    {
        let _rotation = crate::browser::lock(root().join("rotation.lock")).await?;
        let mut logs = std::fs::read_dir(root())?
            .filter_map(|e| e.ok().map(|e| e.path()))
            .filter(|p| p.extension().is_some_and(|s| s == "log"))
            .collect::<Vec<_>>();
        logs.sort();
        for old in logs.iter().take(logs.len().saturating_sub(7)) {
            let _ = std::fs::remove_file(old);
        }
        std::fs::File::create(&log)?;
    }
    let lock = crate::session::lock(name).await?;
    write(&pending(name), &record)?;
    write(&root().join("latest.json"), &record)?;
    if notify {
        println!("ready");
        std::io::stdout().flush()?;
    }
    let logger = capture(&log)?;
    drop(lock);
    let mut abandoned = None;
    let work = async {
        eprintln!("prefetch {id}: browser endpoint");
        let endpoint = crate::browser::endpoint(cdp).await?;
        eprintln!("prefetch {id}: connect {endpoint}");
        let browser = std::sync::Arc::new(webjit_cdp::Browser::connect(&endpoint).await?);
        eprintln!("prefetch {id}: create unpublished tab");
        let target = browser
            .new_target("about:blank", crate::browser::attached(&endpoint))
            .await?;
        abandoned = Some((browser.clone(), target.clone()));
        {
            let _lock = tokio::time::timeout(Duration::from_millis(20), crate::session::lock(name))
                .await??;
            anyhow::ensure!(
                read(&pending(name)).is_some_and(|p| p["id"] == id),
                "consumer already claimed session"
            );
            record["cdp"] = json!(endpoint);
            record["target"] = json!(target);
            write(&pending(name), &record)?;
        }
        let prepare = async {
            eprintln!("prefetch {id}: attach {target}");
            let surface = crate::session::attach(&browser, &target, &endpoint).await?;
            eprintln!("prefetch {id}: navigate {url}");
            surface.navigate(url.as_str()).await?;
            surface.settle().await?;
            anyhow::ensure!(
                surface.url().await? != "about:blank",
                "navigation left speculative tab blank"
            );
            Ok::<_, anyhow::Error>(())
        };
        prepare.await?;
        let lock =
            tokio::time::timeout(Duration::from_millis(20), crate::session::lock(name)).await??;
        if read(&pending(name)).is_some_and(|p| p["id"] == id) {
            crate::session::save(
                name,
                &crate::session::Session {
                    target: target.clone(),
                    cdp: endpoint,
                },
            )?;
            record["outcome"] = json!("ok");
            record["ms"] = json!(start.elapsed().as_millis() as u64);
            write(&pending(name), &record)?;
            drop(lock);
            eprintln!("prefetch {id}: published {target}");
            abandoned = None;
            Ok(())
        } else {
            drop(lock);
            Err(anyhow::anyhow!("consumer already claimed session"))
        }
    };
    let canceled = async {
        loop {
            tokio::time::sleep(Duration::from_millis(10)).await;
            if !read(&pending(name)).is_some_and(|p| p["id"] == id) {
                break;
            }
        }
    };
    let result = tokio::time::timeout(
        Duration::from_millis(7800).saturating_sub(start.elapsed()),
        async {
            tokio::select! {
                biased;
                r = work => r,
                _ = canceled => Err(anyhow::anyhow!("consumer took over after two-second wait")),
            }
        },
    )
    .await;
    if let Some((browser, target)) = abandoned {
        let _ =
            tokio::time::timeout(Duration::from_millis(100), browser.close_target(&target)).await;
    }
    match result {
        Ok(Ok(())) => record["outcome"] = json!("ok"),
        Ok(Err(e)) => {
            record["outcome"] = json!("error");
            record["error"] = json!(format!("{e:#}"));
        }
        Err(_) => {
            record["outcome"] = json!("timeout");
            record["error"] = json!("eight-second prefetch deadline");
        }
    }
    record["ms"] = json!(start.elapsed().as_millis() as u64);
    {
        if let Ok(Ok(_lock)) =
            tokio::time::timeout(Duration::from_millis(50), crate::session::lock(name)).await
        {
            if read(&pending(name)).is_some_and(|p| p["id"] == id) {
                write(&pending(name), &record)?;
            }
        }
    }
    write(&root().join("latest.json"), &record)?;
    eprintln!("prefetch outcome: {record}");
    // Exit bypasses any outstanding blocking browser-lock thread after timeout.
    // This subcommand is exclusively a detached/one-shot helper.
    unsafe {
        libc::close(libc::STDOUT_FILENO);
        libc::close(libc::STDERR_FILENO);
    }
    let _ = logger.join();
    let _ = done.send(());
    std::process::exit(0);
}
