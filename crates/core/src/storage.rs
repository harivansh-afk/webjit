//! Bounded JSON reads and durable private replacement. Callers own locks and versions.
use std::fs::{File, OpenOptions};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use anyhow::{Context, Result};
use serde::de::DeserializeOwned;
#[cfg(unix)]
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt, PermissionsExt};

/// Missing files return `None`; unreadable, oversized and malformed files are errors.
/// Size is checked before allocation and again through a limited reader (including growth).
pub fn read_json_bounded<T: DeserializeOwned>(path: &Path, max_bytes: u64) -> Result<Option<T>> {
    let mut options = OpenOptions::new();
    options.read(true);
    #[cfg(unix)]
    options.custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK);
    let file = match options.open(path) {
        Ok(file) => file,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => {
            return Err(e).with_context(|| {
                format!(
                    "cannot read {}; inspect permissions and retry",
                    path.display()
                )
            })
        }
    };
    let meta = file
        .metadata()
        .with_context(|| format!("inspect {}", path.display()))?;
    anyhow::ensure!(
        meta.is_file(),
        "{} is not a regular file; move it aside and retry",
        path.display()
    );
    anyhow::ensure!(
        meta.len() <= max_bytes,
        "{} exceeds the {max_bytes}-byte limit; move it aside or prune the store",
        path.display()
    );
    let mut bytes = Vec::new();
    file.take(max_bytes.saturating_add(1))
        .read_to_end(&mut bytes)
        .with_context(|| format!("cannot read {}; inspect storage and retry", path.display()))?;
    anyhow::ensure!(
        bytes.len() as u64 <= max_bytes,
        "{} exceeds the {max_bytes}-byte limit; move it aside or prune the store",
        path.display()
    );
    serde_json::from_slice(&bytes).map(Some).with_context(|| {
        format!(
            "invalid JSON in {}; preserve it for inspection, then move it aside and retry",
            path.display()
        )
    })
}

/// Create/repair a domain-owned directory as 0700. Never pass a shared parent directory.
pub fn create_private_dir(path: &Path) -> Result<()> {
    // Refuse symlinked ancestors rather than repairing permissions outside the store.
    for ancestor in path.ancestors() {
        match std::fs::symlink_metadata(ancestor) {
            Ok(meta) => anyhow::ensure!(
                !meta.file_type().is_symlink(),
                "{} is a symlink; choose a real private directory",
                ancestor.display()
            ),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => (),
            Err(e) => {
                return Err(e).with_context(|| {
                    format!("inspect {}; fix permissions and retry", ancestor.display())
                })
            }
        }
    }
    let mut builder = std::fs::DirBuilder::new();
    builder.recursive(true);
    #[cfg(unix)]
    builder.mode(0o700);
    builder
        .create(path)
        .with_context(|| format!("create {}; fix permissions and retry", path.display()))?;
    #[cfg(unix)]
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o700))
        .with_context(|| format!("make {} private; fix ownership and retry", path.display()))?;
    Ok(())
}

struct Temporary(PathBuf);
impl Drop for Temporary {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

/// Replace `path` with 0600 bytes using a unique same-directory temporary file.
/// Syncs the file before rename and the parent afterward; cleans up on ordinary failures.
/// A killed process may leave a private `.webjit-tmp-*` file, never a partial destination.
/// The parent must already exist. This function does not acquire a domain lock.
pub fn write_private_atomic(path: &Path, bytes: &[u8]) -> Result<()> {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let parent = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    options.mode(0o600).custom_flags(libc::O_NOFOLLOW);
    let (mut file, temp) = loop {
        let candidate = parent.join(format!(
            ".webjit-tmp-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        match options.open(&candidate) {
            Ok(file) => break (file, Temporary(candidate)),
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => {
                return Err(e).with_context(|| {
                    format!(
                        "create temporary file in {}; check free space and permissions, then retry",
                        parent.display()
                    )
                })
            }
        }
    };
    #[cfg(unix)]
    file.set_permissions(std::fs::Permissions::from_mode(0o600))
        .with_context(|| {
            format!(
                "make temporary file for {} private; fix ownership and retry",
                path.display()
            )
        })?;
    file.write_all(bytes)
        .and_then(|()| file.sync_all())
        .with_context(|| format!("write {}; check free space and retry", path.display()))?;
    std::fs::rename(&temp.0, path)
        .with_context(|| format!("replace {}; check permissions and retry", path.display()))?;
    File::open(parent)
        .and_then(|dir| dir.sync_all())
        .with_context(|| {
            format!(
                "sync directory {}; check storage and retry",
                parent.display()
            )
        })?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn root() -> PathBuf {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let p = std::env::temp_dir().join(format!(
            "webjit-storage-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        create_private_dir(&p).unwrap();
        p
    }
    #[test]
    fn absent_oversized_corrupt_and_interrupted_are_distinct() {
        let root = root();
        let path = root.join("state.json");
        assert!(read_json_bounded::<serde_json::Value>(&path, 8)
            .unwrap()
            .is_none());
        std::fs::write(&path, b"[12345678]").unwrap();
        assert!(read_json_bounded::<serde_json::Value>(&path, 8)
            .unwrap_err()
            .to_string()
            .contains("8-byte limit"));
        std::fs::write(&path, b"{\"x\":").unwrap();
        let error = read_json_bounded::<serde_json::Value>(&path, 8)
            .unwrap_err()
            .to_string();
        assert!(
            error.contains("invalid JSON")
                && error.contains("state.json")
                && error.contains("move it aside")
        );
        std::fs::remove_dir_all(root).unwrap();
    }
    #[test]
    fn atomic_replacement_is_private_and_failure_cleans_temp() {
        let root = root();
        let path = root.join("state.json");
        write_private_atomic(&path, b"1").unwrap();
        // A crash after writing a temp cannot replace the committed destination.
        std::fs::write(root.join(".webjit-tmp-interrupted"), b"{partial").unwrap();
        assert_eq!(read_json_bounded::<u32>(&path, 8).unwrap(), Some(1));
        write_private_atomic(&path, b"2").unwrap();
        #[cfg(unix)]
        {
            assert_eq!(
                std::fs::metadata(&root).unwrap().permissions().mode() & 0o777,
                0o700
            );
            assert_eq!(
                std::fs::metadata(&path).unwrap().permissions().mode() & 0o777,
                0o600
            );
        }
        let target = root.join("directory");
        std::fs::create_dir(&target).unwrap();
        assert!(write_private_atomic(&target, b"3").is_err());
        assert_eq!(std::fs::read_dir(&root).unwrap().count(), 3);
        std::fs::remove_dir_all(root).unwrap();
    }
    #[cfg(unix)]
    #[test]
    fn refuses_symlinks_and_special_files() {
        let root = root();
        let path = root.join("link");
        std::os::unix::fs::symlink("/dev/zero", &path).unwrap();
        assert!(read_json_bounded::<u32>(&path, 8).is_err());
        assert!(read_json_bounded::<u32>(Path::new("/dev/zero"), 8).is_err());
        assert!(create_private_dir(&path).is_err());
        std::fs::remove_dir_all(root).unwrap();
    }
}
