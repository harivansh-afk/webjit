//! Built-in compiler orchestration. Ingest is isolated from the user's task.
use anyhow::{Context, Result};
use serde_json::Value;
use std::{
    path::{Path, PathBuf},
    process::Stdio,
    time::Duration,
};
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

fn option<'a>(args: &'a [String], name: &str) -> Option<&'a str> {
    args.windows(2)
        .find(|w| w[0] == name)
        .map(|w| w[1].as_str())
}
pub async fn step(args: &[String], seconds: u64) -> Result<Value> {
    tokio::time::timeout(Duration::from_secs(seconds), dispatch(args))
        .await
        .context("JIT compiler timed out")?
}
async fn dispatch(args: &[String]) -> Result<Value> {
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
            webjit_jit::explore::explore(
                args.get(1).context("missing origin")?,
                option(args, "--cdp").unwrap_or(""),
                &atlas,
                option(args, "--goal").unwrap_or(""),
            )
            .await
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
pub async fn finish(conn: &webjit_cdp::Connection) {
    if !webjit_core::jit_enabled() {
        return;
    }
    let result = async {
        let path = crate::session::persist_requests(conn).await?;
        let log = std::fs::File::create(path.with_file_name("ingest.log"))?;
        let mut command = tokio::process::Command::new(std::env::current_exe()?);
        command
            .arg("jit")
            .arg("ingest")
            .arg(&path)
            .arg("--atlas")
            .arg(webjit_core::atlas_dir())
            .arg("--remove-recording")
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(log);
        unsafe {
            command.pre_exec(|| {
                if libc::setsid() < 0 {
                    return Err(std::io::Error::last_os_error());
                }
                Ok(())
            });
        }
        command.spawn()?;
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
        let root =
            std::env::temp_dir().join(format!("jit-retention-{}", webjit_jit::ingest::stamp()));
        for i in 0..25 {
            std::fs::create_dir_all(root.join(format!("{i:02}"))).unwrap();
        }
        super::prune(&root, 20).unwrap();
        assert_eq!(std::fs::read_dir(&root).unwrap().count(), 20);
        assert!(!root.join("04").exists());
        std::fs::remove_dir_all(root).unwrap();
    }
}
