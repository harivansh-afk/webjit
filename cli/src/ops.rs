//! Shared one-shot browser operations for the CLI and MCP server.
use crate::{profile::span, run, session, surface::ChromeSurface};
use anyhow::{bail, Context, Result};
use webjit_cdp::Browser;
use webjit_core::{resolve, Surface, Target};
use serde_json::{json, Value};
use std::sync::Arc;

#[derive(Clone)]
pub struct Ops {
    pub cdp: String,
    pub background: bool,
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
        let browser = Arc::new(Browser::connect(&self.cdp).await?);
        let existing = session::load(name).filter(|s| s.cdp == self.cdp);
        let target = match (existing, create_url) {
            (Some(s), _) if browser.targets().await?.iter().any(|t| t.id == s.target) => s.target,
            (_, Some(url)) => {
                let id = browser.new_target(url, self.background).await?;
                session::save(
                    name,
                    &session::Session {
                        target: id.clone(),
                        cdp: self.cdp.clone(),
                    },
                )?;
                id
            }
            _ => bail!("no tab for session {:?}; run `webjit open <url>` first", name),
        };
        let surface = ChromeSurface::attach(&browser, &target, !self.background).await?;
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
            std::env::temp_dir().join(format!(
                "webjit-screenshot-{}-{}.jpg",
                std::process::id(),
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap_or_default()
                    .as_nanos()
            ))
        });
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
            let v = if std::env::var("WEBJIT_LIFT").as_deref() == Ok("apc") {
                webjit_lift::apc::raw_snapshot(&s.page).await?
            } else {
                webjit_lift::raw_snapshot(&s.page).await?
            };
            return Ok(v);
        }
        let t = s.tree().await?;
        let text = if full {
            t.render()
        } else {
            webjit_lift::compact(&t, budget, interactive)
        };
        Ok(json!({"text": text, "nodes": t.root.walk().count()}))
    }

    pub async fn click(&self, name: &str, target: &str) -> Result<Value> {
        let (_b, s) = self.open_session(name, None).await?;
        let t = s.tree().await?;
        let node = resolve(&t, &parse_target(target)?).map_err(|e| anyhow::anyhow!("{e}"))?;
        let r = node.r#ref;
        let effect = s.click(r).await.context("click")?;
        let quiet = s.settle().await?;
        Ok(json!({"effect": effect, "clicked": r, "quiet": quiet, "url": s.url().await?}))
    }

    pub async fn fill(&self, name: &str, target: &str, text: &str, submit: bool) -> Result<Value> {
        let (_b, s) = self.open_session(name, None).await?;
        let t = s.tree().await?;
        let node = resolve(&t, &parse_target(target)?).map_err(|e| anyhow::anyhow!("{e}"))?;
        let r = node.r#ref;
        let effect = s.fill(r, text, submit).await?;
        let quiet = s.settle().await?;
        Ok(json!({"effect": effect, "filled": r, "quiet": quiet}))
    }

    pub async fn select(&self, name: &str, target: &str, value: &str) -> Result<Value> {
        let (_b, s) = self.open_session(name, None).await?;
        let t = s.tree().await?;
        let node = resolve(&t, &parse_target(target)?).map_err(|e| anyhow::anyhow!("{e}"))?;
        let effect = s.select(node.r#ref, value).await?;
        let quiet = s.settle().await?;
        Ok(json!({"effect": effect, "selected": node.r#ref, "quiet": quiet}))
    }

    pub async fn key(&self, name: &str, keys: &str) -> Result<Value> {
        let (_b, s) = self.open_session(name, None).await?;
        let effect = s.key(keys).await?;
        let quiet = s.settle().await?;
        Ok(json!({"effect": effect, "key": keys, "quiet": quiet}))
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

    pub async fn run(&self, name: &str, goal: &str, max_calls: usize) -> Result<Value> {
        let start = std::time::Instant::now();
        let trajectory = crate::trajectories::Run::new();
        let (b, s) = match self.open_session(name, Some("about:blank")).await {
            Ok(session) => session,
            Err(e) => {
                let mut value = run_failure(&e, start.elapsed().as_secs_f64());
                trajectory.finish(goal, "about:blank", name, &mut value);
                return Ok(value);
            }
        };
        let connect_ms = start.elapsed().as_secs_f64() * 1000.0;
        let result = run::run(
            b.clone(),
            s,
            goal,
            max_calls,
            self.verbose,
            name,
            &self.cdp,
            trajectory.audit.clone(),
        )
        .await;
        let requests_path = match session::persist_requests(name, &b.conn).await {
            Ok(path) => path,
            Err(e) => {
                let mut value = result
                    .as_ref()
                    .ok()
                    .and_then(|r| serde_json::to_value(r).ok())
                    .unwrap_or_else(|| run_failure(&e, start.elapsed().as_secs_f64()));
                value["error"] = json!(format!("persist recording: {e:#}"));
                value["success"] = json!(false);
                trajectory.finish(goal, "about:blank", name, &mut value);
                let _ = self.close(name).await;
                return Ok(value);
            }
        };
        if let Err(error) = session::compile_recording(&requests_path, Some(goal), &self.cdp).await
        {
            eprintln!("atlas compilation could not start: {error}");
        }
        let mut r = match result {
            Ok(r) => r,
            Err(e) => {
                let mut value = run_failure(&e, start.elapsed().as_secs_f64());
                value["requests_path"] = json!(requests_path);
                trajectory.finish(goal, "about:blank", name, &mut value);
                let _ = self.close(name).await;
                return Ok(value);
            }
        };
        r.requests_path = Some(requests_path);
        r.phases.connect = connect_ms;
        r.wall_s = start.elapsed().as_secs_f64();
        let accounted_ms =
            r.env_ms as f64 + r.model_ms as f64 - r.overlap_ms as f64 + r.phases.total();
        r.unattributed_ms = r.wall_s * 1000.0 - accounted_ms;
        let mut value = serde_json::to_value(&r)?;
        trajectory.finish(goal, "about:blank", name, &mut value);
        let spans = crate::profile::records();
        if !spans.is_empty() {
            value["profile"] = json!(spans);
        }
        Ok(value)
    }

    pub async fn program_language(&self, name: &str, src: &str, language: &str) -> Result<Value> {
        let (b, s) = self.open_session(name, Some("about:blank")).await?;
        let result = run::execute(b.clone(), s, src, language).await;
        let requests_path = session::persist_requests(name, &b.conn).await?;
        let mut r = result?;
        r.requests_path = Some(requests_path);
        Ok(serde_json::to_value(&r)?)
    }

    pub async fn close(&self, name: &str) -> Result<Value> {
        if let Some(sess) = session::load(name) {
            if let Ok(b) = Browser::connect(&self.cdp).await {
                let _ = b.close_target(&sess.target).await;
            }
        }
        session::clear(name);
        Ok(json!({"closed": true}))
    }
}

/// Failed goal runs still obey the JSON result protocol. Unknown accounting is
/// explicitly marked, rather than treating a discarded partial run as zero work.
fn run_failure(error: &anyhow::Error, wall_s: f64) -> Value {
    let detail = format!("{error:#}");
    let mut value = serde_json::to_value(run::RunResult {
        answer: format!("Could not complete the task: {detail}"),
        error: Some(detail),
        wall_s,
        ..Default::default()
    })
    .expect("serializable run result");
    value["accounting_available"] = json!(false);
    value
}

#[cfg(test)]
mod run_failure_tests {
    #[test]
    fn navigation_cause_survives_json_result() {
        let error = anyhow::anyhow!("net::ERR_NAME_NOT_RESOLVED").context("navigate");
        let value = super::run_failure(&error, 25.0);
        let decoded: serde_json::Value = serde_json::from_str(&value.to_string()).unwrap();
        assert_eq!(decoded["success"], false);
        assert_eq!(decoded["accounting_available"], false);
        assert!(decoded["error"]
            .as_str()
            .unwrap()
            .contains("net::ERR_NAME_NOT_RESOLVED"));
        assert!(!decoded["answer"].as_str().unwrap().is_empty());
    }
}
