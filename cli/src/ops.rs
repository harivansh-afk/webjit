//! Shared one-shot browser operations for the CLI and MCP server.
use crate::{profile::span, program, session, surface::ChromeSurface};
use anyhow::{bail, Context, Result};
use serde_json::{json, Value};
use std::{
    collections::HashMap,
    io::{Read, Write},
    path::Path,
    sync::Arc,
    time::Instant,
};
use tokio::sync::Mutex;
use webjit_cdp::Browser;
use webjit_core::{resolve, Surface, Target};

const MAX_SESSIONS: usize = 32;
const MAX_SIDECAR_BYTES: u64 = 2 * 1024 * 1024;
const MAX_REFS: usize = 2048;
struct CachedSession {
    browser: Arc<Browser>,
    surface: Arc<ChromeSurface>,
    used: Instant,
}
type Sessions = HashMap<String, CachedSession>;

// Local adapters until slice 2's core::storage API is available. Missing state is
// distinct from corrupt state; never overwrite the latter during recovery.
pub(crate) fn read_json<T: serde::de::DeserializeOwned>(path: &Path) -> Result<Option<T>> {
    let file = match std::fs::File::open(path) {
        Ok(file) => file,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => {
            return Err(e).with_context(|| {
                format!(
                    "Cannot read {}; check permissions and retry",
                    path.display()
                )
            })
        }
    };
    anyhow::ensure!(
        file.metadata()?.len() <= MAX_SIDECAR_BYTES,
        "State {} exceeds 2 MiB; preserve it elsewhere, then repair or remove this file",
        path.display()
    );
    let mut bytes = Vec::new();
    file.take(MAX_SIDECAR_BYTES + 1).read_to_end(&mut bytes)?;
    anyhow::ensure!(
        bytes.len() as u64 <= MAX_SIDECAR_BYTES,
        "State {} exceeds 2 MiB; preserve it elsewhere, then repair or remove this file",
        path.display()
    );
    serde_json::from_slice(&bytes).with_context(|| format!("Invalid state {}; preserve the original, then repair or remove this file and retry",path.display())).map(Some)
}

pub(crate) fn private_dir(path: &Path) -> Result<()> {
    use std::os::unix::fs::PermissionsExt;
    std::fs::create_dir_all(path)?;
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o700))?;
    Ok(())
}
pub(crate) fn write_private(path: &Path, bytes: &[u8]) -> Result<()> {
    let parent = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    std::fs::create_dir_all(parent)?;
    let mut temp = tempfile::NamedTempFile::new_in(parent)?;
    temp.write_all(bytes)?;
    temp.as_file().sync_all()?;
    temp.persist(path).with_context(|| {
        format!(
            "Cannot publish {}; check directory permissions and retry",
            path.display()
        )
    })?;
    std::fs::File::open(parent)?.sync_all()?;
    Ok(())
}
fn write_state(path: &Path, value: &impl serde::Serialize) -> Result<()> {
    let bytes = serde_json::to_vec(value)?;
    anyhow::ensure!(
        bytes.len() as u64 <= MAX_SIDECAR_BYTES,
        "Session state exceeds 2 MiB; narrow the task and retry"
    );
    private_dir(&session::dir())?;
    write_private(path, &bytes)
}
fn saved_session(name: &str) -> Result<Option<session::Session>> {
    let saved: Option<session::Session> = read_json(&session::path(name))?;
    if let Some(saved) = &saved {
        anyhow::ensure!(
            !saved.target.is_empty()
                && reqwest::Url::parse(&saved.cdp)
                    .is_ok_and(|u| matches!(u.scheme(), "http" | "https")),
            "Invalid session {}; repair or remove this file and reopen the page",
            session::path(name).display()
        );
    }
    Ok(saved)
}
type SavedRefs = (String, String, HashMap<u64, (String, String)>);
fn restore_refs(surface: &ChromeSurface, endpoint: &str, saved: Option<SavedRefs>) {
    let mut memory = saved
        .filter(|(target, cdp, _)| *target == surface.page.target && cdp == endpoint)
        .map(|(_, _, memory)| memory)
        .unwrap_or_default();
    crate::surface::bound_ref_memory(&mut memory, &Default::default(), MAX_REFS);
    *surface.ref_memory.lock().unwrap() = memory;
}
fn valid_name(name: &str) -> Result<()> {
    anyhow::ensure!(
        !name.is_empty() && name.len() <= 96,
        "Session name must contain 1–96 bytes; choose a shorter name"
    );
    Ok(())
}

/// A look is either an observation or a typed live program result. Text is a
/// boundary renderer; hook and JSON consumers never infer status from prose.
#[derive(serde::Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum LookResult {
    Page {
        text: String,
        url: String,
        title: String,
        completeness: Value,
        wall_s: f64,
        #[serde(skip_serializing_if = "Option::is_none")]
        task_source: Option<&'static str>,
    },
    Replay {
        #[serde(flatten)]
        result: Box<program::ProgramResult>,
    },
    Incomplete {
        text: String,
        completeness: Value,
    },
}
impl LookResult {
    fn observation_budget() -> Self {
        Self::Incomplete {
            text: "completeness=incomplete reason=budget\nPage observation exceeded 15 s; use look again or read a smaller target. An interrupted action must be inspected before retrying.".into(),
            completeness: json!({"complete":false,"reason":"budget","continuation":{"command":["look"]}}),
        }
    }
    pub fn text(&self) -> String {
        match self {
            Self::Page {
                text,
                task_source: Some(source),
                ..
            } => format!("task: ({source})\n{text}"),
            Self::Page { text, .. } | Self::Incomplete { text, .. } => text.clone(),
            Self::Replay { result } => result.text(),
        }
    }
    fn set_task_source(&mut self, source: &'static str) {
        match self {
            Self::Page { task_source, .. } => *task_source = Some(source),
            Self::Replay { result } => result.task_source = Some(source),
            Self::Incomplete { .. } => {}
        }
    }
    pub fn success(&self) -> bool {
        match self {
            Self::Replay { result } => result.success,
            Self::Incomplete { .. } => true,
            Self::Page { .. } => true,
        }
    }
}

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

fn python_value(value: &Value) -> String {
    // json.loads keeps literal values out of executable source, including booleans/null.
    format!(
        "json.loads({})",
        serde_json::to_string(&value.to_string()).unwrap()
    )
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
        valid_name(name)?;
        let _s = span("connect");
        let creation_lock = session::lock(name).await?;
        let endpoint = crate::browser::endpoint(self.cdp.as_deref()).await?;
        let saved = saved_session(name)?;
        let saved_refs: Option<SavedRefs> =
            read_json(&session::path(name).with_extension("refs.json"))?;
        let cached = {
            let mut sessions = self.sessions.lock().await;
            sessions.get_mut(name).map(|entry| {
                entry.used = Instant::now();
                (entry.browser.clone(), entry.surface.clone())
            })
        };
        if let Some((browser, surface)) = cached {
            if saved
                .as_ref()
                .is_some_and(|s| s.cdp == endpoint && s.target == surface.page.target)
                && browser
                    .targets()
                    .await?
                    .iter()
                    .any(|t| t.id == surface.page.target)
            {
                restore_refs(&surface, &endpoint, saved_refs);
                return Ok((browser, surface, creation_lock));
            }
        }
        {
            let mut sessions = self.sessions.lock().await;
            sessions.remove(name);
            while sessions.len() >= MAX_SESSIONS {
                let oldest = sessions
                    .iter()
                    .filter(|(_, entry)| Arc::strong_count(&entry.surface) == 1)
                    .min_by_key(|(_, entry)| entry.used)
                    .map(|(name, _)| name.clone());
                if let Some(oldest) = oldest {
                    sessions.remove(&oldest);
                } else {
                    bail!("All 32 session handles are active; wait for a task to finish and retry");
                }
            }
        }
        let browser = Arc::new(Browser::connect(&endpoint).await?);
        let existing = saved.filter(|s| s.cdp == endpoint);
        let target = match (existing, create_url) {
            (Some(s), _) if browser.targets().await?.iter().any(|t| t.id == s.target) => s.target,
            (_, url) => {
                let id = browser
                    .new_target(
                        url.unwrap_or("about:blank"),
                        crate::browser::attached(&endpoint),
                    )
                    .await?;
                write_state(
                    &session::path(name),
                    &session::Session {
                        target: id.clone(),
                        cdp: endpoint.clone(),
                    },
                )?;
                id
            }
        };
        let surface = Arc::new(session::attach(&browser, &target, &endpoint).await?);
        restore_refs(&surface, &endpoint, saved_refs);
        let mut sessions = self.sessions.lock().await;
        if sessions.len() < MAX_SESSIONS {
            sessions.insert(
                name.to_owned(),
                CachedSession {
                    browser: browser.clone(),
                    surface: surface.clone(),
                    used: Instant::now(),
                },
            );
        }
        Ok((browser, surface, creation_lock))
    }

    async fn remember_refs(
        &self,
        name: &str,
        surface: &Arc<ChromeSurface>,
        brief: Option<&str>,
    ) -> Result<()> {
        if let Some(brief) = brief {
            let saved_surface = surface.clone();
            webjit_program::Executor::new(saved_surface)
                .with_ref_memory(surface.ref_memory.clone())
                .remember_brief(brief)
                .await?;
        }
        let current = saved_session(name)?
            .ok_or_else(|| anyhow::anyhow!("session disappeared; reopen the page"))?;
        surface.trim_ref_memory(MAX_REFS).await;
        write_state(
            &session::path(name).with_extension("refs.json"),
            &(
                current.target,
                current.cdp,
                &*surface.ref_memory.lock().unwrap(),
            ),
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

    pub async fn observe(
        &self,
        name: &str,
        url: Option<&str>,
        task: Option<&str>,
    ) -> Result<LookResult> {
        self.look_inner(name, url, task).await
    }

    // Compatibility for existing program/browser tests; production consumes observe.
    #[cfg(test)]
    pub async fn look(&self, name: &str, url: Option<&str>, task: Option<&str>) -> Result<String> {
        Ok(self.observe(name, url, task).await?.text())
    }

    async fn look_inner(
        &self,
        name: &str,
        url: Option<&str>,
        task: Option<&str>,
    ) -> Result<LookResult> {
        valid_name(name)?;
        // A session remembers the last task any tool received; a taskless look
        // matches against it instead of against nothing.
        let remembered: Option<String> = if task.is_none() {
            read_json(&session::path(name).with_extension("request.json"))?
        } else {
            None
        };
        let Some(remembered) = remembered else {
            return self.look_resolved(name, url, task).await;
        };
        match self.look_resolved(name, url, Some(&remembered)).await {
            Ok(mut result) => {
                result.set_task_source("from session");
                Ok(result)
            }
            Err(error) => Err(error.context("task: (from session)")),
        }
    }

    async fn look_resolved(
        &self,
        name: &str,
        url: Option<&str>,
        task: Option<&str>,
    ) -> Result<LookResult> {
        let start = Instant::now();
        let setup =
            tokio::time::timeout(webjit_cdp::budget::HOST_CALL, self.open_session(name, None))
                .await;
        let (b, s, _lock) = match setup {
            Ok(result) => result?,
            Err(_) => return Ok(LookResult::observation_budget()),
        };
        crate::jit::wait_pending().await?;
        let url = url.map(normalize_url).transpose()?;
        if let Some(task) = task {
            write_state(&session::path(name).with_extension("request.json"), &task)?;
            let current = match &url {
                Some(url) => url.clone(),
                None => s.url().await?,
            };
            let key = program::task_key(Some(task), "", &current).unwrap();
            let registry = crate::functions::store()?;
            let replay = tokio::time::timeout(
                webjit_cdp::budget::PROGRAM,
                program::replay(&registry, b.clone(), s.clone(), &key),
            )
            .await;
            let replay = match replay {
                Ok(result) => result?,
                Err(_) => return Ok(LookResult::Incomplete {
                    text: "completeness=incomplete reason=budget\nProgram replay exceeded 60 s; inspect the page before retrying.".into(),
                    completeness: json!({"complete":false,"reason":"budget","continuation":{"command":["look"]}}),
                }),
            };
            if let Some(result) = replay {
                crate::jit::finish(&b.conn).await;
                self.remember_refs(name, &s, None).await?;
                if result.success {
                    return Ok(LookResult::Replay {
                        result: Box::new(result),
                    });
                }
                let pending = program::Continuation {
                    task: task.to_owned(),
                    source: String::new(),
                    url: s.url().await?,
                    cacheable: false,
                    navigation_urls: result.navigation_urls.clone(),
                    effect_reports: result.action_outcomes.clone(),
                };
                write_state(&session::path(name).with_extension("task.json"), &pending)?;
                return Ok(LookResult::Replay {
                    result: Box::new(result),
                });
            }
        }
        tokio::time::timeout(webjit_cdp::budget::HOST_CALL, async {
            if let Some(url) = url {
                s.navigate(&url).await?;
                s.settle().await?;
            }
            let brief = crate::brief::observe(&s, task).await?;
            self.remember_refs(name, &s, Some(&brief.text)).await?;
            crate::jit::finish(&b.conn).await;
            Ok(LookResult::Page {
                text: brief.text,
                url: brief.url,
                title: brief.title,
                completeness: brief.completeness,
                wall_s: start.elapsed().as_secs_f64(),
                task_source: None,
            })
        })
        .await
        .unwrap_or_else(|_| Ok(LookResult::observation_budget()))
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
            src.len() <= 1024 * 1024 && task.len() <= 65536,
            "Program/task exceeds the 1 MiB / 64 KiB input limit; narrow the task and retry"
        );
        anyhow::ensure!(
            !task.trim().is_empty(),
            "task is empty; pass the user's request"
        );
        valid_name(name)?;
        // Session task memory is independent of whether the browser opens.
        write_state(&session::path(name).with_extension("request.json"), &task)?;
        let (b, s, _lock) = self.open_session(name, None).await?;
        let pending_path = session::path(name).with_extension("task.json");
        let prior: Option<program::Continuation> = read_json(&pending_path)?;
        // Navigation evidence belongs to the task, including successful intermediate do calls.
        let navigation_path = session::path(name).with_extension("navigation.json");
        let mut navigation_urls = read_json::<(String, Vec<String>)>(&navigation_path)?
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
        .await;
        crate::jit::finish(&b.conn).await;
        let result = result?;
        self.remember_refs(name, &s, None).await?;
        navigation_urls.extend(result.navigation_urls.iter().cloned());
        navigation_urls.sort();
        navigation_urls.dedup();
        navigation_urls.truncate(256);
        write_state(&navigation_path, &(task, navigation_urls))?;
        if let Some(pending) = &result.continuation {
            write_state(&pending_path, pending)?;
        } else {
            remove_state(&pending_path)?;
        }
        Ok(result)
    }

    pub async fn run_function(
        &self,
        session: &str,
        name: &str,
        params: &std::collections::BTreeMap<String, Value>,
    ) -> Result<program::ProgramResult> {
        let task: Option<String> =
            read_json(&session::path(session).with_extension("request.json"))?;
        let (_browser, surface, lock) = self.open_session(session, None).await?;
        if let Some(url) = crate::functions::landing(
            &surface.url().await?,
            name,
            task.as_deref().unwrap_or_default(),
        )? {
            surface.navigate(&url).await?;
            surface.settle().await?;
        }
        drop(lock);
        let source = format!(
            "answer = _functions_call({}, {})\ndone(answer)",
            serde_json::to_string(name)?,
            python_value(&serde_json::to_value(params)?)
        );
        self.do_task(
            session,
            &source,
            task.as_deref().unwrap_or("Run stored read function"),
        )
        .await
    }

    pub async fn capture(&self, name: &str) -> Result<crate::screenshot::Shot> {
        let (_b, s, _lock) = self.open_session(name, None).await?;
        crate::screenshot::capture(&s).await
    }

    pub async fn screenshot(&self, name: &str, out: Option<&str>) -> Result<Value> {
        let shot = self.capture(name).await?;
        let path = crate::screenshot::save(&shot, out)?;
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
            return webjit_lift::raw_snapshot(&s.page).await;
        }
        let t = s.tree().await?;
        let (text, completeness) = if full {
            (t.render(), webjit_lift::completeness(&t, None))
        } else {
            let compact = webjit_lift::compact_observation(&t, budget, interactive);
            (compact.text, compact.completeness)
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
                    json!({"text": text,"completeness":webjit_lift::completeness(&t,None),
                        "ready":!t.root.states.iter().any(|s| matches!(s.as_str(), "pending_render" | "budget"))}),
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
        anyhow::ensure!(
            src.len() <= 1024 * 1024,
            "Program exceeds 1 MiB; narrow the program and retry"
        );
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
        valid_name(name)?;
        let _lock = session::lock(name).await?;
        let saved = saved_session(name)?;
        let mut existed = false;
        if let Some(saved) = saved {
            anyhow::ensure!(
                self.cdp
                    .as_ref()
                    .is_none_or(|cdp| cdp.trim_end_matches('/') == saved.cdp.trim_end_matches('/')),
                "Session belongs to another CDP endpoint; use {} to close it",
                saved.cdp
            );
            let browser = Browser::connect(&saved.cdp).await.with_context(|| format!("Cannot connect to {} to close the session; restore that browser and retry close",saved.cdp))?;
            existed = browser
                .targets()
                .await?
                .iter()
                .any(|t| t.id == saved.target);
            if existed {
                browser
                    .close_target(&saved.target)
                    .await
                    .context("Session tab closure failed; inspect the tab and retry close")?;
                tokio::time::timeout(std::time::Duration::from_secs(2), async {
                    while browser
                        .targets()
                        .await?
                        .iter()
                        .any(|t| t.id == saved.target)
                    {
                        tokio::time::sleep(std::time::Duration::from_millis(10)).await;
                    }
                    Ok::<_, anyhow::Error>(())
                })
                .await
                .context("Cannot confirm session tab closed; inspect it and retry close")??;
            }
        }
        // Keep the stable lock inode. Remove only this session's data after
        // successful/confirmed closure; a failed close retains recovery state.
        for extension in ["refs.json", "task.json", "navigation.json", "request.json"] {
            remove_state(&session::path(name).with_extension(extension))?;
        }
        remove_state(&session::path(name))?;
        self.sessions.lock().await.remove(name);
        Ok(json!({"closed":true,"tab_closed":existed}))
    }
}
fn remove_state(path: &Path) -> Result<()> {
    match std::fs::remove_file(path) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(e).with_context(|| {
            format!(
                "Cannot remove {}; check permissions and retry close",
                path.display()
            )
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn state_reads_distinguish_absent_corrupt_and_oversized_without_repair() {
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("state.json");
        assert!(read_json::<Value>(&path).unwrap().is_none());
        std::fs::write(&path, b"broken").unwrap();
        assert!(read_json::<Value>(&path)
            .unwrap_err()
            .to_string()
            .contains("Invalid state"));
        assert_eq!(std::fs::read(&path).unwrap(), b"broken");
        std::fs::File::create(&path)
            .unwrap()
            .set_len(MAX_SIDECAR_BYTES + 1)
            .unwrap();
        assert!(read_json::<Value>(&path)
            .unwrap_err()
            .to_string()
            .contains("exceeds 2 MiB"));
    }
    #[test]
    fn private_publication_is_atomic_and_repairs_owned_file_mode() {
        use std::os::unix::fs::PermissionsExt;
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("state.json");
        std::fs::write(&path, b"old").unwrap();
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o644)).unwrap();
        write_private(&path, b"new").unwrap();
        assert_eq!(std::fs::read(&path).unwrap(), b"new");
        assert_eq!(path.metadata().unwrap().permissions().mode() & 0o777, 0o600);
        assert_eq!(std::fs::read_dir(root.path()).unwrap().count(), 1);
        assert!(valid_name(&"x".repeat(97)).is_err());
    }
    #[tokio::test]
    #[ignore = "requires isolated XDG roots and disposable stock Chromium at WEBJIT_CDP"]
    async fn close_serializes_preserves_failed_state_and_removes_sidecars() -> Result<()> {
        let name = format!("close-contract-{}", std::process::id());
        let ops = Ops::new(Some(std::env::var("WEBJIT_CDP")?));
        ops.observe(
            &name,
            Some("data:text/html,<main>close contract</main>"),
            None,
        )
        .await?;
        let refs = session::path(&name).with_extension("refs.json");
        let original = std::fs::read(&refs)?;
        write_private(&refs, b"broken refs")?;
        assert!(ops.observe(&name, None, None).await.is_err());
        assert_eq!(std::fs::read(&refs)?, b"broken refs");
        write_private(&refs, &original)?;
        for ext in ["task.json", "navigation.json"] {
            write_state(
                &session::path(&name).with_extension(ext),
                &json!({"test":true}),
            )?;
        }
        let target = saved_session(&name)?.unwrap().target;
        let wrong = Ops::new(Some("http://127.0.0.1:1".into()));
        assert!(wrong.close(&name).await.is_err());
        assert_eq!(saved_session(&name)?.unwrap().target, target);
        let lock = session::lock(&name).await?;
        let copy = ops.clone();
        let name2 = name.clone();
        let closing = tokio::spawn(async move { copy.close(&name2).await });
        tokio::time::sleep(std::time::Duration::from_millis(30)).await;
        assert!(!closing.is_finished());
        drop(lock);
        assert_eq!(closing.await??["tab_closed"], true);
        for ext in [
            "json",
            "refs.json",
            "task.json",
            "navigation.json",
            "request.json",
        ] {
            assert!(!session::path(&name).with_extension(ext).exists());
        }
        assert!(session::path(&name).with_extension("lock").exists());
        Ok(())
    }
}
