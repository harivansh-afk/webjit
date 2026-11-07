//! Registry storage policy. Mutations take root then stable site locks; lock files stay put.
use super::*;
use std::fs::{File, OpenOptions};
use std::os::unix::fs::{MetadataExt, OpenOptionsExt, PermissionsExt};
use std::path::Path;
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use webjit_core::storage::{create_private_dir, read_json_bounded, write_private_atomic};

pub const MAX_ENTRY_BYTES: u64 = 256 * 1024;
const MAX_SCAN_FILES: usize = 8192;
const MAX_SCAN_BYTES: u64 = 32 * 1024 * 1024;
const MAX_SITES: usize = 256;

/// Retention includes quarantine bytes. Lock files and directory metadata are excluded.
#[derive(Clone, Copy, Debug)]
pub struct Limits {
    pub site_entries: usize,
    pub site_bytes: u64,
    pub global_entries: usize,
    pub global_bytes: u64,
    pub max_age: Duration,
    pub quarantine_entries: usize,
    pub quarantine_bytes: u64,
    pub quarantine_age: Duration,
}
impl Default for Limits {
    fn default() -> Self {
        Self {
            site_entries: 64,
            site_bytes: 4 * 1024 * 1024,
            global_entries: 256,
            global_bytes: 16 * 1024 * 1024,
            max_age: Duration::from_secs(90 * 86400),
            quarantine_entries: 8,
            quarantine_bytes: 1024 * 1024,
            quarantine_age: Duration::from_secs(7 * 86400),
        }
    }
}
#[derive(Clone, Debug, Serialize)]
pub struct Diagnostic {
    pub path: PathBuf,
    pub message: String,
}
#[derive(Clone, Debug, Default, Serialize)]
pub struct Status {
    pub current: usize,
    pub stale: usize,
    pub corrupt: usize,
    pub future: usize,
    pub diagnostics: Vec<Diagnostic>,
}
#[derive(Clone, Debug, Default, Serialize)]
pub struct GcReport {
    pub removed: usize,
    pub quarantined: usize,
}

#[derive(Clone)]
pub(crate) struct Entry {
    pub path: PathBuf,
    pub cap: Capability,
    pub template: Option<Regex>,
}
pub(crate) struct Snapshot {
    pub entries: Vec<Entry>,
    pub by_id: BTreeMap<String, Vec<usize>>,
    pub status: Status,
}
#[derive(Clone, PartialEq, Eq)]
struct Stamp(PathBuf, u64, i64, i64, i64, i64, u64, u32);
fn stamp_for(path: &Path, meta: &std::fs::Metadata) -> Stamp {
    Stamp(
        path.to_path_buf(),
        meta.len(),
        meta.mtime(),
        meta.mtime_nsec(),
        meta.ctime(),
        meta.ctime_nsec(),
        meta.ino(),
        meta.mode(),
    )
}
struct Cached {
    stamps: Vec<Stamp>,
    snapshot: Arc<Snapshot>,
}
static CACHE: OnceLock<Mutex<BTreeMap<PathBuf, Cached>>> = OnceLock::new();

pub(crate) fn site_component(site: &str) -> Result<String> {
    if let Some(hex) = site.strip_prefix("ipv6_") {
        anyhow::ensure!(
            hex.len() == 32
                && hex
                    .bytes()
                    .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase()),
            "unsafe IPv6 registry key; use core::url::site_key"
        );
        return Ok(site.to_owned());
    }
    anyhow::ensure!(
        !site.contains(['/', '\\', '@', ':']) && site != "." && site != "..",
        "unsafe registry site {site:?}; use a canonical host key"
    );
    let key = webjit_core::url::site_key(&format!("https://{site}"))?;
    anyhow::ensure!(
        key == site,
        "noncanonical registry site {site:?}; use {key}"
    );
    Ok(key)
}

pub(crate) struct Lock(File);
impl Drop for Lock {
    fn drop(&mut self) {
        unsafe {
            libc::flock(std::os::fd::AsRawFd::as_raw_fd(&self.0), libc::LOCK_UN);
        }
    }
}
pub(crate) fn lock(path: &Path) -> Result<Lock> {
    use std::os::fd::AsRawFd;
    let file = OpenOptions::new()
        .create(true)
        .truncate(false)
        .read(true)
        .write(true)
        .mode(0o600)
        .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
        .open(path)
        .with_context(|| format!("open lock {}; fix permissions and retry", path.display()))?;
    anyhow::ensure!(
        file.metadata()?.is_file(),
        "lock {} is not a regular file; move it aside and retry",
        path.display()
    );
    file.set_permissions(std::fs::Permissions::from_mode(0o600))?;
    let start = std::time::Instant::now();
    loop {
        if unsafe { libc::flock(file.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) } == 0 {
            return Ok(Lock(file));
        }
        let err = std::io::Error::last_os_error();
        anyhow::ensure!(
            err.kind() == std::io::ErrorKind::WouldBlock,
            "cannot lock {}: {err}; inspect storage and retry",
            path.display()
        );
        anyhow::ensure!(
            start.elapsed() < Duration::from_secs(5),
            "registry lock {} is busy; wait for the other registry operation and retry",
            path.display()
        );
        std::thread::sleep(Duration::from_millis(10));
    }
}

impl Registry {
    pub(crate) fn mutation_lock(&self) -> Result<Lock> {
        create_private_dir(&self.root)?;
        lock(&self.root.join(".registry.lock"))
    }
    pub(crate) fn prepare_site(&self, site: &str) -> Result<PathBuf> {
        let path = self.root.join(site_component(site)?);
        if !path.try_exists()? {
            anyhow::ensure!(self.site_dirs(None)?.len() < MAX_SITES, "registry has {MAX_SITES} site directories; clear an existing site or choose a new registry root");
        }
        create_private_dir(&path)?;
        Ok(path)
    }
    fn site_dirs(&self, site: Option<&str>) -> Result<Vec<PathBuf>> {
        if let Some(site) = site {
            return Ok(vec![self.root.join(site_component(site)?)]);
        }
        let entries = match std::fs::read_dir(&self.root) {
            Ok(entries) => entries,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(e) => {
                return Err(e).with_context(|| {
                    format!("list {}; fix permissions and retry", self.root.display())
                })
            }
        };
        let mut dirs = Vec::new();
        for entry in entries {
            let entry = entry?;
            if entry.file_type()?.is_dir() && entry.file_name() != ".quarantine" {
                anyhow::ensure!(dirs.len() < MAX_SITES, "registry exceeds {MAX_SITES} site directories; move excess directories aside and retry");
                site_component(&entry.file_name().to_string_lossy())?;
                dirs.push(entry.path());
            } else if entry.file_type()?.is_symlink() {
                anyhow::bail!(
                    "registry path {} is a symlink; move it aside and retry",
                    entry.path().display()
                );
            }
        }
        dirs.sort();
        Ok(dirs)
    }
    pub(crate) fn snapshot(&self, site: Option<&str>) -> Result<Arc<Snapshot>> {
        self.snapshot_with_cache(site, CACHE.get_or_init(|| Mutex::new(BTreeMap::new())))
    }
    fn snapshot_with_cache(
        &self,
        site: Option<&str>,
        cache: &Mutex<BTreeMap<PathBuf, Cached>>,
    ) -> Result<Arc<Snapshot>> {
        // Inspect/repair only owned registry directories; never create on a missing read.
        if self.root.try_exists()? {
            create_private_dir(&self.root)?;
        }
        let mut stamps = Vec::new();
        let mut total = 0u64;
        for dir in self.site_dirs(site)? {
            if !dir.try_exists()? {
                continue;
            }
            create_private_dir(&dir)?;
            for entry in std::fs::read_dir(&dir)? {
                let entry = entry?;
                let path = entry.path();
                if path.extension().is_some_and(|e| e == "json") {
                    anyhow::ensure!(stamps.len() < MAX_SCAN_FILES, "registry scan exceeds {MAX_SCAN_FILES} files; prune or move excess entries aside");
                    let meta = std::fs::symlink_metadata(&path)?;
                    // Metadata only: oversized files are diagnosed without reading their bytes.
                    total = total.saturating_add(meta.len().min(MAX_ENTRY_BYTES));
                    anyhow::ensure!(total <= MAX_SCAN_BYTES, "registry scan exceeds {MAX_SCAN_BYTES} bytes; prune or move excess entries aside");
                    stamps.push(Stamp(
                        path,
                        meta.len(),
                        meta.mtime(),
                        meta.mtime_nsec(),
                        meta.ctime(),
                        meta.ctime_nsec(),
                        meta.ino(),
                        meta.mode(),
                    ));
                }
            }
        }
        stamps.sort_by(|a, b| a.0.cmp(&b.0));
        let cache_key = self
            .root
            .canonicalize()
            .unwrap_or_else(|_| self.root.clone())
            .join(site.unwrap_or(".all"));
        if let Some(hit) = cache
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .get(&cache_key)
            .filter(|c| c.stamps == stamps)
        {
            return Ok(hit.snapshot.clone());
        }
        let mut snapshot = Snapshot {
            entries: Vec::new(),
            by_id: BTreeMap::new(),
            status: Status::default(),
        };
        let mut stable_generation = true;
        for stamp in &mut stamps {
            let path = &stamp.0;
            let mut read_stamp = None;
            let loaded = (|| -> Result<Capability> {
                let file = private_file(path)?;
                read_stamp = Some(stamp_for(path, &file.metadata()?));
                let cap: Capability =
                    load_capability(path)?.context("entry disappeared; retry lookup")?;
                anyhow::ensure!(
                    path.parent()
                        .and_then(Path::file_name)
                        .is_some_and(|s| s == cap.site.as_str())
                        && site_component(&cap.site).is_ok(),
                    "entry site disagrees with its directory; move it aside and rerun the task"
                );
                Ok(cap)
            })();
            match loaded {
                Ok(cap) => {
                    let template = template_regex(&cap.goal_template).ok();
                    if !cap.replay_eligible() || template.is_none() {
                        snapshot.status.stale += 1;
                        snapshot.status.diagnostics.push(Diagnostic { path: path.clone(), message: "stale registry schema/evidence or invalid template; run a fresh program or registry prune".into() });
                    } else {
                        snapshot.status.current += 1;
                    }
                    let index = snapshot.entries.len();
                    snapshot
                        .by_id
                        .entry(nearest::id(path))
                        .or_default()
                        .push(index);
                    snapshot.entries.push(Entry {
                        path: path.clone(),
                        cap,
                        template,
                    });
                }
                Err(e) => {
                    let message = if e.downcast_ref::<FutureVersion>().is_some() {
                        snapshot.status.future += 1;
                        format!("{e:#}")
                    } else {
                        snapshot.status.corrupt += 1;
                        format!(
                            "{e:#}; inspect the original or run registry prune to quarantine it"
                        )
                    };
                    snapshot.status.diagnostics.push(Diagnostic {
                        path: path.clone(),
                        message,
                    });
                }
            }
            // Never cache old bytes under a replacement's newer generation.
            match std::fs::symlink_metadata(path) {
                Ok(meta) => {
                    let after = stamp_for(path, &meta);
                    stable_generation &= read_stamp.as_ref().unwrap_or(stamp) == &after;
                    *stamp = after;
                }
                Err(_) => stable_generation = false,
            }
        }
        let snapshot = Arc::new(snapshot);
        if !stable_generation {
            return Ok(snapshot);
        }
        let mut cache = cache.lock().unwrap_or_else(|e| e.into_inner());
        if cache.len() >= 8 {
            cache.clear();
        }
        cache.insert(
            cache_key,
            Cached {
                stamps,
                snapshot: snapshot.clone(),
            },
        );
        Ok(snapshot)
    }
    /// Status includes stale, corrupt and future-version counts without migrating evidence.
    pub fn status(&self, site: Option<&str>) -> Result<Status> {
        Ok(self.snapshot(site)?.status.clone())
    }
    /// Checked list preserves per-entry diagnostics in [`Registry::status`].
    pub fn list_checked(&self, site: Option<&str>) -> Result<Vec<(PathBuf, Capability)>> {
        Ok(self
            .snapshot(site)?
            .entries
            .iter()
            .map(|e| (e.path.clone(), e.cap.clone()))
            .collect())
    }
    pub fn record_checked(&self, path: &Path, success: bool) -> Result<()> {
        // Accept only a direct capability inside a canonical site, never an arbitrary path.
        let site = path
            .parent()
            .and_then(Path::file_name)
            .and_then(|s| s.to_str())
            .context("capability has no site directory; use a path returned by this registry")?;
        anyhow::ensure!(
            path.parent() == Some(self.root.join(site_component(site)?).as_path())
                && path.extension().is_some_and(|s| s == "json"),
            "capability path is outside this registry; use a path returned by this registry"
        );
        let _root = self.mutation_lock()?;
        create_private_dir(path.parent().unwrap())?;
        let site_lock = lock(&path.parent().unwrap().join(".lock"))?;
        let mut cap: Capability =
            load_capability(path)?.context("capability is missing; run a fresh program")?;
        anyhow::ensure!(
            cap.site == site,
            "capability site differs from its directory; inspect it and run a fresh program"
        );
        if success {
            cap.ok = cap.ok.saturating_add(1);
        } else {
            cap.fail = cap.fail.saturating_add(1);
        }
        let bytes = serde_json::to_vec_pretty(&cap)?;
        anyhow::ensure!(
            bytes.len() as u64 <= MAX_ENTRY_BYTES,
            "capability exceeds {MAX_ENTRY_BYTES} bytes; prune it and run a smaller program"
        );
        write_private_atomic(path, &bytes)?;
        drop(site_lock);
        self.gc_locked(Limits::default(), Some(path))?;
        Ok(())
    }
    /// Clear includes malformed JSON entries. Stops and reports the first failed deletion.
    pub fn clear_checked(&self, site: Option<&str>) -> Result<usize> {
        let (removed, result) = self.clear_progress(site);
        result.map_err(|e| {
            anyhow::anyhow!("registry clear removed {removed} entries before failing: {e:#}")
        })?;
        Ok(removed)
    }
    pub(crate) fn clear_progress(&self, site: Option<&str>) -> (usize, Result<()>) {
        let mut removed = 0;
        let result = (|| -> Result<()> {
            if let Some(site) = site {
                site_component(site)?;
            }
            let _root = self.mutation_lock()?;
            for dir in self.site_dirs(site)? {
                if !dir.try_exists()? {
                    continue;
                }
                create_private_dir(&dir)?;
                let _site = lock(&dir.join(".lock"))?;
                for entry in std::fs::read_dir(&dir)? {
                    let path = entry?.path();
                    if path.extension().is_some_and(|e| e == "json") {
                        remove(&path)?;
                        removed += 1;
                    }
                }
                File::open(&dir)?.sync_all()?;
            }
            if site.is_none() {
                let quarantine = self.root.join(".quarantine");
                if quarantine.try_exists()? {
                    create_private_dir(&quarantine)?;
                    for entry in std::fs::read_dir(&quarantine)? {
                        remove(&entry?.path())?;
                        removed += 1;
                    }
                    File::open(quarantine)?.sync_all()?;
                }
            }
            Ok(())
        })();
        (removed, result)
    }
    /// Quarantine corrupt files, remove stale evidence, then enforce retention.
    pub fn prune(&self, site: Option<&str>) -> Result<usize> {
        if let Some(site) = site {
            site_component(site)?;
        }
        let _root = self.mutation_lock()?;
        let snapshot = self.snapshot(site)?;
        let mut removed = 0;
        for entry in &snapshot.entries {
            // Preserve future formats for a newer reader rather than deleting them.
            if !entry.cap.replay_eligible()
                && entry.cap.schema_version <= SCHEMA_VERSION
                && entry.cap.evidence_version <= EVIDENCE_VERSION
            {
                let _site = lock(&entry.path.parent().unwrap().join(".lock"))?;
                remove(&entry.path)?;
                removed += 1;
            }
        }
        let report = self.gc_locked(Limits::default(), None)?;
        Ok(removed + report.removed + report.quarantined)
    }
    /// Explicit retention uses the same policy as store. Useful for maintenance/tests.
    pub fn gc(&self, limits: Limits) -> Result<GcReport> {
        let _root = self.mutation_lock()?;
        self.gc_locked(limits, None)
    }
    pub(crate) fn gc_locked(&self, limits: Limits, protected: Option<&Path>) -> Result<GcReport> {
        let mut report = GcReport::default();
        let mut files = Vec::new();
        let quarantine = self.root.join(".quarantine");
        let mut scanned = 0;
        for dir in self.site_dirs(None)? {
            create_private_dir(&dir)?;
            let _site = lock(&dir.join(".lock"))?;
            for entry in std::fs::read_dir(&dir)? {
                let path = entry?.path();
                if path
                    .file_name()
                    .is_some_and(|name| name.to_string_lossy().starts_with(".webjit-tmp-"))
                {
                    // No registry writer can be active under the root lock. These are
                    // private remnants of interrupted atomic replacements.
                    remove(&path)?;
                    report.removed += 1;
                    continue;
                }
                if path.extension().is_none_or(|e| e != "json") {
                    continue;
                }
                scanned += 1;
                anyhow::ensure!(scanned <= MAX_SCAN_FILES, "registry maintenance exceeds {MAX_SCAN_FILES} files; move excess entries aside and retry");
                let file = private_file(&path)?;
                let metadata = file.metadata()?;
                // Do not follow symlinks or read over-limit entries, even during GC.
                let valid = match load_capability(&path) {
                    Ok(Some(cap)) => cap.site == dir.file_name().unwrap().to_string_lossy(),
                    Ok(None) => continue,
                    Err(e) if e.downcast_ref::<FutureVersion>().is_some() => true,
                    Err(e)
                        if e.chain()
                            .any(|cause| cause.downcast_ref::<std::io::Error>().is_some()) =>
                    {
                        return Err(e)
                    }
                    Err(_) => false,
                };
                if !valid {
                    anyhow::ensure!(
                        metadata.is_file(),
                        "corrupt registry path {} is not a regular file; move it aside and retry",
                        path.display()
                    );
                    create_private_dir(&quarantine)?;
                    let dest = quarantine.join(format!(
                        "{}-{}",
                        dir.file_name().unwrap().to_string_lossy(),
                        path.file_name().unwrap().to_string_lossy()
                    ));
                    anyhow::ensure!(
                        !dest.try_exists()?,
                        "quarantine entry {} already exists; inspect or clear quarantine and retry",
                        dest.display()
                    );
                    // Rename preserves the original bytes, including oversized files.
                    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600))?;
                    std::fs::rename(&path, &dest).with_context(|| {
                        format!(
                            "quarantine {}; inspect permissions and retry",
                            path.display()
                        )
                    })?;
                    report.quarantined += 1;
                } else {
                    files.push(Retained::new(path, metadata));
                }
            }
            File::open(dir)?.sync_all()?;
        }
        files.sort_by(|a, b| a.modified.cmp(&b.modified).then(a.path.cmp(&b.path)));
        let mut site_counts = BTreeMap::<PathBuf, (usize, u64)>::new();
        for file in &files {
            let totals = site_counts
                .entry(file.path.parent().unwrap().to_path_buf())
                .or_default();
            totals.0 += 1;
            totals.1 = totals.1.saturating_add(file.bytes);
        }
        let mut count = files.len();
        let mut bytes: u64 = files.iter().map(|f| f.bytes).sum();
        let mut survivors = Vec::new();
        // Satisfy site/age limits before global pressure, avoiding needless eviction
        // of another site's entries that would already fit after local pruning.
        for file in files {
            let site = site_counts.get_mut(file.path.parent().unwrap()).unwrap();
            if Some(file.path.as_path()) != protected
                && (file.age() > limits.max_age
                    || site.0 > limits.site_entries
                    || site.1 > limits.site_bytes)
            {
                let _site = lock(&file.path.parent().unwrap().join(".lock"))?;
                remove(&file.path)?;
                report.removed += 1;
                site.0 -= 1;
                site.1 -= file.bytes;
                count -= 1;
                bytes -= file.bytes;
            } else {
                survivors.push(file);
            }
        }
        for file in survivors {
            if Some(file.path.as_path()) != protected
                && (count > limits.global_entries || bytes > limits.global_bytes)
            {
                let _site = lock(&file.path.parent().unwrap().join(".lock"))?;
                remove(&file.path)?;
                report.removed += 1;
                let site = site_counts.get_mut(file.path.parent().unwrap()).unwrap();
                site.0 -= 1;
                site.1 -= file.bytes;
                count -= 1;
                bytes -= file.bytes;
            }
        }
        anyhow::ensure!(count <= limits.global_entries && bytes <= limits.global_bytes && site_counts.values().all(|(n,b)| *n <= limits.site_entries && *b <= limits.site_bytes), "new capability cannot fit registry limits; use a smaller program or larger explicit retention limits");
        if quarantine.try_exists()? {
            create_private_dir(&quarantine)?;
            let mut files = Vec::new();
            for entry in std::fs::read_dir(&quarantine)? {
                anyhow::ensure!(files.len() < MAX_SCAN_FILES, "registry quarantine exceeds {MAX_SCAN_FILES} files; clear quarantine and retry");
                let path = entry?.path();
                let metadata = std::fs::symlink_metadata(&path)?;
                anyhow::ensure!(
                    metadata.is_file(),
                    "quarantine path {} is not a regular file; move it aside and retry",
                    path.display()
                );
                files.push(Retained::new(path, metadata));
            }
            files.sort_by(|a, b| a.modified.cmp(&b.modified).then(a.path.cmp(&b.path)));
            let mut count = files.len();
            let mut bytes: u64 = files.iter().map(|f| f.bytes).sum();
            for file in files {
                if file.age() > limits.quarantine_age
                    || count > limits.quarantine_entries
                    || bytes > limits.quarantine_bytes
                {
                    remove(&file.path)?;
                    report.removed += 1;
                    count -= 1;
                    bytes -= file.bytes;
                }
            }
            File::open(quarantine)?.sync_all()?;
        }
        for dir in self.site_dirs(None)? {
            File::open(dir)?.sync_all()?;
        }
        Ok(report)
    }
}
struct Retained {
    path: PathBuf,
    bytes: u64,
    modified: SystemTime,
}
impl Retained {
    fn new(path: PathBuf, meta: std::fs::Metadata) -> Self {
        Self {
            path,
            bytes: meta.len(),
            modified: meta.modified().unwrap_or(UNIX_EPOCH),
        }
    }
    fn age(&self) -> Duration {
        SystemTime::now()
            .duration_since(self.modified)
            .unwrap_or_default()
    }
}
fn remove(path: &Path) -> Result<()> {
    std::fs::remove_file(path)
        .with_context(|| format!("delete {}; inspect permissions and retry", path.display()))
}

#[derive(Debug)]
struct FutureVersion;
impl std::fmt::Display for FutureVersion {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("future registry schema/evidence/contract version; upgrade webjit or move the entry aside")
    }
}
impl std::error::Error for FutureVersion {}

pub(crate) fn load_capability(path: &Path) -> Result<Option<Capability>> {
    let Some(value) = read_json_bounded::<serde_json::Value>(path, MAX_ENTRY_BYTES)? else {
        return Ok(None);
    };
    // Inspect the version before decoding the payload: a future envelope can have
    // an entirely different shape, and must never be reserialized by this writer.
    for (field, current) in [
        ("schema_version", SCHEMA_VERSION),
        ("evidence_version", EVIDENCE_VERSION),
        ("contract_version", CONTRACT_VERSION),
    ] {
        if value
            .get(field)
            .and_then(serde_json::Value::as_u64)
            .is_some_and(|v| v > u64::from(current))
        {
            return Err(anyhow::Error::new(FutureVersion)
                .context(format!("cannot load {}", path.display())));
        }
    }
    serde_json::from_value(value).map(Some).with_context(|| {
        format!(
            "invalid capability in {}; inspect it or run registry prune",
            path.display()
        )
    })
}

fn private_file(path: &Path) -> Result<File> {
    let file = OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
        .open(path)
        .with_context(|| format!("read {}; inspect permissions and retry", path.display()))?;
    let meta = file.metadata()?;
    anyhow::ensure!(
        meta.is_file(),
        "{} is not a regular file; move it aside and retry",
        path.display()
    );
    if meta.permissions().mode() & 0o777 != 0o600 {
        file.set_permissions(std::fs::Permissions::from_mode(0o600))
            .with_context(|| format!("make {} private; fix ownership and retry", path.display()))?;
    }
    Ok(file)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};
    struct Fixture(Registry);
    impl Fixture {
        fn new() -> Self {
            static NEXT: AtomicU64 = AtomicU64::new(0);
            Self(Registry::open(std::env::temp_dir().join(format!(
                "webjit-registry-disk-{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ))))
        }
        fn store(&self, goal: &str) -> PathBuf {
            self.0
                .store(
                    goal,
                    "done(read('main'))",
                    &BTreeMap::from([("title".into(), "read".into())]),
                )
                .unwrap()
        }
    }
    impl Drop for Fixture {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0.root);
        }
    }
    fn write_cap(path: &Path, update: impl FnOnce(&mut Capability)) {
        let mut cap: Capability = read_json_bounded(path, MAX_ENTRY_BYTES).unwrap().unwrap();
        update(&mut cap);
        write_private_atomic(path, &serde_json::to_vec(&cap).unwrap()).unwrap();
    }
    #[test]
    fn process_worker() {
        let Some(root) = std::env::var_os("WEBJIT_REGISTRY_TEST_ROOT") else {
            return;
        };
        let reg = Registry::open(root.into());
        let goal = "https://counter.test/ Read title";
        for _ in 0..12 {
            let path = reg
                .store(
                    goal,
                    "done(read('main'))",
                    &BTreeMap::from([("title".into(), "read".into())]),
                )
                .unwrap();
            reg.record_checked(&path, true).unwrap();
            reg.record_checked(&path, false).unwrap();
        }
    }
    #[test]
    fn independent_processes_preserve_stores_counters_and_complete_json() {
        let f = Fixture::new();
        let path = f.store("https://counter.test/ Read title");
        let mut children = Vec::new();
        for _ in 0..4 {
            children.push(
                std::process::Command::new(std::env::current_exe().unwrap())
                    .args(["--exact", "disk::tests::process_worker", "--nocapture"])
                    .env("WEBJIT_REGISTRY_TEST_ROOT", &f.0.root)
                    .stdout(std::process::Stdio::null())
                    .stderr(std::process::Stdio::piped())
                    .spawn()
                    .unwrap(),
            );
        }
        // Readers must see only full old/new documents during process writes.
        let deadline = std::time::Instant::now() + Duration::from_secs(30);
        while children
            .iter_mut()
            .any(|child| child.try_wait().unwrap().is_none())
        {
            let cap: Capability = read_json_bounded(&path, MAX_ENTRY_BYTES).unwrap().unwrap();
            assert!(cap.ok >= 1 && cap.replay_eligible());
            assert!(
                std::time::Instant::now() < deadline,
                "registry writers did not finish within 30 seconds"
            );
            std::thread::sleep(Duration::from_millis(1));
        }
        for child in children {
            let out = child.wait_with_output().unwrap();
            assert!(
                out.status.success(),
                "{}",
                String::from_utf8_lossy(&out.stderr)
            );
        }
        let cap: Capability = read_json_bounded(&path, MAX_ENTRY_BYTES).unwrap().unwrap();
        assert_eq!((cap.ok, cap.fail), (97, 48));
        write_cap(&path, |c| {
            c.ok = u32::MAX;
            c.fail = u32::MAX;
        });
        f.0.record_checked(&path, true).unwrap();
        f.0.record_checked(&path, false).unwrap();
        f.store("https://counter.test/ Read title");
        let cap: Capability = read_json_bounded(&path, MAX_ENTRY_BYTES).unwrap().unwrap();
        assert_eq!((cap.ok, cap.fail), (u32::MAX, u32::MAX));
    }
    #[test]
    fn schema_evidence_and_generation_cache_fail_closed() {
        let f = Fixture::new();
        let path = f.store("https://schema.test/ Read title");
        // Cache identity requires owned state: other tests may legitimately
        // evict entries from the process-wide eight-key production cache.
        let cache = Mutex::new(BTreeMap::new());
        let a = f.0.snapshot_with_cache(None, &cache).unwrap();
        let competing_cache = Mutex::new(BTreeMap::new());
        for _ in 0..9 {
            Fixture::new()
                .0
                .snapshot_with_cache(None, &competing_cache)
                .unwrap();
        }
        assert_eq!(competing_cache.lock().unwrap().len(), 1);
        let b = f.0.snapshot_with_cache(None, &cache).unwrap();
        assert!(Arc::ptr_eq(&a, &b));
        let original = std::fs::read(&path).unwrap();
        for field in [
            "schema_version",
            "evidence_version",
            "contract_version",
            "proof_summary",
        ] {
            let mut cap: serde_json::Value = serde_json::from_slice(&original).unwrap();
            cap.as_object_mut().unwrap().remove(field);
            write_private_atomic(&path, &serde_json::to_vec(&cap).unwrap()).unwrap();
            let changed = f.0.snapshot_with_cache(None, &cache).unwrap();
            assert!(!Arc::ptr_eq(&a, &changed));
            assert_eq!(changed.status.stale, 1);
            assert!(f.0.find("https://schema.test/ Read title").is_none());
            assert!(f.0.bind(&nearest::id(&path), &BTreeMap::new()).is_err());
            assert_eq!(f.0.status(None).unwrap().stale, 1);
            assert_eq!(
                std::fs::read(&path).unwrap(),
                serde_json::to_vec(&cap).unwrap()
            );
        }
        write_private_atomic(&path, &original).unwrap();
        write_cap(&path, |c| c.schema_version += 1);
        assert_eq!(f.0.status(None).unwrap().future, 1);
        assert_eq!(f.0.prune(None).unwrap(), 0);
        assert!(path.exists());
        assert!(f
            .0
            .store(
                "https://schema.test/ Read title",
                "done(read('main'))",
                &BTreeMap::from([("title".into(), "read".into())])
            )
            .is_err());
    }
    #[test]
    fn future_envelopes_with_unknown_payloads_are_preserved() {
        let f = Fixture::new();
        let path = f.store("https://future.test/ Read title");
        let bytes = br#"{"schema_version":999,"new_payload":[1,2,3]}"#;
        write_private_atomic(&path, bytes).unwrap();
        let status = f.0.status(None).unwrap();
        assert_eq!((status.future, status.corrupt), (1, 0));
        assert_eq!(f.0.prune(None).unwrap(), 0);
        assert!(f.0.record_checked(&path, true).is_err());
        assert_eq!(std::fs::read(&path).unwrap(), bytes);
    }
    #[test]
    fn corrupt_and_oversized_entries_are_diagnostic_quarantined_and_bounded() {
        let f = Fixture::new();
        let path = f.store("https://broken.test/ Read title");
        std::fs::write(&path, b"{interrupted").unwrap();
        let huge = path.parent().unwrap().join("huge.json");
        let file = File::create(&huge).unwrap();
        file.set_len(MAX_ENTRY_BYTES + 1).unwrap();
        let status = f.0.status(None).unwrap();
        assert_eq!(status.corrupt, 2);
        assert!(status
            .diagnostics
            .iter()
            .any(|d| d.message.contains("invalid JSON")));
        assert!(status
            .diagnostics
            .iter()
            .any(|d| d.message.contains("byte limit")));
        assert!(f.0.record_checked(&path, false).is_err());
        assert_eq!(std::fs::read(&path).unwrap(), b"{interrupted");
        let report = f.0.gc(Limits::default()).unwrap();
        assert_eq!(report.quarantined, 2);
        let quarantine = f.0.root.join(".quarantine");
        assert_eq!(
            std::fs::read(quarantine.join(format!(
                "broken.test-{}",
                path.file_name().unwrap().to_str().unwrap()
            )))
            .unwrap(),
            b"{interrupted"
        );
        let report =
            f.0.gc(Limits {
                quarantine_entries: 1,
                quarantine_bytes: 64,
                ..Limits::default()
            })
            .unwrap();
        assert!(report.removed >= 1);
        let bytes: u64 = std::fs::read_dir(&quarantine)
            .unwrap()
            .map(|e| e.unwrap().metadata().unwrap().len())
            .sum();
        assert!(bytes <= 64);
        assert!(std::fs::read_dir(&quarantine).unwrap().count() <= 1);
    }
    #[test]
    fn count_byte_and_age_caps_cover_sites_and_global_storage() {
        let f = Fixture::new();
        for site in ["a.test", "b.test"] {
            for i in 0..5 {
                f.store(&format!("https://{site}/ Read title {i}"));
            }
        }
        let report =
            f.0.gc(Limits {
                site_entries: 2,
                global_entries: 3,
                ..Limits::default()
            })
            .unwrap();
        assert_eq!(report.removed, 7);
        assert_eq!(f.0.list(None).len(), 3);
        assert!(f.0.list(Some("a.test")).len() <= 2);
        let size =
            f.0.list(None)
                .iter()
                .map(|(p, _)| std::fs::metadata(p).unwrap().len())
                .max()
                .unwrap();
        f.0.gc(Limits {
            site_bytes: size,
            global_bytes: size,
            ..Limits::default()
        })
        .unwrap();
        assert!(f.0.list(None).len() <= 1);
        f.0.gc(Limits {
            max_age: Duration::ZERO,
            ..Limits::default()
        })
        .unwrap();
        assert!(f.0.list(None).is_empty());
        // Store enforces the production count cap without a separate maintenance call.
        for i in 0..66 {
            f.store(&format!("https://bounded.test/ Read {i}"));
        }
        assert_eq!(f.0.list(None).len(), Limits::default().site_entries);
    }
    #[test]
    fn oversized_store_preserves_committed_entry_and_cleans_interrupted_temp() {
        let f = Fixture::new();
        let goal = "https://size.test/ Read title";
        let path = f.store(goal);
        let original = std::fs::read(&path).unwrap();
        let huge = "x".repeat(MAX_ENTRY_BYTES as usize + 1);
        assert!(f
            .0
            .store(
                goal,
                &huge,
                &BTreeMap::from([("title".into(), "read".into())])
            )
            .is_err());
        assert!(f
            .0
            .store(
                goal,
                "read('main')",
                &BTreeMap::from([(huge, "read".into())])
            )
            .is_err());
        assert_eq!(std::fs::read(&path).unwrap(), original);
        let temp = path.parent().unwrap().join(".webjit-tmp-killed");
        std::fs::write(&temp, b"{partial").unwrap();
        assert_eq!(f.0.gc(Limits::default()).unwrap().removed, 1);
        assert!(!temp.exists());
        assert_eq!(std::fs::read(&path).unwrap(), original);
    }
    #[test]
    fn path_identity_permissions_and_failed_deletions_are_explicit() {
        let f = Fixture::new();
        for goal in ["https://../ read", "https://.../ read"] {
            assert!(f
                .0
                .store(
                    goal,
                    "read('main')",
                    &BTreeMap::from([("title".into(), "read".into())])
                )
                .is_err());
        }
        let credentials = f.store("https://user:secret@actual.test/ Read title");
        assert_eq!(
            credentials.parent().unwrap().file_name().unwrap(),
            "actual.test"
        );
        let path = f.store("http://[::1]:8080/ Read title");
        assert_eq!(path.parent().unwrap().parent().unwrap(), f.0.root);
        for site in ["..", ".", "...", "a/b", "a:b", "www.example.com"] {
            assert!(f.0.clear_checked(Some(site)).is_err(), "{site}");
        }
        assert!(f
            .0
            .record_checked(Path::new("/tmp/outside.json"), true)
            .is_err());
        std::fs::set_permissions(&f.0.root, std::fs::Permissions::from_mode(0o755)).unwrap();
        std::fs::set_permissions(
            path.parent().unwrap(),
            std::fs::Permissions::from_mode(0o755),
        )
        .unwrap();
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o644)).unwrap();
        f.0.status(None).unwrap();
        for (p, mode) in [
            (f.0.root.as_path(), 0o700),
            (path.parent().unwrap(), 0o700),
            (path.as_path(), 0o600),
        ] {
            assert_eq!(
                std::fs::metadata(p).unwrap().permissions().mode() & 0o777,
                mode
            );
        }
        assert_eq!(f.0.clear_checked(Some("actual.test")).unwrap(), 1);
        let bad = path.parent().unwrap().join("cannot-delete.json");
        std::fs::create_dir(&bad).unwrap();
        assert!(f
            .0
            .clear_checked(None)
            .unwrap_err()
            .to_string()
            .contains("delete"));
        std::fs::remove_dir(&bad).unwrap();
        // Clear counts malformed entries, rather than only successfully decoded ones.
        std::fs::write(&path, b"{bad").unwrap();
        assert_eq!(f.0.clear_checked(None).unwrap(), 1);
    }
}
