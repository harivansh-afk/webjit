use crate::*;
use anyhow::ensure;
use fs2::FileExt;
use serde::de::DeserializeOwned;
use std::{
    collections::BTreeMap,
    fs::{self, File, OpenOptions},
    io::{Read, Write},
    os::unix::fs::OpenOptionsExt,
    path::Path,
    sync::atomic::{AtomicU64, Ordering},
};

pub(crate) const READ_BYTES: usize = 32 * MAX_BYTES;
const WRITE_BYTES: usize = 8 * MAX_BYTES;
const MAX_PAGES: usize = 256;
const MAX_HOSTS: usize = 128;
const GLOBAL_BYTES: u64 = 128 * MAX_BYTES as u64;
pub(crate) const RETENTION_SECONDS: u64 = 180 * 86400;

#[derive(Serialize, Deserialize)]
struct Snapshot {
    updated_at: u64,
    functions: Vec<FunctionBrief>,
}
#[derive(Serialize, Deserialize)]
struct Catalog {
    version: u32,
    pages: BTreeMap<String, Snapshot>,
}
impl Default for Catalog {
    fn default() -> Self {
        Self {
            version: 1,
            pages: BTreeMap::new(),
        }
    }
}

pub(crate) fn read<T: DeserializeOwned>(path: &Path) -> Result<Option<T>> {
    let file = match File::open(path) {
        Ok(file) => file,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => {
            return Err(e).with_context(|| {
                format!("cannot read {}; check atlas permissions", path.display())
            })
        }
    };
    let mut bytes = Vec::new();
    file.take(READ_BYTES as u64 + 1).read_to_end(&mut bytes)?;
    ensure!(
        bytes.len() <= READ_BYTES,
        "source store {} exceeds 32 MiB; export it and remove it to recollect",
        path.display()
    );
    serde_json::from_slice(&bytes).map(Some).with_context(|| {
        format!(
            "invalid source store {}; restore a backup or export and remove this file",
            path.display()
        )
    })
}

/// Synchronous callers never wait for a flock on an async runtime thread. A busy
/// transaction returns immediately and can be retried by its caller. Never unlink locks.
pub(crate) fn lock(path: &Path) -> Result<File> {
    fs::create_dir_all(path.parent().context("source lock has no parent")?)?;
    let file = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .mode(0o600)
        .open(path)
        .with_context(|| {
            format!(
                "cannot open source lock {}; check atlas permissions",
                path.display()
            )
        })?;
    file.try_lock_exclusive().with_context(|| {
        format!(
            "source lock {} is busy or unavailable; retry after the current collection finishes",
            path.display()
        )
    })?;
    Ok(file)
}

pub(crate) fn write(path: &Path, bytes: &[u8]) -> Result<()> {
    static SEQ: AtomicU64 = AtomicU64::new(0);
    let tmp = path.with_extension(format!(
        "{}-{}.tmp",
        std::process::id(),
        SEQ.fetch_add(1, Ordering::Relaxed)
    ));
    let result = (|| -> Result<()> {
        let mut file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(&tmp)?;
        file.write_all(bytes)?;
        file.sync_all()?;
        fs::rename(&tmp, path)?;
        File::open(path.parent().unwrap())?.sync_all()?;
        Ok(())
    })()
    .with_context(|| {
        format!(
            "cannot publish source store {}; check free space and atlas permissions",
            path.display()
        )
    });
    if result.is_err() {
        let _ = fs::remove_file(tmp);
    }
    result
}

pub(crate) fn valid_key(key: &str) -> bool {
    !key.is_empty()
        && key.len() <= 253
        && key
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || ".-_:[]".contains(c))
        && !key.starts_with('.')
}

fn validate(url: &str, functions: &[FunctionBrief]) -> Result<()> {
    let parsed = http_url(url)?;
    ensure!(
        valid_key(parsed.host_str().unwrap()),
        "invalid source host; use a valid HTTP(S) page"
    );
    ensure!(
        url.len() <= 16384 && functions.len() <= MAX_FUNCTIONS,
        "source snapshot exceeds URL/function bounds; recollect a smaller page"
    );
    for f in functions {
        ensure!(f.page_url == url && f.provenance.host == parsed.host_str().unwrap()
            && valid_key(&f.provenance.platform) && f.provenance.extracted_at <= now().saturating_add(86400)
            && f.answer_weight.is_finite() && (0.0..=f.provenance.source.answer_weight()).contains(&f.answer_weight)
            && f.discovery_only == (f.provenance.source == Source::Sitemap)
            && f.rows.len() <= MAX_ROWS && f.row_fields.len() <= 10000
            && f.record_paths.len() <= MAX_RECORDS * 3 && f.name.len() <= 256,
            "invalid source snapshot provenance, weight or bounds for {url}; export and remove sources.json, then recollect");
    }
    Ok(())
}

fn load(path: &Path) -> Result<Catalog> {
    let Some(value) = read::<Value>(path)? else {
        return Ok(Catalog::default());
    };
    let catalog = if let Some(version) = value.get("version") {
        ensure!(version.as_u64() == Some(1), "unsupported source catalog version {version} in {}; upgrade webjit or export and remove this file to recollect", path.display());
        serde_json::from_value::<Catalog>(value)
    } else {
        // The only legacy format is the original URL -> brief array map.
        serde_json::from_value::<BTreeMap<String, Vec<FunctionBrief>>>(value).map(|pages| Catalog {
            version: 1,
            pages: pages.into_iter().map(|(url, functions)| {
                let updated_at = functions.iter().map(|f| f.provenance.extracted_at).max().unwrap_or(0);
                (url, Snapshot { updated_at, functions })
            }).collect(),
        })
    }.with_context(|| format!("invalid source catalog {}; restore a backup or export and remove it", path.display()))?;
    for (url, snapshot) in &catalog.pages {
        ensure!(http_url(url)?.host_str() == path.parent().and_then(|p| p.file_name()).and_then(|h| h.to_str()),
            "source catalog {} contains another host's URL; export and remove it, then recollect each host separately", path.display());
        validate(url, &snapshot.functions)
            .with_context(|| format!("source catalog {}", path.display()))?;
        ensure!(
            snapshot.updated_at <= now().saturating_add(86400),
            "future source timestamp in {}; export and remove this file to recollect",
            path.display()
        );
    }
    Ok(catalog)
}

/// Read a URL's snapshots with version/provenance validation. Legacy catalogs migrate
/// in memory on reads and are persisted in the current envelope on the next ingest.
pub fn snapshots(atlas: &Path, raw: &str) -> Result<Vec<FunctionBrief>> {
    let url = http_url(raw)?;
    let host = url.host_str().unwrap();
    ensure!(
        valid_key(host),
        "invalid source host; use a valid HTTP(S) page"
    );
    let mut catalog = load(&atlas.join(host).join("sources.json"))?;
    Ok(catalog
        .pages
        .remove(url.as_str())
        .filter(|s| now().saturating_sub(s.updated_at) <= RETENTION_SECONDS)
        .map(|s| s.functions)
        .unwrap_or_default())
}

pub(crate) fn ingest(atlas: &Path, raw: &str, functions: &[FunctionBrief]) -> Result<()> {
    validate(raw, functions)?;
    let host = http_url(raw)?.host_str().unwrap().to_owned();
    let path = atlas.join(host).join("sources.json");
    // Order: global source GC -> one source lock. Never hold two source locks or
    // acquire a graph/compiler lock. GC preserves shared directories and lock inodes.
    let _gc = lock(&atlas.join(".sources-gc.lock"))?;
    gc_hosts(atlas, &path)?;
    let _lock = lock(&path.with_extension("lock"))?;
    let mut catalog = load(&path)?;
    catalog
        .pages
        .retain(|_, s| now().saturating_sub(s.updated_at) <= RETENTION_SECONDS);
    catalog.pages.insert(
        raw.into(),
        Snapshot {
            updated_at: now(),
            functions: functions.to_vec(),
        },
    );
    let mut oldest: Vec<_> = catalog
        .pages
        .iter()
        .filter(|(url, _)| url.as_str() != raw)
        .map(|(url, s)| (s.updated_at, url.clone()))
        .collect();
    oldest.sort();
    for (_, url) in oldest
        .iter()
        .take(catalog.pages.len().saturating_sub(MAX_PAGES))
    {
        catalog.pages.remove(url);
    }
    let mut oldest = oldest
        .into_iter()
        .filter_map(|(_, url)| catalog.pages.contains_key(&url).then_some(url))
        .collect::<Vec<_>>()
        .into_iter();
    loop {
        let bytes = serde_json::to_vec(&catalog)?;
        if catalog.pages.len() <= MAX_PAGES && bytes.len() <= WRITE_BYTES {
            return write(&path, &bytes);
        }
        let victim = oldest.next();
        let Some(victim) = victim else {
            anyhow::bail!("source snapshot for {raw} exceeds 8 MiB; collect a smaller payload (previous catalog preserved)");
        };
        catalog.pages.remove(&victim);
    }
}

fn gc_hosts(atlas: &Path, keep: &Path) -> Result<()> {
    let mut files = Vec::new();
    for entry in fs::read_dir(atlas)? {
        let entry = entry?;
        if !entry.file_type()?.is_dir() || entry.file_name() == ".platforms" {
            continue;
        }
        let path = entry.path().join("sources.json");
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
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();
        files.push((time, path, meta.len()));
    }
    files.sort();
    let mut bytes: u64 = files.iter().map(|f| f.2).sum();
    let mut count = files.len();
    for (time, path, size) in files {
        if count < MAX_HOSTS
            && bytes + WRITE_BYTES as u64 <= GLOBAL_BYTES
            && now().saturating_sub(time) <= RETENTION_SECONDS
        {
            continue;
        }
        let Ok(_lock) = lock(&path.with_extension("lock")) else {
            continue;
        };
        fs::remove_file(&path)
            .with_context(|| format!("cannot evict {}; check atlas permissions", path.display()))?;
        count -= 1;
        bytes -= size;
    }
    ensure!(
        count < MAX_HOSTS && bytes + WRITE_BYTES as u64 <= GLOBAL_BYTES,
        "source retention is full of active catalogs; retry after their collections finish"
    );
    Ok(())
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use serde_json::json;
    use std::path::PathBuf;
    pub(crate) struct Temp(pub PathBuf);
    impl Temp {
        pub(crate) fn new() -> Self {
            static SEQ: AtomicU64 = AtomicU64::new(0);
            let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("../../.local/source-store-tests")
                .join(format!(
                    "{}-{}",
                    std::process::id(),
                    SEQ.fetch_add(1, Ordering::Relaxed)
                ));
            fs::create_dir_all(&path).unwrap();
            Self(path)
        }
    }
    impl Drop for Temp {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }
    fn functions(url: &str) -> Vec<FunctionBrief> {
        let record = Record::new(
            Source::Hydration,
            url,
            "next",
            "__NEXT_DATA__".into(),
            json!({"products":[{"id":1,"name":"Desk"}]}),
        )
        .unwrap();
        crate::compile(
            &[record],
            |_: &[Value]| json!({"type":"object","properties":{"name":{"type":"string"}}}),
        )
    }
    #[test]
    fn legacy_migration_future_versions_and_invalid_provenance_preserve_files() {
        let temp = Temp::new();
        let raw = "https://test.example/products?q=1";
        let path = temp.0.join("test.example/sources.json");
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        let f = functions(raw);
        fs::write(&path, serde_json::to_vec(&json!({raw: f})).unwrap()).unwrap();
        assert_eq!(snapshots(&temp.0, raw).unwrap().len(), 1);
        ingest(&temp.0, raw, &f).unwrap();
        let saved: Value = read(&path).unwrap().unwrap();
        assert_eq!(saved["version"], 1);
        assert_eq!(
            saved["pages"][raw]["functions"][0]["name"],
            "hydration.products"
        );
        for bad in [
            json!({"version":2,"pages":{}}),
            json!({raw:[42]}),
            json!({raw: [{"unexpected":"shape"}]}),
        ] {
            let bytes = serde_json::to_vec(&bad).unwrap();
            fs::write(&path, &bytes).unwrap();
            assert!(snapshots(&temp.0, raw).is_err());
            assert!(ingest(&temp.0, raw, &f).is_err());
            assert_eq!(fs::read(&path).unwrap(), bytes);
        }
        for change in ["host", "platform", "weight", "timestamp"] {
            let mut bad = functions(raw);
            match change {
                "host" => bad[0].provenance.host = "other.example".into(),
                "platform" => bad[0].provenance.platform = "../escape".into(),
                "weight" => bad[0].answer_weight = -1.0,
                _ => bad[0].provenance.extracted_at = u64::MAX,
            }
            fs::write(&path, serde_json::to_vec(&json!({raw:bad})).unwrap()).unwrap();
            assert!(snapshots(&temp.0, raw).is_err(), "{change}");
        }
    }
    #[test]
    fn gc_evicts_old_query_variants_before_count_and_byte_caps() {
        let temp = Temp::new();
        let raw = "https://test.example/new";
        let path = temp.0.join("test.example/sources.json");
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        let mut catalog = Catalog::default();
        // One serialized legacy file can exceed the write cap and still be recovered.
        for i in 0..MAX_PAGES + 1 {
            let url = format!("https://test.example/old?q={i}");
            let mut f = functions(&url);
            f[0].rows = vec![json!({"value":"x".repeat(36000)})];
            catalog.pages.insert(
                url,
                Snapshot {
                    updated_at: now(),
                    functions: f,
                },
            );
        }
        fs::write(&path, serde_json::to_vec(&catalog).unwrap()).unwrap();
        assert!(fs::metadata(&path).unwrap().len() > WRITE_BYTES as u64);
        ingest(&temp.0, raw, &functions(raw)).unwrap();
        let stored = load(&path).unwrap();
        assert!(stored.pages.len() <= MAX_PAGES);
        assert!(fs::metadata(&path).unwrap().len() <= WRITE_BYTES as u64);
        assert!(stored.pages.contains_key(raw));
        assert!(!stored.pages.contains_key("https://test.example/old?q=0"));
        assert!(!temp.0.join("escape").exists());
    }
    #[test]
    fn global_gc_keeps_active_catalog_and_foreign_files_and_stable_locks() {
        let temp = Temp::new();
        for i in 0..MAX_HOSTS + 1 {
            let dir = temp.0.join(format!("host{i:03}.test"));
            fs::create_dir_all(&dir).unwrap();
            fs::write(dir.join("sources.json"), "{}").unwrap();
            fs::write(dir.join("endpoints.json"), "keep").unwrap();
        }
        let active = temp.0.join("host000.test/sources.json");
        let guard = lock(&active.with_extension("lock")).unwrap();
        let raw = "https://new.test/";
        ingest(&temp.0, raw, &functions(raw)).unwrap();
        assert!(active.exists());
        assert!(active.with_extension("lock").exists());
        assert_eq!(
            fs::read_to_string(temp.0.join("host001.test/endpoints.json")).unwrap(),
            "keep"
        );
        let count = fs::read_dir(&temp.0)
            .unwrap()
            .flatten()
            .filter(|e| e.path().join("sources.json").exists())
            .count();
        assert_eq!(count, MAX_HOSTS);
        drop(guard);
    }
    #[test]
    fn lock_contention_is_immediate_and_retries_preserve_concurrent_pages() {
        let temp = Temp::new();
        let raw = "https://test.example/";
        let guard = lock(&temp.0.join(".sources-gc.lock")).unwrap();
        let start = std::time::Instant::now();
        let err = ingest(&temp.0, raw, &[]).unwrap_err();
        assert!(format!("{err:#}").contains("retry"));
        assert!(start.elapsed() < Duration::from_secs(1));
        drop(guard);
        let workers: Vec<_> = (0..8)
            .map(|i| {
                let root = temp.0.clone();
                std::thread::spawn(move || {
                    let raw = format!("https://test.example/{i}");
                    let deadline = std::time::Instant::now() + Duration::from_secs(10);
                    loop {
                        match ingest(&root, &raw, &[]) {
                            Ok(()) => break,
                            Err(e)
                                if format!("{e:#}").contains("busy")
                                    && std::time::Instant::now() < deadline =>
                            {
                                std::thread::yield_now()
                            }
                            Err(e) => panic!("{e:#}"),
                        }
                    }
                })
            })
            .collect();
        for worker in workers {
            worker.join().unwrap();
        }
        assert_eq!(
            load(&temp.0.join("test.example/sources.json"))
                .unwrap()
                .pages
                .len(),
            8
        );
    }
    #[test]
    fn oversized_single_snapshot_preserves_previous_catalog() {
        let temp = Temp::new();
        let raw = "https://test.example/new";
        let path = temp.0.join("test.example/sources.json");
        ingest(&temp.0, raw, &functions(raw)).unwrap();
        let previous = fs::read(&path).unwrap();
        let mut huge = functions(raw);
        huge[0].rows = vec![json!({"value":"x".repeat(WRITE_BYTES)})];
        let error = ingest(&temp.0, raw, &huge).unwrap_err();
        assert!(error.to_string().contains("smaller payload"));
        assert_eq!(fs::read(&path).unwrap(), previous);
    }

    #[test]
    fn host_gc_applies_byte_and_age_budgets_before_new_catalog() {
        let temp = Temp::new();
        for i in 0..18 {
            let path = temp.0.join(format!("host{i:03}.test/sources.json"));
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            File::create(path)
                .unwrap()
                .set_len(WRITE_BYTES as u64)
                .unwrap();
        }
        let expired = temp.0.join("expired.test/sources.json");
        fs::create_dir_all(expired.parent().unwrap()).unwrap();
        File::create(&expired)
            .unwrap()
            .set_times(fs::FileTimes::new().set_modified(UNIX_EPOCH))
            .unwrap();
        let raw = "https://new.test/";
        ingest(&temp.0, raw, &functions(raw)).unwrap();
        assert!(!expired.exists());
        let bytes: u64 = fs::read_dir(&temp.0)
            .unwrap()
            .flatten()
            .filter_map(|e| fs::metadata(e.path().join("sources.json")).ok())
            .map(|m| m.len())
            .sum();
        assert!(bytes <= GLOBAL_BYTES);
    }

    #[test]
    fn oversized_read_is_bounded_and_original_is_preserved() {
        let temp = Temp::new();
        let path = temp.0.join("source-weights.json");
        File::create(&path)
            .unwrap()
            .set_len(READ_BYTES as u64 + 1)
            .unwrap();
        let err = crate::Weights::open(&temp.0).snapshot().err().unwrap();
        assert!(format!("{err:#}").contains("32 MiB"));
        assert_eq!(fs::metadata(path).unwrap().len(), READ_BYTES as u64 + 1);
    }
}
