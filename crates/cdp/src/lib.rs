//! Chrome DevTools Protocol transport: one WebSocket to the browser, flat sessions per target,
//! request/response by id, events on a broadcast channel.
//!
//! Attaches to a running Chrome (`--remote-debugging-port`) and retains action-attributed
//! network recordings. Semantic page trees live in `webjit-lift`.

pub mod budget;
pub mod recording;
use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use anyhow::{anyhow, bail, Context, Result};
use futures_util::{SinkExt, StreamExt};
use serde::Deserialize;
use serde_json::{json, Value};
use tokio::sync::{broadcast, mpsc, oneshot};
use tokio_tungstenite::tungstenite::{protocol::WebSocketConfig, Message};

// Large accessibility trees can exceed tungstenite's 16 MiB frame limit.
const MAX_CDP_BYTES: usize = 256 * 1024 * 1024;

pub fn navigation_url(url: &str) -> String {
    let url = url.trim();
    if url.starts_with("//") {
        return format!("https:{url}");
    }
    let scheme = url.split_once(':').is_some_and(|(prefix, rest)| {
        !prefix.is_empty()
            && prefix.starts_with(|c: char| c.is_ascii_alphabetic())
            && prefix
                .bytes()
                .all(|c| c.is_ascii_alphanumeric() || b"+-.".contains(&c))
            && !prefix.contains('.')
            && !(rest
                .split('/')
                .next()
                .is_some_and(|port| !port.is_empty() && port.bytes().all(|c| c.is_ascii_digit())))
    });
    if url.contains("://") || scheme {
        url.to_owned()
    } else {
        format!("https://{url}")
    }
}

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
    pending: Arc<Mutex<HashMap<u64, oneshot::Sender<Result<Value>>>>>,
    events: broadcast::Sender<Event>,
    next_id: AtomicU64,
    pub timeout: Duration,
    /// Latest document response per session/frame; retained outside the lossy event channel.
    document_responses: Arc<Mutex<DocumentResponses>>,
    /// Flat sessions are reusable for the lifetime of this connection. Serializing
    /// attach also prevents concurrent callers from enabling the same domains twice.
    sessions: tokio::sync::Mutex<HashMap<String, String>>,
    accessibility: tokio::sync::Mutex<HashSet<String>>,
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
        let v: Version = reqwest::Client::builder()
            .no_proxy()
            .build()?
            .get(format!("{base}/json/version"))
            .timeout(budget::scaled(Duration::from_secs(3)))
            .send()
            .await
            .with_context(|| format!("no Chrome at {base}; start it with --remote-debugging-port"))?
            .json()
            .await?;
        Self::connect_ws(&v.ws).await
    }

    pub async fn connect_ws(ws_url: &str) -> Result<Arc<Self>> {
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
        let conn = Arc::new(Self {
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
                                        Duration::from_secs(3),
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
        self.send_with_timeout(method, params, session, self.timeout)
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
        let timeout = budget::scaled(timeout);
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
        let _ = tokio::time::timeout(budget::scaled(Duration::from_secs(4)), async {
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
                json!({"url": navigation_url(url), "background": background}),
                None,
            )
            .await?;
        Ok(r["targetId"].as_str().context("targetId")?.to_string())
    }

    pub async fn attach(&self, target_id: &str) -> Result<Page> {
        let mut sessions = self.conn.sessions.lock().await;
        if let Some(session) = sessions.get(target_id) {
            return Ok(Page {
                conn: self.conn.clone(),
                session: session.clone(),
                target: target_id.to_string(),
            });
        }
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
        tokio::try_join!(
            page.cmd("Page.enable", json!({})),
            page.cmd("Runtime.enable", json!({})),
            page.cmd("Network.enable", json!({})),
            page.cmd("DOM.enable", json!({})),
        )?;
        page.cmd("Page.setLifecycleEventsEnabled", json!({"enabled":true}))
            .await?;
        sessions.insert(target_id.to_string(), page.session.clone());
        Ok(page)
    }

    pub async fn close_target(&self, target_id: &str) -> Result<()> {
        self.conn
            .send("Target.closeTarget", json!({"targetId": target_id}), None)
            .await?;
        if let Some(session) = self.conn.sessions.lock().await.remove(target_id) {
            self.conn.accessibility.lock().await.remove(&session);
        }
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

    /// Keep AX node identity and the renderer's computed cache alive across lifts.
    pub async fn enable_accessibility(&self) -> Result<()> {
        let mut enabled = self.conn.accessibility.lock().await;
        if !enabled.contains(&self.session) {
            self.cmd("Accessibility.enable", json!({})).await?;
            enabled.insert(self.session.clone());
        }
        Ok(())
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
                || !recording::json_mime(row["response"]["mime"].as_str().unwrap_or(""))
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
        let page_url = self.eval("location.href").await?;
        let base = reqwest::Url::parse(page_url.as_str().unwrap_or_default())?;
        if let Some(origin) = options["page_origin"].as_str() {
            if base.origin().ascii_serialization() != origin {
                return Err(anyhow!(
                    "SDK page not on recorded origin: {} vs {}",
                    base,
                    origin
                ));
            }
        }
        let mut target = base.join(url)?;
        target.set_fragment(None);
        let mut allowed = allowed;
        allowed.push(base.origin().ascii_serialization());
        allowed.sort();
        allowed.dedup();
        if options["mode"] == "same-origin" {
            allowed.retain(|origin| *origin == base.origin().ascii_serialization());
        }
        if !fetch_allowed(target.as_str(), &allowed) {
            return Err(anyhow!(
                "fetch refused {}; allowed origins: {}",
                target,
                allowed.join(", ")
            ));
        }
        let method = method.to_uppercase();
        if !matches!(method.as_str(), "GET" | "HEAD") && !allow_write {
            bail!("fetch requires allow_write=True for non-GET/HEAD");
        }
        let agent = self.eval("navigator.userAgent").await?;
        // Redirects are explicit so each hop is authorized before credentials or bytes leave.
        let client = reqwest::Client::builder()
            .redirect(reqwest::redirect::Policy::none())
            .timeout(budget::scaled(Duration::from_secs(30)))
            .build()?;
        let mut method = reqwest::Method::from_bytes(method.as_bytes())?;
        let mut body = body;
        let mut supplied = reqwest::header::HeaderMap::new();
        if let Some(headers) = headers.as_object() {
            for (name, value) in headers {
                // Session credentials and routing headers come from current CDP state.
                if matches!(
                    name.to_ascii_lowercase().as_str(),
                    "cookie"
                        | "host"
                        | "origin"
                        | "referer"
                        | "user-agent"
                        | "content-length"
                        | "connection"
                ) {
                    continue;
                }
                supplied.insert(
                    reqwest::header::HeaderName::from_bytes(name.as_bytes())?,
                    reqwest::header::HeaderValue::from_str(
                        value.as_str().context("fetch header must be a string")?,
                    )?,
                );
            }
        }
        for hop in 0..=10 {
            if !fetch_allowed(target.as_str(), &allowed) {
                bail!(
                    "fetch refused {}; allowed origins: {}",
                    target,
                    allowed.join(", ")
                );
            }
            // URL-scoped CDP lookup handles domain, path, Secure, expiry and HttpOnly.
            let cookies = self
                .cmd("Network.getCookies", json!({"urls":[target.as_str()]}))
                .await
                .context("cannot read session cookies; reconnect Chrome and retry")?;
            let cookie = cookies["cookies"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|c| Some(format!("{}={}", c["name"].as_str()?, c["value"].as_str()?)))
                .collect::<Vec<_>>()
                .join("; ");
            let mut request = client
                .request(method.clone(), target.clone())
                .headers(supplied.clone())
                .header(
                    reqwest::header::USER_AGENT,
                    agent
                        .as_str()
                        .context("Chrome did not return a User-Agent")?,
                )
                .header(reqwest::header::ORIGIN, base.origin().ascii_serialization())
                .header(reqwest::header::REFERER, base.as_str());
            if !cookie.is_empty() {
                request = request.header(reqwest::header::COOKIE, cookie);
            }
            if !body.is_null() {
                if let Some(text) = body.as_str() {
                    request = request.body(text.to_owned());
                } else {
                    request = request.json(&body);
                }
            }
            let mut response = request
                .send()
                .await
                .context("host fetch failed; check the target URL and connection")?;
            let status = response.status().as_u16();
            if matches!(status, 301 | 302 | 303 | 307 | 308) {
                if let Some(location) = response.headers().get(reqwest::header::LOCATION) {
                    if hop == 10 {
                        bail!("fetch exceeded 10 redirects; use the final allowed URL");
                    }
                    let next = target.join(location.to_str()?)?;
                    if !fetch_allowed(next.as_str(), &allowed) {
                        bail!(
                            "fetch refused redirect to {}; allowed origins: {}",
                            next,
                            allowed.join(", ")
                        );
                    }
                    if next.origin() != target.origin() {
                        supplied.remove(reqwest::header::AUTHORIZATION);
                        let sensitive = supplied
                            .keys()
                            .filter(|name| {
                                let key = name.as_str();
                                key.contains("token")
                                    || key.contains("secret")
                                    || key.contains("api-key")
                            })
                            .cloned()
                            .collect::<Vec<_>>();
                        for name in sensitive {
                            supplied.remove(name);
                        }
                    }
                    if status == 303 && method != reqwest::Method::HEAD
                        || matches!(status, 301 | 302) && method == reqwest::Method::POST
                    {
                        method = reqwest::Method::GET;
                        body = Value::Null;
                        supplied.remove(reqwest::header::CONTENT_TYPE);
                    }
                    target = next;
                    continue;
                }
            }
            const LIMIT: usize = 1024 * 1024;
            if response.content_length().is_some_and(|n| n > LIMIT as u64) {
                bail!("fetch response exceeds 1 MiB; request a smaller result");
            }
            let mime = response
                .headers()
                .get(reqwest::header::CONTENT_TYPE)
                .and_then(|v| v.to_str().ok())
                .unwrap_or("")
                .to_owned();
            let mut bytes = Vec::new();
            while let Some(chunk) = response.chunk().await? {
                if bytes.len() + chunk.len() > LIMIT {
                    bail!("fetch response exceeds 1 MiB; request a smaller result");
                }
                bytes.extend_from_slice(&chunk);
            }
            let text = String::from_utf8(bytes).context("fetch response is not UTF-8")?;
            let data = serde_json::from_str::<Value>(&text).unwrap_or_else(|_| json!(text));
            // Host calls are recorded for compilation but never grant new observed origins.
            self.conn.recording.lock().unwrap().host_response(
                &self.session,
                base.as_str(),
                target.as_str(),
                method.as_str(),
                &body,
                status,
                &mime,
                &text,
            );
            return Ok(json!({"status":status,"body":data}));
        }
        unreachable!()
    }

    pub async fn bring_to_front(&self) -> Result<()> {
        self.cmd("Page.bringToFront", json!({})).await.map(|_| ())
    }
}

fn fetch_allowed(raw: &str, allowed: &[String]) -> bool {
    reqwest::Url::parse(raw).is_ok_and(|u| {
        matches!(u.scheme(), "http" | "https")
            && u.username().is_empty()
            && u.password().is_none()
            && allowed.contains(&u.origin().ascii_serialization())
    })
}

#[cfg(test)]
mod tests {
    #[test]
    fn navigation_accepts_hosts_and_preserves_explicit_schemes() {
        for (input, expected) in [
            ("example.com", "https://example.com"),
            (" example.com/path ", "https://example.com/path"),
            ("localhost:8080/path", "https://localhost:8080/path"),
            ("127.0.0.1:8080", "https://127.0.0.1:8080"),
            ("//example.com", "https://example.com"),
            ("http://example.com", "http://example.com"),
            ("about:blank", "about:blank"),
            ("data:text/html,hello", "data:text/html,hello"),
            ("file:///tmp/test.html", "file:///tmp/test.html"),
            ("https://[", "https://["),
        ] {
            assert_eq!(super::navigation_url(input), expected);
        }
    }

    #[test]
    fn fetch_origin_policy() {
        let allowed = vec!["https://site.test".into(), "https://api.site.test".into()];
        assert!(super::fetch_allowed(
            "https://api.site.test/redirect-target",
            &allowed
        ));
        for url in [
            "https://site.test.evil/x",
            "https://site.test:444/",
            "https://user@site.test/",
            "file:///tmp/x",
            "https://unobserved.test/",
        ] {
            assert!(!super::fetch_allowed(url, &allowed), "{url}");
        }
    }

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
            // Keep the peer alive while the client drains a large response.
            let _ = ws.next().await;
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
    async fn repeated_attachment_and_lift_enable_domains_once() {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        let server = tokio::spawn(async move {
            let (stream, _) = listener.accept().await.unwrap();
            let mut ws = tokio_tungstenite::accept_async(stream).await.unwrap();
            let mut calls = HashMap::<String, usize>::new();
            while let Some(Ok(request)) = ws.next().await {
                let request: Value = serde_json::from_str(request.to_text().unwrap()).unwrap();
                let method = request["method"].as_str().unwrap();
                *calls.entry(method.to_string()).or_default() += 1;
                let result = if method == "Target.attachToTarget" {
                    json!({"sessionId":"reused"})
                } else {
                    json!({})
                };
                ws.send(Message::Text(
                    json!({"id":request["id"],"result":result}).to_string(),
                ))
                .await
                .unwrap();
                if method == "Browser.getVersion" {
                    break;
                }
            }
            calls
        });
        let browser = Browser {
            conn: Connection::connect_ws(&format!("ws://{address}"))
                .await
                .unwrap(),
        };
        let first = browser.attach("tab").await.unwrap();
        first.enable_accessibility().await.unwrap();
        let second = browser.attach("tab").await.unwrap();
        second.enable_accessibility().await.unwrap();
        assert_eq!(first.session, second.session);
        browser
            .conn
            .send("Browser.getVersion", json!({}), None)
            .await
            .unwrap();
        let calls = server.await.unwrap();
        assert_eq!(calls.len(), 8);
        assert!(calls.values().all(|n| *n == 1), "{calls:?}");
    }

    #[tokio::test]
    async fn cdp_errors_keep_chromes_reason_and_next_step() {
        let page = actor_page(
            "Page.navigate",
            json!({"url":"https://["}),
            json!({"mockError":"Cannot navigate to invalid URL"}),
        )
        .await;
        let error = page
            .cmd("Page.navigate", json!({"url":"https://["}))
            .await
            .unwrap_err()
            .to_string();
        assert!(error.contains("Page.navigate"), "{error}");
        assert!(error.contains("Cannot navigate to invalid URL"), "{error}");
        assert!(error.contains("check the URL"), "{error}");
    }

    #[tokio::test]
    async fn replies_larger_than_default_frame_limit_work() {
        let text = "x".repeat(17 * 1024 * 1024);
        let page = actor_page(
            "Accessibility.getFullAXTree",
            json!({}),
            json!({"text": text}),
        )
        .await;
        let reply = page
            .cmd("Accessibility.getFullAXTree", json!({}))
            .await
            .unwrap();
        assert_eq!(reply["text"].as_str().unwrap().len(), 17 * 1024 * 1024);
    }

    #[tokio::test]
    async fn oversized_frame_reports_size_instead_of_connection_closed() {
        use tokio::io::AsyncWriteExt;
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        tokio::spawn(async move {
            let (stream, _) = listener.accept().await.unwrap();
            let mut ws = tokio_tungstenite::accept_async(stream).await.unwrap();
            let _ = ws.next().await.unwrap().unwrap();
            let mut header = vec![0x81, 127];
            header.extend_from_slice(&((MAX_CDP_BYTES + 1) as u64).to_be_bytes());
            ws.get_mut().write_all(&header).await.unwrap();
        });
        let conn = Connection::connect_ws(&format!("ws://{address}"))
            .await
            .unwrap();
        let error = conn
            .send("Accessibility.getFullAXTree", json!({}), None)
            .await
            .unwrap_err()
            .to_string();
        assert!(error.contains("256 MiB frame/message limit"), "{error}");
        assert!(error.contains("smaller page"), "{error}");
    }

    #[tokio::test]
    async fn unavailable_body_does_not_delay_a_run_for_the_command_timeout() {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        let server = tokio::spawn(async move {
            let (stream, _) = listener.accept().await.unwrap();
            let mut ws = tokio_tungstenite::accept_async(stream).await.unwrap();
            for (method, params) in [
                (
                    "Network.requestWillBeSent",
                    json!({"requestId":"r", "documentURL":"https://example.com/", "type":"XHR", "request":{"url":"https://example.com/api","method":"GET"}}),
                ),
                (
                    "Network.responseReceived",
                    json!({"requestId":"r","response":{"status":200,"mimeType":"application/json"}}),
                ),
                (
                    "Network.loadingFinished",
                    json!({"requestId":"r","encodedDataLength":100}),
                ),
            ] {
                ws.send(Message::Text(
                    json!({"method":method,"params":params,"sessionId":"s"}).to_string(),
                ))
                .await
                .unwrap();
            }
            let request = ws.next().await.unwrap().unwrap();
            let request: Value = serde_json::from_str(request.to_text().unwrap()).unwrap();
            assert_eq!(request["method"], "Network.getResponseBody");
            // Keep the socket open but never answer the body request.
            std::future::pending::<()>().await;
        });
        let conn = Connection::connect_ws(&format!("ws://{address}"))
            .await
            .unwrap();
        tokio::time::timeout(Duration::from_secs(1), async {
            while conn.recording.lock().unwrap().bodies_pending == 0 {
                tokio::task::yield_now().await;
            }
        })
        .await
        .unwrap();
        let start = std::time::Instant::now();
        conn.flush_recording().await;
        assert!(start.elapsed() < budget::scaled(Duration::from_secs(4)));
        assert_eq!(conn.recording.lock().unwrap().bodies_pending, 0);
        assert_eq!(
            conn.recording.lock().unwrap().rows[0]["response"]["body_truncated"],
            true
        );
        assert!(conn.pending.lock().unwrap().is_empty());
        server.abort();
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
            let actual = page.agent_available().await;
            match expected {
                Some(value) => assert_eq!(actual.unwrap(), value),
                None => assert!(actual.is_err()),
            }
        }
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
        assert!(page.agent_available().await.unwrap());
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
