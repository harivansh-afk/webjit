//! `bdu`: a browser for agents that pays the model once per task.

mod profile;
mod run;
mod session;
mod surface;

use std::sync::Arc;

use anyhow::{bail, Context, Result};
use bdu_cdp::Browser;
use bdu_core::{resolve, Surface, Target};
use clap::{Parser, Subcommand};
use serde_json::json;

use crate::profile::span;
use crate::surface::ChromeSurface;

#[derive(Parser)]
#[command(
    name = "bdu",
    version,
    about = "A browser for agents that pays the model once per task"
)]
struct Cli {
    /// Chrome DevTools HTTP endpoint
    #[arg(
        long,
        global = true,
        env = "BDU_CDP",
        default_value = "http://127.0.0.1:19222"
    )]
    cdp: String,
    /// Session name: one tab per session
    #[arg(long, global = true, env = "BDU_SESSION", default_value = "default")]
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
    /// Open a URL in the session tab (creates the tab)
    Open { url: String },
    /// Typed state of the page with refs
    Snapshot {
        /// Interactive elements, headings and links only
        #[arg(short, long)]
        interactive: bool,
        /// Token budget
        #[arg(long, default_value_t = 1500)]
        budget: usize,
        /// Full tree, no budget
        #[arg(long)]
        full: bool,
        /// Raw Accessibility.getFullAXTree JSON plus url and title, for fixtures
        #[arg(long)]
        raw: bool,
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
        #[arg(long, default_value_t = 4)]
        max_calls: usize,
    },
    /// Execute a program from stdin (or a file) with no model
    Program { file: Option<String> },
    /// Close the session tab
    Close,
    /// Stored programs: `registry list [site]`, `registry clear [site]`
    Registry {
        action: String,
        site: Option<String>,
    },
}

fn parse_target(words: &[String]) -> Result<Target> {
    let joined = words.join(" ");
    let t = bdu_program::parse_target(&joined).map_err(|e| anyhow::anyhow!("{e}"))?;
    Ok(t)
}

async fn open_session(
    cli: &Cli,
    create_url: Option<&str>,
) -> Result<(Arc<Browser>, Arc<ChromeSurface>)> {
    let _s = span("connect");
    let browser = Arc::new(Browser::connect(&cli.cdp).await?);
    let existing = session::load(&cli.session).filter(|s| s.cdp == cli.cdp);
    let target = match (existing, create_url) {
        (Some(s), _) if browser.targets().await?.iter().any(|t| t.id == s.target) => s.target,
        (_, Some(url)) => {
            let id = browser.new_target(url, cli.background).await?;
            session::save(
                &cli.session,
                &session::Session {
                    target: id.clone(),
                    cdp: cli.cdp.clone(),
                },
            )?;
            id
        }
        _ => bail!(
            "no tab for session {:?}; run `bdu open <url>` first",
            cli.session
        ),
    };
    let surface = ChromeSurface::attach(&browser, &target, !cli.background).await?;
    Ok((browser, Arc::new(surface)))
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
    match &cli.cmd {
        Cmd::Open { url } => {
            let (_b, s) = open_session(cli, Some(url)).await?;
            if s.url().await? != *url {
                s.navigate(url).await?;
            }
            let quiet = s.settle().await?;
            let t = s.tree().await?;
            out(
                cli,
                json!({"url": t.url, "title": t.title, "quiet": quiet}),
                &format!("{}\n{}", t.title, t.url),
            );
        }
        Cmd::Snapshot {
            interactive,
            budget,
            full,
            raw,
        } => {
            let (_b, s) = open_session(cli, None).await?;
            if *raw {
                let v = bdu_lift::raw_snapshot(&s.page).await?;
                println!("{}", serde_json::to_string(&v)?);
                return Ok(());
            }
            let t = s.tree().await?;
            let text = if *full {
                t.render()
            } else {
                bdu_lift::compact(&t, *budget, *interactive)
            };
            out(
                cli,
                json!({"text": text, "nodes": t.root.walk().count()}),
                &text,
            );
        }
        Cmd::Click { target } => {
            let (_b, s) = open_session(cli, None).await?;
            let t = s.tree().await?;
            let node = resolve(&t, &parse_target(target)?).map_err(|e| anyhow::anyhow!("{e}"))?;
            let r = node.r#ref;
            s.click(r).await.context("click")?;
            let quiet = s.settle().await?;
            out(
                cli,
                json!({"clicked": r, "quiet": quiet, "url": s.url().await?}),
                &format!("clicked e{r}"),
            );
        }
        Cmd::Fill {
            submit,
            target,
            text,
        } => {
            let (_b, s) = open_session(cli, None).await?;
            let t = s.tree().await?;
            let node = resolve(&t, &parse_target(std::slice::from_ref(target))?)
                .map_err(|e| anyhow::anyhow!("{e}"))?;
            let r = node.r#ref;
            s.fill(r, text, *submit).await?;
            let quiet = s.settle().await?;
            out(
                cli,
                json!({"filled": r, "quiet": quiet}),
                &format!("filled e{r}"),
            );
        }
        Cmd::Select { target, value } => {
            let (_b, s) = open_session(cli, None).await?;
            let t = s.tree().await?;
            let node = resolve(&t, &parse_target(std::slice::from_ref(target))?)
                .map_err(|e| anyhow::anyhow!("{e}"))?;
            s.select(node.r#ref, value).await?;
            let quiet = s.settle().await?;
            out(
                cli,
                json!({"selected": node.r#ref, "quiet": quiet}),
                "selected",
            );
        }
        Cmd::Key { keys } => {
            let (_b, s) = open_session(cli, None).await?;
            s.key(keys).await?;
            let quiet = s.settle().await?;
            out(cli, json!({"key": keys, "quiet": quiet}), "ok");
        }
        Cmd::Scroll { dy } => {
            let (_b, s) = open_session(cli, None).await?;
            s.scroll(*dy).await?;
            let quiet = s.settle().await?;
            out(cli, json!({"scrolled": dy, "quiet": quiet}), "ok");
        }
        Cmd::Get { what, target } => {
            let (_b, s) = open_session(cli, None).await?;
            match what.as_str() {
                "url" => {
                    let u = s.url().await?;
                    out(cli, json!({"url": u}), &u);
                }
                "title" => {
                    let t = s.tree().await?;
                    out(cli, json!({"title": t.title}), &t.title);
                }
                "text" => {
                    let t = s.tree().await?;
                    let node = if target.is_empty() {
                        &t.root
                    } else {
                        resolve(&t, &parse_target(target)?).map_err(|e| anyhow::anyhow!("{e}"))?
                    };
                    let text = node.lines();
                    out(cli, json!({"text": text}), &text);
                }
                other => bail!("get {other}: use text, url or title"),
            }
        }
        Cmd::Settle => {
            let (_b, s) = open_session(cli, None).await?;
            let quiet = s.settle().await?;
            out(
                cli,
                json!({"quiet": quiet}),
                if quiet { "quiet" } else { "timeout" },
            );
        }
        Cmd::Run { goal, max_calls } => {
            let (b, s) = open_session(cli, Some("about:blank")).await?;
            let r = run::run(b, s, goal, *max_calls, cli.verbose).await?;
            let text = r.answer.clone();
            out(cli, serde_json::to_value(&r)?, &text);
        }
        Cmd::Program { file } => {
            let src = match file {
                Some(f) => std::fs::read_to_string(f)?,
                None => std::io::read_to_string(std::io::stdin())?,
            };
            let (b, s) = open_session(cli, Some("about:blank")).await?;
            let r = run::execute(b, s, &src).await?;
            out(cli, serde_json::to_value(&r)?, &r.answer);
        }
        Cmd::Registry { action, site } => {
            let reg = bdu_registry::Registry::open(bdu_registry::Registry::default_root());
            match action.as_str() {
                "list" => {
                    let items = reg.list(site.as_deref());
                    let mut lines = Vec::new();
                    for (p, c) in &items {
                        lines.push(format!(
                            "{}  ok={} fail={}  {}\n    {}",
                            c.site,
                            c.ok,
                            c.fail,
                            c.goal_template,
                            p.display()
                        ));
                    }
                    out(
                        cli,
                        serde_json::to_value(items.iter().map(|(_, c)| c).collect::<Vec<_>>())?,
                        &lines.join("\n"),
                    );
                }
                "clear" => {
                    let n = reg.clear(site.as_deref());
                    out(cli, json!({"cleared": n}), &format!("cleared {n}"));
                }
                other => bail!("registry {other}: use list or clear"),
            }
        }
        Cmd::Close => {
            if let Some(sess) = session::load(&cli.session) {
                if let Ok(b) = Browser::connect(&cli.cdp).await {
                    let _ = b.close_target(&sess.target).await;
                }
            }
            session::clear(&cli.session);
            out(cli, json!({"closed": true}), "closed");
        }
    }
    Ok(())
}

fn out(cli: &Cli, j: serde_json::Value, text: &str) {
    if cli.json {
        println!("{}", j);
    } else {
        println!("{text}");
    }
}
