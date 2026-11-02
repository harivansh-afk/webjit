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
