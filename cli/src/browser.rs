//! Browser preference and owned Chromium lifecycle, separate from tab sessions.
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

pub(crate) mod download;
pub(crate) mod files;

#[cfg(test)]
#[path = "browser/tests.rs"]
mod lifecycle_tests;

const ATTACH_AUTHORITY: &str = "Attached CDP grants access to this browser profile, cookies and signed-in accounts, including JavaScript and authenticated HTTP requests. Remote endpoints grant the same authority. Background tabs do not isolate account privileges.";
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
    #[command(hide = true)]
    Log,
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
    /// Use a running Chrome profile and its signed-in accounts.
    ///
    /// CDP grants JavaScript and HTTP access with that profile's cookies and storage,
    /// including on remote endpoints. Background tabs do not isolate privileges.
    /// Omit ENDPOINT to discover local CDP.
    Attach { endpoint: Option<String> },
    /// Revert to the owned browser without stopping the attached browser.
    Detach,
    /// Delete owned downloads or profile data after stopping the owned browser.
    Clean {
        /// Delete downloaded browsers; system browsers are preserved.
        #[arg(long, required_unless_present = "profile")]
        downloads: bool,
        /// Delete the owned profile, including cookies and signed-in accounts.
        #[arg(long)]
        profile: bool,
    },
    /// Install stable Chrome for Testing, or a patched browser from --manifest.
    ///
    /// HTTPS authenticates the selected publisher; a supplied manifest's checksum
    /// verifies its asset, not independent authenticity. CfT relies on HTTPS alone.
    /// Local file manifests and executables are explicitly trusted input.
    Install {
        /// Install patched Chromium from an HTTPS or file manifest URL.
        #[arg(long)]
        manifest: Option<String>,
    },
}

#[derive(Default, Serialize, Deserialize)]
struct Preferences {
    endpoint: Option<String>,
}

fn preferences() -> Result<Preferences> {
    match fs::read(state_dir().join("attachment.json")) {
        Ok(bytes) => serde_json::from_slice(&bytes)
            .context("Invalid browser attachment state; run `webjit browser detach` to reset it"),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Preferences::default()),
        Err(e) => Err(e.into()),
    }
}

fn save_preferences(p: &Preferences) -> Result<()> {
    files::write_atomic(
        &state_dir().join("attachment.json"),
        &serde_json::to_vec_pretty(p)?,
    )
}

/// Explicit endpoints are external too, unless they identify our owned browser.
pub fn attached(endpoint: &str) -> bool {
    !owned().is_some_and(|s| s.endpoint() == endpoint.trim_end_matches('/'))
}

fn normalize_endpoint(endpoint: &str) -> Result<String> {
    let url = reqwest::Url::parse(endpoint)
        .context("Invalid CDP endpoint; pass http://127.0.0.1:PORT")?;
    anyhow::ensure!(
        matches!(url.scheme(), "http" | "https") && url.host_str().is_some(),
        "CDP endpoint must be an HTTP URL such as http://127.0.0.1:9222"
    );
    Ok(url.as_str().trim_end_matches('/').to_owned())
}

fn profile_dirs() -> Vec<PathBuf> {
    let Some(base) = directories::BaseDirs::new() else {
        return vec![];
    };
    #[cfg(target_os = "macos")]
    let root = base.home_dir().join("Library/Application Support");
    #[cfg(not(target_os = "macos"))]
    let root = base.config_dir().to_path_buf();
    #[cfg(target_os = "macos")]
    let names = [
        "Google/Chrome",
        "Google/Chrome Beta",
        "Google/Chrome Canary",
        "Chromium",
        "BraveSoftware/Brave-Browser",
        "Microsoft Edge",
    ];
    #[cfg(not(target_os = "macos"))]
    let names = [
        "google-chrome",
        "google-chrome-beta",
        "google-chrome-unstable",
        "chromium",
        "BraveSoftware/Brave-Browser",
        "microsoft-edge",
    ];
    names.iter().map(|name| root.join(name)).collect()
}

async fn attach(endpoint: Option<&str>) -> Result<Value> {
    let candidates = if let Some(endpoint) = endpoint {
        vec![normalize_endpoint(endpoint)?]
    } else {
        let mut candidates: Vec<String> = profile_dirs()
            .iter()
            .filter_map(|dir| {
                let contents = fs::read_to_string(dir.join("DevToolsActivePort")).ok()?;
                let port: u16 = contents.lines().next()?.parse().ok()?;
                (port != 0).then(|| format!("http://127.0.0.1:{port}"))
            })
            .collect();
        candidates.push("http://127.0.0.1:9222".to_owned());
        candidates
    };
    for endpoint in candidates {
        if let Ok(v) = version(&endpoint).await {
            if !v["Browser"].is_string() || !v["webSocketDebuggerUrl"].is_string() {
                continue;
            }
            let mut p = preferences()?;
            p.endpoint = Some(endpoint.clone());
            save_preferences(&p)?;
            return Ok(
                json!({"mode":"attached","cdp":endpoint,"version":v["Browser"],"authority":ATTACH_AUTHORITY,
                "text":format!("attached {} at {endpoint}. {ATTACH_AUTHORITY}", v["Browser"].as_str().unwrap_or("Chrome"))}),
            );
        }
    }
    bail!("No Chrome answers at the requested/discovered CDP endpoint; start Chrome with --remote-debugging-port and pass `webjit browser attach http://127.0.0.1:PORT`")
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
            "Agent engine: native actions and native settle; process-side HTTP fetch"
        } else {
            "standard CDP; process-side HTTP fetch"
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
    if cfg!(target_os = "macos") {
        if let Some(binary) = mac_applications(&[
            PathBuf::from("/Applications"),
            directories::BaseDirs::new()
                .map(|b| b.home_dir().join("Applications"))
                .unwrap_or_default(),
        ]) {
            return Ok(binary);
        }
    }
    bail!("No browser found: searched WEBJIT_CHROMIUM, the compiled default, installed patched Chromium, installed Chrome for Testing, PATH ({}) and macOS Applications folders; run `webjit browser install` or set WEBJIT_CHROMIUM", NAMES.join(", "))
}

fn mac_applications(roots: &[PathBuf]) -> Option<Binary> {
    for root in roots.iter().filter(|r| !r.as_os_str().is_empty()) {
        for app in [
            "Google Chrome",
            "Chromium",
            "Brave Browser",
            "Microsoft Edge",
        ] {
            let path = root.join(format!("{app}.app/Contents/MacOS/{app}"));
            if executable(&path) {
                return Some(Binary {
                    path,
                    kind: Kind::Stock,
                    args: vec![],
                    appimage: false,
                });
            }
        }
    }
    None
}

/// One installation attempt per first run; explicit overrides never trigger downloads.
async fn first_run_binary(
    discover: impl Fn() -> Result<Binary>,
    install: impl std::future::Future<Output = Result<Value>>,
    explicit_override: bool,
) -> Result<Binary> {
    match discover() {
        Ok(binary) => Ok(binary),
        Err(error) if explicit_override => Err(error),
        Err(_) => {
            eprintln!("webjit: no browser found; running `webjit browser install` (one attempt)");
            install.await.context("Automatic browser installation failed; run `webjit browser install`, or install Chrome/Chromium and set WEBJIT_CHROMIUM to its executable, then retry")?;
            discover().context("Installed browser could not be discovered; run `webjit doctor` and set WEBJIT_CHROMIUM to the installed executable")
        }
    }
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
    std::env::var_os("XDG_STATE_HOME")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            directories::BaseDirs::new()
                .map(|base| {
                    base.state_dir()
                        .map(PathBuf::from)
                        .unwrap_or_else(|| base.data_local_dir().join("state"))
                })
                .unwrap_or_else(|| webjit_core::data_dir().join("state"))
        })
        .join(webjit_core::APP_NAME)
}
fn state_path() -> PathBuf {
    state_dir().join("browser.json")
}
fn load() -> Option<State> {
    serde_json::from_slice(&fs::read(state_path()).ok()?).ok()
}
fn save(s: &State) -> Result<()> {
    files::write_atomic(&state_path(), &serde_json::to_vec_pretty(s)?)
}

/// Recover a launch interrupted before the state file was written. Never adopt
/// a PID from a profile lock unless its command names our exact profile.
fn owned() -> Option<State> {
    if let Some(s) = load().filter(State::alive) {
        return Some(s);
    }
    let profile = webjit_core::data_dir().join("profile");
    let lock = fs::read_link(profile.join("SingletonLock")).ok()?;
    let pid: u32 = lock.to_str()?.rsplit_once('-')?.1.parse().ok()?;
    let start_ticks = birth(pid)?;
    let command = process_command(pid)?;
    let port = profile_port(&command, &profile)?
        .filter(|port| *port != 0)
        .or_else(|| {
            fs::read_to_string(profile.join("DevToolsActivePort"))
                .ok()?
                .lines()
                .next()?
                .parse()
                .ok()
        })
        .filter(|port| *port != 19222)?;
    Some(State {
        pid,
        port,
        profile,
        start_ticks,
        headless: command
            .split_whitespace()
            .any(|a| a.starts_with("--headless")),
        browser_kind: None,
    })
}

#[cfg(target_os = "linux")]
fn process_command(pid: u32) -> Option<String> {
    // Chromium may replace argv with one space-separated process title.
    Some(
        fs::read_to_string(format!("/proc/{pid}/cmdline"))
            .ok()?
            .replace('\0', " "),
    )
}
#[cfg(not(target_os = "linux"))]
fn process_command(pid: u32) -> Option<String> {
    let output = Command::new("ps")
        .args(["-ww", "-p", &pid.to_string(), "-o", "command="])
        .output()
        .ok()?;
    output.status.success().then_some(())?;
    String::from_utf8(output.stdout).ok()
}
fn profile_port(command: &str, profile: &std::path::Path) -> Option<Option<u16>> {
    let command = format!(" {} ", command.trim());
    if !command.contains(&format!(" --user-data-dir={} ", profile.display())) {
        return None;
    }
    // Wrappers may prepend a port; Chrome uses the last switch.
    Some(
        command
            .split_whitespace()
            .filter_map(|arg| arg.strip_prefix("--remote-debugging-port=")?.parse().ok())
            .next_back(),
    )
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
        .args(["-p", &pid.to_string(), "-o", "stat=", "-o", "lstart="])
        .output()
        .ok()?;
    let text = String::from_utf8(output.stdout).ok()?;
    output.status.success().then_some(())?;
    process_stamp(&text)
}
#[cfg(any(not(target_os = "linux"), test))]
fn process_stamp(text: &str) -> Option<String> {
    let (state, stamp) = text.trim().split_once(char::is_whitespace)?;
    (!state.starts_with('Z') && !stamp.trim().is_empty()).then(|| stamp.trim().to_owned())
}
fn client() -> reqwest::Client {
    reqwest::Client::builder()
        .no_proxy()
        .timeout(webjit_cdp::budget::scaled(Duration::from_secs(1)))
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
        let endpoint = normalize_endpoint(endpoint)?;
        version(&endpoint).await.map_err(|_| anyhow::anyhow!("No Chrome answers at {endpoint}; run `webjit browser start` and omit --cdp, or launch Chrome with --remote-debugging-port=<port> and a separate --user-data-dir"))?;
        return Ok(endpoint);
    }
    if let Some(endpoint) = preferences()?.endpoint {
        version(&endpoint).await.with_context(|| format!("Attached Chrome is unavailable at {endpoint}; restart it, attach another endpoint, or run `webjit browser detach` to use the owned browser"))?;
        return Ok(endpoint);
    }
    if let Some(s) = owned().filter(|_| state_path().exists()) {
        if version(&s.endpoint()).await.is_ok() {
            return Ok(s.endpoint());
        }
    }
    {
        let _lock = lock(state_dir().join("browser.lock")).await?;
        // MCP prewarm discards stderr. Preserve its failure for the first tool,
        // rather than repeating a potentially long failed download silently.
        if owned().is_none() {
            let failure = state_dir().join("start-error.json");
            if let Ok(bytes) = fs::read(&failure) {
                fs::remove_file(&failure)?;
                let message: String = serde_json::from_slice(&bytes)
                    .context("Invalid browser startup diagnostic; run `webjit browser start`")?;
                bail!("Previous browser startup failed: {message}; run `webjit browser start` to retry");
            }
        }
        start_recorded(false, false).await?;
    }
    let endpoint = load()
        .context("Browser state missing after launch; run `webjit doctor`")?
        .endpoint();
    eprintln!("webjit: started browser at {endpoint}");
    Ok(endpoint)
}

/// Backfill must not restart a live browser just to change its display mode.
pub async fn backfill_endpoint(explicit: Option<&str>) -> Result<String> {
    if explicit.is_some() || preferences()?.endpoint.is_some() {
        return endpoint(explicit).await;
    }
    if let Some(state) = owned() {
        anyhow::ensure!(state.headless, "Owned browser is headed; pass --cdp {} to use background tabs, or stop it before running a headless backfill", state.endpoint());
        version(&state.endpoint()).await.context("Owned Chrome is unavailable; run webjit doctor or stop it explicitly before retrying backfill")?;
        return Ok(state.endpoint());
    }
    run(&BrowserCmd::Start {
        headed: false,
        headless: true,
    })
    .await?;
    Ok(load()
        .context("Browser state missing after launch; run webjit doctor")?
        .endpoint())
}

pub async fn run(cmd: &BrowserCmd) -> Result<Value> {
    if matches!(cmd, BrowserCmd::Log) {
        files::copy_log(std::io::stdin().lock(), &state_dir())?;
        return Ok(json!({}));
    }
    fs::create_dir_all(state_dir())?;
    let _lock = lock(state_dir().join("browser.lock")).await?;
    if matches!(cmd, BrowserCmd::Start { .. } | BrowserCmd::Install { .. })
        && preferences()?.endpoint.is_some()
    {
        bail!("An external Chrome is attached; run `webjit browser detach` before starting or installing an owned browser");
    }
    match cmd {
        BrowserCmd::Log => unreachable!("log helper handled before lifecycle lock"),
        BrowserCmd::Start { headed, headless } => start_recorded(*headed, *headless).await,
        BrowserCmd::Stop => stop().await,
        BrowserCmd::Status => status().await,
        BrowserCmd::Attach { endpoint } => attach(endpoint.as_deref()).await,
        BrowserCmd::Detach => {
            // Reset malformed preferences too; never signal the external browser.
            let mut p = preferences().unwrap_or_default();
            p.endpoint = None;
            save_preferences(&p)?;
            Ok(json!({"mode":"owned","text":"detached; preferred browser is owned"}))
        }
        BrowserCmd::Clean { downloads, profile } => {
            anyhow::ensure!(
                owned().is_none(),
                "Owned browser is running; run `webjit browser stop` before cleaning its data"
            );
            let data = webjit_core::data_dir();
            for path in [
                downloads.then(|| data.join("chrome")),
                downloads.then(|| data.join("browser")),
                profile.then(|| data.join("profile")),
            ]
            .into_iter()
            .flatten()
            {
                match fs::remove_dir_all(&path) {
                    Ok(()) => (),
                    Err(e) if e.kind() == std::io::ErrorKind::NotFound => (),
                    Err(e) => {
                        return Err(e).with_context(|| {
                            format!(
                                "Cannot clean {}; check permissions and retry",
                                path.display()
                            )
                        })
                    }
                }
            }
            Ok(
                json!({"text":"Owned browser data cleaned", "downloads":downloads, "profile":profile}),
            )
        }
        BrowserCmd::Install { manifest } => install_browser(manifest.as_deref()).await,
    }
}

pub(crate) async fn lock(path: PathBuf) -> Result<fs::File> {
    use std::os::unix::fs::OpenOptionsExt;
    fs::create_dir_all(path.parent().context("lock directory missing")?)?;
    let file = fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .mode(0o600)
        .open(&path)
        .with_context(|| {
            format!(
                "Cannot open lock {}; check permissions and retry",
                path.display()
            )
        })?;
    let deadline = tokio::time::Instant::now() + Duration::from_secs(30);
    loop {
        if unsafe { libc::flock(file.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) } == 0 {
            return Ok(file);
        }
        let error = std::io::Error::last_os_error();
        if !matches!(
            error.kind(),
            std::io::ErrorKind::WouldBlock | std::io::ErrorKind::Interrupted
        ) {
            return Err(error)
                .with_context(|| format!("Cannot lock {}; retry the command", path.display()));
        }
        anyhow::ensure!(tokio::time::Instant::now() < deadline,
            "Timed out waiting for lock {}; wait for the other browser command to finish, then retry", path.display());
        // Dropping this future closes its descriptor; no worker survives cancellation.
        tokio::time::sleep(Duration::from_millis(5)).await;
    }
}

async fn start_recorded(headed: bool, headless: bool) -> Result<Value> {
    let result = start(headed, headless).await;
    let path = state_dir().join("start-error.json");
    match &result {
        Ok(_) => {
            let _ = fs::remove_file(path);
        }
        Err(error) => {
            files::write_atomic(&path, &serde_json::to_vec(&format!("{error:#}"))?)?;
        }
    }
    result
}

async fn install_browser(manifest: Option<&str>) -> Result<Value> {
    if let Some(installed) = crate::browser_install::install(manifest).await? {
        Ok(
            json!({"version":installed.chromium,"kind":"patched prebuilt","path":installed.path,"text":format!("Installed patched prebuilt Chromium {}: {}",installed.chromium,installed.path.display())}),
        )
    } else {
        eprintln!("webjit: stock Chrome uses standard CDP and process-side HTTP fetch");
        install().await
    }
}
async fn status() -> Result<Value> {
    if let Some(endpoint) = preferences()?.endpoint {
        let v = version(&endpoint).await.ok();
        return Ok(
            json!({"mode":"attached","running":v.is_some(),"cdp":endpoint,"version":v.as_ref().map(|v| &v["Browser"]),
            "authority":ATTACH_AUTHORITY,"text":format!("attached browser at {endpoint} ({})", if v.is_some() {"reachable"} else {"unavailable; restart Chrome or run `webjit browser detach`"})}),
        );
    }
    let Some(s) = owned() else {
        return Ok(json!({"running":false,"text":"owned browser stopped"}));
    };
    save(&s)?;
    let v = version(&s.endpoint())
        .await
        .context("owned browser process exists but CDP is unavailable; run `webjit browser start` to recover, or `webjit browser stop`")?;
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
    if let Some(s) = owned() {
        save(&s)?;
        let ready = wait_ready(&s).await;
        if ready && headed && !s.headless {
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
        if !ready || (headed && s.headless) || (headless && !s.headless) {
            eprintln!("webjit: restarting browser to recover or change display mode; profile is preserved, tabs will close");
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
    let binary = first_run_binary(
        discover,
        install_browser(None),
        std::env::var_os("WEBJIT_CHROMIUM").is_some_and(|v| !v.is_empty()),
    )
    .await?;
    let log = files::browser_log(&state_dir())?;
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
    let mut child = command.spawn().with_context(|| format!("Cannot launch {}; check its permissions or set WEBJIT_CHROMIUM to a working Chrome executable, then retry `webjit browser start`", binary.path.display()))?;
    let pid = child.id();
    // Retain and reap the child even when this async start future is cancelled.
    std::thread::spawn(move || {
        let _ = child.wait();
    });
    let s = State {
        pid,
        port,
        profile,
        start_ticks: birth(pid).with_context(|| format!("Chromium {} exited during launch; see {} and set WEBJIT_CHROMIUM to a working Chrome executable, then retry `webjit browser start`", binary.path.display(), state_dir().join("browser.log").display()))?,
        headless: headless || !display,
        browser_kind: Some(binary.kind),
    };
    if let Err(e) = save(&s) {
        unsafe {
            libc::kill(-(pid as i32), libc::SIGTERM);
        }
        return Err(e);
    }
    if wait_ready(&s).await {
        return status().await;
    }
    let exited = !s.alive();
    unsafe {
        libc::kill(-(pid as i32), libc::SIGTERM);
    }
    let reason = if exited {
        fs::read_to_string(state_dir().join("browser.log"))
            .ok()
            .and_then(|log| {
                log.lines()
                    .rev()
                    .find(|line| !line.trim().is_empty())
                    .map(str::to_owned)
            })
            .unwrap_or_else(|| "Chromium exited during launch".into())
    } else {
        "Chromium CDP did not become ready".into()
    };
    bail!(
        "{reason}; see {}; install Chromium with your package manager and set WEBJIT_CHROMIUM to its executable, or retry `webjit browser start`",
        state_dir().join("browser.log").display()
    )
}
async fn wait_ready(s: &State) -> bool {
    let deadline =
        tokio::time::Instant::now() + webjit_cdp::budget::scaled(Duration::from_secs(15));
    let started = std::time::Instant::now();
    while tokio::time::Instant::now() < deadline {
        if !s.alive() {
            return false;
        }
        if version(&s.endpoint()).await.is_ok() {
            return true;
        }
        // Back off according to observed launch/HTTP latency, never a fixed
        // number of retries. Only a successful CDP response establishes readiness.
        let delay = started.elapsed() / 4;
        tokio::time::sleep(
            delay.min(deadline.saturating_duration_since(tokio::time::Instant::now())),
        )
        .await;
    }
    false
}
async fn stop() -> Result<Value> {
    if let Some(s) = owned() {
        if s.alive() {
            if unsafe { libc::kill(-(s.pid as i32), libc::SIGTERM) } != 0
                && std::io::Error::last_os_error().raw_os_error() != Some(libc::ESRCH)
            {
                return Err(std::io::Error::last_os_error().into());
            }
            let stopping = std::time::Instant::now();
            let budget = webjit_cdp::budget::scaled(Duration::from_secs(3));
            while stopping.elapsed() < budget {
                // Reap when this invocation is the parent; ECHILD is expected
                // when a previous CLI invocation launched the browser.
                unsafe { libc::waitpid(s.pid as i32, std::ptr::null_mut(), libc::WNOHANG) };
                if !s.alive() {
                    break;
                }
                tokio::time::sleep(
                    (stopping.elapsed() / 4).min(budget.saturating_sub(stopping.elapsed())),
                )
                .await;
            }
            if s.alive() || version(&s.endpoint()).await.is_ok() {
                if unsafe { libc::kill(-(s.pid as i32), libc::SIGKILL) } != 0
                    && std::io::Error::last_os_error().raw_os_error() != Some(libc::ESRCH)
                {
                    return Err(std::io::Error::last_os_error().into());
                }
                let stopping = std::time::Instant::now();
                let budget = webjit_cdp::budget::scaled(Duration::from_secs(2));
                while stopping.elapsed() < budget {
                    unsafe { libc::waitpid(s.pid as i32, std::ptr::null_mut(), libc::WNOHANG) };
                    if !s.alive() {
                        break;
                    }
                    tokio::time::sleep(
                        (stopping.elapsed() / 4).min(budget.saturating_sub(stopping.elapsed())),
                    )
                    .await;
                }
                if s.alive() || version(&s.endpoint()).await.is_ok() {
                    bail!("Chromium did not stop after SIGKILL; state retained; inspect PID {} and retry `webjit browser stop`", s.pid);
                }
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
    let platform = platform()?;
    let http = download::client()?;
    let metadata = download::read(&http, "https://googlechromelabs.github.io/chrome-for-testing/last-known-good-versions-with-downloads.json", download::MANIFEST_BYTES).await
        .context("Cannot download Chrome for Testing metadata; check network access or install Chrome and set WEBJIT_CHROMIUM, then retry browser install")?;
    let manifest: Value = serde_json::from_slice(&metadata).context(
        "Invalid Chrome for Testing metadata; retry browser install or set WEBJIT_CHROMIUM",
    )?;
    let stable = &manifest["channels"]["Stable"];
    let version = stable["version"]
        .as_str()
        .context("Stable Chrome version missing; retry `webjit browser install`")?;
    anyhow::ensure!(
        !version.is_empty()
            && version
                .split('.')
                .all(|part| !part.is_empty() && part.bytes().all(|c| c.is_ascii_digit())),
        "Invalid Chrome version in download manifest"
    );
    let url = stable["downloads"]["chrome"].as_array().and_then(|a| a.iter().find(|v| v["platform"] == platform))
        .and_then(|v| v["url"].as_str()).with_context(|| format!("Chrome for Testing has no stable {platform} build; install Chromium with your package manager and set WEBJIT_CHROMIUM"))?;
    let root = webjit_core::data_dir().join("chrome");
    fs::create_dir_all(&root)?;
    let destination = root.join(format!("{version}-{platform}"));
    download::local(url)?;
    anyhow::ensure!(
        reqwest::Url::parse(url)?.scheme() == "https",
        "Chrome for Testing requires an HTTPS archive; retry browser install with trusted metadata"
    );
    if !destination.exists() {
        let staging = tempfile::tempdir_in(&root)?;
        let archive = staging.path().join("chrome.zip");
        download::transfer(&http, url, &mut fs::File::create(&archive)?).await
            .context("Cannot download Chrome for Testing archive; check network access or set WEBJIT_CHROMIUM, then retry browser install")?;
        // Keep the staging guard in the blocking job so cancellation cannot race
        // extraction cleanup. No persistent version is visible until validated.
        let destination_copy = destination.clone();
        tokio::task::spawn_blocking(move || -> Result<()> {
            download::extract(&archive, staging.path())?;
            fs::remove_file(&archive)?;
            let binary = cft_binary(staging.path(), platform);
            anyhow::ensure!(executable(&binary), "Downloaded Chrome is not executable at {}; install Chrome and set WEBJIT_CHROMIUM or retry browser install", binary.display());
            fs::rename(staging.path(), &destination_copy)?;
            Ok(())
        }).await??;
    }
    let binary = cft_binary(&destination, platform);
    anyhow::ensure!(
        executable(&binary),
        "Downloaded Chrome is not executable; remove {} and retry `webjit browser install`",
        destination.display()
    );
    files::write_atomic(&root.join("current"), binary.to_string_lossy().as_bytes())?;
    Ok(
        json!({"version":version,"path":binary,"authentication":"HTTPS metadata and archive; no independent digest","text":format!("Installed Chrome for Testing {version}: {} (HTTPS metadata/archive; no independent digest)", binary.display())}),
    )
}

fn cft_binary(destination: &std::path::Path, platform: &str) -> PathBuf {
    destination
        .join(format!("chrome-{platform}"))
        .join(if platform.starts_with("mac-") {
            "Google Chrome for Testing.app/Contents/MacOS/Google Chrome for Testing"
        } else {
            "chrome"
        })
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
    let owned = owned();
    let preferred = preferences()?;
    let endpoint = explicit
        .map(normalize_endpoint)
        .transpose()?
        .or(preferred.endpoint)
        .or_else(|| owned.as_ref().map(State::endpoint));
    let external = endpoint.as_deref().is_some_and(attached);
    let mode = if external { "attached" } else { "owned" };
    let reachable = match &endpoint {
        Some(url) => version(url).await.is_ok(),
        None => false,
    };
    let kind = owned
        .as_ref()
        .and_then(|s| s.browser_kind)
        .or_else(|| binary.as_ref().ok().map(|b| b.kind));
    let browser_kind = if external {
        "attached browser"
    } else {
        kind.map(Kind::label).unwrap_or("unavailable")
    };
    let features = if external {
        "standard CDP; process-side HTTP fetch; background tabs"
    } else {
        kind.map(Kind::features)
            .unwrap_or("install a browser to enable browsing")
    };
    // Never attach diagnostics to a user's existing page.
    let agent = if let Some(endpoint) = endpoint.as_ref().filter(|_| !external) {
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
    let data = webjit_core::data_dir();
    let state = state_dir();
    let sessions = crate::session::dir();
    let registry = webjit_registry::Registry::default_root();
    let jit = if !webjit_core::jit_enabled() {
        "built in; disabled".to_owned()
    } else {
        "built in; deterministic local compiler".to_owned()
    };
    let atlas = webjit_core::atlas_dir();
    let profile = data.join("profile");
    let downloads = bytes(&data.join("chrome")).saturating_add(bytes(&data.join("browser")));
    let text = format!("JIT: {jit}\natlas: {} ({} bytes)\nbrowser: {browser}\nkind: {browser_kind} — {features}\npreferred: {mode}\nCDP authority: {ATTACH_AUTHORITY}\nprofile: {} ({} bytes; cookies and account storage)\ndownloads: {downloads} bytes; stop owned browser then use `webjit browser clean --downloads` or `--profile`\nAgent engine probe (owned only): {agent:?}\nowned browser: {}\nCDP: {} ({})\nregistry: {} ({} bytes)\ndata: {} ({} bytes)\nstate: {} ({} bytes)\nsessions: {} ({} bytes)",
        atlas.display(), bytes(&atlas), profile.display(), bytes(&profile), if owned.is_some() { "running" } else { "stopped" }, endpoint.as_deref().unwrap_or("not started; first browser command starts it"), if reachable { "reachable" } else { "not connected" },
        registry.display(), bytes(&registry), data.display(), bytes(&data), state.display(), bytes(&state), sessions.display(), bytes(&sessions));
    Ok(
        json!({"jit":jit,"atlas":atlas,"browser":browser,"browser_kind":browser_kind,"mode":mode,"authority":ATTACH_AUTHORITY,"profile_bytes":bytes(&profile),"download_bytes":downloads,"features":features,"agent_engine":agent,"browser_found":binary.is_ok(),"running":reachable,"cdp":endpoint,"reachable":reachable,"registry":registry,"data_dir":data,"state_dir":state,"session_dir":sessions,"text":text}),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn attachment_endpoint_is_http_and_canonical() {
        assert_eq!(
            normalize_endpoint("http://localhost:9222/").unwrap(),
            "http://localhost:9222"
        );
        assert!(normalize_endpoint("ws://localhost:9222/devtools/browser/id").is_err());
        assert!(normalize_endpoint("file:///tmp/DevToolsActivePort").is_err());
        assert!(normalize_endpoint("localhost:9222").is_err());
        let _p: Preferences =
            serde_json::from_str(r#"{"endpoint":"http://localhost:9222"}"#).unwrap();
    }
    #[test]
    fn recovery_handles_chromium_process_titles_and_wrapper_switches() {
        let profile = std::path::Path::new("/tmp/our profile");
        assert_eq!(profile_port("chromium --remote-debugging-port=19222 --user-data-dir=/tmp/our profile --remote-debugging-port=39877 --headless=new", profile), Some(Some(39877)));
        assert_eq!(
            profile_port(
                "chromium --user-data-dir=/tmp/our profile-other --remote-debugging-port=39877",
                profile
            ),
            None
        );
        assert_eq!(
            profile_port("chromium --user-data-dir=/tmp/our profile", profile),
            Some(None)
        );
    }
    #[test]
    fn ps_birth_rejects_zombies() {
        assert_eq!(process_stamp("Z+ Fri Nov 6 12:00:00 2026"), None);
        assert_eq!(process_stamp(""), None);
        assert_eq!(
            process_stamp("Ss Fri Nov 6 12:00:00 2026"),
            Some("Fri Nov 6 12:00:00 2026".into())
        );
    }

    #[test]
    fn exited_child_is_not_alive_before_reaping() {
        let mut child = Command::new(std::env::current_exe().unwrap())
            .arg("--list")
            .stdout(Stdio::null())
            .spawn()
            .unwrap();
        for _ in 0..100 {
            if birth(child.id()).is_none() {
                break;
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        let alive = birth(child.id()).is_some();
        child.wait().unwrap();
        assert!(!alive, "an exited, unreaped child must not count as alive");
    }

    #[tokio::test(flavor = "current_thread")]
    async fn file_lock_serializes_without_blocking_async_runtime() {
        let root = std::env::temp_dir().join(format!(
            "webjit-lock-test-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let path = root.join("session.lock");
        let first = lock(path.clone()).await.unwrap();
        let mut second = tokio::spawn(lock(path));
        assert!(tokio::time::timeout(Duration::from_millis(50), &mut second)
            .await
            .is_err());
        drop(first);
        drop(
            tokio::time::timeout(Duration::from_secs(2), second)
                .await
                .unwrap()
                .unwrap()
                .unwrap(),
        );
        fs::remove_dir_all(root).unwrap();
    }
    #[tokio::test(flavor = "current_thread")]
    async fn cancelled_browser_waiter_closes_its_descriptor() {
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("browser.lock");
        let first = lock(path.clone()).await.unwrap();
        for _ in 0..4 {
            let waiter = tokio::spawn(lock(path.clone()));
            tokio::time::sleep(Duration::from_millis(20)).await;
            waiter.abort();
            assert!(waiter.await.unwrap_err().is_cancelled());
        }
        #[cfg(target_os = "linux")]
        {
            let descriptors = fs::read_dir("/proc/self/fd")
                .unwrap()
                .filter_map(|e| fs::read_link(e.ok()?.path()).ok())
                .filter(|p| p == &path)
                .count();
            assert_eq!(
                descriptors, 1,
                "cancelled waiters retained browser lock descriptors"
            );
        }
        drop(first);
        drop(
            tokio::time::timeout(Duration::from_millis(100), lock(path))
                .await
                .unwrap()
                .unwrap(),
        );
    }

    #[tokio::test]
    async fn first_run_macos_fake_app_and_failed_download_have_next_steps() {
        use std::{cell::Cell, os::unix::fs::PermissionsExt};
        let root = tempfile::tempdir().unwrap();
        let calls = Cell::new(0);
        let app = root
            .path()
            .join("Applications/Google Chrome.app/Contents/MacOS/Google Chrome");
        let applications = root.path().join("Applications");
        let discovered = || {
            calls.set(calls.get() + 1);
            mac_applications(std::slice::from_ref(&applications)).context("No fake macOS browser")
        };
        let binary = first_run_binary(
            discovered,
            async {
                fs::create_dir_all(app.parent().unwrap())?;
                fs::write(&app, b"#!/bin/sh\nexit 0\n")?;
                fs::set_permissions(&app, fs::Permissions::from_mode(0o755))?;
                Ok(json!({"path":app}))
            },
            false,
        )
        .await
        .unwrap();
        assert_eq!(calls.get(), 2);
        assert_eq!(binary.path, app);
        assert_eq!(cft_binary(root.path(), "mac-arm64"), root.path().join("chrome-mac-arm64/Google Chrome for Testing.app/Contents/MacOS/Google Chrome for Testing"));
        let missing =
            || mac_applications(&[root.path().join("missing")]).context("No fake macOS browser");
        let result = first_run_binary(
            missing,
            async {
                download::read(
                    &download::client()?,
                    "file:///nonexistent/webjit-macos-manifest.json",
                    download::MANIFEST_BYTES,
                )
                .await?;
                Ok(json!({}))
            },
            false,
        )
        .await;
        let error = format!("{:#}", result.err().unwrap());
        assert!(
            error.contains("Automatic browser installation failed")
                && error.contains("WEBJIT_CHROMIUM")
                && error.contains("file:// path"),
            "{error}"
        );
        let result = first_run_binary(
            missing,
            async { panic!("must not download for an invalid override") },
            true,
        )
        .await;
        assert!(result.is_err());
    }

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
