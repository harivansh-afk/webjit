//! `webjit`: a browser runtime for host-authored guarded Python programs.

mod backfill;
mod brief;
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
mod screenshot;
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
    #[arg(long, global = true, env = "WEBJIT_SESSION", default_value = "default")]
    session: String,
    /// JSON output.
    #[arg(long, global = true)]
    json: bool,
    /// Print a span tree of where the milliseconds went.
    #[arg(long)]
    profile: bool,
    /// Show detailed errors.
    #[arg(long, global = true)]
    verbose: bool,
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
            let mut value = browser::doctor(cli.cdp.as_deref()).await?;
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
            println!("{}", ops.look(name, url.as_deref(), task.as_deref()).await?);
            return Ok(true);
        }
        Cmd::Do {
            file,
            task,
            reuse,
            confirm_writes,
            args,
            base,
        } => {
            let src = match file.as_deref() {
                _ if reuse.is_some() => String::new(),
                Some(f) if f != "-" => std::fs::read_to_string(f)?,
                _ => std::io::read_to_string(std::io::stdin())?,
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
            println!("{}", result.text());
            return Ok(result.success);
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
        Cmd::Explore { origin } => ops.explore(name, origin).await?,
        Cmd::Program { file, goal } => {
            let src = match file {
                Some(f) => std::fs::read_to_string(f)?,
                None => std::io::read_to_string(std::io::stdin())?,
            };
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
    if failed && !cli.json {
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
            Cmd::Look { .. }
            | Cmd::Do { .. }
            | Cmd::Mcp
            | Cmd::Hook { .. }
            | Cmd::Prefetch { .. }
            | Cmd::Skills { .. } => unreachable!(),
        };
        println!("{text}");
    }
    Ok(!failed)
}
