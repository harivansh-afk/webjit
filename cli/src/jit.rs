//! Optional compiler, embedded at build time and extracted by content identity.
use anyhow::{Context, Result};
use include_dir::{include_dir, Dir};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::{
    path::{Path, PathBuf},
    process::Stdio,
    time::Duration,
};
static SOURCE: Dir<'_> = include_dir!("$OUT_DIR/jit");

pub fn project() -> Result<PathBuf> {
    project_at(&webjit_core::data_dir())
}

fn project_at(data: &Path) -> Result<PathBuf> {
    use std::os::fd::AsRawFd;
    let parent = data.join("jit");
    std::fs::create_dir_all(&parent)?;
    let lock = std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(parent.join(".extract.lock"))?;
    anyhow::ensure!(
        unsafe { libc::flock(lock.as_raw_fd(), libc::LOCK_EX) } == 0,
        "cannot lock compiler extraction"
    );
    let mut hash = Sha256::new();
    for file in SOURCE.files() {
        hash.update(file.path().to_string_lossy().as_bytes());
        hash.update(file.contents());
    }
    let root = parent.join(format!("{:x}", hash.finalize()));
    if root.join(".ready").exists() {
        return Ok(root);
    }
    std::fs::create_dir_all(&root)?;
    for file in SOURCE.files() {
        std::fs::write(root.join(file.path()), file.contents())?;
    }
    std::fs::write(root.join(".ready"), "")?;
    Ok(root)
}

pub fn unavailable() -> Option<String> {
    if std::process::Command::new("uv")
        .arg("--version")
        .output()
        .is_err()
    {
        return Some("uv is missing; install it from https://docs.astral.sh/uv/getting-started/installation/".into());
    }
    if std::env::var("OPENAI_API_KEY")
        .unwrap_or_default()
        .is_empty()
    {
        return Some(
            "OPENAI_API_KEY is missing; set it to enable Decisions labelling and warm answers"
                .into(),
        );
    }
    None
}

pub fn prune(root: &Path, keep: usize) -> Result<()> {
    if !root.exists() {
        return Ok(());
    }
    let mut paths = std::fs::read_dir(root)?
        .filter_map(|e| e.ok())
        .filter(|e| e.path().is_dir())
        .map(|e| e.path())
        .collect::<Vec<_>>();
    paths.sort();
    let remove = paths.len().saturating_sub(keep);
    for path in paths.into_iter().take(remove) {
        std::fs::remove_dir_all(path)?;
    }
    Ok(())
}

pub fn run_dir() -> Result<PathBuf> {
    let root = webjit_core::data_dir().join("runs");
    std::fs::create_dir_all(&root)?;
    prune(&root, 19)?;
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)?
        .as_nanos();
    let dir = root.join(format!("{stamp}-{}", std::process::id()));
    std::fs::create_dir_all(&dir)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o700))?;
    }
    Ok(dir)
}

pub async fn step(args: &[String], seconds: u64) -> Result<Value> {
    use std::os::unix::process::CommandExt;
    let project = project()?;
    let mut command = tokio::process::Command::new("uv");
    command
        .args(["run", "--project"])
        .arg(project)
        .arg("jit")
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true);
    command.as_std_mut().process_group(0);
    let child = command
        .spawn()
        .context("cannot start uv; install uv to enable JIT")?;
    let pid = child.id();
    let output = tokio::time::timeout(Duration::from_secs(seconds), child.wait_with_output()).await;
    if output.is_err() {
        if let Some(pid) = pid {
            unsafe {
                libc::kill(-(pid as i32), libc::SIGKILL);
            }
        }
    }
    let output = output.context("JIT compiler timed out")??;
    anyhow::ensure!(
        output.status.success(),
        "JIT failed: {}",
        String::from_utf8_lossy(&output.stderr)
            .lines()
            .last()
            .unwrap_or("unknown compiler error")
    );
    serde_json::from_slice(&output.stdout).context("invalid JIT response")
}

pub async fn finish(conn: &webjit_cdp::Connection) {
    if !webjit_core::jit_enabled() {
        return;
    }
    if let Some(reason) = unavailable() {
        eprintln!("JIT skipped: {reason}; task result is unchanged.");
        return;
    }
    let result = async {
        let path = crate::session::persist_requests(conn).await?;
        crate::session::compile_recording(&path).await
    }
    .await;
    if let Err(error) = result {
        eprintln!("JIT skipped: {error}; task result is unchanged.");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn embedded_compiler_excludes_tests() {
        assert!(SOURCE.get_file("cli.py").is_some());
        assert!(SOURCE.get_file("uv.lock").is_some());
        assert!(SOURCE.dirs().next().is_none());
    }
    #[test]
    fn extracted_compiler_and_retention_are_complete() {
        let data = std::env::temp_dir().join(format!("webjit-embed-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&data);
        let project = project_at(&data).unwrap();
        for file in SOURCE.files() {
            assert_eq!(
                std::fs::read(project.join(file.path())).unwrap(),
                file.contents()
            );
        }
        assert!(project.join(".ready").exists());
        assert!(!project.join("tests").exists());
        assert_eq!(project_at(&data).unwrap(), project);
        let runs = data.join("runs");
        for i in 0..25 {
            std::fs::create_dir_all(runs.join(format!("{i:02}"))).unwrap();
        }
        prune(&runs, 20).unwrap();
        assert_eq!(std::fs::read_dir(&runs).unwrap().count(), 20);
        assert!(!runs.join("04").exists());
        assert!(runs.join("05").exists());
        std::fs::remove_dir_all(data).unwrap();
    }

    #[tokio::test]
    #[ignore = "requires uv and cached Python dependencies; exercises the extracted compiler"]
    async fn embedded_compiler_runs_without_checkout() {
        let data = std::env::temp_dir().join(format!("webjit-embed-live-{}", std::process::id()));
        let project = project_at(&data).unwrap();
        let recording = data.join("requests.jsonl");
        std::fs::write(&recording, "").unwrap();
        let output = tokio::process::Command::new("uv")
            .args(["run", "--project"])
            .arg(&project)
            .args(["jit", "ingest"])
            .arg(&recording)
            .arg("--atlas")
            .arg(data.join("atlas"))
            .current_dir(&data)
            .output()
            .await
            .unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert_eq!(
            serde_json::from_slice::<Value>(&output.stdout).unwrap(),
            serde_json::json!([])
        );
        std::fs::remove_dir_all(data).unwrap();
    }
}
