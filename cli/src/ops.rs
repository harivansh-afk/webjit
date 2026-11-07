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

fn action_failure(kind: &str, target: &str, error: webjit_core::SurfaceError) -> Value {
    let reason = error.to_string();
    json!({"success":false,"error":reason,"outcome":"no_effect","action_outcomes":[{"kind":kind,"target":target,"outcome":"no_effect","reason":reason,"effect":webjit_core::Effect::default()}]})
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
        let (creation_lock, fallback) = crate::prefetch::handoff(name).await?;
        let endpoint = crate::browser::endpoint(self.cdp.as_deref()).await?;
        if let Some((browser, surface)) = self.sessions.lock().await.get(name).cloned() {
            if fallback.is_none()
                && session::load(name)
                    .is_some_and(|s| s.cdp == endpoint && s.target == surface.page.target)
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
        let existing = session::load(name).filter(|s| s.cdp == endpoint && fallback.is_none());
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
        if let Some((saved_target, saved_cdp, memory)) =
            std::fs::read(session::path(name).with_extension("refs.json"))
                .ok()
                .and_then(|bytes| {
                    serde_json::from_slice::<(
                        String,
                        String,
                        std::collections::HashMap<u64, (String, String)>,
                    )>(&bytes)
                    .ok()
                })
        {
            if saved_target == target && saved_cdp == endpoint {
                *surface.ref_memory.lock().unwrap() = memory;
            }
        }
        if let Some(url) = fallback {
            surface.navigate(&url).await?;
            surface.settle().await?;
        }
        self.sessions
            .lock()
            .await
            .insert(name.to_owned(), (browser.clone(), surface.clone()));
        Ok((browser, surface, creation_lock))
    }

    async fn remember_refs(
        &self,
        name: &str,
        surface: &ChromeSurface,
        brief: Option<&str>,
    ) -> Result<()> {
        if let Some(brief) = brief {
            let saved_surface = self.sessions.lock().await.get(name).unwrap().1.clone();
            webjit_program::Executor::new(saved_surface)
                .with_ref_memory(surface.ref_memory.clone())
                .remember_brief(brief)
                .await?;
        }
        let current = session::load(name)
            .ok_or_else(|| anyhow::anyhow!("session disappeared; reopen the page"))?;
        std::fs::write(
            session::path(name).with_extension("refs.json"),
            serde_json::to_vec(&(
                current.target,
                current.cdp,
                &*surface.ref_memory.lock().unwrap(),
            ))?,
        )?;
        Ok(())
    }

    pub async fn open(&self, name: &str, url: &str) -> Result<Value> {
        let (_b, s, _lock) = self.open_session(name, None).await?;
        s.navigate(&normalize_url(url)?).await?;
        let quiet = s.settle().await?;
        let t = s.tree().await?;
        Ok(json!({"url": t.url, "title": t.title, "quiet": quiet}))
    }

    pub async fn look(&self, name: &str, url: Option<&str>, task: Option<&str>) -> Result<String> {
        tokio::time::timeout(webjit_cdp::budget::HOST_CALL, self.look_inner(name, url, task))
            .await
            .unwrap_or_else(|_| Ok("completeness=incomplete reason=budget\nPage observation exceeded 15 s; use look again or read a smaller target. An interrupted action must be inspected before retrying.".into()))
    }

    async fn look_inner(
        &self,
        name: &str,
        url: Option<&str>,
        task: Option<&str>,
    ) -> Result<String> {
        let (b, s, _lock) = self.open_session(name, None).await?;
        let url = url.map(normalize_url).transpose()?;
        if let Some(task) = task {
            let current = url.clone().unwrap_or(s.url().await?);
            let key = program::task_key(Some(task), "", &current).unwrap();
            let registry =
                webjit_registry::Registry::open(webjit_registry::Registry::default_root());
            if let Some(result) = program::replay(&registry, b.clone(), s.clone(), &key).await? {
                crate::jit::finish(&b.conn).await;
                self.remember_refs(name, &s, None).await?;
                if result.success {
                    return Ok(result.text());
                }
                let pending = program::Continuation {
                    task: task.to_owned(),
                    source: String::new(),
                    url: s.url().await?,
                    cacheable: false,
                    navigation_urls: result.navigation_urls.clone(),
                };
                std::fs::write(
                    session::path(name).with_extension("task.json"),
                    serde_json::to_vec(&pending)?,
                )?;
                return Ok(result.text());
            }
        }
        if let Some(url) = url {
            s.navigate(&url).await?;
            s.settle().await?;
        }
        let brief = crate::brief::page(&s, task).await?;
        self.remember_refs(name, &s, Some(&brief)).await?;
        crate::jit::finish(&b.conn).await;
        Ok(brief)
    }

    pub async fn do_task(
        &self,
        name: &str,
        src: &str,
        task: &str,
    ) -> Result<program::ProgramResult> {
        tokio::time::timeout(webjit_cdp::budget::PROGRAM, self.do_task_inner(name, src, task))
            .await
            .unwrap_or_else(|_| Ok(program::ProgramResult {
                error: Some("incomplete completeness=incomplete reason=budget: program exceeded 60 s; inspect the page before retrying an action".into()),
                observations: vec![json!({"kind":"program","target":"document","text":"","ready":false,"completeness":{"complete":false,"reason":"budget","continuation":{"command":["get","text"]}}})],
                wall_s: 60.,
                ..Default::default()
            }))
    }

    async fn do_task_inner(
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
        // Navigation evidence belongs to the task, including successful intermediate do calls.
        let navigation_path = session::path(name).with_extension("navigation.json");
        let mut navigation_urls = std::fs::read(&navigation_path)
            .ok()
            .and_then(|bytes| serde_json::from_slice::<(String, Vec<String>)>(&bytes).ok())
            .filter(|(saved_task, _)| saved_task == task)
            .map(|(_, urls)| urls)
            .unwrap_or_default();
        let result = program::execute(
            b.clone(),
            s.clone(),
            src,
            Some(task),
            prior.as_ref(),
            &navigation_urls,
        )
        .await?;
        self.remember_refs(name, &s, None).await?;
        navigation_urls.extend(result.navigation_urls.iter().cloned());
        navigation_urls.sort();
        navigation_urls.dedup();
        std::fs::write(
            &navigation_path,
            serde_json::to_vec(&(task, navigation_urls))?,
        )?;
        if let Some(pending) = &result.continuation {
            std::fs::write(&pending_path, serde_json::to_vec(pending)?)?;
        } else {
            let _ = std::fs::remove_file(&pending_path);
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
        s.settle().await?;
        if raw {
            let mut snapshot = webjit_lift::raw_snapshot(&s.page).await?;
            snapshot["completeness"] = webjit_lift::completeness(&s.tree().await?, None);
            return Ok(snapshot);
        }
        let t = s.tree().await?;
        let text = if full {
            t.render()
        } else {
            webjit_lift::compact(&t, budget, interactive)
        };
        let completeness = webjit_lift::completeness(&t, if full { None } else { Some(&text) });
        let text = format!(
            "url: {}\ntitle: {}\n{}",
            t.url,
            t.title,
            text.lines()
                .filter(|l| !l.starts_with("url ") && !l.starts_with("title "))
                .collect::<Vec<_>>()
                .join("\n")
        );
        Ok(json!({"text": text, "url":t.url,"title":t.title,"completeness":completeness}))
    }

    async fn control_report(
        &self,
        surface: &ChromeSurface,
        kind: &str,
        target: &str,
        effect: webjit_core::Effect,
        before: &webjit_core::Node,
    ) -> Value {
        let mut report = webjit_program::effect_report(kind, target, effect);
        report["before"] = json!({"states":before.states,"value":before.value});
        report["state"] = json!("unavailable");
        if !effect.navigation_started && !effect.url_changed {
            if let Ok(tree) = surface.fresh_tree().await {
                let mut same = tree
                    .root
                    .walk()
                    .filter(|n| n.role == before.role && n.name == before.name);
                let first = same.next();
                let node = tree
                    .root
                    .walk()
                    .find(|n| n.r#ref == before.r#ref)
                    .or_else(|| same.next().is_none().then_some(first).flatten());
                if let Some(node) = node {
                    report["state"] = json!({"states":node.states,"value":node.value});
                }
            }
        }
        report["after"] = report["state"].clone();
        report
    }

    pub async fn click(&self, name: &str, target: &str) -> Result<Value> {
        let (_b, s, _lock) = self.open_session(name, None).await?;
        let t = s.tree().await?;
        let node = resolve(&t, &parse_target(target)?).map_err(|e| anyhow::anyhow!("{e}"))?;
        let r = node.r#ref;
        let effect = match s.click(r).await {
            Ok(effect) => effect,
            Err(error) => return Ok(action_failure("click", target, error)),
        };
        let action = self.control_report(&s, "click", target, effect, node).await;
        let quiet = s.settle().await?;
        Ok(
            json!({"effect":effect,"outcome":action["outcome"],"action_outcomes":[action],"clicked": r, "quiet": quiet, "url": s.url().await?}),
        )
    }

    pub async fn fill(&self, name: &str, target: &str, text: &str, submit: bool) -> Result<Value> {
        let (_b, s, _lock) = self.open_session(name, None).await?;
        let t = s.tree().await?;
        let node = resolve(&t, &parse_target(target)?).map_err(|e| anyhow::anyhow!("{e}"))?;
        let r = node.r#ref;
        let effect = match s.fill(r, text, submit).await {
            Ok(effect) => effect,
            Err(error) => return Ok(action_failure("fill", target, error)),
        };
        let action = self.control_report(&s, "fill", target, effect, node).await;
        let quiet = s.settle().await?;
        Ok(
            json!({"effect":effect,"outcome":action["outcome"],"action_outcomes":[action],"filled": r, "quiet": quiet}),
        )
    }

    pub async fn select(&self, name: &str, target: &str, value: &str) -> Result<Value> {
        let (_b, s, _lock) = self.open_session(name, None).await?;
        let t = s.tree().await?;
        let node = resolve(&t, &parse_target(target)?).map_err(|e| anyhow::anyhow!("{e}"))?;
        let effect = match s.select(node.r#ref, value).await {
            Ok(effect) => effect,
            Err(error) => return Ok(action_failure("select", target, error)),
        };
        let action = self
            .control_report(&s, "select", target, effect, node)
            .await;
        let quiet = s.settle().await?;
        Ok(
            json!({"effect":effect,"outcome":action["outcome"],"action_outcomes":[action],"selected": node.r#ref, "quiet": quiet}),
        )
    }

    pub async fn key(&self, name: &str, keys: &str) -> Result<Value> {
        let (_b, s, _lock) = self.open_session(name, None).await?;
        let effect = match s.key(keys).await {
            Ok(effect) => effect,
            Err(error) => return Ok(action_failure("key", keys, error)),
        };
        let action = webjit_program::effect_report("key", keys, effect);
        let quiet = s.settle().await?;
        Ok(
            json!({"effect":effect,"outcome":action["outcome"],"action_outcomes":[action],"key": keys, "quiet": quiet}),
        )
    }

    pub async fn scroll(&self, name: &str, dy: i64) -> Result<Value> {
        let (_b, s, _lock) = self.open_session(name, None).await?;
        let action = s.scroll_report(dy).await?;
        Ok(
            json!({"scrolled": dy, "outcome":action["outcome"], "effect":action["effect"], "action_outcomes":[action]}),
        )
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
                let t = s
                    .read_tree(if target.is_empty() {
                        None
                    } else {
                        Some(parse_target(target)?)
                    })
                    .await?;
                let node = if target.is_empty() {
                    &t.root
                } else {
                    resolve(&t, &parse_target(target)?).map_err(|e| anyhow::anyhow!("{e}"))?
                };
                let text = node.lines();
                Ok(
                    json!({"text": text,"completeness":webjit_lift::completeness(&t,None),"ready":true}),
                )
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
        tokio::time::timeout(webjit_cdp::budget::PROGRAM, self.program_inner(name, src, goal))
            .await.unwrap_or_else(|_| Ok(json!({"success":false,"answer":"","error":"incomplete completeness=incomplete reason=budget: program exceeded 60 s; inspect the page before retrying an action","observations":[{"kind":"program","target":"document","text":"","ready":false,"completeness":{"complete":false,"reason":"budget","continuation":{"command":["get","text"]}}}]})))
    }

    async fn program_inner(&self, name: &str, src: &str, goal: Option<&str>) -> Result<Value> {
        let (b, s, _lock) = self.open_session(name, Some("about:blank")).await?;
        Ok(serde_json::to_value({
            let result = program::execute(b.clone(), s.clone(), src, goal, None, &[]).await?;
            self.remember_refs(name, &s, None).await?;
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
