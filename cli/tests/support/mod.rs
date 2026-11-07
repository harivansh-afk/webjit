#![allow(dead_code)]
use std::{
    fs,
    path::{Path, PathBuf},
    process::{Command, ExitStatus, Stdio},
    sync::atomic::{AtomicUsize, Ordering},
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

pub fn unique_root(group: &str) -> PathBuf {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .join(".local")
        .join(group)
        .join(format!(
            "{}-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ))
}

/// Keep PATH for browser discovery, but no user runtime, credentials or proxies.
pub fn isolated<'a>(command: &'a mut Command, root: &Path) -> &'a mut Command {
    let path = std::env::var_os("PATH").unwrap_or_default();
    command
        .env_clear()
        .env("PATH", path)
        .env("HOME", root.join("home"))
        .env("XDG_CONFIG_HOME", root.join("config"))
        .env("XDG_CACHE_HOME", root.join("cache"))
        .env("XDG_DATA_HOME", root.join("data"))
        .env("XDG_STATE_HOME", root.join("state"))
        .env("XDG_RUNTIME_DIR", root.join("run"))
        .env("WEBJIT_JIT", "0")
        .env("WEBJIT_NO_SCREENSHOT", "1")
}

pub fn browser() -> Result<PathBuf, String> {
    static BROWSER: std::sync::OnceLock<Result<PathBuf, String>> = std::sync::OnceLock::new();
    BROWSER.get_or_init(browser_preflight).clone()
}
fn browser_preflight() -> Result<PathBuf, String> {
    let selected = std::env::var_os("WEBJIT_CHROMIUM").unwrap_or_else(|| "chromium".into());
    let path = PathBuf::from(&selected);
    let resolved = if path.components().count() > 1 {
        fs::canonicalize(&path).ok()
    } else {
        std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default())
            .map(|dir| dir.join(&path))
            .find(|p| p.is_file())
    }
    .ok_or_else(|| {
        format!(
            "browser {:?} not found; set WEBJIT_CHROMIUM to a stock Chromium executable",
            selected
        )
    })?;
    let root = unique_root("browser-preflight");
    fs::create_dir_all(&root).map_err(|e| e.to_string())?;
    let mut command = Command::new(&resolved);
    isolated(&mut command, &root).arg("--version");
    let result = capture(&mut command, &root, "version", Duration::from_secs(10))?;
    result.require_success()?;
    let _ = fs::remove_dir_all(&root);
    Ok(resolved)
}

pub struct Captured {
    pub status: ExitStatus,
    pub timed_out: bool,
    pub stdout: Vec<u8>,
    pub stderr: Vec<u8>,
    pub artifacts: PathBuf,
}
impl Captured {
    pub fn diagnostic(&self) -> String {
        format!(
            "child {}{}; artifacts {}; stdout {}; stderr {}",
            self.status,
            if self.timed_out {
                " (harness timeout)"
            } else {
                ""
            },
            self.artifacts.display(),
            String::from_utf8_lossy(&self.stdout),
            String::from_utf8_lossy(&self.stderr)
        )
    }
    pub fn require_success(&self) -> Result<(), String> {
        if self.status.success() && !self.timed_out {
            Ok(())
        } else {
            Err(self.diagnostic())
        }
    }
}

/// File-backed output cannot deadlock on full pipes. Always reap even on timeout.
pub fn capture(
    command: &mut Command,
    root: &Path,
    label: &str,
    budget: Duration,
) -> Result<Captured, String> {
    let out = root.join(format!("{label}.stdout"));
    let err = root.join(format!("{label}.stderr"));
    let mut run = || -> std::io::Result<Captured> {
        let mut child = command
            .stdin(Stdio::null())
            .stdout(fs::File::create(&out)?)
            .stderr(fs::File::create(&err)?)
            .spawn()?;
        let started = Instant::now();
        let mut timed_out = false;
        let status = loop {
            match child.try_wait() {
                Ok(Some(status)) => break status,
                Ok(None) if started.elapsed() < budget => {
                    std::thread::sleep(Duration::from_millis(10))
                }
                Ok(None) => {
                    timed_out = true;
                    let _ = child.kill();
                    break child.wait()?;
                }
                Err(e) => {
                    let _ = child.kill();
                    let _ = child.wait();
                    return Err(e);
                }
            }
        };
        fs::write(
            root.join(format!("{label}.status.json")),
            serde_json::to_vec_pretty(
                &serde_json::json!({"status":status.to_string(),"code":status.code(),"signal":signal(status),"timed_out":timed_out}),
            )?,
        )?;
        Ok(Captured {
            status,
            timed_out,
            stdout: fs::read(&out)?,
            stderr: fs::read(&err)?,
            artifacts: root.to_owned(),
        })
    };
    run().map_err(|e| {
        format!(
            "cannot run {command:?}: {e}; artifacts {}; check executable and available disk space",
            root.display()
        )
    })
}
fn signal(status: ExitStatus) -> Option<i32> {
    use std::os::unix::process::ExitStatusExt;
    status.signal()
}

/// Independent last resort, only for the process whose private profile we own.
/// Never trust a PID by itself: PID reuse must not kill another browser.
pub fn stop_fallback(root: &Path) -> Result<(), String> {
    let state = root.join("state/webjit/browser.json");
    let Ok(bytes) = fs::read(&state) else {
        return Ok(());
    };
    let value: serde_json::Value = serde_json::from_slice(&bytes).map_err(|e| e.to_string())?;
    let pid = value["pid"].as_u64().ok_or("browser state missing pid")? as i32;
    let profile = value["profile"]
        .as_str()
        .ok_or("browser state missing profile")?;
    if pid <= 1 || !Path::new(profile).starts_with(root) {
        return Err("cleanup refused browser outside case root".into());
    }
    #[cfg(target_os = "linux")]
    let command = {
        let Ok(stat) = fs::read_to_string(format!("/proc/{pid}/stat")) else {
            return Ok(());
        };
        let birth = stat
            .rsplit_once(')')
            .and_then(|(_, rest)| rest.split_whitespace().nth(19));
        if birth != value["start_ticks"].as_str() {
            return Err("cleanup refused changed process identity".into());
        }
        fs::read(format!("/proc/{pid}/cmdline")).map_err(|e| e.to_string())?
    };
    #[cfg(not(target_os = "linux"))]
    let command = Command::new("ps")
        .args(["-ww", "-p", &pid.to_string(), "-o", "command="])
        .output()
        .map_err(|e| e.to_string())?
        .stdout;
    if !String::from_utf8_lossy(&command).contains(profile) {
        return Err("cleanup refused changed browser profile".into());
    }
    unsafe {
        libc::kill(-pid, libc::SIGTERM);
    }
    std::thread::sleep(Duration::from_millis(200));
    // Verify again before escalation; a PID may have disappeared or been reused.
    #[cfg(target_os = "linux")]
    if fs::read(format!("/proc/{pid}/cmdline"))
        .is_ok_and(|cmd| String::from_utf8_lossy(&cmd).contains(profile))
    {
        unsafe {
            libc::kill(-pid, libc::SIGKILL);
        }
    }
    Ok(())
}
