use anyhow::{Context, Result};
use clap::Subcommand;
use serde_json::{json, Value};

#[derive(Subcommand)]
pub enum GraphCmd {
    /// Crawl at most 30 public pages using same-origin GET only. No browser scripts.
    Seed {
        #[arg(long)]
        platform: String,
        /// Override the known platform's public source host.
        #[arg(long)]
        host: Option<String>,
    },
    /// Retrieve ranked action sequences from a recorded page type.
    Route {
        #[arg(long)]
        scope: String,
        #[arg(long)]
        from: String,
        #[arg(long)]
        goal: String,
    },
}
pub async fn run(cmd: &GraphCmd) -> Result<Value> {
    match cmd {
        GraphCmd::Seed { platform, host } => {
            let default = match platform.as_str() {
                "mediawiki" => Some("https://en.wikipedia.org/wiki/Main_Page"),
                "wordpress" => Some("https://wptavern.com/"),
                _ => None,
            };
            let url = host.as_deref().or(default).context(
                "platform has no default host; pass --host with its public homepage URL",
            )?;
            let report = graph::seed(&webjit_core::atlas_dir(), platform, url).await?;
            let text=format!("graph seed {}: {} pages, {} page types, {} transitions, {} GET attempts; {} errors",platform,report.pages,report.page_types,report.transitions,report.requests,report.errors.len());
            let mut value = serde_json::to_value(report)?;
            value["text"] = json!(text);
            Ok(value)
        }
        GraphCmd::Route { scope, from, goal } => {
            let paths = graph::route(scope, from, goal)?;
            Ok(json!({"text":serde_json::to_string_pretty(&paths)?,"paths":paths}))
        }
    }
}
