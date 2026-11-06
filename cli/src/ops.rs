//! Shared one-shot browser operations for the CLI and MCP server.
use crate::{profile::span, program, session, surface::ChromeSurface};
use anyhow::{bail, Result};
use serde_json::{json, Value};
use std::{collections::HashMap, sync::Arc};
use tokio::sync::Mutex;
use webjit_cdp::Browser;
use webjit_core::{resolve, Surface, Target};

type Sessions = HashMap<String, (Arc<Browser>, Arc<ChromeSurface>)>;

#[derive(Clone)]
pub struct Ops {
    pub cdp: Option<String>,
    sessions: Arc<Mutex<Sessions>>,
}

fn parse_target(text: &str) -> Result<Target> {
    webjit_program::parse_target(text).map_err(|e| anyhow::anyhow!("{e}"))
}

fn normalize_url(raw: &str) -> Result<String> {
    let raw = raw.trim();
    let url = if raw.contains("://") || raw.starts_with("about:") || raw.starts_with("data:") {
        reqwest::Url::parse(raw)?
    } else {
        reqwest::Url::parse(&format!("https://{raw}"))?
    };
    Ok(url.to_string())
}

impl Ops {
    pub fn new(cdp: Option<String>) -> Self {
        Self {
            cdp,
            sessions: Default::default(),
        }
    }
    async fn open_session(
        &self,
        name: &str,
        create_url: Option<&str>,
    ) -> Result<(Arc<Browser>, Arc<ChromeSurface>, std::fs::File)> {
        let _s = span("connect");
        let creation_lock = session::lock(name).await?;
        let endpoint = crate::browser::endpoint(self.cdp.as_deref()).await?;
        if let Some((browser, surface)) = self.sessions.lock().await.get(name).cloned() {
            if session::load(name).is_some_and(|s| s.cdp == endpoint)
                && browser
                    .targets()
                    .await?
                    .iter()
                    .any(|t| t.id == surface.page.target)
            {
                return Ok((browser, surface, creation_lock));
            }
        }
        let browser = Arc::new(Browser::connect(&endpoint).await?);
        let existing = session::load(name).filter(|s| s.cdp == endpoint);
        let target = match (existing, create_url) {
            (Some(s), _) if browser.targets().await?.iter().any(|t| t.id == s.target) => s.target,
            (_, url) => {
                let id = browser
                    .new_target(
                        url.unwrap_or("about:blank"),
                        crate::browser::attached(&endpoint),
                    )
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
        let surface = Arc::new(session::attach(&browser, &target, &endpoint).await?);
        self.sessions
            .lock()
            .await
            .insert(name.to_owned(), (browser.clone(), surface.clone()));
        Ok((browser, surface, creation_lock))
    }

    pub async fn open(&self, name: &str, url: &str) -> Result<Value> {
        let (_b, s, _lock) = self.open_session(name, None).await?;
        s.navigate(&normalize_url(url)?).await?;
        let quiet = s.settle().await?;
        let t = s.tree().await?;
        Ok(json!({"url": t.url, "title": t.title, "quiet": quiet}))
    }

    pub async fn look(&self, name: &str, url: Option<&str>, task: Option<&str>) -> Result<String> {
        let (b, s, _lock) = self.open_session(name, None).await?;
        let url = url.map(normalize_url).transpose()?;
        if let Some(task) = task {
            let current = url.clone().unwrap_or(s.url().await?);
            let key = program::task_key(Some(task), "", &current).unwrap();
            let registry =
                webjit_registry::Registry::open(webjit_registry::Registry::default_root());
            if let Some(result) = program::replay(&registry, b.clone(), s.clone(), &key).await? {
                crate::jit::finish(&b.conn).await;
                if result.success {
                    return Ok(result.text());
                }
                let pending = program::Continuation {
                    task: task.to_owned(),
                    source: String::new(),
                    url: s.url().await?,
                    cacheable: false,
                };
                std::fs::write(
                    session::path(name).with_extension("task.json"),
                    serde_json::to_vec(&pending)?,
                )?;
                return Ok(format!(
                    "{}\n{}",
                    result
                        .error
                        .unwrap_or_default()
                        .lines()
                        .next()
                        .unwrap_or("replay stopped"),
                    crate::brief::page(&s).await?
                ));
            }
        }
        if let Some(url) = url {
            s.navigate(&url).await?;
            s.settle().await?;
        }
        let brief = crate::brief::page(&s).await?;
        crate::jit::finish(&b.conn).await;
        Ok(brief)
    }

    pub async fn do_task(
        &self,
        name: &str,
        src: &str,
        task: &str,
    ) -> Result<program::ProgramResult> {
        anyhow::ensure!(
            !task.trim().is_empty(),
            "task is empty; pass the user's request"
        );
        let (b, s, _lock) = self.open_session(name, None).await?;
        let pending_path = session::path(name).with_extension("task.json");
        let prior: Option<program::Continuation> = std::fs::read(&pending_path)
            .ok()
            .and_then(|b| serde_json::from_slice(&b).ok());
        let mut result =
            program::execute(b.clone(), s.clone(), src, Some(task), prior.as_ref()).await?;
        if let Some(pending) = &result.continuation {
            std::fs::write(&pending_path, serde_json::to_vec(pending)?)?;
        } else {
            let _ = std::fs::remove_file(&pending_path);
        }
        if !result.success {
            // The executor owns step/reason; enrich its fresh tree with data and SDK discovery.
            let error = result.error.as_deref().unwrap_or_default();
            let reason = error.split("\nurl ").next().unwrap_or(error).to_owned();
            result.error = Some(format!("{reason}\n{}", crate::brief::page(&s).await?));
        }
        crate::jit::finish(&b.conn).await;
        Ok(result)
    }

    pub async fn capture(&self, name: &str) -> Result<crate::screenshot::Shot> {
        let (_b, s, _lock) = self.open_session(name, None).await?;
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
        let (_b, s, _lock) = self.open_session(name, None).await?;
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
        let (_b, s, _lock) = self.open_session(name, None).await?;
        let t = s.tree().await?;
        let node = resolve(&t, &parse_target(target)?).map_err(|e| anyhow::anyhow!("{e}"))?;
        let r = node.r#ref;
        let effect = s.click(r).await?;
        let quiet = s.settle().await?;
        Ok(json!({"effect":effect,"clicked": r, "quiet": quiet, "url": s.url().await?}))
    }

    pub async fn fill(&self, name: &str, target: &str, text: &str, submit: bool) -> Result<Value> {
        let (_b, s, _lock) = self.open_session(name, None).await?;
        let t = s.tree().await?;
        let node = resolve(&t, &parse_target(target)?).map_err(|e| anyhow::anyhow!("{e}"))?;
        let r = node.r#ref;
        let effect = s.fill(r, text, submit).await?;
        let quiet = s.settle().await?;
        Ok(json!({"effect":effect,"filled": r, "quiet": quiet}))
    }

    pub async fn select(&self, name: &str, target: &str, value: &str) -> Result<Value> {
        let (_b, s, _lock) = self.open_session(name, None).await?;
        let t = s.tree().await?;
        let node = resolve(&t, &parse_target(target)?).map_err(|e| anyhow::anyhow!("{e}"))?;
        let effect = s.select(node.r#ref, value).await?;
        let quiet = s.settle().await?;
        Ok(json!({"effect":effect,"selected": node.r#ref, "quiet": quiet}))
    }

    pub async fn key(&self, name: &str, keys: &str) -> Result<Value> {
        let (_b, s, _lock) = self.open_session(name, None).await?;
        let effect = s.key(keys).await?;
        let quiet = s.settle().await?;
        Ok(json!({"effect":effect,"key": keys, "quiet": quiet}))
    }

    pub async fn scroll(&self, name: &str, dy: i64) -> Result<Value> {
        let (_b, s, _lock) = self.open_session(name, None).await?;
        s.scroll(dy).await?;
        let quiet = s.settle().await?;
        Ok(json!({"scrolled": dy, "quiet": quiet}))
    }

    pub async fn get(&self, name: &str, what: &str, target: &str) -> Result<Value> {
        let (_b, s, _lock) = self.open_session(name, None).await?;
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
        let (_b, s, _lock) = self.open_session(name, None).await?;
        let quiet = s.settle().await?;
        Ok(json!({"quiet": quiet}))
    }

    pub async fn program(&self, name: &str, src: &str, goal: Option<&str>) -> Result<Value> {
        let (b, s, _lock) = self.open_session(name, Some("about:blank")).await?;
        Ok(serde_json::to_value({
            let result = program::execute(b.clone(), s, src, goal, None).await?;
            crate::jit::finish(&b.conn).await;
            result
        })?)
    }

    pub async fn explore(&self, _name: &str, origin: &str) -> Result<Value> {
        anyhow::ensure!(
            webjit_core::jit_enabled(),
            "JIT is disabled; unset WEBJIT_JIT to explore"
        );
        crate::jit::step(
            &[
                "explore".into(),
                origin.into(),
                "--atlas".into(),
                webjit_core::atlas_dir().to_string_lossy().into_owned(),
            ],
            120,
        )
        .await
    }
    pub async fn close(&self, name: &str) -> Result<Value> {
        self.sessions.lock().await.remove(name);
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
