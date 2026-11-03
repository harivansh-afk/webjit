//! Chrome DevTools Protocol transport: one WebSocket to the browser, flat sessions per target,
//! request/response by id, events on a broadcast channel.
//!
//! Attaches to a running Chrome (`--remote-debugging-port`). Nothing here knows about pages
//! as state; that is `bdu-lift`. This crate only moves JSON.

use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use anyhow::{anyhow, bail, Context, Result};
use futures_util::{SinkExt, StreamExt};
use serde::Deserialize;
use serde_json::{json, Value};
use tokio::sync::{broadcast, mpsc, oneshot};
use tokio_tungstenite::tungstenite::Message;

#[derive(Clone, Debug)]
pub struct Event {
    pub method: String,
    pub params: Value,
    pub session: Option<String>,
}

type DocumentResponses = HashMap<(String, String), (String, u16)>;

pub struct Connection {
    tx: mpsc::Sender<String>,
    pending: Arc<Mutex<HashMap<u64, oneshot::Sender<Result<Value>>>>>,
    events: broadcast::Sender<Event>,
    next_id: AtomicU64,
    pub timeout: Duration,
    /// Latest document response per session/frame; retained outside the lossy event channel.
    document_responses: Arc<Mutex<DocumentResponses>>,
}

#[derive(Deserialize)]
struct Version {
    #[serde(rename = "webSocketDebuggerUrl")]
    ws: String,
}

impl Connection {
    /// `http_base` like `http://127.0.0.1:19222`.
    pub async fn connect(http_base: &str) -> Result<Arc<Self>> {
        let base = http_base.trim_end_matches('/');
        let v: Version = reqwest::Client::new()
            .get(format!("{base}/json/version"))
            .timeout(Duration::from_secs(3))
            .send()
            .await
            .with_context(|| format!("no Chrome at {base}; start it with --remote-debugging-port"))?
            .json()
            .await?;
        Self::connect_ws(&v.ws).await
    }

    pub async fn connect_ws(ws_url: &str) -> Result<Arc<Self>> {
        let (ws, _) = tokio_tungstenite::connect_async(ws_url)
            .await
            .context("websocket")?;
        let (mut sink, mut stream) = ws.split();
        let (tx, mut rx) = mpsc::channel::<String>(256);
        let (events, _) = broadcast::channel::<Event>(4096);
        let pending: Arc<Mutex<HashMap<u64, oneshot::Sender<Result<Value>>>>> = Default::default();
        let document_responses = Arc::new(Mutex::new(HashMap::new()));
        let conn = Arc::new(Self {
            document_responses: document_responses.clone(),
            tx,
            pending: pending.clone(),
            events: events.clone(),
            next_id: AtomicU64::new(1),
            timeout: Duration::from_secs(30),
        });
        tokio::spawn(async move {
            while let Some(text) = rx.recv().await {
                if sink.send(Message::Text(text)).await.is_err() {
                    break;
                }
            }
        });
        tokio::spawn(async move {
            while let Some(Ok(msg)) = stream.next().await {
                let text = match msg {
                    Message::Text(t) => t.to_string(),
                    _ => continue,
                };
                let v: Value = match serde_json::from_str(&text) {
                    Ok(v) => v,
                    Err(_) => continue,
                };
                if let Some(id) = v.get("id").and_then(Value::as_u64) {
                    if let Some(tx) = pending.lock().unwrap().remove(&id) {
                        let out = match v.get("error") {
                            Some(e) => Err(anyhow!(
                                "{}",
                                e.get("message")
                                    .and_then(Value::as_str)
                                    .unwrap_or("cdp error")
                            )),
                            None => Ok(v.get("result").cloned().unwrap_or(Value::Null)),
                        };
                        let _ = tx.send(out);
                    }
                } else if let Some(method) = v.get("method").and_then(Value::as_str) {
                    if method == "Network.responseReceived" && v["params"]["type"] == "Document" {
                        if let (Some(session), Some(frame), Some(loader), Some(status)) = (
                            v["sessionId"].as_str(),
                            v["params"]["frameId"].as_str(),
                            v["params"]["loaderId"].as_str(),
                            v["params"]["response"]["status"].as_u64(),
                        ) {
                            document_responses.lock().unwrap().insert(
                                (session.to_string(), frame.to_string()),
                                (loader.to_string(), status as u16),
                            );
                        }
                    } else if method == "Target.detachedFromTarget" {
                        if let Some(session) = v["params"]["sessionId"].as_str() {
                            document_responses
                                .lock()
                                .unwrap()
                                .retain(|(s, _), _| s != session);
                        }
                    }
                    let _ = events.send(Event {
                        method: method.to_string(),
                        params: v.get("params").cloned().unwrap_or(Value::Null),
                        session: v
                            .get("sessionId")
                            .and_then(Value::as_str)
                            .map(str::to_string),
                    });
                }
            }
            pending.lock().unwrap().clear();
        });
        Ok(conn)
    }

    pub async fn send(&self, method: &str, params: Value, session: Option<&str>) -> Result<Value> {
        let id = self.next_id.fetch_add(1, Ordering::Relaxed);
        let (tx, rx) = oneshot::channel();
        self.pending.lock().unwrap().insert(id, tx);
        let mut msg = json!({"id": id, "method": method, "params": params});
        if let Some(s) = session {
            msg["sessionId"] = Value::String(s.to_string());
        }
        self.tx
            .send(msg.to_string())
            .await
            .map_err(|_| anyhow!("connection closed"))?;
        match tokio::time::timeout(self.timeout, rx).await {
            Ok(Ok(r)) => r.with_context(|| method.to_string()),
            Ok(Err(_)) => bail!("connection closed during {method}"),
            Err(_) => {
                self.pending.lock().unwrap().remove(&id);
                bail!("CDP {method} did not answer within {:?}", self.timeout)
            }
        }
    }

    pub fn document_status(&self, session: &str, frame: &str, loader: &str) -> Option<u16> {
        self.document_responses
            .lock()
            .unwrap()
            .get(&(session.to_string(), frame.to_string()))
            .filter(|(id, _)| id == loader)
            .map(|(_, status)| *status)
    }

    pub fn subscribe(&self) -> broadcast::Receiver<Event> {
        self.events.subscribe()
    }
}

#[derive(Clone, Debug)]
pub struct TargetInfo {
    pub id: String,
    pub kind: String,
    pub url: String,
    pub title: String,
}

pub struct Browser {
    pub conn: Arc<Connection>,
}

impl Browser {
    pub async fn connect(http_base: &str) -> Result<Self> {
        Ok(Self {
            conn: Connection::connect(http_base).await?,
        })
    }

    pub async fn targets(&self) -> Result<Vec<TargetInfo>> {
        let r = self.conn.send("Target.getTargets", json!({}), None).await?;
        Ok(r["targetInfos"]
            .as_array()
            .map(|a| {
                a.iter()
                    .map(|t| TargetInfo {
                        id: t["targetId"].as_str().unwrap_or_default().into(),
                        kind: t["type"].as_str().unwrap_or_default().into(),
                        url: t["url"].as_str().unwrap_or_default().into(),
                        title: t["title"].as_str().unwrap_or_default().into(),
                    })
                    .collect()
            })
            .unwrap_or_default())
    }

    /// A new tab. Never touches existing tabs: a sleeping tab can hang `Page.enable` for
    /// seconds, and the user's pages are not ours to attach to.
    pub async fn new_target(&self, url: &str, background: bool) -> Result<String> {
        let r = self
            .conn
            .send(
                "Target.createTarget",
                json!({"url": url, "background": background}),
                None,
            )
            .await?;
        Ok(r["targetId"].as_str().context("targetId")?.to_string())
    }

    pub async fn attach(&self, target_id: &str) -> Result<Page> {
        let r = self
            .conn
            .send(
                "Target.attachToTarget",
                json!({"targetId": target_id, "flatten": true}),
                None,
            )
            .await?;
        let session = r["sessionId"].as_str().context("sessionId")?.to_string();
        let page = Page {
            conn: self.conn.clone(),
            session,
            target: target_id.to_string(),
        };
        for d in [
            "Page.enable",
            "Runtime.enable",
            "Network.enable",
            "DOM.enable",
        ] {
            page.cmd(d, json!({}))
                .await
                .with_context(|| d.to_string())?;
        }
        // Desktop viewport regardless of the window: hidden and tiled windows gave pages a
        // 530 px viewport, so sites served mobile layouts (hamburger menus, hidden tables).
        // BDU_VIEWPORT=WxH overrides; BDU_VIEWPORT=0 disables.
        let viewport = std::env::var("BDU_VIEWPORT").unwrap_or_else(|_| "1280x900".to_string());
        if viewport != "0" {
            let (w, h) = viewport
                .split_once('x')
                .and_then(|(w, h)| Some((w.parse::<u32>().ok()?, h.parse::<u32>().ok()?)))
                .unwrap_or((1280, 900));
            page.cmd(
                "Emulation.setDeviceMetricsOverride",
                json!({"width": w, "height": h, "deviceScaleFactor": 1, "mobile": false}),
            )
            .await
            .context("Emulation.setDeviceMetricsOverride")?;
        }
        Ok(page)
    }

    pub async fn close_target(&self, target_id: &str) -> Result<()> {
        self.conn
            .send("Target.closeTarget", json!({"targetId": target_id}), None)
            .await?;
        Ok(())
    }
}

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

    /// Explicit engine choices bypass discovery; otherwise probe exactly once per attach.
    pub async fn use_agent(&self, preference: Option<&str>) -> Result<bool> {
        match preference {
            Some("cdp") => Ok(false),
            Some("agent") => Ok(true),
            _ => self.agent_available().await,
        }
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

    pub async fn bring_to_front(&self) -> Result<()> {
        self.cmd("Page.bringToFront", json!({})).await.map(|_| ())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    async fn actor_page(method: &'static str, params: Value, result: Value) -> Page {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        tokio::spawn(async move {
            let (stream, _) = listener.accept().await.unwrap();
            let mut ws = tokio_tungstenite::accept_async(stream).await.unwrap();
            let request = ws.next().await.unwrap().unwrap();
            let request: Value = serde_json::from_str(request.to_text().unwrap()).unwrap();
            assert_eq!(request["method"], method);
            assert_eq!(request["params"], params);
            assert_eq!(request["sessionId"], "actor-test");
            let response = if let Some(error) = result.get("mockError") {
                json!({"id": request["id"], "error": {"message": error}})
            } else {
                json!({"id": request["id"], "result": result})
            };
            ws.send(Message::Text(response.to_string())).await.unwrap();
        });
        Page {
            conn: Connection::connect_ws(&format!("ws://{address}"))
                .await
                .unwrap(),
            session: "actor-test".into(),
            target: "target-test".into(),
        }
    }

    #[tokio::test]
    async fn agent_invoke_preserves_effect_in_one_command() {
        let action = json!({"click": {"button": "left", "count": 1}});
        let result =
            json!({"result": "kOk", "message": "", "effect": {"requiresPageStabilization": true}});
        let page = actor_page(
            "Agent.invoke",
            json!({"nodeId": 42, "action": action}),
            result.clone(),
        )
        .await;
        assert_eq!(page.agent_invoke(42, action).await.unwrap(), result);
    }

    #[tokio::test]
    async fn agent_invoke_fails_closed_on_actor_failure_or_missing_code() {
        for result in [
            json!({"result": "kInvalidDomNodeId", "message": "stale node"}),
            json!({}),
        ] {
            let page = actor_page(
                "Agent.invoke",
                json!({"nodeId": 42, "action": {"mouseMove": {}}}),
                result,
            )
            .await;
            assert!(page
                .agent_invoke(42, json!({"mouseMove": {}}))
                .await
                .is_err());
        }
    }

    #[tokio::test]
    async fn agent_wait_preserves_completion_and_timeout_reasons() {
        for reason in ["monitorCompleted", "timeout", "frameGone"] {
            let page = actor_page(
                "Agent.waitStable",
                json!({"timeoutMs": 1500}),
                json!({"reason": reason}),
            )
            .await;
            assert_eq!(page.agent_wait_stable(1500).await.unwrap(), reason);
        }
    }
    #[tokio::test]
    async fn engine_discovery_handles_registration_and_preserves_real_errors() {
        for (reply, expected) in [
            (json!({"reason":"timeout"}), Some(true)),
            (
                json!({"mockError":"'Agent.waitStable' wasn't found"}),
                Some(false),
            ),
            (
                json!({"mockError":"Requires --enable-agent-protocol"}),
                Some(false),
            ),
            (json!({"mockError":"target crashed"}), None),
        ] {
            let page = actor_page("Agent.waitStable", json!({"timeoutMs":1}), reply).await;
            let actual = page.use_agent(None).await;
            match expected {
                Some(value) => assert_eq!(actual.unwrap(), value),
                None => assert!(actual.is_err()),
            }
        }
    }

    #[tokio::test]
    async fn explicit_engine_bypasses_the_probe() {
        // Drop the command receiver: any unexpected probe would fail.
        let (tx, rx) = mpsc::channel(1);
        drop(rx);
        let (events, _) = broadcast::channel(1);
        let page = Page {
            conn: Arc::new(Connection {
                tx,
                events,
                pending: Default::default(),
                next_id: AtomicU64::new(1),
                timeout: Duration::from_millis(10),
                document_responses: Default::default(),
            }),
            session: "test".into(),
            target: "test".into(),
        };
        assert!(!page.use_agent(Some("cdp")).await.unwrap());
        assert!(page.use_agent(Some("agent")).await.unwrap());
    }
    #[tokio::test]
    async fn discovery_then_repeated_native_calls_keep_the_same_session() {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        let server = tokio::spawn(async move {
            let (stream, _) = listener.accept().await.unwrap();
            let mut ws = tokio_tungstenite::accept_async(stream).await.unwrap();
            for method in [
                "Agent.waitStable",
                "Agent.invoke",
                "Agent.waitStable",
                "Agent.waitStable",
            ] {
                let request = ws.next().await.unwrap().unwrap();
                let request: Value = serde_json::from_str(request.to_text().unwrap()).unwrap();
                assert_eq!(request["method"], method);
                assert_eq!(request["sessionId"], "direct-test");
                let result = if method == "Agent.invoke" {
                    json!({"result":"kOk","effect":{"requiresPageStabilization":true}})
                } else {
                    json!({"reason":"monitorCompleted"})
                };
                ws.send(Message::Text(
                    json!({"id":request["id"],"result":result}).to_string(),
                ))
                .await
                .unwrap();
            }
        });
        let page = Page {
            conn: Connection::connect_ws(&format!("ws://{address}"))
                .await
                .unwrap(),
            session: "direct-test".into(),
            target: "target-test".into(),
        };
        assert!(page.use_agent(None).await.unwrap());
        page.agent_invoke(42, json!({"click":{}})).await.unwrap();
        for _ in 0..2 {
            assert_eq!(
                page.agent_wait_stable(1000).await.unwrap(),
                "monitorCompleted"
            );
        }
        server.await.unwrap();
    }
}
