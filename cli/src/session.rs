//! A session is one tab. The file holds the target id so one-shot commands find it again.

use std::path::PathBuf;

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Default)]
pub struct Session {
    pub target: String,
    pub cdp: String,
}

pub fn dir() -> PathBuf {
    use std::hash::{Hash, Hasher};
    let mut hash = std::collections::hash_map::DefaultHasher::new();
    webjit_core::data_dir().hash(&mut hash);
    let root = std::env::var_os("XDG_RUNTIME_DIR")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            std::env::temp_dir().join(format!("webjit-{}", unsafe { libc::getuid() }))
        });
    root.join(format!("webjit-{:x}", hash.finish()))
}

pub fn path(name: &str) -> PathBuf {
    {
        // Encode names rather than treating client input as a filesystem path.
        let encoded: String = name.bytes().map(|b| format!("{b:02x}")).collect();
        dir().join(format!("{encoded}.json"))
    }
}

pub fn load(name: &str) -> Option<Session> {
    let s = std::fs::read_to_string(path(name)).ok()?;
    serde_json::from_str(&s).ok()
}

pub fn save(name: &str, s: &Session) -> Result<()> {
    use std::os::unix::fs::PermissionsExt;
    std::fs::create_dir_all(dir())?;
    std::fs::set_permissions(dir(), std::fs::Permissions::from_mode(0o700))?;
    let temporary = path(&format!("{name}.tmp-{}", std::process::id()));
    std::fs::write(&temporary, serde_json::to_string(s)?).context("write session")?;
    std::fs::rename(temporary, path(name)).context("save session")
}

pub fn clear(name: &str) {
    let _ = std::fs::remove_file(path(name));
}

pub async fn persist_requests(conn: &webjit_cdp::Connection) -> Result<PathBuf> {
    use std::io::Write;
    conn.flush_recording().await;
    let path = crate::jit::run_dir()?.join("requests.jsonl");
    let mut file = std::io::BufWriter::new(std::fs::File::create(&path)?);
    for row in &conn.recording.lock().unwrap().rows {
        writeln!(file, "{}", webjit_cdp::recording::jsonl(row)?)?;
    }
    file.flush()?;
    Ok(path)
}

pub async fn compile_recording(path: &std::path::Path) -> Result<()> {
    crate::jit::step(
        &[
            "ingest".into(),
            path.to_string_lossy().into_owned(),
            "--atlas".into(),
            webjit_core::atlas_dir().to_string_lossy().into_owned(),
        ],
        90,
    )
    .await?;
    std::fs::remove_file(path)?;
    Ok(())
}
