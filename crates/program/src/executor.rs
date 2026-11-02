use bdu_core::{normalize, resolve, Program, Stmt, Surface, SurfaceError, Tabs, Tree};
use futures_util::future::join_all;
use regex::RegexBuilder;
use serde::{Deserialize, Serialize};
use std::{collections::HashMap, future::Future, sync::Arc, time::Instant};
use tokio::sync::{Mutex, Semaphore};

/// How long an `expect` keeps re-checking before it fails.
pub const EXPECT_WAIT: std::time::Duration = std::time::Duration::from_secs(10);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    Done,
    Deopt,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Outcome {
    pub status: Status,
    pub answer: String,
    pub step: usize,
    pub reason: String,
    pub vars: HashMap<String, String>,
    pub brief: String,
    pub env_ms: u64,
    pub observations: u32,
    pub parallel_segments: u32,
}

type Group = (usize, Vec<(usize, usize)>);
/// Find consecutive independent navigate/read/expect segments, with exclusive ends.
pub fn parallel_groups(steps: &[Stmt]) -> Vec<Group> {
    let mut segments = Vec::new();
    let mut i = 0;
    while i < steps.len() {
        if !matches!(steps[i], Stmt::Navigate { .. }) {
            i += 1;
            continue;
        }
        let mut j = i + 1;
        while j < steps.len() && matches!(steps[j], Stmt::Expect { .. } | Stmt::Read { .. }) {
            j += 1;
        }
        let pure =
            j == steps.len() || matches!(steps[j], Stmt::Navigate { .. } | Stmt::Return { .. });
        segments.push((i, if pure { Some(j) } else { None }));
        i = j;
    }
    let mut groups = Vec::new();
    let mut run: Vec<(usize, usize)> = Vec::new();
    for (start, end) in segments.into_iter().chain(std::iter::once((0, None))) {
        if let Some(end) = end {
            if run.last().is_none_or(|s| s.1 == start) {
                run.push((start, end));
                continue;
            }
        }
        if run.len() >= 2 {
            groups.push((run[0].0, std::mem::take(&mut run)));
        }
        run.clear();
        if let Some(end) = end {
            run.push((start, end));
        }
    }
    groups
}

fn surface_error(e: SurfaceError) -> String {
    let kind = match &e {
        SurfaceError::Lookup(_) => "LookupError",
        SurfaceError::Action(_) | SurfaceError::Other(_) => "RuntimeError",
    };
    format!("{kind}: {e}")
}
// Python-style repr for guard messages, whose examples conventionally use single quotes.
fn repr(s: &str) -> String {
    let quote = if s.contains('\'') && !s.contains('"') {
        '"'
    } else {
        '\''
    };
    let escaped = s
        .replace('\\', "\\\\")
        .replace('\n', "\\n")
        .replace('\r', "\\r")
        .replace('\t', "\\t")
        .replace(quote, &format!("\\{quote}"));
    format!("{quote}{escaped}{quote}")
}

/// Stateful executor. Tree caching, environment time and counters persist across runs,
/// as in the prototype. Variables are supplied explicitly and returned in the outcome.
pub struct Executor {
    surface: Arc<dyn Surface>,
    tabs: Option<Arc<dyn Tabs>>,
    max_parallel: usize,
    pool: Vec<Arc<dyn Surface>>,
    tree: Option<Tree>,
    env_ms: u64,
    observations: u32,
    parallel_segments: u32,
    expect_wait: std::time::Duration,
}
impl Executor {
    pub fn new(surface: Arc<dyn Surface>) -> Self {
        Self {
            surface,
            tabs: None,
            max_parallel: 6,
            pool: Vec::new(),
            tree: None,
            env_ms: 0,
            observations: 0,
            parallel_segments: 0,
            expect_wait: EXPECT_WAIT,
        }
    }
    /// How long `expect` keeps re-checking before it fails (default ten seconds).
    pub fn with_expect_wait(mut self, wait: std::time::Duration) -> Self {
        self.expect_wait = wait;
        self
    }
    /// Configure parallel reads. A zero limit is clamped to one to avoid deadlock.
    pub fn with_tabs(mut self, tabs: Arc<dyn Tabs>, max_parallel: usize) -> Self {
        self.tabs = Some(tabs);
        self.max_parallel = max_parallel.max(1);
        self.pool.clear();
        self
    }
    async fn env<T>(
        &mut self,
        f: impl Future<Output = Result<T, SurfaceError>>,
    ) -> Result<T, String> {
        let start = Instant::now();
        let result = f.await;
        self.env_ms += start.elapsed().as_millis() as u64;
        result.map_err(surface_error)
    }
    async fn observe(&mut self) -> Result<(), String> {
        if self.tree.is_none() {
            let s = self.surface.clone();
            self.tree = Some(self.env(s.tree()).await?);
            self.observations += 1;
        }
        Ok(())
    }
    async fn brief(&mut self) -> String {
        let s = self.surface.clone();
        match self.env(s.brief(1500)).await {
            Ok(text) => {
                self.observations += 1;
                text
            }
            Err(e) => format!("(brief unavailable: {e})"),
        }
    }
    async fn act(&mut self, batch: &[Stmt]) -> Result<(), String> {
        // Resolve the whole batch before issuing any action, so a missing trailing
        // target cannot leave an otherwise valid prefix partially executed.
        self.observe().await?;
        let tree = self.tree.as_ref().unwrap();
        let refs = batch
            .iter()
            .map(|stmt| match stmt {
                Stmt::Click { target }
                | Stmt::Fill { target, .. }
                | Stmt::Select { target, .. } => resolve(tree, target)
                    .map(|n| Some(n.r#ref))
                    .map_err(surface_error),
                _ => Ok(None),
            })
            .collect::<Result<Vec<_>, _>>()?;
        self.tree = None;
        let s = self.surface.clone();
        self.env(async {
            for (stmt, r) in batch.iter().zip(refs) {
                match stmt {
                    Stmt::Click { .. } => s.click(r.unwrap()).await?,
                    Stmt::Fill { text, submit, .. } => s.fill(r.unwrap(), text, *submit).await?,
                    Stmt::Select { value, .. } => s.select(r.unwrap(), value).await?,
                    Stmt::Key { keys } => s.key(keys).await?,
                    Stmt::Scroll { dy } => s.scroll(*dy).await?,
                    _ => unreachable!("only actions enter batches"),
                }
            }
            s.settle().await?;
            Ok(())
        })
        .await
    }
    async fn check(&mut self, stmt: &Stmt) -> Result<(), String> {
        let Stmt::Expect {
            url,
            text,
            target,
            absent,
        } = stmt
        else {
            unreachable!()
        };
        if let Some(pattern) = url {
            let s = self.surface.clone();
            let url = self.env(s.url()).await?;
            // Python ignores absent for URL guards.
            if !crate::glob::matches(pattern, &url) {
                return Err(format!(
                    "AssertionError: expect failed: url {} does not match {}",
                    repr(&url),
                    repr(pattern)
                ));
            }
        }
        let tree = self.tree.as_ref().unwrap();
        if let Some(text) = text {
            let present = normalize(&tree.root.text()).contains(&normalize(text));
            if present == *absent {
                return Err(format!(
                    "AssertionError: expect failed: text {} {}",
                    repr(text),
                    if present { "present" } else { "absent" }
                ));
            }
        }
        if let Some(target) = target {
            let present = resolve(tree, target).is_ok();
            if present == *absent {
                return Err(format!(
                    "AssertionError: expect failed: target {} {} {}",
                    target.role,
                    repr(&target.name),
                    if present { "present" } else { "absent" }
                ));
            }
        }
        Ok(())
    }
    fn read(&self, stmt: &Stmt) -> Result<String, String> {
        let Stmt::Read {
            target,
            pattern,
            all,
            lines,
            ..
        } = stmt
        else {
            unreachable!()
        };
        let tree = self.tree.as_ref().unwrap();
        if let Some(target) = target {
            if *all {
                let mut out = Vec::new();
                for index in 0..500 {
                    let mut t = target.clone();
                    t.index = index;
                    match resolve(tree, &t) {
                        Ok(n) => out.push(n.text()),
                        Err(_) => break,
                    }
                }
                return Ok(out.join("\n"));
            }
            let node = match resolve(tree, target) {
                Ok(n) => n,
                // Pages without a landmark: reading `main`/`article` means the whole page.
                Err(_)
                    if target.name.is_empty()
                        && target.r#ref.is_none()
                        && matches!(target.role.as_str(), "main" | "article" | "document") =>
                {
                    &tree.root
                }
                Err(e) => return Err(surface_error(e)),
            };
            return Ok(if *lines { node.lines() } else { node.prose() });
        }
        if let Some(pattern) = pattern {
            let re = RegexBuilder::new(pattern)
                .case_insensitive(true)
                .dot_matches_new_line(true)
                .build()
                .map_err(|e| format!("RegexError: {e}"))?;
            let text = tree.root.text();
            let m = re.captures(&text).ok_or_else(|| {
                format!(
                    "LookupError: pattern {} not found in page text",
                    repr(pattern)
                )
            })?;
            return m
                .get(if re.captures_len() > 1 { 1 } else { 0 })
                .map(|m| m.as_str().to_owned())
                .ok_or_else(|| "LookupError: first capture group did not participate".into());
        }
        Ok(tree.render())
    }
    async fn parallel(
        &mut self,
        steps: &[Stmt],
        group: &[(usize, usize)],
        vars: &mut HashMap<String, String>,
    ) -> Result<(), String> {
        let tabs = self.tabs.as_ref().unwrap();
        while self.pool.len() < group.len().min(self.max_parallel) {
            self.pool.push(tabs.open().await.map_err(surface_error)?);
        }
        let sem = Semaphore::new(self.pool.len());
        let free = Mutex::new(self.pool.clone());
        let start = Instant::now();
        let wait = self.expect_wait;
        let results = join_all(group.iter().map(|&(a, b)| {
            let sem = &sem;
            let free = &free;
            async move {
                let _permit = sem.acquire().await.expect("semaphore remains open");
                let surface = free.lock().await.pop().unwrap();
                let mut sub = Executor::new(surface.clone()).with_expect_wait(wait);
                let mut program = Program {
                    steps: steps[a..b].to_vec(),
                };
                program.steps.push(Stmt::Return {
                    answer: String::new(),
                });
                // Box breaks the run -> parallel -> run recursive future type.
                let outcome = Box::pin(sub.run(&program, HashMap::new())).await;
                free.lock().await.push(surface);
                (a, outcome)
            }
        }))
        .await;
        self.env_ms += start.elapsed().as_millis() as u64;
        self.parallel_segments += group.len() as u32;
        self.observations += results.iter().map(|(_, o)| o.observations).sum::<u32>();
        for (a, o) in &results {
            if o.status != Status::Done {
                return Err(format!(
                    "RuntimeError: parallel segment at step {} failed: {}",
                    a + o.step,
                    o.reason
                ));
            }
        }
        for (_, o) in results {
            vars.extend(o.vars);
        }
        Ok(())
    }
    pub async fn run(&mut self, program: &Program, mut vars: HashMap<String, String>) -> Outcome {
        let groups: HashMap<_, _> = if self.tabs.is_some() {
            parallel_groups(&program.steps).into_iter().collect()
        } else {
            HashMap::new()
        };
        let mut i = 0;
        let result: Result<String, String> = async {
            while i < program.steps.len() {
                if let Some(group) = groups.get(&i) {
                    self.parallel(&program.steps, group, &mut vars).await?;
                    i = group.last().unwrap().1;
                    continue;
                }
                match &program.steps[i] {
                    Stmt::Navigate { url } => {
                        self.tree = None;
                        let s = self.surface.clone();
                        self.env(async {
                            s.navigate(url).await?;
                            s.settle().await?;
                            Ok(())
                        })
                        .await?;
                    }
                    stmt if stmt.is_action() => {
                        let mut j = i;
                        while j < program.steps.len() && program.steps[j].is_action() {
                            j += 1;
                            if matches!(
                                program.steps[j - 1],
                                Stmt::Click { .. } | Stmt::Fill { submit: true, .. }
                            ) {
                                break;
                            }
                        }
                        self.act(&program.steps[i..j]).await?;
                        i = j;
                        continue;
                    }
                    stmt @ Stmt::Expect { .. } => {
                        // A guard waits: dynamic content that arrives on a timer, with no
                        // network or mutation to settle on, gets up to ten seconds.
                        let deadline = std::time::Instant::now() + self.expect_wait;
                        loop {
                            self.observe().await?;
                            match self.check(stmt).await {
                                Ok(()) => break,
                                Err(e) if std::time::Instant::now() < deadline => {
                                    let _ = e;
                                    tokio::time::sleep(std::time::Duration::from_millis(250)).await;
                                    // Settle invalidates the surface's cached tree, so the
                                    // next observe sees content that arrived on a timer.
                                    let s = self.surface.clone();
                                    let _ = self.env(s.settle()).await;
                                    self.tree = None;
                                }
                                Err(e) => return Err(e),
                            }
                        }
                    }
                    stmt @ Stmt::Read { var, .. } => {
                        self.observe().await?;
                        vars.insert(var.clone(), self.read(stmt)?);
                    }
                    Stmt::Return { answer } => {
                        let mut answer = answer.clone();
                        // Stable ordering avoids randomized HashMap iteration. Normal
                        // placeholders behave identically; nested values are unspecified.
                        let mut keys: Vec<_> = vars.keys().collect();
                        keys.sort();
                        for k in keys {
                            answer = answer.replace(&format!("{{{k}}}"), &vars[k]);
                        }
                        return Ok(answer);
                    }
                    _ => unreachable!("all statement variants handled"),
                }
                i += 1;
            }
            Err("program ended without return".into())
        }
        .await;
        let (status, answer, reason, brief) = match result {
            Ok(answer) => (Status::Done, answer, String::new(), String::new()),
            Err(reason) => (Status::Deopt, String::new(), reason, self.brief().await),
        };
        Outcome {
            status,
            answer,
            step: i,
            reason,
            vars,
            brief,
            env_ms: self.env_ms,
            observations: self.observations,
            parallel_segments: self.parallel_segments,
        }
    }
}
