//! MCP stdio adapter. Each call uses the same one-shot operations as the CLI.
use crate::ops::Ops;
use rmcp::{
    handler::server::{router::tool::ToolRouter, wrapper::Parameters},
    model::{CallToolResult, ServerCapabilities, ServerConfig},
    schemars, tool, tool_handler, tool_router, ServerHandler, ServiceExt,
};
use serde::Deserialize;

const INSTRUCTIONS: &str = r#"webjit drives Chrome and starts its owned browser on first use. Sessions persist across calls; actions settle automatically.

For whole tasks use program: you are the model, so write the guarded DSL yourself. No provider key is needed. For step-by-step work use open, snapshot, then actions and reads. run is optional autonomous mode with a provider key.

Targets: e42 (Chrome node ID), role "name", "name", or role "name" @2. Snapshot again after navigation.

navigate URL
click TARGET
fill TARGET = "text" [submit]
select TARGET = "value"
key Enter | scroll 800
expect url GLOB | expect [!]text "text" | expect [!]TARGET
read VAR = TARGET | read all VAR = TARGET | read lines VAR = TARGET
read VAR = /regex/ | screenshot
require LABEL
return answer with {VAR} proved r1=VAR, r2=g1

require/proved enables evidence-checked registry replay when program has a goal (include its URL). Each passing expect is g1, g2, etc.; ordinary programs can omit require/proved.

DEOPT: use the supplied brief and continue from the current state. No browser found: run webjit browser install or set WEBJIT_CHROMIUM. Access blocked: ask the user to resolve login/challenge using webjit browser start --headed, then retry. Full reference: webjit skills get."#;

#[derive(Debug, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Run {
    /// Session name for a persistent tab; defaults to the server session. Use the same name on related calls.
    session: Option<String>,
    /// Task goal, including its site URL for registry replay.
    goal: String,
    /// Maximum autonomous model calls; defaults to 12.
    max_calls: Option<usize>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Program {
    /// Session name for a persistent tab; defaults to the server session. Use the same name on related calls.
    session: Option<String>,
    /// Newline-separated DSL source. You write this whole-task program; require/proved statements provide evidence for goal-based caching.
    program: String,
    /// Task goal, including its site URL for registry replay.
    goal: Option<String>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Open {
    /// Session name for a persistent tab; defaults to the server session. Use the same name on related calls.
    session: Option<String>,
    /// Absolute URL to open in the session tab.
    url: String,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Snapshot {
    /// Session name for a persistent tab; defaults to the server session. Use the same name on related calls.
    session: Option<String>,
    /// Show controls, headings, and links only; defaults to false.
    interactive: Option<bool>,
    /// Approximate snapshot token budget; defaults to 1500.
    budget: Option<usize>,
    /// Return the full tree without a token budget; defaults to false.
    full: Option<bool>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Click {
    /// Session name for a persistent tab; defaults to the server session. Use the same name on related calls.
    session: Option<String>,
    /// A snapshot ref such as e42, role and quoted name, or quoted name; optional @2 selects the second match.
    target: String,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Fill {
    /// Session name for a persistent tab; defaults to the server session. Use the same name on related calls.
    session: Option<String>,
    /// A snapshot ref such as e42, role and quoted name, or quoted name; optional @2 selects the second match.
    target: String,
    /// Text to type into the target, replacing its existing value.
    text: String,
    /// Press Enter after filling; defaults to false.
    submit: Option<bool>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Select {
    /// Session name for a persistent tab; defaults to the server session. Use the same name on related calls.
    session: Option<String>,
    /// A snapshot ref such as e42, role and quoted name, or quoted name; optional @2 selects the second match.
    target: String,
    /// Option value or visible label to select.
    value: String,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Key {
    /// Session name for a persistent tab; defaults to the server session. Use the same name on related calls.
    session: Option<String>,
    /// Key chord such as Enter, Tab, or Control+a.
    keys: String,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Scroll {
    /// Session name for a persistent tab; defaults to the server session. Use the same name on related calls.
    session: Option<String>,
    /// Vertical scroll distance in pixels; positive scrolls down, default 800.
    dy: Option<i64>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct GetText {
    /// Session name for a persistent tab; defaults to the server session. Use the same name on related calls.
    session: Option<String>,
    /// A snapshot ref such as e42, role and quoted name, or quoted name; optional @2 selects the second match.
    target: Option<String>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Session {
    /// Session name for a persistent tab; defaults to the server session. Use the same name on related calls.
    session: Option<String>,
}

#[derive(Clone)]
pub struct Mcp {
    ops: Ops,
    default_session: String,
    tool_router: ToolRouter<Self>,
}

#[tool_router]
impl Mcp {
    fn new(ops: Ops, default_session: String) -> Self {
        Self {
            ops,
            default_session,
            tool_router: Self::tool_router(),
        }
    }
    #[tool(
        description = "Run a goal autonomously using a configured provider key. If no key is available, use program and write the DSL yourself."
    )]
    async fn run(&self, Parameters(p): Parameters<Run>) -> CallToolResult {
        let session = p.session.as_deref().unwrap_or(&self.default_session);
        result(
            self.ops
                .run(session, &p.goal, p.max_calls.unwrap_or(12), false)
                .await,
        )
    }
    #[tool(
        description = "Execute a whole-task guarded DSL program written by you, the host agent, without another model or provider key. Use newline-separated navigate URL; click TARGET; fill TARGET = \"text\" [submit]; select TARGET = \"value\"; key Enter; scroll N; expect url GLOB or text \"text\" or TARGET; read VAR = TARGET; return answer with {VAR}, and require LABEL / proved r1=VAR for goal-based replay."
    )]
    async fn program(&self, Parameters(p): Parameters<Program>) -> CallToolResult {
        let session = p.session.as_deref().unwrap_or(&self.default_session);
        result(
            self.ops
                .program(session, &p.program, p.goal.as_deref())
                .await,
        )
    }
    #[tool(
        description = "Open a URL in the session tab and wait for the page to settle. A missing browser or tab is created automatically."
    )]
    async fn open(&self, Parameters(p): Parameters<Open>) -> CallToolResult {
        let session = p.session.as_deref().unwrap_or(&self.default_session);
        result(self.ops.open(session, &p.url).await)
    }
    #[tool(
        description = "Read the page URL, title, and typed accessibility tree with stable eNN node refs. Use these refs or role/name targets for subsequent actions."
    )]
    async fn snapshot(&self, Parameters(p): Parameters<Snapshot>) -> CallToolResult {
        let session = p.session.as_deref().unwrap_or(&self.default_session);
        result(
            self.ops
                .snapshot(
                    session,
                    p.interactive.unwrap_or(false),
                    p.budget.unwrap_or(1500),
                    p.full.unwrap_or(false),
                    false,
                )
                .await,
        )
    }
    #[tool(description = "Capture the viewport as a JPEG image (at most 1280 pixels wide).")]
    async fn screenshot(&self, Parameters(p): Parameters<Session>) -> CallToolResult {
        let session = p.session.as_deref().unwrap_or(&self.default_session);
        match self.ops.capture(session).await {
            Ok(shot) => {
                let mut result = CallToolResult::structured(
                    serde_json::json!({"ok":true,"url":shot.url,"width":shot.width,"height":shot.height}),
                );
                result
                    .content
                    .insert(0, rmcp::model::ContentBlock::image(shot.data, "image/jpeg"));
                result
            }
            Err(e) => result(Err(e)),
        }
    }
    #[tool(description = "Click a ref (e42) or role and name.")]
    async fn click(&self, Parameters(p): Parameters<Click>) -> CallToolResult {
        let session = p.session.as_deref().unwrap_or(&self.default_session);
        result(self.ops.click(session, &p.target).await)
    }
    #[tool(description = "Fill a target; submit presses Enter after typing.")]
    async fn fill(&self, Parameters(p): Parameters<Fill>) -> CallToolResult {
        let session = p.session.as_deref().unwrap_or(&self.default_session);
        result(
            self.ops
                .fill(session, &p.target, &p.text, p.submit.unwrap_or(false))
                .await,
        )
    }
    #[tool(description = "Select an option by value or label.")]
    async fn select(&self, Parameters(p): Parameters<Select>) -> CallToolResult {
        let session = p.session.as_deref().unwrap_or(&self.default_session);
        result(self.ops.select(session, &p.target, &p.value).await)
    }
    #[tool(description = "Press Enter, Tab, or Control+a.")]
    async fn press(&self, Parameters(p): Parameters<Key>) -> CallToolResult {
        let session = p.session.as_deref().unwrap_or(&self.default_session);
        result(self.ops.key(session, &p.keys).await)
    }
    #[tool(description = "Scroll the page by pixels.")]
    async fn scroll(&self, Parameters(p): Parameters<Scroll>) -> CallToolResult {
        let session = p.session.as_deref().unwrap_or(&self.default_session);
        result(self.ops.scroll(session, p.dy.unwrap_or(800)).await)
    }
    #[tool(
        description = "Read structured text from the page or a target subtree. Lines include roles, names, values, and link URLs."
    )]
    async fn get_text(&self, Parameters(p): Parameters<GetText>) -> CallToolResult {
        let session = p.session.as_deref().unwrap_or(&self.default_session);
        result(
            self.ops
                .get(session, "text", p.target.as_deref().unwrap_or(""))
                .await,
        )
    }
    #[tool(description = "Read the page URL.")]
    async fn get_url(&self, Parameters(p): Parameters<Session>) -> CallToolResult {
        let session = p.session.as_deref().unwrap_or(&self.default_session);
        result(self.ops.get(session, "url", "").await)
    }
    #[tool(description = "Read the current page title.")]
    async fn title(&self, Parameters(p): Parameters<Session>) -> CallToolResult {
        let session = p.session.as_deref().unwrap_or(&self.default_session);
        result(self.ops.get(session, "title", "").await)
    }
    #[tool(description = "Wait until the page is quiet.")]
    async fn settle(&self, Parameters(p): Parameters<Session>) -> CallToolResult {
        let session = p.session.as_deref().unwrap_or(&self.default_session);
        result(self.ops.settle(session).await)
    }
    #[tool(description = "Close the session tab.")]
    async fn close(&self, Parameters(p): Parameters<Session>) -> CallToolResult {
        let session = p.session.as_deref().unwrap_or(&self.default_session);
        result(self.ops.close(session).await)
    }
}

fn result(value: anyhow::Result<serde_json::Value>) -> CallToolResult {
    let mut value = match value {
        Ok(value) => value,
        Err(error) => serde_json::json!({"ok":false,"error":error.to_string()}),
    };
    if let Some(object) = value.as_object_mut() {
        object.remove("effect");
    }
    let failed = value["ok"] == false || value["success"] == false;
    value["ok"] = serde_json::json!(!failed);
    // Text is required by clients that do not render structuredContent.
    let text = value["text"]
        .as_str()
        .map(str::to_owned)
        .unwrap_or_else(|| value.to_string());
    let mut result = CallToolResult::structured(value);
    result.content = vec![rmcp::model::ContentBlock::text(text)];
    result.is_error = Some(failed);
    result
}

#[tool_handler(router = self.tool_router)]
impl ServerHandler for Mcp {
    fn get_info(&self) -> ServerConfig {
        let mut config = ServerConfig::default().with_instructions(INSTRUCTIONS);
        config.capabilities = ServerCapabilities::builder().enable_tools().build();
        config.server_info =
            rmcp::model::Implementation::new(webjit_core::APP_NAME, env!("CARGO_PKG_VERSION"));
        config
    }
}

pub async fn serve(ops: Ops, default_session: String) -> anyhow::Result<()> {
    Mcp::new(ops, default_session)
        .serve(rmcp::transport::stdio())
        .await?
        .waiting()
        .await?;
    Ok(())
}
