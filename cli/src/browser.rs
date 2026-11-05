//! Owned, headful Chromium lifecycle. State is separate from one-shot tab sessions.
use anyhow::{bail, Context, Result};
use clap::Subcommand;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{
    fs,
    os::{fd::AsRawFd, unix::process::CommandExt},
    path::PathBuf,
    process::{Command, Stdio},
    time::Duration,
};

const PATCHED: &str =
    "/nix/store/xbxz077kh6zk5hkxi0qalnba3b2bv8zv-chromium-149.0.7827.114/bin/chromium";
const FOREIGN: &str = "http://127.0.0.1:19222";

#[derive(Subcommand)]
pub enum BrowserCmd {
    Start,
    Stop,
    Status,
}

#[derive(Serialize, Deserialize)]
struct State {
    pid: u32,
    port: u16,
    profile: PathBuf,
    /// Linux process birth time prevents signalling a recycled PID.
    start_ticks: String,
}
impl State {
    fn endpoint(&self) -> String {
        format!("http://127.0.0.1:{}", self.port)
    }
    fn alive(&self) -> bool {
        birth(self.pid).is_some_and(|b| b == self.start_ticks)
    }
}

fn root(var: &str, fallback: &str) -> PathBuf {
    std::env::var_os(var)
        .filter(|s| !s.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            PathBuf::from(std::env::var_os("HOME").expect("HOME must be set")).join(fallback)
        })
        .join("webjit")
}
fn state_dir() -> PathBuf {
    root("XDG_STATE_HOME", ".local/state")
}
fn state_path() -> PathBuf {
    state_dir().join("browser.json")
}
fn load() -> Option<State> {
    serde_json::from_slice(&fs::read(state_path()).ok()?).ok()
}
fn birth(pid: u32) -> Option<String> {
    let stat = fs::read_to_string(format!("/proc/{pid}/stat")).ok()?;
    let fields: Vec<_> = stat.rsplit_once(") ")?.1.split_whitespace().collect();
    if fields.first() == Some(&"Z") {
        return None;
    }
    fields.get(19).map(|s| s.to_string())
}
fn client() -> reqwest::Client {
    reqwest::Client::builder()
        .no_proxy()
        .timeout(Duration::from_secs(1))
        .build()
        .expect("HTTP client")
}
async fn version(endpoint: &str) -> Result<Value> {
    Ok(client()
        .get(format!("{endpoint}/json/version"))
        .send()
        .await?
        .error_for_status()?
        .json()
        .await?)
}

pub async fn default_endpoint() -> String {
    if let Some(s) = load() {
        if s.alive() && version(&s.endpoint()).await.is_ok() {
            return s.endpoint();
        }
    }
    FOREIGN.into()
}

pub async fn run(cmd: &BrowserCmd) -> Result<Value> {
    fs::create_dir_all(state_dir())?;
    let lock = fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(state_dir().join("browser.lock"))?;
    // Serializes start/stop/status across CLI processes; released on file close.
    if unsafe { libc::flock(lock.as_raw_fd(), libc::LOCK_EX) } != 0 {
        bail!("lock browser state");
    }
    match cmd {
        BrowserCmd::Start => start().await,
        BrowserCmd::Stop => stop().await,
        BrowserCmd::Status => status().await,
    }
}
async fn status() -> Result<Value> {
    let Some(s) = load().filter(State::alive) else {
        return Ok(json!({"running":false,"text":"owned browser stopped"}));
    };
    let v = version(&s.endpoint())
        .await
        .context("owned browser process exists but CDP is unavailable")?;
    let tabs: Vec<Value> = client()
        .get(format!("{}/json/list", s.endpoint()))
        .send()
        .await?
        .error_for_status()?
        .json()
        .await?;
    let count = tabs.iter().filter(|t| t["type"] == "page").count();
    Ok(
        json!({"running":true,"pid":s.pid,"port":s.port,"profile":s.profile,"version":v["Browser"],"tabs":count,
        "text":format!("{} port={} profile={} tabs={} pid={}", v["Browser"].as_str().unwrap_or("Chromium"), s.port, s.profile.display(), count, s.pid)}),
    )
}
async fn start() -> Result<Value> {
    if load().is_some_and(|s| s.alive()) {
        return status().await;
    }
    let port: u16 = std::env::var("WEBJIT_PORT")
        .unwrap_or_else(|_| "19223".into())
        .parse()
        .context("WEBJIT_PORT must be a port number")?;
    if port == 0 || port == 19222 {
        bail!("owned browser requires a nonzero port other than the user's 19222");
    }
    // Reserve-check before launch; never adopt a foreign process already using this port.
    let probe = std::net::TcpListener::bind(("127.0.0.1", port))
        .context("owned browser port is already in use")?;
    drop(probe);
    let profile = root("XDG_DATA_HOME", ".local/share").join("profile");
    fs::create_dir_all(&profile)?;
    let binary = std::env::var_os("WEBJIT_CHROMIUM").unwrap_or_else(|| {
        if std::path::Path::new(PATCHED).is_file() { PATCHED.into() }
        else { eprintln!("warning: patched Chromium unavailable; using chromium on PATH (native Agent actions may be unavailable)"); "chromium".into() }
    });
    let log = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(state_dir().join("browser.log"))?;
    let mut command = Command::new(binary);
    command
        .args([
            "--ozone-platform=wayland",
            "--disable-gpu-compositing",
            "--remote-debugging-address=127.0.0.1",
            "--no-first-run",
            "--no-default-browser-check",
            "--disable-background-timer-throttling",
            "--disable-renderer-backgrounding",
            "--disable-backgrounding-occluded-windows",
            "--window-position=-5000,-5000",
            "--window-size=1280,900",
            "--enable-agent-protocol",
        ])
        .arg(format!("--user-data-dir={}", profile.display()))
        .arg(format!("--remote-debugging-port={port}"))
        .arg("about:blank")
        .stdin(Stdio::null())
        .stdout(log.try_clone()?)
        .stderr(log);
    // Detach from the invoking terminal while retaining the user's display environment.
    unsafe {
        command.pre_exec(|| {
            if libc::setsid() == -1 {
                return Err(std::io::Error::last_os_error());
            }
            Ok(())
        });
    }
    let mut child = command.spawn().context("launch Chromium")?;
    let pid = child.id();
    let s = State {
        pid,
        port,
        profile,
        start_ticks: birth(pid).context("Chromium exited during launch")?,
    };
    for _ in 0..150 {
        if child.try_wait()?.is_some() {
            bail!(
                "Chromium exited; see {}",
                state_dir().join("browser.log").display()
            );
        }
        if version(&s.endpoint()).await.is_ok() {
            let tmp = state_dir().join("browser.json.tmp");
            if let Err(e) = (|| -> Result<()> {
                fs::write(&tmp, serde_json::to_vec_pretty(&s)?)?;
                fs::rename(tmp, state_path())?;
                Ok(())
            })() {
                unsafe {
                    libc::kill(pid as i32, libc::SIGTERM);
                }
                let _ = child.wait();
                return Err(e);
            }
            return status().await;
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    unsafe {
        libc::kill(pid as i32, libc::SIGTERM);
    }
    let _ = child.wait();
    bail!(
        "Chromium CDP did not become ready; see {}",
        state_dir().join("browser.log").display()
    )
}
async fn stop() -> Result<Value> {
    if let Some(s) = load() {
        if s.alive() {
            if unsafe { libc::kill(s.pid as i32, libc::SIGTERM) } != 0 {
                return Err(std::io::Error::last_os_error().into());
            }
            for _ in 0..150 {
                if !s.alive() {
                    break;
                }
                tokio::time::sleep(Duration::from_millis(100)).await;
            }
            if s.alive() {
                bail!("Chromium did not stop after SIGTERM; state retained");
            }
        }
    }
    match fs::remove_file(state_path()) {
        Ok(()) => (),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => (),
        Err(e) => return Err(e.into()),
    }
    Ok(json!({"running":false,"text":"owned browser stopped"}))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pid_identity_rejects_reused_pid() {
        let pid = std::process::id();
        let mut s = State {
            pid,
            port: 19223,
            profile: PathBuf::from("/tmp/profile"),
            start_ticks: birth(pid).unwrap(),
        };
        assert!(s.alive());
        s.start_ticks.push('0');
        assert!(!s.alive());
        assert_eq!(s.endpoint(), "http://127.0.0.1:19223");
    }
}
