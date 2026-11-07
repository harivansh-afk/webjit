//! `webjit`: a browser runtime for host-authored guarded Python programs.

mod backfill;
mod brief;
// Legacy doctor stays with slice 5; the bounded read-only CLI probe lives below.
#[allow(dead_code)]
mod browser;
mod browser_install;
mod graph;
mod hook;
mod jit;
mod mcp;
mod ops;
mod prefetch;
mod profile;
mod program;
mod retention_lock;
mod screenshot;
// Ops uses diagnostic bounded reads and checked deletion; legacy adapters stay
// in the session owner's file until its additive API lands.
#[allow(dead_code)]
mod session;
mod surface;

use crate::profile::span;
use anyhow::{Context, Result};
use clap::{Parser, Subcommand};
use serde_json::json;

const SKILL: &str = include_str!("../../skills/webjit/SKILL.md");

#[derive(Subcommand)]
enum SkillsCmd {
    /// Print the agent reference shipped with this binary.
    Get,
}

#[derive(Parser)]
#[command(
    name = webjit_core::APP_NAME,
    version = env!("WEBJIT_BUILD_VERSION"),
    about = "Drive Chrome with snapshots and guarded browser programs."
)]
struct Cli {
    /// Chrome DevTools HTTP endpoint.
    #[arg(long, global = true, env = "WEBJIT_CDP")]
    cdp: Option<String>,
    /// Session name: one tab per session.
    #[arg(long, global = true, env = "WEBJIT_SESSION", default_value = "default", value_parser = session_name)]
    session: String,
    /// JSON output.
    #[arg(long, global = true)]
    json: bool,
    /// Print a span tree of where the milliseconds went.
    #[arg(long)]
    profile: bool,
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// Look at a page, or replay a matching task live.
    Look {
        url: Option<String>,
        #[arg(long)]
        task: Option<String>,
    },
    /// Execute a whole-task Python program. FILE defaults to stdin; '-' also reads stdin.
    Do {
        file: Option<String>,
        #[arg(long)]
        task: String,
        /// Replay a stored program with new slot values.
        #[arg(long, conflicts_with_all = ["base", "file"])]
        reuse: Option<String>,
        /// Authorize reuse of a saved program that performs writes.
        #[arg(long, requires = "reuse")]
        confirm_writes: bool,
        /// Slot values as a JSON object, e.g. '{"p1":"Dune"}'.
        #[arg(long, requires = "reuse")]
        args: Option<String>,
        /// Link a full replacement program to this stored capability.
        #[arg(long)]
        base: Option<String>,
    },
    /// Built-in site compiler: ingest, explore, compile.
    Jit {
        #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
        args: Vec<String>,
    },
    /// Learn and retrieve page-transition routes without a model.
    Graph {
        #[command(subcommand)]
        cmd: graph::GraphCmd,
    },
    /// Warm the local atlas from browser history (opt-in, GET only).
    Backfill(backfill::Options),
    /// Diagnose browser discovery, connection, and local storage.
    Doctor,
    /// Manage webjit's persistent Chromium.
    Browser {
        #[command(subcommand)]
        cmd: browser::BrowserCmd,
    },
    /// Serve browser tools over MCP stdio.
    Mcp,
    /// Prepare browser tasks before Claude Code processes a prompt.
    Hook {
        #[command(subcommand)]
        cmd: hook::HookCmd,
    },
    /// Open and settle a URL, ordering subsequent calls in this session.
    Prefetch {
        url: String,
        /// Internal readiness handshake for the prompt hook.
        #[arg(long, hide = true)]
        notify_ready: bool,
    },
    /// Read the embedded agent reference.
    Skills {
        #[command(subcommand)]
        cmd: SkillsCmd,
    },
    /// Open a URL in the session tab (creates the tab).
    Open { url: String },
    /// Show typed page state with stable node refs.
    Snapshot {
        /// Interactive elements, headings and links only.
        #[arg(short, long)]
        interactive: bool,
        /// Token budget.
        #[arg(long, default_value_t = 1500)]
        budget: usize,
        /// Full tree, no budget.
        #[arg(long)]
        full: bool,
        /// Raw source CDP JSON (AX also includes URL and title), for fixtures.
        #[arg(long)]
        raw: bool,
    },
    /// Capture the viewport as a JPEG.
    Screenshot {
        #[arg(long)]
        out: Option<String>,
    },
    /// Click an element: a ref (e42) or `role "name"`.
    Click { target: Vec<String> },
    /// Clear and type into an element; --submit presses Enter.
    Fill {
        #[arg(long)]
        submit: bool,
        target: String,
        text: String,
    },
    /// Select an option by value or label.
    Select { target: String, value: String },
    /// Press a key such as Enter, Tab, or Control+a.
    Key { keys: String },
    /// Scroll the page by pixels.
    Scroll {
        #[arg(default_value_t = 800)]
        dy: i64,
    },
    /// Read something: `text <target>`, `url`, `title`.
    Get {
        #[arg(value_parser = ["text", "url", "title"])]
        what: String,
        target: Vec<String>,
    },
    /// Wait until the page is quiet.
    Settle,
    /// Execute a program from stdin (or a file) with no model.
    Program {
        file: Option<String>,
        /// Cache an evidence-checked success for this goal and replay matching goals.
        #[arg(long)]
        goal: Option<String>,
    },
    /// Discover and compile the data API used by a site.
    Explore { origin: String },
    /// Close the session tab.
    Close,
    /// Inspect, clear, or prune stored browser programs.
    Registry {
        #[command(subcommand)]
        cmd: RegistryCmd,
    },
}
#[derive(Subcommand)]
enum RegistryCmd {
    /// Suggest the closest reusable programs for a host and task.
    Nearest {
        #[arg(long)]
        site: String,
        #[arg(long)]
        task: String,
        #[arg(short = 'k', long, default_value_t = 2)]
        k: usize,
    },
    /// List stored programs, optionally for one site.
    List { site: Option<String> },
    /// Clear stored programs, optionally for one site.
    Clear { site: Option<String> },
    /// Remove legacy entries that lack checked evidence.
    Prune { site: Option<String> },
}

#[tokio::main]
async fn main() -> std::process::ExitCode {
    let cli = Cli::parse();
    if cli.profile {
        profile::enable();
    }
    let result = go(&cli).await;
    if cli.profile {
        eprintln!("{}", profile::report());
    }
    match result {
        Ok(true) => std::process::ExitCode::SUCCESS,
        Ok(false) => std::process::ExitCode::FAILURE,
        Err(error) => {
            let message = format!("{error:#}");
            if cli.json {
                println!("{}", json!({"ok":false,"error":message}));
            } else {
                eprintln!("error: {message}");
            }
            std::process::ExitCode::FAILURE
        }
    }
}

async fn go(cli: &Cli) -> Result<bool> {
    let _total = span("total");
    let ops = ops::Ops::new(cli.cdp.clone());
    let name = &cli.session;
    let mut value = match &cli.cmd {
        Cmd::Backfill(options) => backfill::run(options, cli.cdp.as_deref()).await?,
        Cmd::Graph { cmd } => graph::run(cmd).await?,
        Cmd::Jit { args } => {
            validate_jit_args(args)?;
            anyhow::ensure!(args.first().is_none_or(|s| s != "explore") || cli.cdp.is_none(), "JIT commands use static local compilation/GETs; omit --cdp and unset WEBJIT_CDP for this command");
            if args.first().is_some_and(|s| s == "ingest")
                && args.iter().any(|s| s == "--remove-recording")
            {
                // A hard deadline also bounds synchronous parsing and schema inference.
                unsafe {
                    libc::alarm(90);
                }
            }
            let value = jit::step(
                args,
                if args.first().is_some_and(|s| s == "explore") {
                    120
                } else {
                    90
                },
            )
            .await?;
            if args.first().is_some_and(|s| s == "ingest")
                && args.iter().any(|s| s == "--remove-recording")
            {
                std::fs::remove_file(args.get(1).context("missing recording")?)?;
            }
            value
        }
        Cmd::Doctor => {
            let mut value = diagnostics(cli.cdp.as_deref()).await?;
            value["prefetch"] = prefetch::diagnostic();
            value["backfill"] = backfill::diagnostic();
            value["text"] = json!(format!(
                "{}\nprefetch: {}\nbackfill: {}",
                value["text"].as_str().unwrap_or_default(),
                value["prefetch"],
                value["backfill"]
            ));
            value
        }
        Cmd::Browser { cmd } => browser::run(cmd).await?,
        Cmd::Mcp => return mcp::serve(ops, cli.session.clone()).await.map(|_| true),
        Cmd::Hook { cmd } => {
            hook::run(cmd, cli.cdp.as_deref(), name).await?;
            return Ok(true);
        }
        Cmd::Prefetch { url, notify_ready } => {
            prefetch::run(cli.cdp.as_deref(), name, url, *notify_ready).await?;
            return Ok(true);
        }
        Cmd::Skills {
            cmd: SkillsCmd::Get,
        } => {
            print!("{}", SKILL);
            return Ok(true);
        }
        Cmd::Look { url, task } => {
            let result = ops.observe(name, url.as_deref(), task.as_deref()).await?;
            let mut value = serde_json::to_value(&result)?;
            value["text"] = json!(result.text());
            value["success"] = json!(result.success());
            value
        }
        Cmd::Do {
            file,
            task,
            reuse,
            confirm_writes,
            args,
            base,
        } => {
            let src = if reuse.is_some() {
                String::new()
            } else {
                read_program(file.as_deref())?
            };
            let src = if reuse.is_some() || base.is_some() {
                program::request_source(
                    &src,
                    &program::DoOptions {
                        reuse: reuse.clone(),
                        confirm_writes: *confirm_writes,
                        args: args
                            .as_deref()
                            .map(serde_json::from_str)
                            .transpose()?
                            .unwrap_or_default(),
                        base: base.clone(),
                    },
                )?
            } else {
                src
            };
            let result = ops.do_task(name, &src, task).await?;
            let mut value = serde_json::to_value(&result)?;
            value["text"] = json!(result.text());
            value
        }
        Cmd::Open { url } => ops.open(name, url).await?,
        Cmd::Snapshot {
            interactive,
            budget,
            full,
            raw,
        } => {
            ops.snapshot(name, *interactive, *budget, *full, *raw)
                .await?
        }
        Cmd::Screenshot { out } => ops.screenshot(name, out.as_deref()).await?,
        Cmd::Click { target } => ops.click(name, &target.join(" ")).await?,
        Cmd::Fill {
            target,
            text,
            submit,
        } => ops.fill(name, target, text, *submit).await?,
        Cmd::Select { target, value } => ops.select(name, target, value).await?,
        Cmd::Key { keys } => ops.key(name, keys).await?,
        Cmd::Scroll { dy } => ops.scroll(name, *dy).await?,
        Cmd::Get { what, target } => ops.get(name, what, &target.join(" ")).await?,
        Cmd::Settle => ops.settle(name).await?,
        Cmd::Explore { origin } => {
            anyhow::ensure!(
                cli.cdp.is_none(),
                "Static exploration uses public GETs; omit --cdp and unset WEBJIT_CDP for explore"
            );
            ops.explore(name, origin).await?
        }
        Cmd::Program { file, goal } => {
            let src = read_program(file.as_deref())?;
            ops.program(name, &src, goal.as_deref()).await?
        }
        Cmd::Close => ops.close(name).await?,
        Cmd::Registry { cmd } => {
            let reg = webjit_registry::Registry::open(webjit_registry::Registry::default_root());
            match cmd {
                RegistryCmd::Nearest { site, task, k } => {
                    let items = reg.nearest(site.as_str(), task, *k);
                    let text = items
                        .iter()
                        .map(|n| {
                            format!(
                                "{} {} slots={} ok={} fail={}\n    {}",
                                n.id,
                                n.capability.goal_template,
                                serde_json::to_string(&n.capability.params).unwrap(),
                                n.capability.ok,
                                n.capability.fail,
                                n.capability.program.replace('\n', " ")
                            )
                        })
                        .collect::<Vec<_>>()
                        .join("\n");
                    json!({"text": text, "items": items})
                }
                RegistryCmd::List { site } => {
                    let items = reg.list(site.as_deref());
                    let text = items
                        .iter()
                        .map(|(p, c)| {
                            format!(
                                "{}  ok={} fail={}  {}\n    {}\n    contract={} proof={}",
                                c.site,
                                c.ok,
                                c.fail,
                                c.goal_template,
                                p.display(),
                                c.contract_version,
                                serde_json::to_string(&c.proof_summary).unwrap_or_default()
                            )
                        })
                        .collect::<Vec<_>>()
                        .join("\n");
                    json!({"text": text, "items": items.iter().map(|(_, c)| c).collect::<Vec<_>>()})
                }
                RegistryCmd::Prune { site } => {
                    json!({"text": format!("pruned {}", reg.prune(site.as_deref())?)})
                }
                RegistryCmd::Clear { site } => {
                    json!({"text": format!("cleared {}", reg.clear(site.as_deref()))})
                }
            }
        }
    };
    if matches!(cli.cmd, Cmd::Jit { .. }) {
        println!("{value}");
        return Ok(true);
    }
    let failed = value["success"] == false;
    value["ok"] = json!(!failed);
    if failed && !cli.json && !matches!(cli.cmd, Cmd::Do { .. } | Cmd::Look { .. }) {
        anyhow::bail!(
            "{}",
            value["error"]
                .as_str()
                .unwrap_or("Program did not complete; inspect a snapshot and retry")
        );
    }
    if cli.json || matches!(cli.cmd, Cmd::Snapshot { raw: true, .. }) {
        println!("{value}");
    } else {
        let text = match &cli.cmd {
            Cmd::Open { .. } => format!(
                "{}\n{}",
                value["title"].as_str().unwrap(),
                value["url"].as_str().unwrap()
            ),
            Cmd::Screenshot { .. } => value["path"].as_str().unwrap().into(),
            Cmd::Snapshot { .. } => value["text"].as_str().unwrap().into(),
            Cmd::Click { .. } => format!("clicked e{}", value["clicked"]),
            Cmd::Fill { .. } => format!("filled e{}", value["filled"]),
            Cmd::Select { .. } => "selected".into(),
            Cmd::Key { .. } | Cmd::Scroll { .. } => "ok".into(),
            Cmd::Get { what, .. } => value[what].as_str().unwrap().into(),
            Cmd::Settle => if value["quiet"] == true {
                "quiet"
            } else {
                "timeout"
            }
            .into(),
            Cmd::Program { .. } => value["answer"].as_str().unwrap().into(),
            Cmd::Close => "closed".into(),
            Cmd::Jit { .. }
            | Cmd::Graph { .. }
            | Cmd::Backfill(..)
            | Cmd::Doctor
            | Cmd::Browser { .. }
            | Cmd::Registry { .. }
            | Cmd::Explore { .. } => value["text"].as_str().unwrap_or_default().into(),
            Cmd::Look { .. } | Cmd::Do { .. } => value["text"].as_str().unwrap_or_default().into(),
            Cmd::Mcp | Cmd::Hook { .. } | Cmd::Prefetch { .. } | Cmd::Skills { .. } => {
                unreachable!()
            }
        };
        println!("{text}");
    }
    Ok(!failed)
}

// The legacy JIT adapter is owned by slice 3. Reject inert/unknown options at
// the public CLI boundary instead of silently accepting them there.
fn validate_jit_args(args: &[String]) -> Result<()> {
    let operation = args.first().map(String::as_str).unwrap_or("");
    let flags: &[&str] = match operation {
        "explore" => &["--atlas"],
        "ingest" => &["--atlas", "--remove-recording"],
        "compile" => &["--atlas", "--out", "--host"],
        _ => anyhow::bail!("Unknown JIT operation; use ingest, compile or explore"),
    };
    anyhow::ensure!(
        args.get(1).is_some_and(|s| !s.starts_with('-')),
        "JIT {operation} needs an input path/origin; see webjit skills get"
    );
    let mut seen = std::collections::HashSet::new();
    let mut index = 2;
    while index < args.len() {
        let flag = args[index].as_str();
        anyhow::ensure!(
            flags.contains(&flag) && seen.insert(flag),
            "Unknown or repeated JIT {operation} option {flag}; supported options: {}",
            flags.join(", ")
        );
        index += 1;
        if flag != "--remove-recording" {
            anyhow::ensure!(
                args.get(index).is_some_and(|s| !s.starts_with('-')),
                "JIT option {flag} needs a value; see webjit skills get"
            );
            index += 1;
        }
    }
    Ok(())
}

/// Read-only diagnosis: no browser start, page attach, store repair or write probe.
async fn diagnostics(explicit: Option<&str>) -> Result<serde_json::Value> {
    use std::{
        os::unix::fs::PermissionsExt,
        path::{Path, PathBuf},
    };
    let data = webjit_core::data_dir();
    let state = browser::state_dir();
    let sessions = session::dir();
    let mut issues = Vec::new();
    let mut read = |path: &Path| -> serde_json::Value {
        match ops::read_json::<serde_json::Value>(path) {
            Ok(Some(value)) => value,
            Ok(None) => serde_json::Value::Null,
            Err(error) => {
                issues.push(format!("{error:#}"));
                serde_json::Value::Null
            }
        }
    };
    let installed = read(&data.join("browser/installed.json"));
    let owned = read(&state.join("browser.json"));
    let attachment = read(&state.join("attachment.json"));
    let chrome = {
        use std::io::Read;
        std::fs::File::open(data.join("chrome/current"))
            .ok()
            .and_then(|file| {
                if file.metadata().ok()?.len() > 4096 {
                    return None;
                }
                let mut bytes = Vec::new();
                file.take(4097).read_to_end(&mut bytes).ok()?;
                (bytes.len() <= 4096)
                    .then(|| String::from_utf8(bytes).ok())
                    .flatten()
                    .map(|s| PathBuf::from(s.trim()))
            })
    };
    let executable = |path: &Path| {
        path.metadata()
            .is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
    };
    let on_path = |name: &std::ffi::OsStr| -> Option<PathBuf> {
        let direct = PathBuf::from(name);
        if direct.components().count() > 1 {
            return executable(&direct).then_some(direct);
        }
        std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default())
            .map(|p| p.join(name))
            .find(|p| executable(p))
    };
    let (binary, provenance) =
        if let Some(name) = std::env::var_os("WEBJIT_CHROMIUM").filter(|n| !n.is_empty()) {
            (on_path(&name), "WEBJIT_CHROMIUM")
        } else if let Some(path) = option_env!("WEBJIT_CHROMIUM_DEFAULT")
            .map(PathBuf::from)
            .filter(|p| executable(p))
        {
            (Some(path), "Nix build default")
        } else if let Some(path) = installed["path"]
            .as_str()
            .map(PathBuf::from)
            .filter(|p| executable(p))
        {
            (
                Some(path),
                "patched install record; manifest digest recorded",
            )
        } else if let Some(path) = chrome.filter(|p| executable(p)) {
            (Some(path), "Chrome for Testing install pointer")
        } else {
            let mut candidates: Vec<PathBuf> = [
                "chromium",
                "chromium-browser",
                "google-chrome",
                "google-chrome-stable",
                "brave-browser",
                "microsoft-edge",
            ]
            .iter()
            .filter_map(|n| on_path(n.as_ref()))
            .collect();
            if cfg!(target_os = "macos") {
                let mut roots = vec![PathBuf::from("/Applications")];
                if let Some(base) = directories::BaseDirs::new() {
                    roots.push(base.home_dir().join("Applications"));
                }
                for root in roots {
                    for app in [
                        "Google Chrome",
                        "Chromium",
                        "Brave Browser",
                        "Microsoft Edge",
                    ] {
                        let path = root.join(format!("{app}.app/Contents/MacOS/{app}"));
                        if executable(&path) {
                            candidates.push(path);
                        }
                    }
                }
            }
            (candidates.into_iter().next(), "system discovery")
        };
    let version = if let Some(path) = &binary {
        use tokio::io::AsyncReadExt;
        let probe = async {
            let mut child = tokio::process::Command::new(path)
                .arg("--version")
                .env("APPIMAGE_EXTRACT_AND_RUN", "1")
                .stdin(std::process::Stdio::null())
                .stdout(std::process::Stdio::piped())
                .stderr(std::process::Stdio::null())
                .kill_on_drop(true)
                .spawn()?;
            let mut bytes = Vec::new();
            child
                .stdout
                .take()
                .unwrap()
                .take(8193)
                .read_to_end(&mut bytes)
                .await?;
            anyhow::ensure!(
                bytes.len() <= 8192,
                "browser --version output exceeded 8 KiB"
            );
            anyhow::ensure!(child.wait().await?.success(), "browser --version failed");
            Ok::<_, anyhow::Error>(String::from_utf8_lossy(&bytes).trim().to_owned())
        };
        match tokio::time::timeout(std::time::Duration::from_secs(2), probe).await {
            Ok(Ok(version)) => Some(version),
            other => {
                issues.push(format!("Browser version unavailable ({other:?}); check WEBJIT_CHROMIUM or run browser install"));
                None
            }
        }
    } else {
        issues.push("No executable Chrome found; install Chromium or set WEBJIT_CHROMIUM".into());
        None
    };
    let endpoint = explicit
        .map(str::to_owned)
        .or_else(|| attachment["endpoint"].as_str().map(str::to_owned))
        .or_else(|| {
            owned["port"]
                .as_u64()
                .filter(|p| *p > 0 && *p <= 65535)
                .map(|p| format!("http://127.0.0.1:{p}"))
        });
    // Diagnose configured mode from the already bounded state. The lifecycle
    // helper can recover ownership by scanning process/profile state; doctor
    // must not invoke that unbounded recovery path.
    let configured_owned = owned["port"]
        .as_u64()
        .filter(|p| *p > 0 && *p <= 65535)
        .map(|p| format!("http://127.0.0.1:{p}"));
    let attached = endpoint.as_deref().is_some_and(|endpoint| {
        Some(endpoint.trim_end_matches('/')) != configured_owned.as_deref()
    });
    if let Some(endpoint) = &endpoint {
        let url = reqwest::Url::parse(endpoint)
            .context("Invalid doctor CDP endpoint; pass http://127.0.0.1:PORT and retry doctor")?;
        anyhow::ensure!(matches!(url.scheme(),"http"|"https"),"Doctor needs a CDP HTTP(S) endpoint; pass http://127.0.0.1:PORT instead of a WebSocket URL");
    }
    let reachable = if let Some(endpoint) = &endpoint {
        let http = reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(2))
            .redirect(reqwest::redirect::Policy::none())
            .build()?;
        let probe = async {
            let mut response = http
                .get(format!("{}/json/version", endpoint.trim_end_matches('/')))
                .send()
                .await?
                .error_for_status()?;
            anyhow::ensure!(
                response.content_length().is_none_or(|n| n <= 65536),
                "CDP version reply exceeds 64 KiB"
            );
            let mut bytes = Vec::new();
            while let Some(chunk) = response.chunk().await? {
                anyhow::ensure!(
                    bytes.len() + chunk.len() <= 65536,
                    "CDP version reply exceeds 64 KiB"
                );
                bytes.extend_from_slice(&chunk);
            }
            let version: serde_json::Value = serde_json::from_slice(&bytes)?;
            anyhow::ensure!(
                version["Browser"].as_str().is_some_and(|s| !s.is_empty())
                    && version["webSocketDebuggerUrl"]
                        .as_str()
                        .and_then(|s| reqwest::Url::parse(s).ok())
                        .is_some_and(|u| matches!(u.scheme(), "ws" | "wss")),
                "endpoint did not return a CDP version reply"
            );
            Ok::<_, anyhow::Error>(())
        };
        matches!(
            tokio::time::timeout(std::time::Duration::from_secs(2), probe).await,
            Ok(Ok(()))
        )
    } else {
        false
    };
    if let Some(endpoint) = endpoint.as_ref().filter(|_| !reachable) {
        issues.push(format!("CDP {endpoint} did not answer /json/version successfully within two seconds; restart that browser or correct --cdp and retry doctor"));
    }
    let roots = [data.clone(), state.clone(), sessions.clone()];
    let paths: Vec<_> = roots.iter().map(|root| path_diagnostic(root)).collect();
    let storage = storage_diagnostic(&roots);
    issues.extend(
        storage["issues"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|v| v.as_str().map(str::to_owned)),
    );
    let jit = if webjit_core::jit_enabled() {
        "built in; deterministic local compiler"
    } else {
        "built in; disabled"
    };
    let features =
        "standard CDP; process-side HTTP fetch; background tabs; native Agent engine not probed";
    let authority="Attached tabs share the browser profile's cookies and account authority; JS and SDK fetches use that authority. Doctor never starts or attaches a page.";
    let text=format!("JIT: {jit}\nfeatures: {features}\nbrowser: {} ({})\nprovenance: {provenance}\nCDP: {} ({})\n{authority}\npaths: {}\nstorage: {}\nissues: {}",
        binary.as_ref().map(|p|p.display().to_string()).unwrap_or_else(||"unavailable".into()),version.as_deref().unwrap_or("version unavailable"),endpoint.as_deref().unwrap_or("not started"),if reachable{"reachable"}else{"not connected"},serde_json::to_string(&paths)?,storage,issues.join("; "));
    Ok(
        json!({"browser":binary,"browser_found":binary.is_some(),"version":version,"install_provenance":provenance,"install_record":installed,"jit":jit,"features":features,"agent_engine":null,"websocket_verified":false,"cdp":endpoint,"reachable":reachable,"running":reachable,"mode":if attached{"attached"}else{"owned"},"authority":authority,"paths":paths,"profile_bytes":storage["categories_bytes"]["browser profile (cookies/storage)"].as_u64().unwrap_or(0),"download_bytes":storage["categories_bytes"]["browser downloads"].as_u64().unwrap_or(0),"storage":storage,"issues":issues,"data_dir":data,"state_dir":state,"session_dir":sessions,"atlas":webjit_core::atlas_dir(),"registry":webjit_registry::Registry::default_root(),"text":text}),
    )
}
fn path_diagnostic(path: &std::path::Path) -> serde_json::Value {
    use std::os::unix::ffi::OsStrExt;
    let mut existing = path;
    while !existing.exists() {
        if let Some(parent) = existing.parent() {
            existing = parent
        } else {
            break;
        }
    }
    let mut free = None;
    let mut writable = false;
    if let Ok(c) = std::ffi::CString::new(existing.as_os_str().as_bytes()) {
        unsafe {
            writable = libc::access(c.as_ptr(), libc::W_OK | libc::X_OK) == 0;
            let mut stat: libc::statvfs = std::mem::zeroed();
            if libc::statvfs(c.as_ptr(), &mut stat) == 0 {
                free = Some((stat.f_bavail as u64).saturating_mul(stat.f_frsize as u64));
            }
        }
    }
    json!({"path":path,"exists":path.exists(),"writable_by_permissions":writable,"free_bytes":free,"check":"read-only permission/free-space inspection; no write attempted","next_step":if writable{"none"}else{"fix directory ownership/permissions or select a writable XDG root"}})
}
fn storage_diagnostic(roots: &[std::path::PathBuf]) -> serde_json::Value {
    use std::collections::BTreeMap;
    let mut roots = roots.to_vec();
    roots.sort();
    roots.dedup();
    let roots: Vec<_> = roots
        .iter()
        .filter(|p| {
            !roots
                .iter()
                .any(|other| *p != other && p.starts_with(other))
        })
        .cloned()
        .collect();
    let mut pending = roots;
    let mut categories: BTreeMap<&str, u64> = BTreeMap::new();
    let mut files = 0usize;
    let mut issues = Vec::new();
    let mut complete = true;
    let started = std::time::Instant::now();
    while let Some(path) = pending.pop() {
        if files >= 10000 || started.elapsed() > std::time::Duration::from_millis(300) {
            complete = false;
            break;
        }
        let meta = match path.symlink_metadata() {
            Ok(m) => m,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => continue,
            Err(e) => {
                issues.push(format!(
                    "Cannot inspect {}: {e}; check permissions",
                    path.display()
                ));
                continue;
            }
        };
        if meta.is_dir() {
            match std::fs::read_dir(&path) {
                Ok(entries) => {
                    for entry in entries.take(10001) {
                        if pending.len() >= 10000 {
                            complete = false;
                            break;
                        }
                        match entry {
                            Ok(entry) => pending.push(entry.path()),
                            Err(e) => {
                                issues.push(format!(
                                    "Cannot list {}: {e}; check permissions",
                                    path.display()
                                ));
                                break;
                            }
                        }
                    }
                }
                Err(e) => issues.push(format!(
                    "Cannot list {}: {e}; check permissions",
                    path.display()
                )),
            }
        } else if meta.is_file() {
            files += 1;
            let category = if path.components().any(|p| p.as_os_str() == "profile") {
                "browser profile (cookies/storage)"
            } else if path
                .components()
                .any(|p| matches!(p.as_os_str().to_str(), Some("browser" | "chrome")))
            {
                "browser downloads"
            } else if path.components().any(|p| p.as_os_str() == "screenshots") {
                "screenshots (viewport text/images)"
            } else if path.components().any(|p| p.as_os_str() == "registry") {
                "programs (tasks/slots/evidence)"
            } else if path.components().any(|p| p.as_os_str() == "atlas") {
                "atlas (URLs/source rows/response samples)"
            } else if path.components().any(|p| p.as_os_str() == "runs") {
                "recordings (URLs/bodies/actions)"
            } else if path
                .components()
                .any(|p| p.as_os_str() == "chrome" || p.as_os_str() == "browser")
            {
                "browser downloads (installed Chrome builds)"
            } else {
                "state/logs (tabs/refs/tasks/diagnostics)"
            };
            *categories.entry(category).or_default() += meta.len();
            if path.extension().is_some_and(|e| e == "json")
                && !path.components().any(|p| p.as_os_str() == "profile")
            {
                if meta.len() > 2 * 1024 * 1024 {
                    issues.push(format!("{}: schema not inspected (over diagnostic 2 MiB limit); inspect/export this store before resetting",path.display()));
                    continue;
                }
                match ops::read_json::<serde_json::Value>(&path) {
                    Ok(Some(value)) => {
                        let name = path.file_name().unwrap_or_default().to_string_lossy();
                        let bad = match name.as_ref() {
                            "graph.json" => {
                                value["version"] != 1
                                    || !value["pages"].is_object()
                                    || !value["edges"].is_array()
                            }
                            "endpoints.json" => value
                                .as_array()
                                .or_else(|| value["endpoints"].as_array())
                                .is_none_or(|entries| {
                                    entries.iter().any(|entry| !entry.is_object())
                                }),
                            "browser.json" => !value["port"].is_u64() || !value["pid"].is_u64(),
                            _ => !value.is_object() && !value.is_array(),
                        };
                        if bad {
                            issues.push(format!("{}: stale/invalid store schema; preserve/export it, then repair or reset",path.display()));
                        }
                    }
                    Err(e) => issues.push(format!("{e:#}")),
                    _ => {}
                }
            }
            if meta
                .modified()
                .ok()
                .and_then(|t| t.elapsed().ok())
                .is_some_and(|age| age.as_secs() > 30 * 86400)
                && category.starts_with("state/logs")
            {
                issues.push(format!(
                    "{}: state/log older than 30 days; inspect before removing orphan session data",
                    path.display()
                ));
            }
        }
        if issues.len() > 32 {
            issues.truncate(32);
            complete = false;
            break;
        }
    }
    json!({"categories_bytes":categories,"files":files,"complete":complete,"limit":"10000 files / 300 ms; symlinks skipped; overlapping roots scanned once","issues":issues})
}

fn read_program(file: Option<&str>) -> Result<String> {
    use std::io::Read;
    let reader: Box<dyn Read> = match file {
        Some(path) if path != "-" => Box::new(std::fs::File::open(path).with_context(|| {
            format!("Cannot read program {path}; check the path/permissions and retry")
        })?),
        _ => Box::new(std::io::stdin()),
    };
    let mut source = String::new();
    reader
        .take(1024 * 1024 + 1)
        .read_to_string(&mut source)
        .context("Cannot read UTF-8 Python; repair the program and retry")?;
    anyhow::ensure!(
        source.len() <= 1024 * 1024,
        "Program exceeds 1 MiB; narrow the program and retry"
    );
    Ok(source)
}

fn session_name(name: &str) -> std::result::Result<String, String> {
    if name.is_empty() || name.len() > 96 {
        Err("session name must contain 1–96 bytes".into())
    } else {
        Ok(name.to_owned())
    }
}
#[cfg(test)]
mod contract_tests {
    use super::*;
    #[test]
    fn inert_flags_and_incomplete_jit_options_are_rejected() {
        assert!(Cli::try_parse_from(["webjit", "--verbose", "look"]).is_err());
        assert!(Cli::try_parse_from(["webjit", "--session", &"x".repeat(97), "look"]).is_err());
        for args in [
            vec!["explore", "https://example.test/", "--goal", "task"],
            vec!["compile", "recordings", "--atlas"],
            vec!["ingest", "input", "--unknown"],
        ] {
            assert!(
                validate_jit_args(&args.into_iter().map(str::to_owned).collect::<Vec<_>>())
                    .is_err()
            );
        }
        assert!(validate_jit_args(
            &[
                "ingest",
                "requests.jsonl",
                "--atlas",
                "atlas",
                "--remove-recording"
            ]
            .map(str::to_owned)
        )
        .is_ok());
    }
    #[test]
    fn doctor_counts_nested_roots_once_and_detects_bad_schema() {
        let root = tempfile::tempdir().unwrap();
        let nested = root.path().join("atlas");
        std::fs::create_dir(&nested).unwrap();
        std::fs::write(nested.join("endpoints.json"), b"42").unwrap();
        let value = storage_diagnostic(&[root.path().to_owned(), nested]);
        assert_eq!(value["files"], 1);
        assert_eq!(
            value["categories_bytes"]["atlas (URLs/source rows/response samples)"],
            2
        );
        assert_eq!(value["issues"].as_array().unwrap().len(), 1);
    }
}
