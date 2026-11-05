//! MCP stdio adapter. Each call uses the same one-shot operations as the CLI.
use crate::ops::Ops;
use rmcp::{
    handler::server::{router::tool::ToolRouter, wrapper::Parameters},
    model::{CallToolResult, ServerCapabilities, ServerConfig},
    schemars, tool, tool_handler, tool_router, ServerHandler, ServiceExt,
};
use serde::Deserialize;

const INSTRUCTIONS: &str = r#"webjit drives Chrome over CDP (running owned browser preferred, otherwise port 19222; override WEBJIT_CDP). Prefer run(goal) for whole tasks: one model call writes a guarded program; re-entry happens only on deopt. program executes text without a model. Use open first for step-by-step work, then snapshot to discover refs. Targets: e42, role "name", role "name" @2, or "name"; names match exactly then case-insensitive substring. Use session names to keep tabs apart. Each call reconnects; refs are Chrome node ids. Every action settles before returning; never add sleeps. snapshot defaults to a 1500-token budget; interactive filters to controls/headings/links, full removes the budget. get_text reads structured subtree lines with hrefs. fill submit presses Enter; select accepts value or label; key accepts Enter, Tab, Control+a; scroll defaults to 800 pixels. Program statements: navigate URL; click TARGET; fill TARGET = "text" [submit]; select TARGET = "value"; key Enter; scroll 800; expect url GLOB; expect [!]text "substring"; expect [!]TARGET; read VAR = TARGET; read all VAR = TARGET; read lines VAR = TARGET; read VAR = /regex/; return answer with {VAR} placeholders. Guards wait up to 10 seconds. Missing session: open a URL. Missing Chrome: run webjit browser start. Close sessions when finished. Full reference: webjit skills get."#;

#[derive(Debug, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Run {
    session: Option<String>,
    goal: String,
    max_calls: Option<usize>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Program {
    session: Option<String>,
    language: Option<String>,
    program: String,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Open {
    session: Option<String>,
    url: String,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Snapshot {
    session: Option<String>,
    interactive: Option<bool>,
    budget: Option<usize>,
    full: Option<bool>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Click {
    session: Option<String>,
    target: String,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Fill {
    session: Option<String>,
    target: String,
    text: String,
    submit: Option<bool>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Select {
    session: Option<String>,
    target: String,
    value: String,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Key {
    session: Option<String>,
    keys: String,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Scroll {
    session: Option<String>,
    dy: Option<i64>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct GetText {
    session: Option<String>,
    target: Option<String>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Session {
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
        description = "reads the page, asks the model for one complete program, executes it with guards, and re-enters the model only if a guard fails."
    )]
    async fn run(&self, Parameters(p): Parameters<Run>) -> CallToolResult {
        let session = p.session.as_deref().unwrap_or(&self.default_session);
        result(
            self.ops
                .run(session, &p.goal, p.max_calls.unwrap_or(12))
                .await,
        )
    }
    #[tool(description = "Execute a program with no model.")]
    async fn program(&self, Parameters(p): Parameters<Program>) -> CallToolResult {
        let session = p.session.as_deref().unwrap_or(&self.default_session);
        let language = p.language.as_deref().unwrap_or("dsl");
        if !matches!(language, "py" | "dsl") {
            return result(Err(anyhow::anyhow!("language must be dsl or py")));
        }
        result(
            self.ops
                .program_language(session, &p.program, language)
                .await,
        )
    }
    #[tool(description = "Creates the session tab, settles.")]
    async fn open(&self, Parameters(p): Parameters<Open>) -> CallToolResult {
        let session = p.session.as_deref().unwrap_or(&self.default_session);
        result(self.ops.open(session, &p.url).await)
    }
    #[tool(description = "Typed state: eNN role name = value -> href [states].")]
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
            Ok(shot) => CallToolResult::success(vec![rmcp::model::ContentBlock::image(
                shot.data,
                "image/jpeg",
            )]),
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
    async fn key(&self, Parameters(p): Parameters<Key>) -> CallToolResult {
        let session = p.session.as_deref().unwrap_or(&self.default_session);
        result(self.ops.key(session, &p.keys).await)
    }
    #[tool(description = "Scroll the page by pixels.")]
    async fn scroll(&self, Parameters(p): Parameters<Scroll>) -> CallToolResult {
        let session = p.session.as_deref().unwrap_or(&self.default_session);
        result(self.ops.scroll(session, p.dy.unwrap_or(800)).await)
    }
    #[tool(description = "Subtree as role name = value -> href lines.")]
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
    match value {
        Ok(value) => CallToolResult::structured(value),
        Err(error) => {
            CallToolResult::error(vec![rmcp::model::ContentBlock::text(format!("{error:#}"))])
        }
    }
}

#[tool_handler(router = self.tool_router)]
impl ServerHandler for Mcp {
    fn get_info(&self) -> ServerConfig {
        let mut config = ServerConfig::default().with_instructions(INSTRUCTIONS);
        config.capabilities = ServerCapabilities::builder().enable_tools().build();
        config.server_info = rmcp::model::Implementation::new("webjit", env!("CARGO_PKG_VERSION"));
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
