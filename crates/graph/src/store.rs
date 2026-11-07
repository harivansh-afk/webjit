use crate::*;
use anyhow::{ensure, Context, Result};
use fs2::FileExt;
use serde::de::DeserializeOwned;
use serde_json::Value;
use std::{
    fs::{self, OpenOptions},
    io::{Read, Write},
    os::unix::fs::OpenOptionsExt,
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
};
use url::Url;

pub const MAX_PAGES: usize = 256;
pub const MAX_EDGES: usize = 1024;
const MAX_BYTES: u64 = 4 * 1024 * 1024;
#[derive(Clone)]
pub struct Store {
    pub(crate) atlas: PathBuf,
    pending: std::sync::Arc<std::sync::Mutex<BTreeMap<String, Vec<Action>>>>,
}
impl Store {
    pub fn open(atlas: impl AsRef<Path>) -> Self {
        Self {
            atlas: atlas.as_ref().to_owned(),
            pending: Default::default(),
        }
    }
    pub fn platform(&self, raw: &str, records: &[Value]) -> Result<Option<String>> {
        let u = Url::parse(raw)?;
        let origin = u.origin().ascii_serialization();
        let identity = webjit_jit::platform::fingerprint(records, &origin);
        if identity["conflicted"] == true {
            return Ok(None);
        }
        if let Some(id) = identity["id"].as_str() {
            return Ok(Some(id.into()));
        }
        let identities: Value = read(&self.atlas.join(host(&u)?).join("platform.json"))?;
        Ok(identities[&origin]["id"]
            .as_str()
            .filter(|_| identities[&origin]["conflicted"] != true)
            .map(str::to_owned))
    }
    pub fn load(&self, scope: &str) -> Result<Graph> {
        let graph: Graph = read(&self.file(scope)?)?;
        ensure!(
            graph.version == 1,
            "unsupported graph version in {}; upgrade webjit or export and remove this file to rebuild observations", self.file(scope)?.display()
        );
        Ok(graph)
    }

    /// Complete deferred joins after the JIT compiler has published endpoints.
    /// Untagged historical records join only when the path template has one type.
    pub fn refresh(&self, records: &[Value]) -> Result<()> {
        let urls: std::collections::BTreeSet<_> = records
            .iter()
            .filter_map(|r| r["page_url"].as_str())
            .collect();
        for raw in urls {
            let Ok(u) = Url::parse(raw) else {
                continue;
            };
            if !matches!(u.scheme(), "http" | "https") {
                continue;
            }
            let platform = self.platform(raw, records)?;
            let local = self.load(host(&u)?)?;
            let template = url_template(raw, platform.as_deref());
            let tagged: std::collections::BTreeSet<_> = records
                .iter()
                .filter(|r| r["page_url"] == raw)
                .filter_map(|r| r["graph_page_type"].as_str())
                .collect();
            let matching: Vec<_> = local
                .pages
                .iter()
                .filter(|(_, p)| p.page_type.url_template == template)
                .map(|(id, _)| id)
                .collect();
            let ids: Vec<_> = if tagged.is_empty() && matching.len() == 1 {
                matching
            } else {
                matching
                    .into_iter()
                    .filter(|id| tagged.contains(id.as_str()))
                    .collect()
            };
            if ids.is_empty() {
                continue;
            }
            let calls = self.calls(raw, platform.as_deref(), records)?;
            for file in self.files(host(&u)?, platform.as_deref())? {
                update(&self.atlas, &file, |g| {
                    for id in &ids {
                        if let Some(p) = g.pages.get_mut(*id) {
                            p.calls.extend(calls.clone());
                            p.calls.sort();
                            p.calls.dedup();
                            p.calls.truncate(32);
                        }
                    }
                    Ok(())
                })?;
            }
        }
        Ok(())
    }
    fn file(&self, scope: &str) -> Result<PathBuf> {
        ensure!(
            !scope.is_empty()
                && scope.len() <= 253
                && scope
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_' | ':'))
                && !scope.starts_with('.'),
            "invalid graph scope; use a platform id or host name"
        );
        let shared = self.atlas.join(".platforms").join(scope).join("graph.json");
        Ok(if shared.exists() {
            shared
        } else {
            self.atlas.join(scope).join("graph.json")
        })
    }
    pub fn observe(
        &self,
        tree: &webjit_core::Tree,
        platform: Option<&str>,
        records: &[Value],
    ) -> Result<PageType> {
        ensure!(
            blocked_page(tree).is_none()
                && !tree
                    .root
                    .states
                    .iter()
                    .any(|s| matches!(s.as_str(), "partial" | "pending_render")),
            "graph observation is blocked or incomplete; load a complete public page"
        );
        let u = Url::parse(&tree.url)?;
        let h = host(&u)?;
        let p = page_type(tree, platform);
        let calls = self.calls(&tree.url, platform, records)?;
        for file in self.files(h, platform)? {
            update(&self.atlas, &file, |g| {
                g.platform = platform.map(str::to_owned);
                let entry = g.pages.entry(p.id.clone()).or_insert(Page {
                    page_type: p.clone(),
                    calls: Vec::new(),
                    count: 0,
                    last_seen: 0,
                });
                entry.count = entry.count.saturating_add(1);
                entry.last_seen = now();
                entry.calls.extend(calls.clone());
                entry.calls.sort();
                entry.calls.dedup();
                entry.calls.truncate(32);
                entry.page_type.fields.extend(p.fields.clone());
                entry.page_type.fields.sort();
                entry.page_type.fields.dedup();
                entry.page_type.fields.truncate(64);
                Ok(())
            })?;
        }
        Ok(p)
    }
    fn files(&self, h: &str, platform: Option<&str>) -> Result<Vec<PathBuf>> {
        self.file(h)?; // validate path components before using them
        let mut files = vec![self.atlas.join(h).join("graph.json")];
        if let Some(p) = platform {
            self.file(p)?;
            files.push(self.atlas.join(".platforms").join(p).join("graph.json"));
        }
        Ok(files)
    }
    pub fn transition(
        &self,
        host: &str,
        platform: Option<&str>,
        from: &PageType,
        to: &PageType,
        action: Action,
        evidence: &str,
    ) -> Result<()> {
        for file in self.files(host, platform)? {
            update(&self.atlas, &file, |g| {
                // A bounded observation may already have evicted the source.
                if !g.pages.contains_key(&from.id) || !g.pages.contains_key(&to.id) {
                    return Ok(());
                }
                if let Some(edge) = g.edges.iter_mut().find(|e| {
                    e.from == from.id
                        && e.to == to.id
                        && e.action == action
                        && e.evidence == evidence
                }) {
                    edge.count = edge.count.saturating_add(1);
                    edge.last_seen = now();
                } else {
                    g.edges.push(Transition {
                        from: from.id.clone(),
                        to: to.id.clone(),
                        action: action.clone(),
                        url_template: to.url_template.clone(),
                        count: 1,
                        last_seen: now(),
                        evidence: evidence.into(),
                    });
                }
                Ok(())
            })?;
        }
        Ok(())
    }
    /// Ingest the actual settled executor report, even when the containing program
    /// later deopts. Failed/no-effect reports and cross-origin landings add no edge.
    pub fn record_report(
        &self,
        before: &webjit_core::Tree,
        report: &Value,
        after: &webjit_core::Tree,
        records: &[Value],
    ) -> Result<()> {
        if report["outcome"] != "effect" {
            return Ok(());
        }
        let Some(mut action) = Action::from_report(report) else {
            return Ok(());
        };
        let platform = self.platform(&after.url, records)?;
        let to = self.observe(after, platform.as_deref(), records)?;
        let (a, b) = (Url::parse(&before.url)?, Url::parse(&after.url)?);
        if a.origin() != b.origin() || !matches!(a.scheme(), "http" | "https") {
            return Ok(());
        }
        let from = self.observe(before, platform.as_deref(), records)?;
        if from.id != to.id
            || report["effect"]["url_changed"] == true
            || report["effect"]["navigation_started"] == true
        {
            action.setup = self
                .pending
                .lock()
                .unwrap()
                .remove(&before.url)
                .unwrap_or_default();
            self.transition(host(&a)?, platform.as_deref(), &from, &to, action, "effect")?;
        } else if matches!(action.kind.as_str(), "fill" | "select") {
            let mut pending = self.pending.lock().unwrap();
            if pending.len() >= 64 {
                pending.clear();
            }
            let steps = pending.entry(before.url.clone()).or_default();
            if steps.len() < 8 {
                steps.push(action);
            }
        }
        Ok(())
    }
    fn calls(&self, raw: &str, platform: Option<&str>, records: &[Value]) -> Result<Vec<DataCall>> {
        let u = Url::parse(raw)?;
        let mut files = vec![self.atlas.join(host(&u)?).join("endpoints.json")];
        if let Some(p) = platform {
            self.file(p)?;
            files.push(self.atlas.join(".platforms").join(p).join("endpoints.json"));
        }
        let mut out = Vec::new();
        for file in files {
            let endpoints: Value = read(&file)?;
            for e in endpoints.as_array().into_iter().flatten() {
                let Some(template) = e["template"].as_str() else {
                    continue;
                };
                let pattern = webjit_jit::ingest::route_pattern(template);
                let matched = records.iter().any(|r| {
                    if r["page_url"].as_str().map(|s| s.split('#').next())
                        != Some(raw.split('#').next())
                    {
                        return false;
                    }
                    let Ok(request) = Url::parse(r["request"]["url"].as_str().unwrap_or("")) else {
                        return false;
                    };
                    let query: std::collections::BTreeSet<_> =
                        request.query_pairs().map(|(k, _)| k.into_owned()).collect();
                    let params: std::collections::BTreeSet<_> = e["params"]
                        .as_array()
                        .into_iter()
                        .flatten()
                        .filter(|p| p["location"] == "query")
                        .filter_map(|p| p["name"].as_str().map(str::to_owned))
                        .collect();
                    r["request"]["method"] == e["method"]
                        && (e["origin"]
                            .as_str()
                            .map(|s| s == request.origin().ascii_serialization())
                            .unwrap_or_else(|| request.origin() == u.origin()))
                        && pattern.is_match(request.path())
                        && query == params
                        && e["params"]
                            .as_array()
                            .into_iter()
                            .flatten()
                            .filter(|p| {
                                matches!(
                                    p["name"].as_str(),
                                    Some(
                                        "action"
                                            | "list"
                                            | "prop"
                                            | "meta"
                                            | "format"
                                            | "formatversion"
                                            | "rest_route"
                                    )
                                )
                            })
                            .all(|p| {
                                p["example"].is_null()
                                    || request.query_pairs().any(|(k, v)| {
                                        Some(k.as_ref()) == p["name"].as_str()
                                            && Some(v.as_ref()) == p["example"].as_str()
                                    })
                            })
                        && (200..300).contains(&r["response"]["status"].as_u64().unwrap_or(0))
                        && r["response"]["body_truncated"] != true
                });
                if matched {
                    out.push(DataCall {
                        function: clip(e["function"].as_str().unwrap_or("")),
                        method: clip(e["method"].as_str().unwrap_or("GET")),
                        template: clip(template),
                        fields: e["row_fields"]
                            .as_array()
                            .into_iter()
                            .flatten()
                            .filter_map(|f| f["name"].as_str().map(clip))
                            .take(64)
                            .collect(),
                        source: None,
                    });
                }
            }
        }
        for f in sources::snapshots(&self.atlas, raw)?
            .iter()
            .filter(|f| !f.discovery_only)
        {
            out.push(DataCall {
                function: clip(&f.name),
                method: "snapshot".into(),
                template: page::url_template(raw, platform),
                fields: f
                    .row_fields
                    .iter()
                    .map(|f| clip(&f.name))
                    .take(64)
                    .collect(),
                source: Some(f.provenance.source),
            });
        }
        out.sort();
        out.dedup();
        out.truncate(32);
        Ok(out)
    }
}
fn clip(s: &str) -> String {
    s.chars().filter(|c| !c.is_control()).take(256).collect()
}
fn host(u: &Url) -> Result<&str> {
    ensure!(
        matches!(u.scheme(), "http" | "https") && u.username().is_empty() && u.password().is_none(),
        "graph needs an HTTP(S) URL without credentials; navigate to a public page"
    );
    u.host_str()
        .context("graph URL has no host; use an HTTP(S) URL")
}
pub(crate) fn read<T: DeserializeOwned + Default>(path: &Path) -> Result<T> {
    let file = match fs::File::open(path) {
        Ok(f) => f,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(T::default()),
        Err(e) => {
            return Err(e).with_context(|| {
                format!("cannot read {}; check atlas permissions", path.display())
            })
        }
    };
    // Endpoint/source catalogs have their own larger limits. Reads still stay bounded.
    let mut bytes = Vec::new();
    let limit = if path.file_name().is_some_and(|n| n == "graph.json") {
        MAX_BYTES
    } else {
        32 * MAX_BYTES
    };
    file.take(limit + 1).read_to_end(&mut bytes)?;
    ensure!(
        bytes.len() as u64 <= limit,
        "atlas file too large; prune {}",
        path.display()
    );
    serde_json::from_slice(&bytes).with_context(|| {
        format!(
            "invalid atlas file {}; restore or remove it",
            path.display()
        )
    })
}
fn update(atlas: &Path, file: &Path, change: impl FnOnce(&mut Graph) -> Result<()>) -> Result<()> {
    let parent = file.parent().unwrap();
    fs::create_dir_all(atlas)?;
    // Global GC -> one graph lock at a time; never source/compiler locks.
    let _gc = graph_lock(&atlas.join(".graph-gc.lock"))?;
    gc(atlas, file)?;
    fs::create_dir_all(parent)?;
    let _lock = graph_lock(&file.with_extension("lock"))?;
    let mut graph: Graph = read(file)?;
    ensure!(
        graph.version == 1,
        "unsupported graph version; upgrade webjit or export and remove {} to rebuild observations",
        file.display()
    );
    change(&mut graph)?;
    while graph.pages.len() > MAX_PAGES {
        let id = graph
            .pages
            .iter()
            .min_by_key(|(id, p)| (p.last_seen, p.count, *id))
            .map(|(id, _)| id.clone())
            .unwrap();
        graph.pages.remove(&id);
    }
    graph
        .edges
        .retain(|e| graph.pages.contains_key(&e.from) && graph.pages.contains_key(&e.to));
    graph.edges.sort_by(|a, b| {
        b.last_seen
            .cmp(&a.last_seen)
            .then(b.count.cmp(&a.count))
            .then(a.from.cmp(&b.from))
            .then(a.to.cmp(&b.to))
            .then(a.action.cmp(&b.action))
    });
    graph.edges.truncate(MAX_EDGES);
    let bytes = loop {
        let bytes = serde_json::to_vec(&graph)?;
        if bytes.len() as u64 <= MAX_BYTES {
            break bytes;
        }
        if graph.edges.pop().is_none() {
            let Some(id) = graph
                .pages
                .iter()
                .min_by_key(|(id, p)| (p.last_seen, p.count, *id))
                .map(|(id, _)| id.clone())
            else {
                anyhow::bail!("graph metadata exceeds limit; remove {}", file.display())
            };
            graph.pages.remove(&id);
            graph
                .edges
                .retain(|e| graph.pages.contains_key(&e.from) && graph.pages.contains_key(&e.to));
        }
    };
    static SEQ: AtomicU64 = AtomicU64::new(0);
    let tmp = file.with_extension(format!(
        "{}-{}.tmp",
        std::process::id(),
        SEQ.fetch_add(1, Ordering::Relaxed)
    ));
    let result = (|| -> Result<()> {
        let mut f = OpenOptions::new()
            .create_new(true)
            .write(true)
            .mode(0o600)
            .open(&tmp)?;
        f.write_all(&bytes)?;
        f.sync_all()?;
        fs::rename(&tmp, file)?;
        fs::File::open(parent)?.sync_all()?;
        Ok(())
    })();
    if result.is_err() {
        let _ = fs::remove_file(tmp);
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn caps_evict_dangling_edges_private_atomic_files_and_concurrent_counts() {
        use std::os::unix::fs::PermissionsExt;
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../.local/graph-store-tests")
            .join(std::process::id().to_string());
        let _ = fs::remove_dir_all(&root);
        let file = root.join("host/graph.json");
        let tree = crate::tree_from_html("https://host/", "<title>Home</title><main></main>");
        let p = crate::page_type(&tree, None);
        update(&root, &file, |g| {
            for i in 0..300 {
                let mut p = p.clone();
                p.id = format!("id{i:04}");
                g.pages.insert(
                    p.id.clone(),
                    Page {
                        page_type: p,
                        calls: Vec::new(),
                        count: 1,
                        last_seen: i,
                    },
                );
            }
            let action = Action::from_report(
                &serde_json::json!({"kind":"click","graph_target":{"role":"link"}}),
            )
            .unwrap();
            for i in 0..1500 {
                g.edges.push(Transition {
                    from: format!("id{:04}", i % 300),
                    to: format!("id{:04}", (i + 1) % 300),
                    action: action.clone(),
                    url_template: "/".into(),
                    count: 1,
                    last_seen: i,
                    evidence: "effect".into(),
                });
            }
            Ok(())
        })
        .unwrap();
        let g: Graph = read(&file).unwrap();
        assert_eq!(g.pages.len(), MAX_PAGES);
        assert_eq!(g.edges.len(), MAX_EDGES);
        assert!(g
            .edges
            .iter()
            .all(|e| g.pages.contains_key(&e.from) && g.pages.contains_key(&e.to)));
        assert!(fs::metadata(&file).unwrap().len() <= MAX_BYTES);
        assert_eq!(
            fs::metadata(&file).unwrap().permissions().mode() & 0o777,
            0o600
        );
        let store = Store::open(&root);
        let mut workers = Vec::new();
        for _ in 0..8 {
            let store = store.clone();
            let tree = tree.clone();
            workers.push(std::thread::spawn(move || {
                for _ in 0..4 {
                    loop {
                        match store.observe(&tree, None, &[]) {
                            Ok(_) => break,
                            Err(e) if format!("{e:#}").contains("busy") => std::thread::yield_now(),
                            Err(e) => panic!("{e:#}"),
                        }
                    }
                }
            }));
        }
        for worker in workers {
            worker.join().unwrap();
        }
        assert_eq!(store.load("host").unwrap().pages[&p.id].count, 32);
        assert!(!fs::read_dir(file.parent().unwrap()).unwrap().any(|e| e
            .unwrap()
            .path()
            .extension()
            .is_some_and(|e| e == "tmp")));
        fs::remove_dir_all(root).unwrap();
    }
}

fn graph_lock(path: &Path) -> Result<fs::File> {
    let lock = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .mode(0o600)
        .open(path)
        .with_context(|| {
            format!(
                "cannot open graph lock {}; check atlas permissions",
                path.display()
            )
        })?;
    lock.try_lock_exclusive().with_context(|| {
        format!(
            "graph lock {} is busy or unavailable; retry after the current observation finishes",
            path.display()
        )
    })?;
    Ok(lock)
}

const MAX_HOST_GRAPHS: usize = 128;
const MAX_PLATFORM_GRAPHS: usize = 64;
const MAX_GLOBAL_BYTES: u64 = 128 * 1024 * 1024;
const RETENTION_SECONDS: u64 = 180 * 86400;
/// Evict graph files only: host/platform directories may contain compiler-owned data.
/// Stable lock inodes remain in place, including for evicted scopes.
fn gc(atlas: &Path, keep: &Path) -> Result<()> {
    let mut files = Vec::new();
    for (root, shared) in [(atlas.to_owned(), false), (atlas.join(".platforms"), true)] {
        let entries = match fs::read_dir(root) {
            Ok(entries) => entries,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => continue,
            Err(e) => {
                return Err(e).context("cannot scan graph retention; check atlas permissions")
            }
        };
        for entry in entries {
            let entry = entry?;
            if !entry.file_type()?.is_dir() || (entry.file_name() == ".platforms" && !shared) {
                continue;
            }
            let path = entry.path().join("graph.json");
            if path == keep {
                continue;
            }
            let meta = match fs::symlink_metadata(&path) {
                Ok(meta) => meta,
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => continue,
                Err(e) => {
                    return Err(e).with_context(|| {
                        format!("cannot inspect {}; check atlas permissions", path.display())
                    })
                }
            };
            if !meta.is_file() {
                continue;
            }
            let time = meta
                .modified()?
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_secs();
            files.push((time, path, meta.len(), shared));
        }
    }
    files.sort();
    let mut hosts = files.iter().filter(|f| !f.3).count();
    let mut platforms = files.len() - hosts;
    let mut bytes: u64 = files.iter().map(|f| f.2).sum();
    let keep_shared = keep
        .parent()
        .and_then(|p| p.parent())
        .is_some_and(|p| p == atlas.join(".platforms"));
    let host_cap = MAX_HOST_GRAPHS - usize::from(!keep_shared);
    let platform_cap = MAX_PLATFORM_GRAPHS - usize::from(keep_shared);
    for (time, path, size, shared) in files {
        let over_count = if shared {
            platforms > platform_cap
        } else {
            hosts > host_cap
        };
        if !over_count
            && bytes + MAX_BYTES <= MAX_GLOBAL_BYTES
            && now().saturating_sub(time) <= RETENTION_SECONDS
        {
            continue;
        }
        let Ok(_lock) = graph_lock(&path.with_extension("lock")) else {
            continue;
        };
        fs::remove_file(&path)
            .with_context(|| format!("cannot evict {}; check atlas permissions", path.display()))?;
        bytes -= size;
        if shared {
            platforms -= 1;
        } else {
            hosts -= 1;
        }
    }
    ensure!(
        hosts <= host_cap && platforms <= platform_cap && bytes + MAX_BYTES <= MAX_GLOBAL_BYTES,
        "graph retention is full of active catalogs; retry after their observations finish"
    );
    Ok(())
}

#[cfg(test)]
mod retention_tests {
    use super::*;
    struct Temp(PathBuf);
    impl Temp {
        fn new(label: &str) -> Self {
            let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("../../.local/graph-retention-tests")
                .join(format!("{}-{label}", std::process::id()));
            fs::create_dir_all(&path).unwrap();
            Self(path)
        }
    }
    impl Drop for Temp {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }
    #[test]
    fn future_version_load_and_update_fail_without_overwriting() {
        let temp = Temp::new("version");
        let path = temp.0.join("test.example/graph.json");
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        let graph = Graph {
            version: 2,
            ..Graph::default()
        };
        let bytes = serde_json::to_vec(&graph).unwrap();
        fs::write(&path, &bytes).unwrap();
        let err = Store::open(&temp.0).load("test.example").unwrap_err();
        assert!(err.to_string().contains(&path.display().to_string()));
        assert!(err.to_string().contains("export"));
        assert!(update(&temp.0, &path, |_| Ok(())).is_err());
        assert_eq!(fs::read(&path).unwrap(), bytes);
    }
    #[test]
    fn global_gc_bounds_hosts_platforms_and_preserves_locked_shared_data() {
        let temp = Temp::new("gc");
        for (root, cap) in [
            (temp.0.clone(), MAX_HOST_GRAPHS),
            (temp.0.join(".platforms"), MAX_PLATFORM_GRAPHS),
        ] {
            for i in 0..cap + 1 {
                let dir = root.join(format!("scope{i:03}"));
                fs::create_dir_all(&dir).unwrap();
                fs::write(
                    dir.join("graph.json"),
                    serde_json::to_vec(&Graph::default()).unwrap(),
                )
                .unwrap();
                fs::write(dir.join("endpoints.json"), "keep").unwrap();
            }
        }
        let active = temp.0.join(".platforms/scope000/graph.json");
        let guard = graph_lock(&active.with_extension("lock")).unwrap();
        let new = temp.0.join("new.example/graph.json");
        update(&temp.0, &new, |_| Ok(())).unwrap();
        assert!(active.exists());
        assert!(active.with_extension("lock").exists());
        for (root, cap) in [
            (temp.0.clone(), MAX_HOST_GRAPHS),
            (temp.0.join(".platforms"), MAX_PLATFORM_GRAPHS),
        ] {
            assert_eq!(
                fs::read_dir(&root)
                    .unwrap()
                    .flatten()
                    .filter(|e| e.path().join("graph.json").exists())
                    .count(),
                cap
            );
            assert_eq!(
                fs::read_to_string(root.join("scope001/endpoints.json")).unwrap(),
                "keep"
            );
        }
        drop(guard);
    }
    #[test]
    fn graph_gc_applies_byte_and_age_budgets_before_publication() {
        let temp = Temp::new("gc-bytes");
        for i in 0..35 {
            let path = temp.0.join(format!("host{i:03}.test/graph.json"));
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::File::create(path).unwrap().set_len(MAX_BYTES).unwrap();
        }
        let expired = temp.0.join(".platforms/expired/graph.json");
        fs::create_dir_all(expired.parent().unwrap()).unwrap();
        fs::File::create(&expired)
            .unwrap()
            .set_times(fs::FileTimes::new().set_modified(std::time::UNIX_EPOCH))
            .unwrap();
        update(&temp.0, &temp.0.join("new.test/graph.json"), |_| Ok(())).unwrap();
        assert!(!expired.exists());
        let bytes: u64 = fs::read_dir(&temp.0)
            .unwrap()
            .flatten()
            .filter_map(|e| fs::metadata(e.path().join("graph.json")).ok())
            .map(|m| m.len())
            .sum();
        assert!(bytes <= MAX_GLOBAL_BYTES);
    }

    #[test]
    fn graph_lock_contention_returns_without_waiter_and_retries_work() {
        let temp = Temp::new("locks");
        let path = temp.0.join("test.example/graph.json");
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        let guard = graph_lock(&path.with_extension("lock")).unwrap();
        let start = std::time::Instant::now();
        let err = update(&temp.0, &path, |_| Ok(())).unwrap_err();
        assert!(err.to_string().contains("retry"));
        assert!(start.elapsed() < std::time::Duration::from_secs(1));
        drop(guard);
        update(&temp.0, &path, |_| Ok(())).unwrap();
        assert!(path.exists());
    }
}
