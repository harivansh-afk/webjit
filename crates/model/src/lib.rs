//! Anthropic Messages API client: one tool, `run_program`, whose input is the program text.
//!
//! Reads `ANTHROPIC_BASE_URL`, `ANTHROPIC_API_KEY` or `ANTHROPIC_AUTH_TOKEN`, `ANTHROPIC_MODEL`
//! (program calls) and `BDU_MODEL_FAST` (formatting an answer from values already read).

use std::time::Duration;

use anyhow::{bail, Context, Result};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

pub const LANGUAGE: &str = include_str!("language.md");

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
pub struct Usage {
    #[serde(default)]
    pub input_tokens: u64,
    #[serde(default)]
    pub output_tokens: u64,
    #[serde(default)]
    pub cache_read_input_tokens: u64,
    #[serde(default)]
    pub cache_creation_input_tokens: u64,
}

#[derive(Clone, Debug)]
pub struct Reply {
    /// Raw assistant content blocks, appended verbatim to the conversation.
    pub content: Value,
    pub text: String,
    pub program: Option<(String, String)>, // (tool_use_id, program text)
    pub usage: Usage,
    pub model: String,
}

pub struct Client {
    http: reqwest::Client,
    base: String,
    auth: (String, String),
    pub model: String,
    pub fast_model: String,
}

impl Client {
    pub fn from_env() -> Result<Self> {
        let base = std::env::var("ANTHROPIC_BASE_URL")
            .unwrap_or_else(|_| "https://api.anthropic.com".into())
            .trim_end_matches('/')
            .to_string();
        let auth = if let Ok(k) = std::env::var("ANTHROPIC_API_KEY") {
            ("x-api-key".to_string(), k)
        } else if let Ok(t) = std::env::var("ANTHROPIC_AUTH_TOKEN") {
            ("authorization".to_string(), format!("Bearer {t}"))
        } else {
            bail!("set ANTHROPIC_API_KEY or ANTHROPIC_AUTH_TOKEN")
        };
        let model = std::env::var("ANTHROPIC_MODEL").unwrap_or_else(|_| "claude-opus-5-5".into());
        let fast_model = std::env::var("BDU_MODEL_FAST").unwrap_or_else(|_| model.clone());
        Ok(Self {
            http: reqwest::Client::builder()
                .timeout(Duration::from_secs(180))
                .build()?,
            base,
            auth,
            model,
            fast_model,
        })
    }

    fn tool() -> Value {
        json!({
            "name": "run_program",
            "description": "Run a complete browser program against the current page.",
            "input_schema": {"type": "object",
                "properties": {"program": {"type": "string", "description": "one statement per line"}},
                "required": ["program"]}
        })
    }

    /// One call. `messages` is the running conversation (user/assistant/tool_result turns).
    pub async fn call(&self, model: &str, messages: &[Value]) -> Result<Reply> {
        let body = json!({
            "model": model,
            "max_tokens": 4096,
            "system": [{"type": "text", "text": LANGUAGE, "cache_control": {"type": "ephemeral"}}],
            "tools": [Self::tool()],
            "messages": messages,
        });
        let resp = self
            .http
            .post(format!("{}/v1/messages", self.base))
            .header(&self.auth.0, &self.auth.1)
            .header("anthropic-version", "2023-06-01")
            .header("content-type", "application/json")
            .json(&body)
            .send()
            .await
            .context("anthropic request")?;
        let status = resp.status();
        let v: Value = resp.json().await.context("anthropic response")?;
        if !status.is_success() {
            bail!(
                "anthropic {}: {}",
                status,
                v["error"]["message"].as_str().unwrap_or("error")
            );
        }
        let content = v["content"].clone();
        let mut text = String::new();
        let mut program = None;
        for b in content.as_array().into_iter().flatten() {
            match b["type"].as_str() {
                Some("text") => {
                    if !text.is_empty() {
                        text.push(' ');
                    }
                    text.push_str(b["text"].as_str().unwrap_or_default());
                }
                Some("tool_use") if b["name"] == "run_program" && program.is_none() => {
                    program = Some((
                        b["id"].as_str().unwrap_or_default().to_string(),
                        b["input"]["program"]
                            .as_str()
                            .unwrap_or_default()
                            .to_string(),
                    ));
                }
                _ => {}
            }
        }
        let usage: Usage = serde_json::from_value(v["usage"].clone()).unwrap_or_default();
        Ok(Reply {
            content,
            text,
            program,
            usage,
            model: model.to_string(),
        })
    }
}
