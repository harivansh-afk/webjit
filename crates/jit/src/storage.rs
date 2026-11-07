//! Private compiler IO until the shared core storage API is available.
use anyhow::{ensure, Context, Result};
use std::{
    io::{Read, Write},
    os::unix::fs::OpenOptionsExt,
    path::Path,
};

pub(crate) fn read(path: &Path, limit: usize) -> Result<Vec<u8>> {
    let file = std::fs::File::open(path)
        .with_context(|| format!("read {}; inspect the file and permissions", path.display()))?;
    ensure!(
        file.metadata()?.len() <= limit as u64,
        "{} exceeds {limit} bytes; move it aside or import a smaller recording",
        path.display()
    );
    let mut bytes = Vec::new();
    file.take(limit as u64 + 1).read_to_end(&mut bytes)?;
    ensure!(
        bytes.len() <= limit,
        "{} grew past {limit} bytes; retry with a smaller file",
        path.display()
    );
    Ok(bytes)
}

pub(crate) fn atomic(path: &Path, text: &str) -> Result<()> {
    let parent = path.parent().context("output needs a parent directory")?;
    let tmp = parent.join(format!(
        ".{}-{}-{}.tmp",
        path.file_name()
            .context("missing file name")?
            .to_string_lossy(),
        std::process::id(),
        crate::ingest::stamp()
    ));
    let result: Result<()> = (|| {
        let mut file = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(&tmp)?;
        file.write_all(text.as_bytes())?;
        file.sync_all()?;
        std::fs::rename(&tmp, path)?;
        std::fs::File::open(parent)?.sync_all()?;
        Ok(())
    })();
    if result.is_err() {
        let _ = std::fs::remove_file(&tmp);
    }
    result.with_context(|| {
        format!(
            "publish {}; check free space and directory permissions, then retry",
            path.display()
        )
    })
}
