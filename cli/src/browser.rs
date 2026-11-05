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

const DEFAULT: Option<&str> = option_env!("WEBJIT_CHROMIUM_DEFAULT");
const NAMES: &[&str] = &[
    "chromium",
    "chromium-browser",
    "google-chrome",
    "google-chrome-stable",
    "chrome",
    "brave",
    "brave-browser",
    "microsoft-edge",
];

#[derive(Subcommand)]
pub enum BrowserCmd {
    /// Start the persistent browser, keeping it offscreen when a display exists.
    Start {
        /// Show the browser window so you can log in.
        #[arg(long, conflicts_with = "headless")]
        headed: bool,
        /// Run without a window even when a display exists.
        #[arg(long)]
        headless: bool,
    },
    /// Stop the owned browser while preserving its profile.
    Stop,
    /// Show the owned browser's status.
    Status,
    /// Install patched Chromium, falling back to stable Chrome for Testing.
    Install {
        /// Override the release manifest with an HTTPS or file URL.
        #[arg(long)]
        manifest: Option<String>,
    },
}

#[derive(Clone, Copy, Serialize, Deserialize)]
enum Kind {
    PatchedPrebuilt,
    PatchedNix,
    ChromeForTesting,
    Stock,
}
impl Kind {
    fn label(self) -> &'static str {
        match self {
            Self::PatchedPrebuilt => "patched prebuilt",
            Self::PatchedNix => "patched Nix",
            Self::ChromeForTesting => "Chrome for Testing",
            Self::Stock => "stock",
        }
    }
    fn patched(self) -> bool {
        matches!(self, Self::PatchedPrebuilt | Self::PatchedNix)
    }
    fn features(self) -> &'static str {
        if self.patched() {
            "Agent engine: native actions, native settle; Agent.fetch when supported by this build"
        } else {
            "standard CDP; no native actions, native settle, or Agent.fetch"
        }
    }
}
struct Binary {
    path: PathBuf,
    kind: Kind,
    args: Vec<String>,
    appimage: bool,
}
impl Binary {
    fn command(&self) -> Command {
        let mut command = Command::new(&self.path);
        command.args(&self.args);
        if self.appimage {
            command.env("APPIMAGE_EXTRACT_AND_RUN", "1");
        }
        command
    }
}
fn prebuilt() -> Option<Binary> {
    let installed = crate::browser_install::installed()?;
    executable(&installed.path).then_some(Binary {
        path: installed.path,
        kind: Kind::PatchedPrebuilt,
        args: installed.args,
        appimage: installed.kind == "appimage",
    })
}
fn executable(path: &std::path::Path) -> bool {
    use std::os::unix::fs::PermissionsExt;
    path.metadata()
        .is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
}
fn on_path(name: &std::ffi::OsStr) -> Option<PathBuf> {
    let path = PathBuf::from(name);
    if path.components().count() > 1 {
        return executable(&path).then_some(path);
    }
    std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default())
        .map(|d| d.join(name))
        .find(|p| executable(p))
}
fn same_binary(a: &std::path::Path, b: &std::path::Path) -> bool {
    a.canonicalize()
        .ok()
        .zip(b.canonicalize().ok())
        .is_some_and(|(a, b)| a == b)
}
fn discover() -> Result<Binary> {
    if let Some(value) = std::env::var_os("WEBJIT_CHROMIUM").filter(|v| !v.is_empty()) {
        let path = on_path(&value).with_context(|| {
            format!(
                "WEBJIT_CHROMIUM={} is not executable; set it to a Chrome binary or unset it",
                value.to_string_lossy()
            )
        })?;
        let patched = DEFAULT.is_some_and(|d| same_binary(&path, std::path::Path::new(d)));
        if let Some(mut installed) = prebuilt().filter(|b| same_binary(&path, &b.path)) {
            installed.path = path;
            return Ok(installed);
        }
        return Ok(Binary {
            path,
            kind: if patched {
                Kind::PatchedNix
            } else {
                Kind::Stock
            },
            args: vec![],
            appimage: false,
        });
    }
    if let Some(path) = DEFAULT.map(PathBuf::from).filter(|p| executable(p)) {
        return Ok(Binary {
            path,
            kind: Kind::PatchedNix,
            args: vec![],
            appimage: false,
        });
    }
    if let Some(binary) = prebuilt() {
        return Ok(binary);
    }
    if let Ok(path) = fs::read_to_string(webjit_core::data_dir().join("chrome/current")) {
        let path = PathBuf::from(path.trim());
        if executable(&path) {
            return Ok(Binary {
                path,
                kind: Kind::ChromeForTesting,
                args: vec![],
                appimage: false,
            });
        }
    }
    for name in NAMES {
        if let Some(path) = on_path(name.as_ref()) {
            return Ok(Binary {
                path,
                kind: Kind::Stock,
                args: vec![],
                appimage: false,
            });
        }
    }
    #[cfg(target_os = "macos")]
    for root in [
        PathBuf::from("/Applications"),
        directories::BaseDirs::new()
            .unwrap()
            .home_dir()
            .join("Applications"),
    ] {
        for app in [
            "Google Chrome",
            "Chromium",
            "Brave Browser",
            "Microsoft Edge",
        ] {
            let path = root.join(format!("{app}.app/Contents/MacOS/{app}"));
            if executable(&path) {
                return Ok(Binary {
                    path,
                    kind: Kind::Stock,
                    args: vec![],
                    appimage: false,
                });
            }
        }
    }
    bail!("No browser found: searched WEBJIT_CHROMIUM, the compiled default, installed patched Chromium, installed Chrome for Testing, PATH ({}) and macOS Applications folders; run `webjit browser install` or set WEBJIT_CHROMIUM", NAMES.join(", "))
}

#[derive(Serialize, Deserialize)]
struct State {
    pid: u32,
    port: u16,
    profile: PathBuf,
    /// Linux process birth time prevents signalling a recycled PID.
    start_ticks: String,
    #[serde(default)]
    headless: bool,
    #[serde(default)]
    browser_kind: Option<Kind>,
}
impl State {
    fn endpoint(&self) -> String {
        format!("http://127.0.0.1:{}", self.port)
    }
    fn alive(&self) -> bool {
        birth(self.pid).is_some_and(|b| b == self.start_ticks)
    }
}

pub fn state_dir() -> PathBuf {
    let base = directories::BaseDirs::new().expect("home directory must be available");
    std::env::var_os("XDG_STATE_HOME")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            base.state_dir()
                .map(PathBuf::from)
                .unwrap_or_else(|| base.data_local_dir().join("state"))
        })
        .join(webjit_core::APP_NAME)
}
fn state_path() -> PathBuf {
    state_dir().join("browser.json")
}
fn load() -> Option<State> {
    serde_json::from_slice(&fs::read(state_path()).ok()?).ok()
}
#[cfg(target_os = "linux")]
fn birth(pid: u32) -> Option<String> {
    let stat = fs::read_to_string(format!("/proc/{pid}/stat")).ok()?;
    let fields: Vec<_> = stat.rsplit_once(") ")?.1.split_whitespace().collect();
    if fields.first() == Some(&"Z") {
        return None;
    }
    fields.get(19).map(|s| s.to_string())
}
#[cfg(not(target_os = "linux"))]
fn birth(pid: u32) -> Option<String> {
    if unsafe { libc::kill(pid as i32, 0) } != 0 {
        return None;
    }
    let output = Command::new("ps")
        .args(["-p", &pid.to_string(), "-o", "lstart="])
        .output()
        .ok()?;
    let stamp = String::from_utf8(output.stdout).ok()?.trim().to_owned();
    (output.status.success() && !stamp.is_empty()).then_some(stamp)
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

/// Resolve lazily: MCP initialization and diagnostics never launch a browser.
pub async fn endpoint(explicit: Option<&str>) -> Result<String> {
    if let Some(endpoint) = explicit {
        version(endpoint).await.map_err(|_| anyhow::anyhow!("No Chrome answers at {endpoint}; run `webjit browser start` and omit --cdp, or launch Chrome with --remote-debugging-port=<port> and a separate --user-data-dir"))?;
        return Ok(endpoint.to_owned());
    }
    if let Some(s) = load().filter(State::alive) {
        version(&s.endpoint())
            .await
            .context("Owned browser is unresponsive; run `webjit browser stop` then retry")?;
        return Ok(s.endpoint());
    }
    run(&BrowserCmd::Start {
        headed: false,
        headless: false,
    })
    .await?;
    let endpoint = load()
        .context("Browser state missing after launch; run `webjit doctor`")?
        .endpoint();
    eprintln!("webjit: started browser at {endpoint}");
    Ok(endpoint)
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
        BrowserCmd::Start { headed, headless } => start(*headed, *headless).await,
        BrowserCmd::Stop => stop().await,
        BrowserCmd::Status => status().await,
        BrowserCmd::Install { manifest } => {
            if let Some(installed) = crate::browser_install::install(manifest.as_deref()).await? {
                Ok(
                    json!({"version":installed.chromium,"kind":"patched prebuilt","path":installed.path,"text":format!("Installed patched prebuilt Chromium {}: {}",installed.chromium,installed.path.display())}),
                )
            } else {
                eprintln!("webjit: stock Chrome uses standard CDP; native actions, native settle, and Agent.fetch are unavailable");
                install().await
            }
        }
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
async fn start(headed: bool, headless: bool) -> Result<Value> {
    let display = cfg!(target_os = "macos")
        || std::env::var_os("WAYLAND_DISPLAY").is_some()
        || std::env::var_os("DISPLAY").is_some();
    if headed && !display {
        bail!("No display is available; use --headless or attach with --cdp to a desktop browser");
    }
    if let Some(s) = load().filter(State::alive) {
        if headed && !s.headless {
            let browser = webjit_cdp::Browser::connect(&s.endpoint()).await?;
            if let Some(tab) = browser.targets().await?.first() {
                let window = browser
                    .conn
                    .send(
                        "Browser.getWindowForTarget",
                        json!({"targetId":tab.id}),
                        None,
                    )
                    .await?;
                browser
                    .conn
                    .send(
                        "Browser.setWindowBounds",
                        json!({"windowId":window["windowId"],"bounds":{"windowState":"normal"}}),
                        None,
                    )
                    .await?;
                browser.conn.send("Browser.setWindowBounds", json!({"windowId":window["windowId"],"bounds":{"left":80,"top":80,"width":1280,"height":900}}), None).await?;
                browser.attach(&tab.id).await?.bring_to_front().await?;
            }
            return status().await;
        }
        if (headed && s.headless) || (headless && !s.headless) {
            eprintln!("webjit: restarting browser to change display mode; profile is preserved, tabs will close");
            stop().await?;
        } else {
            return status().await;
        }
    }
    let port: u16 = 19223;
    // Reserve-check before launch; never adopt a foreign process already using this port.
    // Choose another high port when a different profile or user owns the preferred port.
    let probe = std::net::TcpListener::bind(("127.0.0.1", port))
        .or_else(|_| std::net::TcpListener::bind(("127.0.0.1", 0)))?;
    let port = probe.local_addr()?.port();
    drop(probe);
    let profile = webjit_core::data_dir().join("profile");
    fs::create_dir_all(&profile)?;
    let binary = discover()?;
    let log = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(state_dir().join("browser.log"))?;
    let mut command = binary.command();
    command
        .args([
            "--disable-gpu-compositing",
            "--remote-debugging-address=127.0.0.1",
            "--no-first-run",
            "--no-default-browser-check",
            "--disable-background-timer-throttling",
            "--disable-renderer-backgrounding",
            "--disable-backgrounding-occluded-windows",
            "--window-size=1280,900",
        ])
        .arg(format!("--user-data-dir={}", profile.display()))
        .arg(format!("--remote-debugging-port={port}"))
        .arg("about:blank")
        .stdin(Stdio::null())
        .stdout(log.try_clone()?)
        .stderr(log);
    if headless || !display {
        command.arg("--headless=new");
    } else if !headed {
        command.arg("--window-position=-5000,-5000");
    }
    if !headless && std::env::var_os("WAYLAND_DISPLAY").is_some() {
        command.arg("--ozone-platform=wayland");
    }
    if binary.kind.patched() {
        command.arg("--enable-agent-protocol");
    }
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
        headless: headless || !display,
        browser_kind: Some(binary.kind),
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
                    libc::kill(-(pid as i32), libc::SIGTERM);
                }
                let _ = child.wait();
                return Err(e);
            }
            return status().await;
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    unsafe {
        libc::kill(-(pid as i32), libc::SIGTERM);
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
            if unsafe { libc::kill(-(s.pid as i32), libc::SIGTERM) } != 0 {
                return Err(std::io::Error::last_os_error().into());
            }
            for _ in 0..150 {
                if !s.alive() && version(&s.endpoint()).await.is_err() {
                    break;
                }
                tokio::time::sleep(Duration::from_millis(100)).await;
            }
            if s.alive() || version(&s.endpoint()).await.is_ok() {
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

fn platform() -> Result<&'static str> {
    match (std::env::consts::OS, std::env::consts::ARCH) {
        ("linux", "x86_64") => Ok("linux64"),
        ("linux", "aarch64") => Ok("linux-arm64"),
        ("macos", "aarch64") => Ok("mac-arm64"),
        ("macos", "x86_64") => Ok("mac-x64"),
        (os, arch) => bail!("Chrome for Testing does not support {os}/{arch}; install Chromium and set WEBJIT_CHROMIUM"),
    }
}

async fn install() -> Result<Value> {
    use std::io::Write;
    let platform = platform()?;
    let http = reqwest::Client::builder()
        .timeout(Duration::from_secs(600))
        .build()?;
    let manifest: Value = http.get("https://googlechromelabs.github.io/chrome-for-testing/last-known-good-versions-with-downloads.json")
        .send().await?.error_for_status()?.json().await?;
    let stable = &manifest["channels"]["Stable"];
    let version = stable["version"]
        .as_str()
        .context("Stable Chrome version missing; retry `webjit browser install`")?;
    anyhow::ensure!(
        version.bytes().all(|c| c.is_ascii_digit() || c == b'.'),
        "Invalid Chrome version in download manifest"
    );
    let url = stable["downloads"]["chrome"].as_array().and_then(|a| a.iter().find(|v| v["platform"] == platform))
        .and_then(|v| v["url"].as_str()).with_context(|| format!("Chrome for Testing has no stable {platform} build; install Chromium with your package manager and set WEBJIT_CHROMIUM"))?;
    let root = webjit_core::data_dir().join("chrome");
    fs::create_dir_all(&root)?;
    let destination = root.join(format!("{version}-{platform}"));
    if !destination.exists() {
        let staging = root.join("download.tmp");
        if staging.exists() {
            fs::remove_dir_all(&staging)?;
        }
        fs::create_dir(&staging)?;
        let archive = staging.join("chrome.zip");
        let mut file = fs::File::create(&archive)?;
        let mut response = http.get(url).send().await?.error_for_status()?;
        while let Some(chunk) = response.chunk().await? {
            file.write_all(&chunk)?;
        }
        drop(file);
        let unpack = staging.clone();
        tokio::task::spawn_blocking(move || -> Result<()> {
            zip::ZipArchive::new(fs::File::open(&archive)?)?.extract(&unpack)?;
            fs::remove_file(archive)?;
            Ok(())
        })
        .await??;
        fs::rename(staging, &destination)?;
    }
    let binary =
        destination
            .join(format!("chrome-{platform}"))
            .join(if cfg!(target_os = "macos") {
                "Google Chrome for Testing.app/Contents/MacOS/Google Chrome for Testing"
            } else {
                "chrome"
            });
    anyhow::ensure!(
        executable(&binary),
        "Downloaded Chrome is not executable; remove {} and retry `webjit browser install`",
        destination.display()
    );
    fs::write(
        root.join("current.tmp"),
        binary.to_string_lossy().as_bytes(),
    )?;
    fs::rename(root.join("current.tmp"), root.join("current"))?;
    Ok(
        json!({"version":version,"path":binary,"text":format!("Installed Chrome for Testing {version}: {}", binary.display())}),
    )
}

fn bytes(path: &std::path::Path) -> u64 {
    let Ok(meta) = path.symlink_metadata() else {
        return 0;
    };
    if meta.is_file() {
        return meta.len();
    }
    if !meta.is_dir() {
        return 0;
    }
    fs::read_dir(path)
        .into_iter()
        .flatten()
        .filter_map(Result::ok)
        .map(|e| bytes(&e.path()))
        .sum()
}

pub async fn doctor(explicit: Option<&str>) -> Result<Value> {
    let binary = discover();
    let browser = match &binary {
        Ok(binary) => {
            let version = binary
                .command()
                .arg("--version")
                .output()
                .ok()
                .filter(|o| o.status.success())
                .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_owned())
                .unwrap_or_else(|| "version unavailable".into());
            format!("{} ({version})", binary.path.display())
        }
        Err(e) => e.to_string(),
    };
    let owned = load().filter(State::alive);
    let endpoint = explicit
        .map(str::to_owned)
        .or_else(|| owned.as_ref().map(State::endpoint));
    let reachable = match &endpoint {
        Some(url) => version(url).await.is_ok(),
        None => false,
    };
    let kind = owned
        .as_ref()
        .and_then(|s| s.browser_kind)
        .or_else(|| binary.as_ref().ok().map(|b| b.kind));
    let browser_kind = if explicit.is_some() {
        "attached browser"
    } else {
        kind.map(Kind::label).unwrap_or("unavailable")
    };
    let features = kind
        .map(Kind::features)
        .unwrap_or("install a browser to enable browsing");
    let agent = if let Some(endpoint) = &endpoint {
        async {
            let browser = webjit_cdp::Browser::connect(endpoint).await.ok()?;
            let target = browser
                .targets()
                .await
                .ok()?
                .into_iter()
                .find(|t| t.kind == "page")?;
            browser
                .attach(&target.id)
                .await
                .ok()?
                .agent_available()
                .await
                .ok()
        }
        .await
    } else {
        None
    };
    let provider = match webjit_model::Client::from_env() {
        Ok(_) => "configured for run".to_owned(),
        Err(e) => format!("{e}; program needs no provider key"),
    };
    let data = webjit_core::data_dir();
    let state = state_dir();
    let sessions = crate::session::dir();
    let registry = webjit_registry::Registry::default_root();
    let uv = Command::new("uv")
        .arg("--version")
        .output()
        .ok()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_owned())
        .unwrap_or_else(|| {
            "missing; install from https://docs.astral.sh/uv/getting-started/installation/".into()
        });
    let python = Command::new("uv")
        .args(["python", "find", "--no-python-downloads", ">=3.12"])
        .output()
        .ok()
        .filter(|o| o.status.success())
        .and_then(|o| {
            let path = String::from_utf8_lossy(&o.stdout).trim().to_owned();
            Command::new(&path)
                .arg("--version")
                .output()
                .ok()
                .filter(|o| o.status.success())
                .map(|o| format!("{} ({path})", String::from_utf8_lossy(&o.stdout).trim()))
        })
        .unwrap_or_else(|| "Python >=3.12 missing; run uv python install 3.12".into());
    let jit = if !webjit_core::jit_enabled() {
        "disabled".into()
    } else {
        crate::jit::unavailable()
            .unwrap_or_else(|| "ready; cold runs compile, warm runs check live rows".into())
    };
    let atlas = webjit_core::atlas_dir();
    let text = format!("JIT: {jit}\nuv: {uv}\nPython >=3.12: {python}\natlas: {} ({} bytes)\nbrowser: {browser}\nkind: {browser_kind} — {features}\nAgent engine probe: {agent:?}\nowned browser: {}\nCDP: {} ({})\nprovider: {provider}\nregistry: {} ({} bytes)\ndata: {} ({} bytes)\nstate: {} ({} bytes)\nsessions: {} ({} bytes)",
        atlas.display(), bytes(&atlas), if owned.is_some() { "running" } else { "stopped" }, endpoint.as_deref().unwrap_or("not started; first browser command starts it"), if reachable { "reachable" } else { "not connected" },
        registry.display(), bytes(&registry), data.display(), bytes(&data), state.display(), bytes(&state), sessions.display(), bytes(&sessions));
    Ok(
        json!({"jit":jit,"uv":uv,"python":python,"atlas":atlas,"browser":browser,"browser_kind":browser_kind,"features":features,"agent_engine":agent,"browser_found":binary.is_ok(),"running":owned.is_some(),"cdp":endpoint,"reachable":reachable,"provider":provider,"registry":registry,"data_dir":data,"state_dir":state,"session_dir":sessions,"text":text}),
    )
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
            headless: true,
            browser_kind: Some(Kind::Stock),
        };
        assert!(s.alive());
        s.start_ticks.push('0');
        assert!(!s.alive());
        assert_eq!(s.endpoint(), "http://127.0.0.1:19223");
    }
}
