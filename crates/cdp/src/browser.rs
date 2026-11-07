//! Target discovery and reusable session attachment.
use crate::{navigation_url, Connection, Page};
use anyhow::{Context, Result};
use serde_json::json;
use std::sync::Arc;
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

    /// Explicitly authorized remote endpoint; grants full CDP browser authority.
    pub async fn connect_remote(http_base: &str) -> Result<Self> {
        Ok(Self {
            conn: Connection::connect_remote(http_base).await?,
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
