//! Built-in compiler orchestration. Ingest is isolated from the user's task.
use crate::retention_lock::{try_lock, RetentionLock};
use anyhow::{Context, Result};
use serde_json::Value;
use std::{
    path::{Path, PathBuf},
    process::Stdio,
    time::Duration,
};
const RUNS: usize = 20;
const RUN_BYTES: u64 = 256 * 1024 * 1024;
const RUN_RESERVE: u64 = 64 * 1024 * 1024;
const RUN_AGE: Duration = Duration::from_secs(30 * 24 * 60 * 60);
static ACTIVE: std::sync::LazyLock<
    std::sync::Mutex<std::collections::HashMap<PathBuf, RetentionLock>>,
> = std::sync::LazyLock::new(Default::default);
// Child processes survive the CLI's exit. In an MCP server retain their handles
// so the next observation sees the completed atlas, without delaying do itself.
static PENDING: tokio::sync::Mutex<Vec<tokio::process::Child>> =
    tokio::sync::Mutex::const_new(Vec::new());
pub async fn wait_pending() -> Result<()> {
    tokio::time::timeout(Duration::from_secs(15), async {
        let mut pending = PENDING.lock().await;
        for child in pending.iter_mut() {
            let status = child.wait().await?;
            if !status.success() {
                eprintln!("JIT ingest exited {status}; inspect runs/*/ingest.log; live page observation remains available");
            }
        }
        pending.clear();
        Ok::<_, anyhow::Error>(())
    }).await.context("JIT compilation is still pending after 15 s; retry look to see the compiled functions")?
}
fn rotation(root: &Path) -> Result<RetentionLock> {
    let start = std::time::Instant::now();
    loop {
        if let Some(lock) = try_lock(&root.join(".rotation.lock"))? {
            return Ok(lock);
        }
        anyhow::ensure!(
            start.elapsed() < Duration::from_millis(250),
            "run rotation is busy in {}; retry after the current run is created",
            root.display()
        );
        std::thread::sleep(Duration::from_millis(5));
    }
}
fn age(path: &Path) -> Duration {
    std::fs::metadata(path)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| t.elapsed().ok())
        .unwrap_or_default()
}
fn bytes(path: &Path) -> Result<u64> {
    let meta = std::fs::symlink_metadata(path)?;
    if !meta.is_dir() {
        return Ok(meta.len());
    }
    let mut total: u64 = 0;
    for entry in std::fs::read_dir(path)? {
        total = total.saturating_add(bytes(&entry?.path())?);
    }
    Ok(total)
}
fn prune_locked(root: &Path, keep: usize, reserve: u64) -> Result<()> {
    let mut paths = vec![];
    for entry in std::fs::read_dir(root)? {
        let entry = entry?;
        if entry.file_type()?.is_dir() {
            paths.push(entry.path());
        }
    }
    paths.sort();
    let mut count = paths.len();
    let mut total: u64 = 0;
    let mut candidates = vec![];
    for path in paths {
        let size = bytes(&path)?;
        let expired = age(&path) > RUN_AGE;
        let lock = try_lock(&path.join(".active.lock"))?;
        let pending = path.join(".pending").exists()
            && age(&path.join(".pending")) < Duration::from_secs(300);
        let active = lock.is_none() || pending;
        let accounted = if active { size.max(RUN_RESERVE) } else { size };
        total = total.saturating_add(accounted);
        candidates.push((path, size, accounted, expired, active, lock));
    }
    for (path, size, accounted, expired, active, _lock) in candidates {
        if !active
            && (count > keep
                || total.saturating_add(reserve) > RUN_BYTES
                || size > RUN_RESERVE
                || expired)
        {
            std::fs::remove_dir_all(&path)?;
            count -= 1;
            total = total.saturating_sub(accounted);
        }
    }
    anyhow::ensure!(
        count <= keep && total.saturating_add(reserve) <= RUN_BYTES,
        "run retention {} is full of active recordings; retry after ingest completes",
        root.display()
    );
    Ok(())
}
#[cfg(test)]
fn prune(root: &Path, keep: usize) -> Result<()> {
    if !root.exists() {
        return Ok(());
    }
    let _rotation = rotation(root)?;
    prune_locked(root, keep, 0)
}
fn create_run(root: &Path) -> Result<(PathBuf, RetentionLock)> {
    webjit_jit::ingest::private_dir(root)?;
    let _rotation = rotation(root)?;
    prune_locked(root, RUNS - 1, RUN_RESERVE)?;
    let dir = root.join(format!(
        "{}-{}",
        webjit_jit::ingest::stamp(),
        std::process::id()
    ));
    webjit_jit::ingest::private_dir(&dir)?;
    let lock =
        try_lock(&dir.join(".active.lock"))?.context("new run unexpectedly locked; retry")?;
    Ok((dir, lock))
}
pub fn run_dir() -> Result<PathBuf> {
    let (dir, lock) = create_run(&webjit_core::data_dir().join("runs"))?;
    ACTIVE.lock().unwrap().insert(dir.clone(), lock);
    Ok(dir)
}

fn option<'a>(args: &'a [String], name: &str) -> Option<&'a str> {
    args.windows(2)
        .find(|w| w[0] == name)
        .map(|w| w[1].as_str())
}
pub async fn step(args: &[String], seconds: u64) -> Result<Value> {
    tokio::time::timeout(Duration::from_secs(seconds), dispatch(args))
        .await
        .with_context(|| format!("JIT {} timed out after {seconds}s; retry with a smaller recording or inspect retained compiler inputs", args.first().map(String::as_str).unwrap_or("command")))?
}
async fn dispatch(args: &[String]) -> Result<Value> {
    validate_args(args)?;
    let atlas = option(args, "--atlas")
        .map(PathBuf::from)
        .unwrap_or_else(webjit_core::atlas_dir);
    match args.first().map(String::as_str) {
        Some("ingest") => {
            let path = Path::new(args.get(1).context("missing recording")?);
            let result = webjit_jit::ingest::ingest(path, &atlas).await?;
            let records = webjit_jit::ingest::records(path)?;
            graph::Store::open(&atlas).refresh(&records)?;
            Ok(result)
        }
        Some("explore") => {
            webjit_jit::explore::explore(args.get(1).context("missing origin")?, &atlas).await
        }
        Some("compile") => {
            webjit_jit::ingest::compile_all(
                Path::new(args.get(1).context("missing recordings directory")?),
                &atlas,
                option(args, "--out").map(Path::new),
                option(args, "--host"),
            )
            .await
        }
        _ => anyhow::bail!("expected ingest, explore, or compile"),
    }
}
fn validate_args(args: &[String]) -> Result<()> {
    let cmd = args.first().map(String::as_str).unwrap_or("");
    anyhow::ensure!(
        matches!(cmd, "ingest" | "compile" | "explore"),
        "expected jit ingest, compile, or explore; inspect webjit jit help"
    );
    anyhow::ensure!(
        args.get(1).is_some_and(|s| !s.starts_with("--")),
        "jit {cmd} needs an input path or origin; supply it before the options"
    );
    let mut seen = std::collections::HashSet::new();
    let mut i = 2;
    while i < args.len() {
        let flag = args[i].as_str();
        anyhow::ensure!(
            seen.insert(flag),
            "duplicate jit option {flag}; supply it once"
        );
        if cmd == "ingest" && flag == "--remove-recording" {
            i += 1;
            continue;
        }
        anyhow::ensure!(flag == "--atlas" || cmd == "compile" && matches!(flag, "--out" | "--host"), "unknown jit {cmd} option {flag}; explore performs static GET traversal and accepts only --atlas");
        anyhow::ensure!(
            args.get(i + 1).is_some_and(|s| !s.starts_with("--")),
            "jit option {flag} needs a value; supply it after the option"
        );
        i += 2;
    }
    Ok(())
}
pub async fn finish(conn: &webjit_cdp::Connection) {
    if !webjit_core::jit_enabled() {
        return;
    }
    let result = async {
        let path = crate::session::persist_requests(conn).await?;
        let run = path.parent().context("recording needs a run directory")?;
        let _active = ACTIVE.lock().unwrap().remove(run);
        // Cover process handoff/cancellation until detached ingest owns the run lock.
        webjit_jit::ingest::atomic(&run.join(".pending"), "detached ingest pending")?;
        use std::io::Write;
        let mut log = std::fs::File::create(path.with_file_name("ingest.log"))?;
        writeln!(log, "ingest queued: {}", path.display())?;
        let mut command = tokio::process::Command::new(std::env::current_exe()?);
        command
            .arg("jit")
            .arg("ingest")
            .arg(&path)
            .arg("--atlas")
            .arg(webjit_core::atlas_dir())
            .arg("--remove-recording")
            .stdin(Stdio::null())
            .stdout(log.try_clone()?)
            .stderr(log);
        unsafe {
            command.pre_exec(|| {
                if libc::setsid() < 0 {
                    return Err(std::io::Error::last_os_error());
                }
                Ok(())
            });
        }
        let child = command.spawn()?;
        let mut pending = PENDING.lock().await;
        pending.retain_mut(|child| child.try_wait().ok().flatten().is_none());
        pending.push(child);
        Ok::<_, anyhow::Error>(())
    }
    .await;
    if let Err(error) = result {
        eprintln!("JIT skipped: {error}; task result is unchanged.");
    }
}
#[cfg(test)]
mod tests {
    #[test]
    fn retention() {
        let directory = tempfile::tempdir().unwrap();
        let root = directory.path();
        for i in 0..25 {
            std::fs::create_dir_all(root.join(format!("{i:02}"))).unwrap();
        }
        super::prune(root, 20).unwrap();
        assert_eq!(
            std::fs::read_dir(root)
                .unwrap()
                .filter(|e| e.as_ref().unwrap().path().is_dir())
                .count(),
            20
        );
        assert!(!root.join("04").exists());
    }
    #[test]
    fn rotation_preserves_active_ingest_and_pending_handoff() {
        let directory = tempfile::tempdir().unwrap();
        let root = directory.path();
        for i in 0..22 {
            std::fs::create_dir(root.join(format!("{i:02}"))).unwrap();
        }
        let active = root.join("00");
        let _guard = super::try_lock(&active.join(".active.lock"))
            .unwrap()
            .unwrap();
        std::fs::write(root.join("01/.pending"), "pending").unwrap();
        super::prune(root, 20).unwrap();
        assert!(active.exists());
        assert!(root.join("01").exists());
        assert!(!root.join("02").exists());
        assert!(!root.join("03").exists());
    }
    #[test]
    fn run_rotation_enforces_bytes_age_and_concurrent_creator_lock() {
        let directory = tempfile::tempdir().unwrap();
        let root = directory.path();
        let big = root.join("00");
        std::fs::create_dir(&big).unwrap();
        std::fs::File::create(big.join("requests.jsonl"))
            .unwrap()
            .set_len(super::RUN_BYTES + 1)
            .unwrap();
        super::prune(root, 20).unwrap();
        assert!(!big.exists());
        let old = root.join("old");
        std::fs::create_dir(&old).unwrap();
        let time =
            std::time::SystemTime::now() - super::RUN_AGE - std::time::Duration::from_secs(1);
        std::fs::File::open(&old)
            .unwrap()
            .set_times(std::fs::FileTimes::new().set_modified(time))
            .unwrap();
        // Acquiring an active lock creates a file and changes directory mtime. Use
        // the recording/lease timestamp for age, rather than GC's own lock file.
        std::fs::write(old.join(".active.lock"), "").unwrap();
        std::fs::File::open(&old)
            .unwrap()
            .set_times(std::fs::FileTimes::new().set_modified(time))
            .unwrap();
        super::prune(root, 20).unwrap();
        assert!(!old.exists());
        let _rotation = super::try_lock(&root.join(".rotation.lock"))
            .unwrap()
            .unwrap();
        assert!(super::create_run(root)
            .unwrap_err()
            .to_string()
            .contains("rotation is busy"));
    }
    #[test]
    fn active_byte_reservations_prevent_overcommit_and_creation_caps_count() {
        let directory = tempfile::tempdir().unwrap();
        let root = directory.path();
        let runs = std::thread::scope(|scope| {
            let handles: Vec<_> = (0..super::RUN_BYTES / super::RUN_RESERVE)
                .map(|_| scope.spawn(|| super::create_run(root)))
                .collect();
            handles
                .into_iter()
                .map(|handle| handle.join().unwrap().unwrap())
                .collect::<Vec<_>>()
        });
        assert!(super::create_run(root)
            .unwrap_err()
            .to_string()
            .contains("active"));
        // This test owns its reservations; production's ACTIVE map is untouched.
        drop(runs);
        for _ in 0..25 {
            let (_path, lock) = super::create_run(root).unwrap();
            drop(lock);
        }
        assert_eq!(
            std::fs::read_dir(root)
                .unwrap()
                .filter(|e| e.as_ref().unwrap().path().is_dir())
                .count(),
            super::RUNS
        );
    }
    #[test]
    fn jit_options_reject_obsolete_unknown_missing_and_duplicate_flags() {
        for args in [
            vec![
                "explore",
                "https://example.com",
                "--cdp",
                "http://localhost",
            ],
            vec!["explore", "https://example.com", "--goal", "x"],
            vec!["compile", "input", "--out"],
            vec!["ingest", "input", "--atlas", "--out"],
            vec!["ingest", "input", "--atlas", "a", "--atlas", "b"],
        ] {
            assert!(
                super::validate_args(&args.into_iter().map(str::to_owned).collect::<Vec<_>>())
                    .is_err()
            );
        }
        assert!(super::validate_args(
            &["ingest", "input", "--atlas", "a", "--remove-recording"].map(str::to_owned)
        )
        .is_ok());
    }
}
