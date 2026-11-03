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

pub struct Connection {
    tx: mpsc::Sender<String>,
    pending: Arc<Mutex<HashMap<u64, oneshot::Sender<Result<Value>>>>>,
    events: broadcast::Sender<Event>,
    next_id: AtomicU64,
    pub timeout: Duration,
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
        let conn = Arc::new(Self {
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
        if std::env::var("BDU_BLOCK").map(|v| v == "1").unwrap_or(false) {
            page.cmd("Network.setBlockedURLs", json!({"urls": BLOCKED_URL_PATTERNS}))
                .await
                .context("Network.setBlockedURLs")?;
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

/// Third-party ad, analytics and tag-manager hosts. Blocked when `BDU_BLOCK=1` so pages
/// settle on their own content instead of on trackers. Site functionality is never on this
/// list; patterns are host-level globs for `Network.setBlockedURLs`.
pub const BLOCKED_URL_PATTERNS: &[&str] = &[
    "*doubleclick.net*", "*googlesyndication.com*", "*googleadservices.com*",
    "*google-analytics.com*", "*googletagmanager.com*", "*googletagservices.com*",
    "*adnxs.com*", "*adsrvr.org*", "*rubiconproject.com*", "*pubmatic.com*",
    "*openx.net*", "*criteo.com*", "*criteo.net*", "*taboola.com*", "*outbrain.com*",
    "*amazon-adsystem.com*", "*scorecardresearch.com*", "*quantserve.com*",
    "*hotjar.com*", "*fullstory.com*", "*mouseflow.com*", "*clarity.ms*",
    "*segment.io*", "*segment.com/v1*", "*mixpanel.com*", "*amplitude.com*",
    "*newrelic.com*", "*nr-data.net*", "*bat.bing.com*", "*facebook.net/*/fbevents*",
    "*connect.facebook.net*", "*ads.linkedin.com*", "*snap.licdn.com*",
    "*analytics.tiktok.com*", "*pinterest.com/ct*", "*chartbeat.com*",
    "*parsely.com*", "*optimizely.com*", "*adobedtm.com*", "*demdex.net*",
    "*omtrdc.net*", "*krxd.net*", "*bluekai.com*", "*tealiumiq.com*",
    "*cookielaw.org*", "*onetrust.com*", "*trustarc.com*", "*quantcast.com*",
    "*moatads.com*", "*doubleverify.com*", "*adsafeprotected.com*",
    "*sharethrough.com*", "*media.net*", "*33across.com*", "*casalemedia.com*",
    "*indexww.com*", "*smartadserver.com*", "*yieldmo.com*", "*rlcdn.com*",
    "*id5-sync.com*", "*liveintent.com*", "*permutive.com*", "*bidswitch.net*",
];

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
