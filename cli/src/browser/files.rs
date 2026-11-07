//! Private publication and bounded owned-browser logs.
use anyhow::{Context, Result};
use std::{
    fs::{self, File},
    io::{Read, Write},
    os::{fd::FromRawFd, unix::fs::PermissionsExt},
    path::Path,
};

pub(crate) fn write_atomic(path: &Path, bytes: &[u8]) -> Result<()> {
    let parent = path.parent().context("publication directory missing")?;
    fs::create_dir_all(parent)?;
    let mut temporary = tempfile::NamedTempFile::new_in(parent)?;
    temporary
        .as_file()
        .set_permissions(fs::Permissions::from_mode(0o600))?;
    temporary.write_all(bytes)?;
    temporary.as_file().sync_all()?;
    temporary
        .persist(path)
        .map_err(|e| e.error)
        .with_context(|| {
            format!(
                "Cannot publish {}; check permissions and retry",
                path.display()
            )
        })?;
    File::open(parent)?.sync_all()?;
    Ok(())
}

const LOG_BYTES: u64 = 1024 * 1024;
const LOG_BACKUPS: usize = 3;

fn open_log(root: &Path) -> Result<File> {
    use std::os::unix::fs::OpenOptionsExt;
    Ok(fs::OpenOptions::new()
        .create(true)
        .append(true)
        .mode(0o600)
        .open(root.join("browser.log"))?)
}
fn rotate(root: &Path) -> Result<File> {
    for n in (1..=LOG_BACKUPS).rev() {
        let source = root.join(if n == 1 {
            "browser.log".into()
        } else {
            format!("browser.log.{}", n - 1)
        });
        let target = root.join(format!("browser.log.{n}"));
        if let Ok(file) = fs::OpenOptions::new().write(true).open(&source) {
            if file.metadata()?.len() > LOG_BYTES {
                file.set_len(LOG_BYTES)?;
            }
        }
        match fs::rename(source, target) {
            Ok(()) => (),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => (),
            Err(e) => return Err(e.into()),
        }
    }
    open_log(root)
}
pub(super) fn copy_log(mut input: impl Read, root: &Path) -> Result<()> {
    let mut file = open_log(root)?;
    let mut size = file.metadata()?.len();
    let mut buffer = [0; 8192];
    loop {
        let n = input.read(&mut buffer)?;
        if n == 0 {
            return Ok(());
        }
        let mut remaining = &buffer[..n];
        while !remaining.is_empty() {
            if size >= LOG_BYTES {
                file = rotate(root)?;
                size = 0;
            }
            let take = remaining.len().min((LOG_BYTES - size) as usize);
            file.write_all(&remaining[..take])?;
            remaining = &remaining[take..];
            size += take as u64;
        }
    }
}

/// Drain Chrome's output continuously, rotating even during a long-lived run.
/// The pipe's EOF ends the logger after Chrome and its children exit.
pub(super) fn browser_log(root: &Path) -> Result<File> {
    let mut fds = [0; 2];
    anyhow::ensure!(
        unsafe { libc::pipe(fds.as_mut_ptr()) } == 0,
        "Cannot create browser log pipe; check open-file limits and retry"
    );
    let input = unsafe { File::from_raw_fd(fds[0]) };
    let output = unsafe { File::from_raw_fd(fds[1]) };
    for fd in fds {
        unsafe {
            libc::fcntl(fd, libc::F_SETFD, libc::FD_CLOEXEC);
        }
    }
    drop(open_log(root)?);
    // Outlive the one-shot CLI while retaining the pipe reader. EOF terminates
    // this helper when Chrome exits; no PID polling or shared profile adoption.
    use std::os::unix::process::CommandExt;
    let mut command = std::process::Command::new(std::env::current_exe()?);
    command
        .args(["browser", "log"])
        .stdin(input)
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null());
    unsafe {
        command.pre_exec(|| {
            if libc::setsid() == -1 {
                return Err(std::io::Error::last_os_error());
            }
            Ok(())
        });
    }
    let mut child = command
        .spawn()
        .context("Cannot start browser log helper; retry `webjit browser start`")?;
    std::thread::spawn(move || {
        let _ = child.wait();
    });
    Ok(output)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn logs_rotate_during_a_single_run() {
        let root = tempfile::tempdir().unwrap();
        copy_log(std::io::repeat(b'x').take(LOG_BYTES * 7 + 123), root.path()).unwrap();
        let entries: Vec<_> = fs::read_dir(root.path())
            .unwrap()
            .map(|e| e.unwrap())
            .collect();
        assert_eq!(entries.len(), LOG_BACKUPS + 1);
        assert_eq!(
            fs::metadata(root.path().join("browser.log")).unwrap().len(),
            123
        );
        assert!(entries
            .iter()
            .all(|e| e.metadata().unwrap().len() <= LOG_BYTES));
    }
    #[test]
    fn atomic_publication_is_private_and_leaves_no_temporary_files() {
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("state.json");
        write_atomic(&path, b"old").unwrap();
        write_atomic(&path, b"new").unwrap();
        assert_eq!(fs::read(&path).unwrap(), b"new");
        assert_eq!(
            fs::metadata(path).unwrap().permissions().mode() & 0o777,
            0o600
        );
        assert_eq!(fs::read_dir(root.path()).unwrap().count(), 1);
    }
}
