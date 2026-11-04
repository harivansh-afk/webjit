//! A session is one tab. The file holds the target id so one-shot commands find it again.

use std::path::PathBuf;

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Default)]
pub struct Session {
    pub target: String,
    pub cdp: String,
}

fn dir() -> PathBuf {
    if let Ok(d) = std::env::var("XDG_RUNTIME_DIR") {
        return PathBuf::from(d).join("bdu");
    }
    std::env::temp_dir().join(format!("bdu-{}", whoami()))
}

fn whoami() -> String {
    std::env::var("USER").unwrap_or_else(|_| "user".into())
}

pub fn path(name: &str) -> PathBuf {
    dir().join(format!("{name}.json"))
}

pub fn load(name: &str) -> Option<Session> {
    let s = std::fs::read_to_string(path(name)).ok()?;
    serde_json::from_str(&s).ok()
}

pub fn save(name: &str, s: &Session) -> Result<()> {
    std::fs::create_dir_all(dir())?;
    std::fs::write(path(name), serde_json::to_string(s)?).context("write session")
}

pub fn clear(name: &str) {
    let _ = std::fs::remove_file(path(name));
}

pub fn requests_path(name: &str) -> Result<std::path::PathBuf> {
    let index = dir().join(format!("{name}.requests"));
    Ok(std::path::PathBuf::from(
        std::fs::read_to_string(index).context("no recording for this session")?,
    ))
}

pub async fn persist_requests(name: &str, conn: &bdu_cdp::Connection) -> Result<String> {
    use std::io::Write;
    let _span = crate::profile::span("recording");
    conn.flush_recording().await;
    let root = std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(".local/share")
        });
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)?
        .as_nanos();
    let output = root
        .join("bdu/runs")
        .join(format!("{stamp}-{}", std::process::id()));
    std::fs::create_dir_all(&output)?;
    let path = output.join("requests.jsonl");
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut file = std::io::BufWriter::new(options.open(&path)?);
    for row in &conn.recording.lock().unwrap().rows {
        writeln!(file, "{}", bdu_cdp::recording::jsonl(row)?)?;
    }
    file.flush()?;
    std::fs::create_dir_all(dir())?;
    std::fs::write(
        dir().join(format!("{name}.requests")),
        path.to_string_lossy().as_bytes(),
    )?;
    Ok(path.to_string_lossy().into_owned())
}

/// Queue post-run compilation without waiting for Python, labelling, or publication.
pub async fn compile_recording(path: &str, goal: Option<&str>, cdp: &str) -> Result<()> {
    if std::env::var("BDU_ATLAS").as_deref() == Ok("0") {
        return Ok(());
    }
    let project = std::env::var("BDU_JIT_PROJECT")
        .unwrap_or_else(|_| format!("{}/../jit", env!("CARGO_MANIFEST_DIR")));
    let mut command = std::process::Command::new("uv");
    command.args(["run", "--project", &project, "jit", "ingest", path]);
    if let Ok(atlas) =
        std::env::var("BDU_ATLAS_WRITE_DIR").or_else(|_| std::env::var("BDU_ATLAS_DIR"))
    {
        command.args(["--atlas", &atlas]);
    }
    if let Some(goal) = goal {
        command.args(["--goal", goal, "--cdp", cdp]);
    }
    let log = std::fs::File::create(std::path::Path::new(path).with_file_name("atlas.log"))?;
    command
        .stdin(std::process::Stdio::null())
        .stdout(log.try_clone()?)
        .stderr(log);
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        command.process_group(0);
    }
    command.spawn()?;
    Ok(())
}

/// Lifetime token for an out-of-process crawl. Drop never waits for compilation.
pub struct InlineExplore(std::path::PathBuf);
impl Drop for InlineExplore {
    fn drop(&mut self) {
        let _ = std::fs::write(&self.0, b"stop");
    }
}

pub fn explore_inline(url: &str, goal: &str, cdp: &str, session: &str) -> Result<InlineExplore> {
    let project = std::env::var("BDU_JIT_PROJECT")
        .unwrap_or_else(|_| format!("{}/../jit", env!("CARGO_MANIFEST_DIR")));
    let atlas = std::env::var("BDU_ATLAS_DIR").unwrap_or_else(|_| {
        format!(
            "{}/.local/share/bdu/atlas",
            std::env::var("HOME").unwrap_or_default()
        )
    });
    std::fs::create_dir_all(dir())?;
    let stop = dir().join(format!(
        "inline-{}-{}.stop",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)?
            .as_nanos()
    ));
    let log = std::fs::File::create(stop.with_extension("log"))?;
    let mut cmd = std::process::Command::new("uv");
    cmd.args([
        "run",
        "--project",
        &project,
        "python",
        "-m",
        "jit.inline",
        url,
        cdp,
        &atlas,
        goal,
        &std::process::id().to_string(),
        &stop.to_string_lossy(),
    ]);
    cmd.stdin(std::process::Stdio::null())
        .stdout(log.try_clone()?)
        .stderr(log);
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        cmd.process_group(0);
    }
    if let Some(task) = load(session) { cmd.env("BDU_INLINE_TASK_TARGET", task.target); }
    cmd.spawn()?;
    Ok(InlineExplore(stop))
}
