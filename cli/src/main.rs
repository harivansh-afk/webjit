//! `webjit`: a browser for agents that pays the model once per task.

mod browser;
mod mcp;
mod ops;
mod profile;
mod run;
mod loop_guard;
mod trajectories;
mod screenshot;
mod session;
mod surface;

use crate::profile::span;
use anyhow::{bail, Result};
use clap::{Parser, Subcommand};
use serde_json::json;

const SKILL: &str = include_str!("../../skills/webjit/SKILL.md");

#[derive(Subcommand)]
enum SkillsCmd {
    Get,
}

#[derive(Parser)]
#[command(
    name = "webjit",
    version,
    about = "A browser for agents that pays the model once per task"
)]
struct Cli {
    /// Chrome DevTools HTTP endpoint
    #[arg(long, global = true, env = "WEBJIT_CDP")]
    cdp: Option<String>,
    /// Session name: one tab per session
    #[arg(long, global = true, env = "WEBJIT_SESSION", default_value = "default")]
    session: String,
    /// JSON output
    #[arg(long, global = true)]
    json: bool,
    /// Print a span tree of where the milliseconds went
    #[arg(long, global = true)]
    profile: bool,
    /// Print each executed program statement and elapsed milliseconds
    #[arg(long, global = true)]
    verbose: bool,
    /// Keep the tab in the background (no bringToFront on actions)
    #[arg(long, global = true)]
    background: bool,
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// Inspect and export local training records without connecting to a browser
    Trajectories { #[command(subcommand)] cmd: trajectories::Command },
    /// Manage webjit's persistent headful Chromium
    Browser {
        #[command(subcommand)]
        cmd: browser::BrowserCmd,
    },
    /// Serve browser tools over MCP stdio
    Mcp,
    /// Read the embedded agent reference
    Skills {
        #[command(subcommand)]
        cmd: SkillsCmd,
    },
    /// Learn read-only site coverage in an owned background tab
    Explore { origin: String },
    /// Open a URL in the session tab (creates the tab)
    Open { url: String },
    /// Typed state of the page with refs
    Snapshot {
        /// Observation source (overrides WEBJIT_LIFT)
        #[arg(long, value_parser = ["ax", "apc"])]
        source: Option<String>,
        /// Interactive elements, headings and links only
        #[arg(short, long)]
        interactive: bool,
        /// Token budget
        #[arg(long, default_value_t = 1500)]
        budget: usize,
        /// Full tree, no budget
        #[arg(long)]
        full: bool,
        /// Raw source CDP JSON (AX also includes URL and title), for fixtures
        #[arg(long)]
        raw: bool,
    },
    /// Capture the viewport as a JPEG
    Screenshot {
        #[arg(long)]
        out: Option<String>,
    },
    /// Click an element: a ref (e42) or `role "name"`
    Click { target: Vec<String> },
    /// Clear and type into an element; --submit presses Enter
    Fill {
        #[arg(long)]
        submit: bool,
        target: String,
        text: String,
    },
    /// Select an option by value or label
    Select { target: String, value: String },
    /// Press a key, e.g. Enter, Tab, Control+a
    Key { keys: String },
    /// Scroll the page by pixels
    Scroll {
        #[arg(default_value_t = 800)]
        dy: i64,
    },
    /// Read something: `text <target>`, `url`, `title`
    Get { what: String, target: Vec<String> },
    /// Wait until the page is quiet
    Settle,
    /// Run a goal: one model call writes a program, the runtime executes it
    Run {
        goal: String,
        #[arg(long, default_value_t = 12)]
        max_calls: usize,
    },
    /// Execute a program from stdin (or a file) with no model
    Program {
        #[arg(long, default_value = "dsl", value_parser = ["dsl", "py"])]
        lang: String,
        file: Option<String>,
    },
    /// Print the latest run recording as JSONL (works after closing the tab)
    Requests,
    /// Close the session tab
    Close,
    /// Stored programs: `registry list [site]`, `registry clear [site]`, `registry prune [site]`
    Registry {
        action: String,
        site: Option<String>,
    },
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();
    if cli.profile {
        profile::enable();
    }
    let result = go(&cli).await;
    if cli.profile {
        eprintln!("{}", profile::report());
    }
    result
}

async fn go(cli: &Cli) -> Result<()> {
    let _total = span("total");
    let ops = ops::Ops {
        cdp: match &cli.cdp {
            Some(endpoint) => endpoint.clone(),
            None if matches!(
                cli.cmd,
                Cmd::Browser { .. } | Cmd::Skills { .. } | Cmd::Requests | Cmd::Trajectories { .. }
            ) =>
            {
                String::new()
            }
            None => browser::default_endpoint().await,
        },
        background: cli.background,
        verbose: cli.verbose,
    };
    let name = &cli.session;
    let value = match &cli.cmd {
        Cmd::Trajectories { cmd } => trajectories::run(cmd)?,
        Cmd::Browser { cmd } => browser::run(cmd).await?,
        Cmd::Mcp => return mcp::serve(ops, cli.session.clone()).await,
        Cmd::Skills {
            cmd: SkillsCmd::Get,
        } => {
            print!("{}", SKILL);
            return Ok(());
        }
        Cmd::Requests => {
            print!(
                "{}",
                std::fs::read_to_string(session::requests_path(name)?)?
            );
            return Ok(());
        }
        Cmd::Explore { origin } => {
            let project = std::env::var("WEBJIT_JIT_PROJECT").unwrap_or_else(|_| format!("{}/../jit", env!("CARGO_MANIFEST_DIR")));
            let mut command = tokio::process::Command::new("uv");
            command.args(["run", "--project", &project, "jit", "explore", origin, "--cdp", &ops.cdp]);
            if let Ok(atlas) = std::env::var("WEBJIT_ATLAS_WRITE_DIR").or_else(|_| std::env::var("WEBJIT_ATLAS_DIR")) { command.args(["--atlas", &atlas]); }
            let output = command.output().await?;
            if !output.status.success() { bail!("exploration failed: {}", String::from_utf8_lossy(&output.stderr)); }
            serde_json::from_slice(&output.stdout)?
        }
        Cmd::Open { url } => ops.open(name, url).await?,
        Cmd::Snapshot {
            source,
            interactive,
            budget,
            full,
            raw,
        } => {
            if let Some(source) = source {
                std::env::set_var("WEBJIT_LIFT", source);
            }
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
        Cmd::Run { goal, max_calls } => ops.run(name, goal, *max_calls).await?,
        Cmd::Program { file, lang } => {
            let src = match file {
                Some(f) => std::fs::read_to_string(f)?,
                None => std::io::read_to_string(std::io::stdin())?,
            };
            ops.program_language(name, &src, lang).await?
        }
        Cmd::Close => ops.close(name).await?,
        Cmd::Registry { action, site } => {
            let reg = webjit_registry::Registry::open(webjit_registry::Registry::default_root());
            match action.as_str() {
                "list" => {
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
                "prune" => json!({"text": format!("pruned {}", reg.prune(site.as_deref())?)}),
                "clear" => json!({"text": format!("cleared {}", reg.clear(site.as_deref()))}),
                other => bail!("registry {other}: use list, prune or clear"),
            }
        }
    };
    if cli.json || matches!(cli.cmd, Cmd::Snapshot { raw: true, .. }) {
        println!("{value}");
    } else {
        let text = match &cli.cmd {
            Cmd::Open { .. } => format!(
                "{}\n{}",
                value["title"].as_str().unwrap(),
                value["url"].as_str().unwrap()
            ),
            Cmd::Trajectories { .. } => serde_json::to_string_pretty(&value)?,
            Cmd::Explore { .. } => serde_json::to_string_pretty(&value)?,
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
            Cmd::Run { .. } | Cmd::Program { .. } => value["answer"].as_str().unwrap().into(),
            Cmd::Close => "closed".into(),
            Cmd::Browser { .. } | Cmd::Registry { .. } => {
                value["text"].as_str().unwrap_or_default().into()
            }
            Cmd::Mcp | Cmd::Skills { .. } | Cmd::Requests => unreachable!(),
        };
        println!("{text}");
    }
    Ok(())
}

#[cfg(test)]
mod recorder_tests;
