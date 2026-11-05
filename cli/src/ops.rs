//! Shared one-shot browser operations for the CLI and MCP server.
use crate::{profile::span, run, session, surface::ChromeSurface};
use anyhow::{bail, Result};
use serde_json::{json, Value};
use std::sync::Arc;
use webjit_cdp::Browser;
use webjit_core::{resolve, Surface, Target};

#[derive(Clone)]
pub struct Ops {
    pub cdp: Option<String>,
    pub verbose: bool,
}

fn parse_target(text: &str) -> Result<Target> {
    webjit_program::parse_target(text).map_err(|e| anyhow::anyhow!("{e}"))
}

impl Ops {
    async fn open_session(
        &self,
        name: &str,
        create_url: Option<&str>,
    ) -> Result<(Arc<Browser>, Arc<ChromeSurface>)> {
        let _s = span("connect");
        let endpoint = crate::browser::endpoint(self.cdp.as_deref()).await?;
        let browser = Arc::new(Browser::connect(&endpoint).await?);
        let existing = session::load(name).filter(|s| s.cdp == endpoint);
        let target = match (existing, create_url) {
            (Some(s), _) if browser.targets().await?.iter().any(|t| t.id == s.target) => s.target,
            (_, url) => {
                let id = browser
                    .new_target(url.unwrap_or("about:blank"), false)
                    .await?;
                session::save(
                    name,
                    &session::Session {
                        target: id.clone(),
                        cdp: endpoint.clone(),
                    },
                )?;
                id
            }
        };
        let surface = ChromeSurface::attach(&browser, &target, true).await?;
        Ok((browser, Arc::new(surface)))
    }

    pub async fn open(&self, name: &str, url: &str) -> Result<Value> {
        let (_b, s) = self.open_session(name, Some(url)).await?;
        if s.url().await? != url {
            s.navigate(url).await?;
        }
        let quiet = tokio::time::timeout(std::time::Duration::from_secs(10), async {
            loop {
                if s.page
                    .eval("document.readyState !== 'loading'")
                    .await?
                    .as_bool()
                    == Some(true)
                {
                    break;
                }
                tokio::time::sleep(std::time::Duration::from_millis(25)).await;
            }
            tokio::time::sleep(std::time::Duration::from_millis(300)).await;
            Ok::<_, anyhow::Error>(())
        })
        .await
        .is_ok_and(|r| r.is_ok());
        let t = s.tree().await?;
        Ok(json!({"url": t.url, "title": t.title, "quiet": quiet}))
    }

    pub async fn capture(&self, name: &str) -> Result<crate::screenshot::Shot> {
        let (_b, s) = self.open_session(name, None).await?;
        crate::screenshot::capture(&s).await
    }

    pub async fn screenshot(&self, name: &str, out: Option<&str>) -> Result<Value> {
        let shot = self.capture(name).await?;
        let path = out.map(std::path::PathBuf::from).unwrap_or_else(|| {
            webjit_core::data_dir().join("screenshots").join(format!(
                "webjit-screenshot-{}-{}.jpg",
                std::process::id(),
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap_or_default()
                    .as_nanos()
            ))
        });
        if let Some(parent) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(&path, &shot.bytes)?;
        Ok(json!({"path":path, "width":shot.width, "height":shot.height, "bytes":shot.bytes.len()}))
    }

    pub async fn snapshot(
        &self,
        name: &str,
        interactive: bool,
        budget: usize,
        full: bool,
        raw: bool,
    ) -> Result<Value> {
        let (_b, s) = self.open_session(name, None).await?;
        if raw {
            return webjit_lift::raw_snapshot(&s.page).await;
        }
        let t = s.tree().await?;
        let text = if full {
            t.render()
        } else {
            webjit_lift::compact(&t, budget, interactive)
        };
        let text = format!(
            "url: {}\ntitle: {}\n{}",
            t.url,
            t.title,
            text.lines()
                .filter(|l| !l.starts_with("url ") && !l.starts_with("title "))
                .collect::<Vec<_>>()
                .join("\n")
        );
        Ok(json!({"text": text, "url":t.url,"title":t.title}))
    }

    pub async fn click(&self, name: &str, target: &str) -> Result<Value> {
        let (_b, s) = self.open_session(name, None).await?;
        let t = s.tree().await?;
        let node = resolve(&t, &parse_target(target)?).map_err(|e| anyhow::anyhow!("{e}"))?;
        let r = node.r#ref;
        let effect = s.click(r).await?;
        let quiet = s.settle().await?;
        Ok(json!({"effect":effect,"clicked": r, "quiet": quiet, "url": s.url().await?}))
    }

    pub async fn fill(&self, name: &str, target: &str, text: &str, submit: bool) -> Result<Value> {
        let (_b, s) = self.open_session(name, None).await?;
        let t = s.tree().await?;
        let node = resolve(&t, &parse_target(target)?).map_err(|e| anyhow::anyhow!("{e}"))?;
        let r = node.r#ref;
        let effect = s.fill(r, text, submit).await?;
        let quiet = s.settle().await?;
        Ok(json!({"effect":effect,"filled": r, "quiet": quiet}))
    }

    pub async fn select(&self, name: &str, target: &str, value: &str) -> Result<Value> {
        let (_b, s) = self.open_session(name, None).await?;
        let t = s.tree().await?;
        let node = resolve(&t, &parse_target(target)?).map_err(|e| anyhow::anyhow!("{e}"))?;
        let effect = s.select(node.r#ref, value).await?;
        let quiet = s.settle().await?;
        Ok(json!({"effect":effect,"selected": node.r#ref, "quiet": quiet}))
    }

    pub async fn key(&self, name: &str, keys: &str) -> Result<Value> {
        let (_b, s) = self.open_session(name, None).await?;
        let effect = s.key(keys).await?;
        let quiet = s.settle().await?;
        Ok(json!({"effect":effect,"key": keys, "quiet": quiet}))
    }

    pub async fn scroll(&self, name: &str, dy: i64) -> Result<Value> {
        let (_b, s) = self.open_session(name, None).await?;
        s.scroll(dy).await?;
        let quiet = s.settle().await?;
        Ok(json!({"scrolled": dy, "quiet": quiet}))
    }

    pub async fn get(&self, name: &str, what: &str, target: &str) -> Result<Value> {
        let (_b, s) = self.open_session(name, None).await?;
        match what {
            "url" => {
                let u = s.url().await?;
                Ok(json!({"url": u}))
            }
            "title" => {
                let t = s.tree().await?;
                Ok(json!({"title": t.title}))
            }
            "text" => {
                let t = s.tree().await?;
                let node = if target.is_empty() {
                    &t.root
                } else {
                    resolve(&t, &parse_target(target)?).map_err(|e| anyhow::anyhow!("{e}"))?
                };
                let text = node.lines();
                Ok(json!({"text": text}))
            }
            other => bail!("get {other}: use text, url or title"),
        }
    }

    pub async fn settle(&self, name: &str) -> Result<Value> {
        let (_b, s) = self.open_session(name, None).await?;
        let quiet = s.settle().await?;
        Ok(json!({"quiet": quiet}))
    }

    pub async fn run(
        &self,
        name: &str,
        goal: &str,
        max_calls: usize,
        no_registry: bool,
    ) -> Result<Value> {
        webjit_model::Client::from_env().map_err(|e| {
            anyhow::anyhow!(
                "Cannot use run: {e}. Use program to execute your own DSL without a provider key."
            )
        })?;
        let (b, s) = self.open_session(name, Some("about:blank")).await?;
        Ok(serde_json::to_value({
            let endpoint = session::load(name).unwrap().cdp;
            let result = run::run(
                b.clone(),
                s,
                goal,
                max_calls,
                self.verbose,
                no_registry,
                name,
                &endpoint,
            )
            .await?;
            crate::jit::finish(&b.conn).await;
            result
        })?)
    }
    pub async fn program(&self, name: &str, src: &str, goal: Option<&str>) -> Result<Value> {
        let (b, s) = self.open_session(name, Some("about:blank")).await?;
        Ok(serde_json::to_value({
            let result = run::execute(b.clone(), s, src, goal, false).await?;
            crate::jit::finish(&b.conn).await;
            result
        })?)
    }

    pub async fn python(&self, name: &str, src: &str) -> Result<Value> {
        let (b, s) = self.open_session(name, None).await?;
        let result = run::execute(b.clone(), s, src, None, true).await?;
        crate::jit::finish(&b.conn).await;
        Ok(serde_json::to_value(result)?)
    }
    pub async fn explore(&self, name: &str, origin: &str) -> Result<Value> {
        let _ = self.open(name, origin).await?;
        anyhow::ensure!(
            webjit_core::jit_enabled(),
            "JIT is disabled; unset WEBJIT_JIT to explore"
        );
        if let Some(reason) = crate::jit::unavailable() {
            anyhow::bail!("{reason}");
        }
        let cdp = session::load(name).unwrap().cdp;
        crate::jit::step(
            &[
                "explore".into(),
                origin.into(),
                "--cdp".into(),
                cdp,
                "--atlas".into(),
                webjit_core::atlas_dir().to_string_lossy().into_owned(),
            ],
            120,
        )
        .await
    }
    pub async fn close(&self, name: &str) -> Result<Value> {
        if let Some(sess) = session::load(name) {
            if self.cdp.as_ref().is_some_and(|cdp| *cdp != sess.cdp) {
                bail!("Session belongs to another CDP endpoint; use that endpoint to close it");
            }
            if let Ok(b) = Browser::connect(&sess.cdp).await {
                let _ = b.close_target(&sess.target).await;
            }
        }
        session::clear(name);
        Ok(json!({"closed": true}))
    }
}
