//! WebSocket request ownership, deadlines and recording completion.
use crate::{budget, recording};
use anyhow::{anyhow, bail, Context, Result};
use futures_util::{SinkExt, StreamExt};
use serde_json::{json, Value};
use std::{
    collections::{HashMap, HashSet},
    sync::{
        atomic::{AtomicU64, Ordering},
        Arc, Mutex,
    },
    time::Duration,
};
use tokio::sync::{broadcast, mpsc, oneshot};
use tokio_tungstenite::tungstenite::{protocol::WebSocketConfig, Message};
pub(crate) const MAX_CDP_BYTES: usize = 256 * 1024 * 1024;
#[derive(Clone, Debug)]
pub struct Event {
    pub method: String,
    pub params: Value,
    pub session: Option<String>,
}

type DocumentResponses = HashMap<(String, String), (String, u16)>;

pub struct Connection {
    pub recording: Arc<Mutex<recording::Recording>>,
    bodies_changed: Arc<tokio::sync::Notify>,
    tx: mpsc::Sender<String>,
    pub(crate) pending: Arc<Mutex<HashMap<u64, oneshot::Sender<Result<Value>>>>>,
    events: broadcast::Sender<Event>,
    next_id: AtomicU64,
    pub timeout: Duration,
    body_timeout: Duration,
    pub(crate) recording_timeout: Duration,
    /// Latest document response per session/frame; retained outside the lossy event channel.
    document_responses: Arc<Mutex<DocumentResponses>>,
    /// Flat sessions are reusable for the lifetime of this connection. Serializing
    /// attach also prevents concurrent callers from enabling the same domains twice.
    pub(crate) sessions: tokio::sync::Mutex<HashMap<String, String>>,
    pub(crate) accessibility: tokio::sync::Mutex<HashSet<String>>,
}

impl Connection {
    /// Discover a local Chrome. Both the HTTP endpoint and advertised WebSocket
    /// must be loopback on the same port; discovery cannot authorize a remote peer.
    pub async fn connect(http_base: &str) -> Result<Arc<Self>> {
        let ws = crate::discovery::discover(http_base, false).await?;
        Self::connect_ws(&ws).await
    }

    /// Explicit remote trust mode: this endpoint receives CDP authority over tabs,
    /// cookies and page execution. Only call after the host has authorized that peer.
    /// Discovery still cannot redirect authority to another host/port or downgrade TLS.
    pub async fn connect_remote(http_base: &str) -> Result<Arc<Self>> {
        let ws = crate::discovery::discover(http_base, true).await?;
        Self::connect_ws_remote(&ws).await
    }

    pub async fn connect_ws(ws_url: &str) -> Result<Arc<Self>> {
        crate::discovery::websocket(ws_url, false)?;
        Self::connect_ws_remote(ws_url).await
    }

    /// Explicitly trust a remote CDP WebSocket with full browser authority.
    pub async fn connect_ws_remote(ws_url: &str) -> Result<Arc<Self>> {
        crate::discovery::websocket(ws_url, true)?;
        let config = WebSocketConfig {
            max_message_size: Some(MAX_CDP_BYTES),
            max_frame_size: Some(MAX_CDP_BYTES),
            ..Default::default()
        };
        let (ws, _) = tokio::time::timeout(budget::scaled(Duration::from_secs(30)),
            tokio_tungstenite::connect_async_with_config(ws_url, Some(config), false))
            .await.context("Chrome websocket did not open within the load-scaled budget; restart the browser and retry")?
            .context("websocket")?;
        let (mut sink, mut stream) = ws.split();
        let (tx, mut rx) = mpsc::channel::<String>(256);
        let (events, _) = broadcast::channel::<Event>(4096);
        let pending: Arc<Mutex<HashMap<u64, oneshot::Sender<Result<Value>>>>> = Default::default();
        let document_responses = Arc::new(Mutex::new(HashMap::new()));
        let recording = Arc::new(Mutex::new(recording::Recording::default()));
        let bodies_changed = Arc::new(tokio::sync::Notify::new());
        let scale = budget::scale();
        let body_timeout = Duration::from_secs(3)
            .mul_f64(scale)
            .min(budget::HOST_CALL - Duration::from_secs(1));
        let recording_timeout = body_timeout + Duration::from_secs(1);
        let conn = Arc::new(Self {
            body_timeout,
            recording_timeout,
            bodies_changed: bodies_changed.clone(),
            recording: recording.clone(),
            document_responses: document_responses.clone(),
            tx,
            pending: pending.clone(),
            events: events.clone(),
            next_id: AtomicU64::new(1),
            timeout: Duration::from_secs(30),
            sessions: tokio::sync::Mutex::new(HashMap::new()),
            accessibility: tokio::sync::Mutex::new(HashSet::new()),
        });
        tokio::spawn(async move {
            while let Some(text) = rx.recv().await {
                if sink.send(Message::Text(text)).await.is_err() {
                    break;
                }
            }
        });
        let weak = Arc::downgrade(&conn);
        tokio::spawn(async move {
            let mut closed =
                "Chrome closed the CDP connection; run `webjit browser status`, then retry"
                    .to_owned();
            while let Some(message) = stream.next().await {
                let msg = match message {
                    Ok(msg) => msg,
                    Err(error) => {
                        closed = match error {
                            tokio_tungstenite::tungstenite::Error::Capacity(_) => format!("CDP reply exceeded the {} MiB frame/message limit: {error}; use a smaller page or snapshot", MAX_CDP_BYTES / (1024 * 1024)),
                            _ => format!("CDP websocket failed: {error}; run `webjit browser status`, then retry"),
                        };
                        break;
                    }
                };
                let text = match msg {
                    Message::Text(t) => t.to_string(),
                    _ => continue,
                };
                let v: Value = match serde_json::from_str(&text) {
                    Ok(v) => v,
                    Err(error) => {
                        closed = format!("Cannot decode Chrome's CDP reply ({} bytes): {error}; use a smaller page or snapshot", text.len());
                        break;
                    }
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
                    if let Some(session) = v["sessionId"].as_str() {
                        let body_row =
                            recording
                                .lock()
                                .unwrap()
                                .event(session, method, &v["params"]);
                        if let Some(i) = body_row {
                            let weak = weak.clone();
                            let recording = recording.clone();
                            let bodies_changed = bodies_changed.clone();
                            let session = session.to_string();
                            let id = v["params"]["requestId"].clone();
                            tokio::spawn(async move {
                                let body = if let Some(conn) = weak.upgrade() {
                                    conn.send_with_timeout(
                                        "Network.getResponseBody",
                                        json!({"requestId": id}),
                                        Some(&session),
                                        conn.body_timeout,
                                    )
                                    .await
                                    .ok()
                                    .and_then(|r| {
                                        let body = r["body"].as_str()?;
                                        if r["base64Encoded"] == true {
                                            use base64::Engine;
                                            String::from_utf8(
                                                base64::engine::general_purpose::STANDARD
                                                    .decode(body)
                                                    .ok()?,
                                            )
                                            .ok()
                                        } else {
                                            Some(body.to_string())
                                        }
                                    })
                                } else {
                                    None
                                };
                                recording.lock().unwrap().body(i, body);
                                bodies_changed.notify_one();
                            });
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
            for (_, tx) in pending.lock().unwrap().drain() {
                let _ = tx.send(Err(anyhow!(closed.clone())));
            }
        });
        Ok(conn)
    }

    pub async fn send(&self, method: &str, params: Value, session: Option<&str>) -> Result<Value> {
        self.send_with_timeout(method, params, session, budget::scaled(self.timeout))
            .await
    }

    async fn send_with_timeout(
        &self,
        method: &str,
        params: Value,
        session: Option<&str>,
        timeout: Duration,
    ) -> Result<Value> {
        let id = self.next_id.fetch_add(1, Ordering::Relaxed);
        let (tx, rx) = oneshot::channel();
        self.pending.lock().unwrap().insert(id, tx);
        let mut msg = json!({"id": id, "method": method, "params": params});
        if let Some(s) = session {
            msg["sessionId"] = Value::String(s.to_string());
        }
        let started = std::time::Instant::now();
        let response = tokio::time::timeout(timeout, async {
            self.tx
                .send(msg.to_string())
                .await
                .map_err(|_| anyhow!("connection closed"))?;
            rx.await
                .map_err(|_| anyhow!("connection closed during {method}"))?
        })
        .await;
        self.pending.lock().unwrap().remove(&id);
        // Long-running evaluations intentionally await readiness. Only immediate
        // protocol operations measure transport/renderer responsiveness.
        if matches!(
            method,
            "Target.getTargets"
                | "DOM.resolveNode"
                | "Page.getLayoutMetrics"
                | "Browser.getVersion"
        ) {
            budget::observe(started.elapsed());
        }
        match response {
            Ok(r) => r.map_err(|error| anyhow!("CDP {method} failed: {error:#}; {}", if method == "Page.navigate" || method == "Target.createTarget" { "check the URL and network connection, then retry" } else { "refresh the page and retry; if Chrome disconnected, run `webjit browser stop` first" })),
            Err(_) => {
                self.pending.lock().unwrap().remove(&id);
                bail!("incomplete reason=budget: CDP {method} did not answer within {:?}; inspect the page before retrying an action, or read a smaller target", timeout)
            }
        }
    }

    /// Give already-finished responses time to deliver bodies. Continuous background
    /// traffic cannot indefinitely delay a run; late bodies retain body_truncated=true.
    pub async fn flush_recording(&self) {
        let _ = tokio::time::timeout(self.recording_timeout, async {
            loop {
                let changed = self.bodies_changed.notified();
                if self.recording.lock().unwrap().bodies_pending == 0 {
                    break;
                }
                changed.await;
            }
        })
        .await;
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
