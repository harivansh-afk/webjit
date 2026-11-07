//! Scoped retention locks, including when another thread spawns a subprocess.
use anyhow::Result;
use std::{
    fs::File,
    os::{fd::AsRawFd, unix::fs::OpenOptionsExt},
    path::Path,
};

#[derive(Debug)]
pub(crate) struct RetentionLock(File);

impl Drop for RetentionLock {
    fn drop(&mut self) {
        // close alone leaves flock held while a concurrent spawn's child has
        // an inherited descriptor (CLOEXEC only takes effect at exec). Unlock
        // the shared open file description when this owner leaves its scope.
        unsafe { libc::flock(self.0.as_raw_fd(), libc::LOCK_UN) };
    }
}

pub(crate) fn try_lock(path: &Path) -> Result<Option<RetentionLock>> {
    let file = File::options()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .mode(0o600)
        .open(path)?;
    if unsafe { libc::flock(file.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) } == 0 {
        return Ok(Some(RetentionLock(file)));
    }
    let error = std::io::Error::last_os_error();
    if error.kind() == std::io::ErrorKind::WouldBlock {
        Ok(None)
    } else {
        Err(error.into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn release_does_not_wait_for_an_inherited_descriptor_to_close() {
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("retention.lock");
        let lock = try_lock(&path).unwrap().unwrap();
        // dup and fork share the same open file description. Keep a duplicate
        // alive to deterministically model a child paused between fork and exec.
        let inherited = lock.0.try_clone().unwrap();
        assert!(try_lock(&path).unwrap().is_none());
        drop(lock);
        let next = try_lock(&path).unwrap().expect("owner released its lock");
        drop(inherited);
        assert!(try_lock(&path).unwrap().is_none());
        drop(next);
        assert!(try_lock(&path).unwrap().is_some());
    }
}
