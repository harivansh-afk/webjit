//! Opt-in local history warming. The parent owns tabs and hard worker deadlines;
//! disposable Rust workers use only the existing passive compiler and GET seed.
mod history;
#[cfg(test)]
mod tests;

use anyhow::{ensure, Context, Result};
use clap::{Args, Subcommand};
use history::{safe_url, Site};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{
    collections::{BTreeMap, BTreeSet, VecDeque},
    os::fd::AsRawFd,
    path::{Path, PathBuf},
    process::Stdio,
    sync::Arc,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};
use webjit_core::Surface;

#[derive(Args)]
pub struct Options {
    #[command(subcommand)]
    action: Option<Action>,
    /// Chrome profile directory or History SQLite file; otherwise detect browsers.
    #[arg(global = true, long = "profile")]
    history_profile: Option<PathBuf>,
    /// Maximum registrable domains, ranked by recent visits.
    #[arg(global = true, long, default_value_t = 50, value_parser = clap::value_parser!(u16).range(1..=1000))]
    sites: u16,
    #[arg(global = true, long, default_value = "90d", value_parser = history::duration)]
    since: Duration,
    /// Deny a domain and all its subdomains (repeatable, comma-separated).
    #[arg(global = true, long, value_delimiter = ',')]
    deny: Vec<String>,
    /// File of denied domains, one per line; # starts a comment.
    #[arg(global = true, long)]
    deny_list: Option<PathBuf>,
    #[arg(global = true, long, default_value = "12s", value_parser = history::duration)]
    deadline: Duration,
    #[arg(global = true, long, default_value_t = 2, value_parser = clap::value_parser!(u8).range(1..=8))]
    concurrency: u8,
    #[arg(global = true, long, default_value = "10m", value_parser = history::duration)]
    budget: Duration,
}
#[derive(Subcommand)]
enum Action {
    /// Print eligible roots and most-visited paths without opening a browser.
    Plan,
    #[command(hide = true)]
    Worker { job: PathBuf },
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
struct Row {
    site: String,
    #[serde(default)]
    phase: String,
    #[serde(default)]
    last_url: String,
    platform: Option<String>,
    functions: usize,
    sources: usize,
    page_types: usize,
    transitions: usize,
    status: String,
    errors: Vec<String>,
    completed_urls: BTreeSet<String>,
    seeded: bool,
    #[serde(default)]
    sdk_functions: BTreeSet<String>,
    #[serde(default)]
    source_functions: BTreeSet<String>,
}
#[derive(Default, Serialize, Deserialize)]
struct Manifest {
    version: u32,
    started_at: u64,
    finished_at: Option<u64>,
    rows: BTreeMap<String, Row>,
}
impl Manifest {
    fn load(path: &Path) -> Result<Self> {
        match std::fs::read(path) {
            Ok(b) => {
                ensure!(
                    b.len() <= 8 * 1024 * 1024,
                    "Backfill manifest exceeds 8 MiB; archive {} and retry",
                    path.display()
                );
                let m: Self = serde_json::from_slice(&b).with_context(|| {
                    format!(
                        "Invalid backfill manifest; restore or remove {} and retry",
                        path.display()
                    )
                })?;
                ensure!(
                    m.version == 1,
                    "Unknown backfill manifest version; archive {} and retry",
                    path.display()
                );
                Ok(m)
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Self {
                version: 1,
                ..Self::default()
            }),
            Err(e) => Err(e.into()),
        }
    }
    fn pending(&self, site: &Site) -> bool {
        self.rows
            .get(&site.domain)
            .is_none_or(|r| r.status != "done")
    }
    fn save(&self, path: &Path) -> Result<()> {
        atomic(path, self)
    }
}
#[derive(Serialize, Deserialize)]
struct Job {
    site: Site,
    deny: Vec<String>,
    atlas: PathBuf,
    target: String,
    checkpoint: PathBuf,
    previous: Row,
    seconds: f64,
}
fn checkpoint(job: &Job, row: &mut Row, phase: &str) -> Result<()> {
    row.phase = phase.into();
    atomic(&job.checkpoint, row)
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}
fn root() -> PathBuf {
    crate::browser::state_dir().join("backfill")
}
fn atomic(path: &Path, value: &impl Serialize) -> Result<()> {
    webjit_jit::ingest::atomic(path, &serde_json::to_string_pretty(value)?)
}
pub fn diagnostic() -> Value {
    let path = root().join("manifest.json");
    if !path.exists() {
        return json!({"last_backfill":null,"done":0,"failed":0,"skipped":0});
    }
    match Manifest::load(&path) {
        Ok(m) => json!({"last_backfill":m.finished_at,"started_at":m.started_at,
            "done":m.rows.values().filter(|r| r.status=="done").count(),
            "failed":m.rows.values().filter(|r| r.status=="failed" || r.status=="partial").count(),
            "skipped":m.rows.values().filter(|r| r.status=="skipped").count(),
            "functions":m.rows.values().map(|r|r.functions).sum::<usize>(),
            "sources":m.rows.values().map(|r|r.sources).sum::<usize>(),
            "page_types":m.rows.values().map(|r|r.page_types).sum::<usize>()}),
        Err(e) => json!({"error":format!("{e:#}")}),
    }
}
fn deny_list(options: &Options) -> Result<Vec<String>> {
    let mut entries = options.deny.clone();
    if let Some(path) = &options.deny_list {
        entries.extend(
            std::fs::read_to_string(path)
                .with_context(|| {
                    format!(
                        "Cannot read deny list {}; fix the path and retry",
                        path.display()
                    )
                })?
                .lines()
                .map(|s| s.split('#').next().unwrap_or("").trim().to_owned())
                .filter(|s| !s.is_empty()),
        );
    }
    entries
        .into_iter()
        .map(|s| {
            let s = s
                .trim()
                .trim_start_matches("*.")
                .trim_end_matches('.')
                .to_ascii_lowercase();
            ensure!(
                !s.is_empty()
                    && s.contains('.')
                    && s.bytes()
                        .all(|b| b.is_ascii_alphanumeric() || b == b'.' || b == b'-'),
                "Invalid denied domain {s:?}; use a hostname such as example.com"
            );
            Ok(s)
        })
        .collect()
}

pub async fn run(options: &Options, cdp: Option<&str>) -> Result<Value> {
    if let Some(Action::Worker { job }) = &options.action {
        let job: Job = serde_json::from_slice(&std::fs::read(job)?)?;
        let endpoint =
            cdp.context("Backfill worker requires --cdp; run webjit backfill instead")?;
        worker(&job, endpoint).await?;
        return Ok(json!({"text":""}));
    }
    let start = Instant::now();
    let deny = deny_list(options)?;
    let paths = if let Some(path) = &options.history_profile {
        vec![path.clone()]
    } else {
        let base = directories::BaseDirs::new()
            .context("Cannot find home directory; pass --profile PATH")?;
        history::profiles(
            base.home_dir(),
            base.config_dir(),
            cfg!(target_os = "macos"),
        )
    };
    ensure!(!paths.is_empty(), "No Chrome/Chromium/Brave/Edge History found; pass --profile PATH to a profile directory or History file");
    let sites = history::read(&paths, options.since, options.sites as usize, &deny, now())?;
    if matches!(options.action, Some(Action::Plan)) {
        let text = format!("SITE\tVISITS\tLAST VISIT (unix)\tROOT\tMOST VISITED PATH\n{}\n{} eligible sites; no visits made", sites.iter().map(|s|format!("{}\t{}\t{}\t{}\t{}",s.domain,s.visits,s.last_seen,s.root,s.path.as_deref().unwrap_or("-"))).collect::<Vec<_>>().join("\n"),sites.len());
        return Ok(json!({"text":text,"sites":sites}));
    }
    warm(sites, deny, options, cdp, &std::env::current_exe()?, start).await
}

async fn warm(
    sites: Vec<Site>,
    deny: Vec<String>,
    options: &Options,
    cdp: Option<&str>,
    executable: &Path,
    start: Instant,
) -> Result<Value> {
    webjit_jit::ingest::private_dir(&root())?;
    // Fail immediately if another invocation owns the manifest; do not burn the
    // budget waiting or allow two invocations to revisit the same history host.
    let lock = std::fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(root().join("run.lock"))?;
    ensure!(
        unsafe { libc::flock(lock.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) } == 0,
        "Another backfill is running; wait for it to finish and retry"
    );
    let manifest_path = root().join("manifest.json");
    let mut manifest = Manifest::load(&manifest_path)?;
    manifest.started_at = now();
    manifest.finished_at = None;
    let mut queue: VecDeque<_> = sites
        .iter()
        .filter(|s| manifest.pending(s))
        .cloned()
        .collect();
    manifest.save(&manifest_path)?;
    let end = start + options.budget;
    let mut tasks = tokio::task::JoinSet::new();
    let mut attempted = 0;
    let mut browser = None;
    let mut endpoint = String::new();
    if !queue.is_empty()
        && end.saturating_duration_since(Instant::now()) > Duration::from_millis(500)
    {
        let remaining = end.saturating_duration_since(Instant::now());
        // endpoint() reuses attached Chrome and never restarts an existing owned
        // browser. When launching a new owned browser, force headless via a helper.
        endpoint = tokio::time::timeout(remaining, crate::browser::backfill_endpoint(cdp))
            .await
            .context("Backfill budget expired starting Chrome; run again to resume")??;
        browser = Some(Arc::new(
            tokio::time::timeout(
                end.saturating_duration_since(Instant::now()),
                webjit_cdp::Browser::connect(&endpoint),
            )
            .await
            .context("Backfill budget expired connecting to Chrome; run again to resume")??,
        ));
    }
    loop {
        while tasks.len() < options.concurrency as usize && !queue.is_empty() {
            let remaining = end
                .saturating_duration_since(Instant::now())
                .saturating_sub(Duration::from_millis(250));
            if remaining < Duration::from_millis(200) || browser.is_none() {
                break;
            }
            let site = queue.pop_front().unwrap();
            let previous = manifest
                .rows
                .get(&site.domain)
                .cloned()
                .unwrap_or_else(|| Row {
                    site: site.domain.clone(),
                    ..Row::default()
                });
            let browser = browser.as_ref().unwrap().clone();
            let endpoint = endpoint.clone();
            let deny = deny.clone();
            let exe = executable.to_owned();
            let allowance = options.deadline.min(remaining);
            tasks.spawn(async move {
                visit(browser, &endpoint, site, deny, previous, &exe, allowance).await
            });
            attempted += 1;
        }
        if tasks.is_empty() {
            break;
        }
        let (domain, row) = tasks
            .join_next()
            .await
            .unwrap()
            .context("Backfill worker supervisor failed; rerun to resume")??;
        manifest.rows.insert(domain, row);
        manifest.save(&manifest_path)?;
    }
    for site in queue {
        let row = manifest
            .rows
            .entry(site.domain.clone())
            .or_insert_with(|| Row {
                site: site.domain,
                ..Row::default()
            });
        row.status = "skipped".into();
        row.errors = vec!["total budget exhausted before visit; rerun to continue".into()];
    }
    manifest.finished_at = Some(now());
    manifest.save(&manifest_path)?;
    let rows: Vec<_> = sites
        .iter()
        .filter_map(|s| manifest.rows.get(&s.domain))
        .collect();
    let mut text = String::from("SITE\tPLATFORM\tFUNCTIONS\tSOURCES\tPAGE TYPES\tSTATUS\n");
    for row in &rows {
        text.push_str(&format!(
            "{}\t{}\t{}\t{}\t{}\t{}\n",
            row.site,
            row.platform.as_deref().unwrap_or("-"),
            row.functions,
            row.sources,
            row.page_types,
            row.status
        ));
        for error in &row.errors {
            text.push_str(&format!("  {}: {}\n", row.site, error));
        }
    }
    text.push_str(&format!("{} sites warm; {} attempted, {} resumed; {} functions, {} source records, {} page types, {} transitions available in {:.2}s. Local atlas: {}",rows.iter().filter(|r|r.status=="done").count(),attempted,sites.len()-attempted-rows.iter().filter(|r|r.status=="skipped").count(),rows.iter().map(|r|r.functions).sum::<usize>(),rows.iter().map(|r|r.sources).sum::<usize>(),rows.iter().map(|r|r.page_types).sum::<usize>(),rows.iter().map(|r|r.transitions).sum::<usize>(), start.elapsed().as_secs_f64(),webjit_core::atlas_dir().display()));
    Ok(
        json!({"text":text,"rows":rows,"elapsed_ms":start.elapsed().as_millis(),"attempted":attempted}),
    )
}

// Keep the request guard connected until Chrome confirms destruction, including
// deadline cancellation: detaching Fetch first can release paused page requests.
async fn close_tab(browser: &webjit_cdp::Browser, target: &str) -> bool {
    matches!(
        tokio::time::timeout(Duration::from_millis(200), async {
            if browser.targets().await?.iter().any(|t| t.id == target) {
                browser.close_target(target).await?;
                while browser.targets().await?.iter().any(|t| t.id == target) {
                    tokio::time::sleep(Duration::from_millis(5)).await;
                }
            }
            Ok::<_, anyhow::Error>(())
        })
        .await,
        Ok(Ok(()))
    )
}

async fn visit(
    browser: Arc<webjit_cdp::Browser>,
    endpoint: &str,
    site: Site,
    deny: Vec<String>,
    previous: Row,
    executable: &Path,
    allowance: Duration,
) -> Result<(String, Row)> {
    let began = Instant::now();
    let mut cleanup = None;
    let mut row = previous.clone();
    row.status = "failed".into();
    row.errors.clear();
    // The supervisor, rather than the killable compiler process, owns the tab.
    let target = tokio::time::timeout(
        allowance.min(Duration::from_secs(2)),
        browser.new_target("about:blank", true),
    )
    .await;
    let target = match target {
        Ok(Ok(t)) => t,
        other => {
            row.errors.push(format!(
                "Cannot create background tab: {other:?}; check webjit doctor and retry"
            ));
            return Ok((site.domain, row));
        }
    };
    let result = async {
        let temp = tempfile::tempdir_in(root())?;
        let job = Job {
            site: site.clone(),
            deny,
            atlas: webjit_core::atlas_dir(),
            target: target.clone(),
            checkpoint: temp.path().join("result.json"),
            previous,
            seconds: allowance.as_secs_f64(),
        };
        let job_path = temp.path().join("job.json");
        atomic(&job_path, &job)?;
        let mut child = tokio::process::Command::new(executable)
            .args(["--cdp", endpoint, "backfill", "worker"])
            .arg(job_path)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .kill_on_drop(true)
            .spawn()
            .context("Cannot start backfill worker; rebuild webjit and retry")?;
        let status = tokio::time::timeout(
            allowance
                .saturating_sub(began.elapsed())
                .saturating_sub(Duration::from_millis(250)),
            child.wait(),
        )
        .await;
        let expired = status.is_err();
        if expired {
            cleanup = Some(close_tab(&browser, &target).await);
            child.kill().await?;
            child.wait().await?;
        }
        if job.checkpoint.is_file() {
            row = serde_json::from_slice(&std::fs::read(&job.checkpoint)?)?;
        }
        if expired {
            row.status = if row.completed_urls.is_empty() {
                "failed"
            } else {
                "partial"
            }
            .into();
            row.errors.push(format!(
                "{:.2}s site deadline exceeded during {}; completed pages retained, rerun to continue",
                allowance.as_secs_f64(), row.phase
            ));
        } else if !status.unwrap()?.success() && row.errors.is_empty() {
            row.errors
                .push("Worker exited before finishing; rerun webjit backfill to continue".into());
        }
        Ok::<_, anyhow::Error>(())
    }
    .await;
    // Bound cleanup even if Chrome becomes unresponsive. Only our target ID is used.
    let closed = match cleanup {
        Some(closed) => closed,
        None => close_tab(&browser, &target).await,
    };
    if !closed {
        row.errors.push(format!(
            "Could not confirm closing backfill tab {target}; inspect this tab in Chrome"
        ));
    }
    if let Err(e) = result {
        row.errors.push(format!("{e:#}"));
    }
    Ok((site.domain, row))
}

async fn worker(job: &Job, endpoint: &str) -> Result<()> {
    let mut row = job.previous.clone();
    row.status = "failed".into();
    row.errors.clear();
    atomic(&job.checkpoint, &row)?;
    let result = compile_site(job, endpoint, &mut row).await;
    match result {
        Ok(()) => row.status = "done".into(),
        Err(e) => {
            row.status = if row.completed_urls.is_empty() {
                "failed"
            } else {
                "partial"
            }
            .into();
            row.errors
                .push(format!("{e:#}; rerun backfill to continue"));
        }
    }
    atomic(&job.checkpoint, &row)
}

/// Fetch pauses every request before it is sent. Failure/lag stops this task and
/// leaves subsequent requests paused (fail closed). It never attaches other tabs.
async fn guard(
    page: webjit_cdp::Page,
    deny: Vec<String>,
    domain: String,
) -> Result<tokio::task::JoinHandle<Result<()>>> {
    let mut events = page.conn.subscribe();
    page.cmd("Page.setDownloadBehavior", json!({"behavior":"deny"}))
        .await?;
    page.cmd("Page.addScriptToEvaluateOnNewDocument", json!({"source":r#"
        for (const name of ['Worker', 'SharedWorker', 'WebSocket']) {
            Object.defineProperty(globalThis, name, {value: class {constructor() {throw new Error('webjit backfill: background transports disabled');}}, configurable: false});
        }
        Object.defineProperty(window, 'open', {value: () => null, configurable: false});
        "#})).await?;
    page.cmd(
        "Network.setBlockedURLs",
        json!({"urls":["ws://*", "wss://*"]}),
    )
    .await?;
    page.cmd("Network.setBypassServiceWorker", json!({"bypass":true}))
        .await?;
    page.cmd(
        "Fetch.enable",
        json!({"patterns":[{"urlPattern":"*","requestStage":"Request"}]}),
    )
    .await?;
    Ok(tokio::spawn(async move {
        loop {
            let event = events
                .recv()
                .await
                .context("Backfill request guard lost browser events")?;
            if event.session.as_deref() != Some(&page.session)
                || event.method != "Fetch.requestPaused"
            {
                continue;
            }
            let raw = event.params["request"]["url"].as_str().unwrap_or("");
            let allowed = event.params["request"]["method"] == "GET"
                && safe_url(raw, &deny).is_some_and(|u| {
                    event.params["resourceType"] != "Document"
                        || psl::domain_str(u.host_str().unwrap()) == Some(domain.as_str())
                });
            page.cmd(
                if allowed {
                    "Fetch.continueRequest"
                } else {
                    "Fetch.failRequest"
                },
                if allowed {
                    json!({"requestId":event.params["requestId"]})
                } else {
                    json!({"requestId":event.params["requestId"],"errorReason":"BlockedByClient"})
                },
            )
            .await?;
        }
    }))
}

async fn compile_site(job: &Job, endpoint: &str, row: &mut Row) -> Result<()> {
    let start = Instant::now();
    checkpoint(job, row, "connecting")?;
    let browser = webjit_cdp::Browser::connect(endpoint).await?;
    checkpoint(job, row, "attaching background tab")?;
    let surface = crate::surface::ChromeSurface::attach(&browser, &job.target, false).await?;
    surface
        .page
        .cmd("Page.setWebLifecycleState", json!({"state":"active"}))
        .await?;
    checkpoint(job, row, "installing GET guard")?;
    let guard = guard(
        surface.page.clone(),
        job.deny.clone(),
        job.site.domain.clone(),
    )
    .await?;
    let store = graph::Store::open(&job.atlas);
    let result = async {
        let mut before: Option<webjit_core::Tree> = None;
        let urls = std::iter::once(&job.site.root).chain(job.site.path.iter());
        for raw in urls {
            if row.completed_urls.contains(raw) {continue;}
            ensure!(safe_url(raw,&job.deny).is_some(),"URL rejected by backfill policy");
            checkpoint(job, row, "navigation")?;
            surface.navigate(raw).await?;
            checkpoint(job, row, "readiness")?;
            ensure!(surface.settle().await?,"page did not reach existing readiness; retry later");
            ensure!(!guard.is_finished(),"GET request guard lost browser events; retry later");
            checkpoint(job, row, "page tree")?;
            let tree = surface.tree().await?;
            let actual = safe_url(&tree.url,&job.deny).context("redirect reached a denied, private or auth URL")?;
            ensure!(psl::domain_str(actual.host_str().unwrap()) == Some(job.site.domain.as_str()),"redirect left planned site");
            ensure!(surface.document_status().await?.is_some_and(|s|(200..300).contains(&s)),"landing document did not return HTTP 2xx");
            ensure!(graph::blocked_page(&tree).is_none(),"page contains a challenge or access wall");
            ensure!(!tree.root.states.iter().any(|s|matches!(s.as_str(),"partial"|"pending_render")),"page tree is incomplete");
            checkpoint(job, row, "recording")?;
            surface.requests(None).await?;
            let mut records:Vec<_> = surface.page.conn.recording.lock().unwrap().rows.iter().filter(|r|r["session"] == surface.page.session && r["request"]["method"] == "GET").cloned().collect();
            let tags = surface.page.eval(r#"Array.from(document.querySelectorAll('meta[name="generator"],script[src]')).slice(0,128).map(e=>e.cloneNode(false).outerHTML).join('\n').slice(0,65536)"#).await?;
            records.push(json!({"origin":tree.url,"page_url":tree.url,"request":{"url":tree.url,"method":"GET"},"response":{"status":200,"mime":"text/html","body":tags}}));
            checkpoint(job, row, "fingerprint")?;
            webjit_jit::platform::observe_at(&job.atlas,&tree.url,&records).await?;
            checkpoint(job, row, "inline compiler")?;
            row.sdk_functions.extend(webjit_jit::inline_functions_at(&job.atlas,&records,&tree.url).into_iter().map(|f|f.id));
            row.platform = store.platform(&tree.url,&records)?;
            checkpoint(job, row, "source extraction")?;
            let mut collection = sources::collect(&surface.page,false,webjit_jit::schema::build).await;
            if let Some(platform) = &row.platform { for r in &mut collection.records { r.provenance.platform = platform.clone(); } }
            row.source_functions.extend(sources::ingest(&job.atlas,&tree.url,&collection.records,webjit_jit::schema::build)?.into_iter().map(|f|format!("{}:{}",f.page_url,f.name)));
            row.functions = row.sdk_functions.len() + row.source_functions.len();
            row.sources += collection.records.len();
            row.errors.extend(collection.diagnostics);
            checkpoint(job, row, "graph publication")?;
            let to = store.observe(&tree,row.platform.as_deref(),&records)?;
            if let Some(from_tree) = &before {
                if reqwest::Url::parse(&from_tree.url)?.origin() == actual.origin() {
                    let from = store.observe(from_tree,row.platform.as_deref(),&records)?;
                    if from.id != to.id {
                        store.transition(actual.host_str().unwrap(),row.platform.as_deref(),&from,&to,
                            graph::Action::from_report(&json!({"kind":"navigate"})).unwrap(),"backfill_get")?;
                    }
                }
            }
            before = Some(tree.clone());
            store.refresh(&records)?;
            let host = actual.host_str().unwrap();
            let graph = store.load(host)?;
            row.page_types = graph.pages.len();
            row.transitions = graph.edges.len();
            row.last_url = tree.url.clone();
            row.completed_urls.insert(raw.clone());
            row.completed_urls.insert(tree.url.clone());
            // These edges describe actual direct GET navigation, never clicks.
            row.status = "partial".into();
            atomic(&job.checkpoint,row)?;
        }
        checkpoint(job, row, "platform expansion")?;
        if !row.seeded {
            if let Some(platform) = &row.platform {
                let shared = store.load(platform)?;
                if shared.edges.iter().any(|edge| edge.evidence == "static_get") {row.seeded = true;} else {
                    let remaining = Duration::from_secs_f64(job.seconds).saturating_sub(start.elapsed()).saturating_sub(Duration::from_millis(350));
                    ensure!(remaining > Duration::from_millis(200),"no site budget left for platform expansion");
                    let lock_path = job.atlas.join(".platforms").join(format!("{platform}.backfill.lock"));
                    std::fs::create_dir_all(lock_path.parent().unwrap())?;
                    let lock = std::fs::OpenOptions::new().create(true).truncate(false).write(true).open(lock_path)?;
                    if unsafe {libc::flock(lock.as_raw_fd(),libc::LOCK_EX|libc::LOCK_NB)} == 0 {
                        let allow = |url:&str|safe_url(url,&job.deny).is_some();
                        let seed_url = if row.last_url.is_empty() { job.site.path.as_deref().unwrap_or(&job.site.root) } else { &row.last_url };
                        let seeded = graph::seed_with_policy(&job.atlas,platform,seed_url,8,remaining,allow).await?;
                        row.seeded = true;
                        row.errors.extend(seeded.errors);
                        let graph = store.load(platform)?;
                        row.page_types = row.page_types.max(graph.pages.len());
                        row.transitions = row.transitions.max(graph.edges.len());
                    } else {row.errors.push("platform expansion is running in another worker".into());}
                }
            }
        }
        // Seed can publish additional host and shared-platform endpoints. Count
        // the final catalog at the actual visited origin, including redirects.
        let url = if row.last_url.is_empty() { &job.site.root } else { &row.last_url };
        row.sdk_functions.extend(webjit_jit::inline_functions_at(&job.atlas,&[],url).into_iter().map(|f|f.id));
        row.functions = row.sdk_functions.len() + row.source_functions.len();
        Ok(())
    }.await;
    let closed = close_tab(&browser, &job.target).await;
    guard.abort();
    ensure!(
        closed,
        "Cannot confirm closing backfill tab {}; inspect this tab in Chrome",
        job.target
    );
    result
}
