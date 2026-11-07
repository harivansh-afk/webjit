//! Page evaluation, native actor and read-only process-fetch adapter.
use crate::{transport, Connection, Event};
use anyhow::{bail, Context, Result};
use serde_json::{json, Value};
use std::sync::Arc;
use tokio::sync::broadcast;
#[derive(Clone)]
pub struct Page {
    pub conn: Arc<Connection>,
    pub session: String,
    pub target: String,
}

impl Page {
    pub async fn cmd(&self, method: &str, params: Value) -> Result<Value> {
        self.conn.send(method, params, Some(&self.session)).await
    }

    /// Keep AX node identity and the renderer's computed cache alive across lifts.
    /// True when this call enabled the domain: the renderer has not yet built
    /// the tree.
    pub async fn enable_accessibility(&self) -> Result<bool> {
        let mut enabled = self.conn.accessibility.lock().await;
        if enabled.contains(&self.session) {
            return Ok(false);
        }
        self.cmd("Accessibility.enable", json!({})).await?;
        enabled.insert(self.session.clone());
        Ok(true)
    }

    /// One harmless native wait probes registration and the opt-in switch at attach.
    pub async fn agent_available(&self) -> Result<bool> {
        match self.cmd("Agent.waitStable", json!({"timeoutMs": 1})).await {
            Ok(value) => Ok(value["reason"].is_string()),
            Err(error)
                if error.chain().any(|e| {
                    let message = e.to_string();
                    message.contains("wasn't found")
                        || message.contains("Method not found")
                        || message.contains("enable-agent-protocol")
                }) =>
            {
                Ok(false)
            }
            Err(error) => Err(error),
        }
    }

    /// Invoke Chromium's opt-in renderer actor. ActionResultCode failures remain errors.
    pub async fn agent_invoke(&self, node_id: u64, action: Value) -> Result<Value> {
        let result = self
            .cmd("Agent.invoke", json!({"nodeId": node_id, "action": action}))
            .await?;
        match result["result"].as_str() {
            Some("kOk") => Ok(result),
            Some(code) => bail!(
                "actor {code}: {}",
                result["message"].as_str().unwrap_or_default()
            ),
            None => bail!("Agent.invoke returned no ActionResultCode"),
        }
    }

    /// Wait using Chromium's renderer page stability monitor.
    pub async fn agent_wait_stable(&self, timeout_ms: u64) -> Result<String> {
        let result = self
            .cmd("Agent.waitStable", json!({"timeoutMs": timeout_ms}))
            .await?;
        Ok(result["reason"]
            .as_str()
            .context("Agent.waitStable reason")?
            .to_owned())
    }

    /// Events for this page only.
    pub fn events(&self) -> (broadcast::Receiver<Event>, String) {
        (self.conn.subscribe(), self.session.clone())
    }

    pub async fn eval(&self, expression: &str) -> Result<Value> {
        let r = self
            .cmd(
                "Runtime.evaluate",
                json!({"expression": expression, "returnByValue": true, "awaitPromise": true}),
            )
            .await?;
        if let Some(e) = r.get("exceptionDetails") {
            bail!(
                "evaluate: {}",
                e.get("text").and_then(Value::as_str).unwrap_or("exception")
            );
        }
        Ok(r["result"]["value"].clone())
    }

    async fn eval_data(&self, expression: &str) -> Result<Value> {
        let r = self
            .cmd(
                "Runtime.evaluate",
                json!({"expression": expression, "returnByValue": true, "awaitPromise": true}),
            )
            .await?;
        if let Some(e) = r.get("exceptionDetails") {
            bail!(
                "evaluate: {}",
                e["exception"]["description"]
                    .as_str()
                    .or_else(|| e.get("text").and_then(Value::as_str))
                    .unwrap_or("exception")
            );
        }
        Ok(r["result"]["value"].clone())
    }

    pub fn json_endpoints(&self) -> Vec<String> {
        let log = self.conn.recording.lock().unwrap();
        let mut endpoints = std::collections::BTreeSet::new();
        for row in &log.rows {
            if row["session"] != self.session
                || !crate::recording::json_mime(row["response"]["mime"].as_str().unwrap_or(""))
            {
                continue;
            }
            if let Ok(url) = reqwest::Url::parse(row["request"]["url"].as_str().unwrap_or("")) {
                let mut path = url.path().to_string();
                let data: Value =
                    serde_json::from_str(row["request"]["post_data"].as_str().unwrap_or(""))
                        .unwrap_or(Value::Null);
                let op = data["operationName"]
                    .as_str()
                    .map(str::to_string)
                    .or_else(|| {
                        url.query_pairs()
                            .find(|(k, _)| k == "operationName")
                            .map(|(_, v)| v.into_owned())
                    });
                if let Some(op) = op {
                    path.push_str(&format!(" operation {op}"));
                }
                endpoints.insert(path.replace(['\n', '\r'], " "));
            }
        }
        endpoints.into_iter().collect()
    }

    pub async fn js(&self, expression: &str) -> Result<Value> {
        self.eval_data(&format!(r#"(async () => {{
            const value = await ({expression});
            const seen = new WeakSet();
            const safe = value => {{
                if (value === null || typeof value === 'string' || typeof value === 'boolean') return value;
                if (typeof value === 'number') return Number.isFinite(value) ? value : String(value);
                if (typeof value !== 'object') return String(value);
                if (seen.has(value)) return String(value);
                seen.add(value);
                let result;
                if (Array.isArray(value)) result = value.map(safe);
                else if (Object.getPrototypeOf(value) === Object.prototype || Object.getPrototypeOf(value) === null) result = Object.fromEntries(Object.entries(value).map(([k,v]) => [k,safe(v)]));
                else result = String(value);
                seen.delete(value);
                return result;
            }};
            return safe(value);
        }})()"#)).await
    }

    pub async fn fetch(
        &self,
        url: &str,
        method: &str,
        body: Value,
        headers: Value,
        allow_write: bool,
        allowed: Vec<String>,
    ) -> Result<Value> {
        self.fetch_options(url, method, body, headers, allow_write, allowed, json!({}))
            .await
    }

    #[allow(clippy::too_many_arguments)]
    pub async fn fetch_options(
        &self,
        url: &str,
        method: &str,
        body: Value,
        headers: Value,
        allow_write: bool,
        allowed: Vec<String>,
        options: Value,
    ) -> Result<Value> {
        // Legacy callers (including sitemap discovery) have a strictly read-only API.
        // Program owns GraphQL and write authorization; it calls transport directly.
        let _ = allow_write;
        if !matches!(method.to_ascii_uppercase().as_str(), "GET" | "HEAD") || !body.is_null() {
            bail!("Page::fetch is read-only; use the program SDK with an explicit write contract");
        }
        let result = transport::execute(
            self,
            url,
            method,
            body.clone(),
            headers,
            |raw, _, _| {
                let parsed = reqwest::Url::parse(raw).map_err(|e| e.to_string())?;
                if parsed.query_pairs().any(|(key, _)| {
                    matches!(key.as_ref(), "query" | "extensions" | "operationName")
                }) {
                    return Err(
                        "Page::fetch cannot authorize GraphQL operations; use the program SDK"
                            .into(),
                    );
                }
                Ok(false)
            },
            allowed,
            options,
        )
        .await
        .map_err(anyhow::Error::msg)?;
        transport::record_response(self, url, method, &body, &result)
            .await
            .map_err(anyhow::Error::msg)?;
        if result["truncated"] == true || result["encoding_errors"] == true {
            bail!("fetch response is incomplete or exceeds 1 MiB; request a smaller result");
        }
        Ok(result)
    }

    pub async fn bring_to_front(&self) -> Result<()> {
        self.cmd("Page.bringToFront", json!({})).await.map(|_| ())
    }
}
