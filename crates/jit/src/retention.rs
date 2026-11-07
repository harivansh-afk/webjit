//! Compiler-owned retention only. Stable lock files and graph/source data survive GC.
use crate::ingest;
use anyhow::{ensure, Context, Result};
use std::{
    fs::File,
    os::{fd::AsRawFd, unix::fs::OpenOptionsExt},
    path::{Path, PathBuf},
    time::{Duration, SystemTime},
};
pub(crate) const RECORD_BYTES: usize = 16 * 1024 * 1024;
pub(crate) const RECORDS: usize = 4096;
pub(crate) const HISTORY_BYTES: u64 = 32 * 1024 * 1024;
pub(crate) const HISTORY_FILES: usize = 20;
pub(crate) const AGE: Duration = Duration::from_secs(30 * 24 * 60 * 60);
pub(crate) const HOSTS: usize = 128;
pub(crate) const ATLAS_BYTES: u64 = 256 * 1024 * 1024;
pub(crate) const HOST_BYTES: u64 = 64 * 1024 * 1024;

pub(crate) fn try_lock(path: &Path) -> Result<Option<File>> {
    let file = std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .mode(0o600)
        .open(path)?;
    if unsafe { libc::flock(file.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) } == 0 {
        return Ok(Some(file));
    }
    let error = std::io::Error::last_os_error();
    if error.kind() == std::io::ErrorKind::WouldBlock {
        Ok(None)
    } else {
        Err(error.into())
    }
}
fn modified(path: &Path) -> SystemTime {
    std::fs::metadata(path)
        .and_then(|m| m.modified())
        .unwrap_or(SystemTime::UNIX_EPOCH)
}
pub(crate) fn age(path: &Path) -> Duration {
    std::fs::metadata(path)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| SystemTime::now().duration_since(t).ok())
        .unwrap_or_default()
}
pub(crate) fn bytes(path: &Path) -> Result<u64> {
    let meta = std::fs::symlink_metadata(path)?;
    if !meta.is_dir() {
        return Ok(meta.len());
    }
    let mut total: u64 = 0;
    for e in std::fs::read_dir(path)? {
        total = total.saturating_add(bytes(&e?.path())?);
    }
    Ok(total)
}
fn entries(dir: &Path, extension: &str) -> Result<Vec<PathBuf>> {
    if !dir.exists() {
        return Ok(vec![]);
    }
    let mut paths = vec![];
    for e in std::fs::read_dir(dir)? {
        let e = e?;
        if e.file_type()?.is_file() && e.path().extension().is_some_and(|x| x == extension) {
            paths.push(e.path());
        }
    }
    paths.sort_by_cached_key(|p| (modified(p), p.clone()));
    Ok(paths)
}
pub(crate) fn history(dir: &Path, success: bool) -> Result<()> {
    let paths = entries(dir, "jsonl")?;
    let mut count = paths.len();
    let mut total = paths.iter().try_fold(0u64, |sum, p| -> Result<_> {
        Ok(sum.saturating_add(bytes(p)?))
    })?;
    for path in paths {
        if success || count > HISTORY_FILES || total > HISTORY_BYTES || age(&path) > AGE {
            total = total.saturating_sub(bytes(&path)?);
            count -= 1;
            std::fs::remove_file(path)?;
        }
    }
    Ok(())
}
pub(crate) fn catalog(endpoints: &mut Vec<serde_json::Value>, envelope: bool) -> Result<()> {
    endpoints.retain(|e| serde_json::to_vec(e).is_ok_and(|b| b.len() <= 512 * 1024));
    let mut sizes: std::collections::VecDeque<_> = endpoints
        .iter()
        .map(|e| serde_json::to_vec_pretty(&serde_json::json!([e])).map(|v| v.len() - 1))
        .collect::<std::result::Result<_, _>>()?;
    let mut total: usize = sizes.iter().sum();
    let mut remove = 0;
    // Reserve envelope/indentation overhead, and keep SDK source within host budget too.
    while sizes.len() > 512
        || total + if envelope { 4096 } else { 2 } > webjit_program::sdk::ATLAS_BYTES
    {
        if let Some(size) = sizes.pop_front() {
            total -= size;
            remove += 1;
        } else {
            break;
        }
    }
    endpoints.drain(..remove);
    Ok(())
}
pub(crate) fn catalog_lru(endpoints: &mut Vec<serde_json::Value>, recent: &[String]) -> Result<()> {
    let mut ranked = endpoints.clone();
    let order: std::collections::HashMap<_, _> = recent
        .iter()
        .enumerate()
        .map(|(i, id)| (id.as_str(), i))
        .collect();
    ranked.sort_by_key(|e| order.get(crate::string(&e["id"])).copied().unwrap_or(0));
    catalog(&mut ranked, true)?;
    let kept: std::collections::HashSet<_> =
        ranked.iter().map(|e| crate::string(&e["id"])).collect();
    endpoints.retain(|e| kept.contains(crate::string(&e["id"])));
    Ok(())
}
const OWNED: &[&str] = &[
    "endpoints.json",
    "recency.json",
    "sdk.py",
    "sdk.monty.py",
    "sdk_brief.md",
    "platform.json",
    "format.json",
    "compile-runs.jsonl",
    "recordings",
    "disabled",
];
fn owned_bytes(dir: &Path) -> Result<u64> {
    OWNED.iter().try_fold(0u64, |sum, name| -> Result<_> {
        let p = dir.join(name);
        Ok(sum.saturating_add(if p.exists() { bytes(&p)? } else { 0 }))
    })
}
pub(crate) fn publication(dest: &Path, replacement_bytes: usize) -> Result<()> {
    let mut retained = 0u64;
    for name in [
        "recordings",
        "disabled",
        "platform.json",
        "compile-runs.jsonl",
    ] {
        let path = dest.join(name);
        if path.exists() {
            retained = retained.saturating_add(bytes(&path)?);
        }
    }
    ensure!(retained.saturating_add(replacement_bytes as u64) <= HOST_BYTES,
        "{} exceeds the {} byte compiler host budget; move older retry data aside or use smaller recordings", dest.display(), HOST_BYTES);
    Ok(())
}
fn evict(dir: &Path) -> Result<()> {
    for name in OWNED {
        let path = dir.join(name);
        if path.is_dir() {
            std::fs::remove_dir_all(path)?;
        } else if path.exists() {
            std::fs::remove_file(path)?;
        }
    }
    Ok(())
}
/// Reserve room before a host update. A busy host is never evicted; blocked budgets fail closed.
pub(crate) fn atlas(root: &Path, current: &Path) -> Result<()> {
    ingest::private_dir(root)?;
    let _rotation = try_lock(&root.join(".jit-gc.lock"))?
        .context("atlas retention is busy; retry after the current compiler finishes")?;
    let mut dirs = vec![];
    for entry in std::fs::read_dir(root)? {
        let entry = entry?;
        if entry.file_type()?.is_dir() && !entry.file_name().to_string_lossy().starts_with('.') {
            let path = entry.path();
            let size = owned_bytes(&path)?;
            let active = path.join(".compile.lock").exists()
                && try_lock(&path.join(".compile.lock"))?.is_none();
            if size > 0 || active {
                dirs.push((path, if active { size.max(HOST_BYTES) } else { size }));
            }
        }
    }
    dirs.sort_by_cached_key(|(p, _)| (modified(&p.join("endpoints.json")), p.clone()));
    let mut total: u64 = dirs
        .iter()
        .map(|(p, b)| if p == current { 0 } else { *b })
        .sum();
    let mut count = dirs.iter().filter(|(p, _)| p != current).count();
    for (dir, size) in dirs {
        if dir == current {
            continue;
        }
        if count >= HOSTS
            || total + HOST_BYTES > ATLAS_BYTES
            || age(&dir.join("endpoints.json")) > AGE
        {
            let Some(_guard) = try_lock(&dir.join(".compile.lock"))? else {
                continue;
            };
            evict(&dir)?;
            total = total.saturating_sub(size);
            count -= 1;
        }
    }
    ensure!(count < HOSTS && total + HOST_BYTES <= ATLAS_BYTES, "atlas {} is full of active compiler data; retry after active runs finish or move old catalogs aside", root.display());
    Ok(())
}
/// Obsolete markers disappear only after their endpoint variant is gone. Age alone
/// must never re-enable a still-current drifted contract. Runtime owns marker writes.
pub(crate) fn disabled(dest: &Path, endpoints: &[serde_json::Value]) -> Result<()> {
    let mut ids: std::collections::HashSet<String> = endpoints
        .iter()
        .filter_map(|e| e["id"].as_str().map(str::to_owned))
        .collect();
    if let Some(root) = dest.parent() {
        let platforms = root.join(".platforms");
        if platforms.exists() {
            for entry in std::fs::read_dir(platforms)? {
                let entry = entry?;
                if !entry.file_type()?.is_dir() {
                    continue;
                }
                let path = entry.path().join("endpoints.json");
                let rows = crate::format::catalog(
                    ingest::read_json(&path, serde_json::json!([]))?,
                    &path,
                    true,
                )?;
                ids.extend(
                    rows.iter()
                        .filter_map(|e| e["id"].as_str().map(str::to_owned)),
                );
            }
        }
    }
    let mut count = 0usize;
    let mut total = 0u64;
    for path in entries(&dest.join("disabled"), "json")? {
        let marker = ingest::read_json(&path, serde_json::json!({}))?;
        ensure!(marker.is_object() && marker.get("format_version").is_none_or(|v| v.as_u64() == Some(crate::format::VERSION)),
            "{} has an invalid or unsupported disabled-marker format; inspect the original marker before moving it aside", path.display());
        let name = path.file_stem().unwrap().to_string_lossy();
        let current = ids.iter().any(|id| name.starts_with(&format!("{id}-")));
        if !current && age(&path) > AGE {
            std::fs::remove_file(path)?;
            continue;
        }
        count += 1;
        total = total.saturating_add(bytes(&path)?);
        ensure!(count <= 1024 && total <= webjit_program::sdk::ATLAS_BYTES as u64,
            "{} disabled markers exceed 1024 files or 8 MiB; move obsolete markers aside after inspecting drift failures", dest.display());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn root() -> PathBuf {
        let root = std::env::temp_dir().join(format!("jit-gc-{}", ingest::stamp()));
        std::fs::create_dir(&root).unwrap();
        root
    }
    fn old(path: &Path) {
        let time = SystemTime::now() - AGE - Duration::from_secs(1);
        File::options()
            .write(true)
            .open(path)
            .unwrap()
            .set_times(std::fs::FileTimes::new().set_modified(time))
            .unwrap();
    }
    #[test]
    fn retry_history_applies_count_bytes_age_and_success_cleanup() {
        let root = root();
        for i in 0..25 {
            std::fs::write(root.join(format!("{i:02}.jsonl")), "{}\n").unwrap();
        }
        history(&root, false).unwrap();
        assert_eq!(entries(&root, "jsonl").unwrap().len(), HISTORY_FILES);
        let expired = root.join("expired.jsonl");
        std::fs::write(&expired, "{}\n").unwrap();
        old(&expired);
        history(&root, false).unwrap();
        assert!(!expired.exists());
        for i in 0..3 {
            File::create(root.join(format!("large-{i}.jsonl")))
                .unwrap()
                .set_len(HISTORY_BYTES / 2)
                .unwrap();
        }
        history(&root, false).unwrap();
        assert!(bytes(&root).unwrap() <= HISTORY_BYTES);
        history(&root, true).unwrap();
        assert!(entries(&root, "jsonl").unwrap().is_empty());
        std::fs::remove_dir_all(root).unwrap();
    }
    #[test]
    fn atlas_gc_respects_active_locks_and_preserves_other_owners_and_stable_locks() {
        let root = root();
        for i in 0..HOSTS {
            let dir = root.join(format!("host-{i:03}"));
            std::fs::create_dir(&dir).unwrap();
            std::fs::write(dir.join("endpoints.json"), "[]").unwrap();
            std::fs::write(dir.join("sources.json"), "other owner").unwrap();
            File::create(dir.join(".compile.lock")).unwrap();
            let time = SystemTime::UNIX_EPOCH + Duration::from_secs(1_700_000_000 + i as u64);
            File::options()
                .write(true)
                .open(dir.join("endpoints.json"))
                .unwrap()
                .set_times(std::fs::FileTimes::new().set_modified(time))
                .unwrap();
        }
        let active = root.join("host-000");
        let _guard = try_lock(&active.join(".compile.lock")).unwrap().unwrap();
        let current = root.join("new.test");
        std::fs::create_dir(&current).unwrap();
        atlas(&root, &current).unwrap();
        assert!(active.join("endpoints.json").exists());
        assert!(root.join("host-001/sources.json").exists());
        assert!(root.join("host-001/.compile.lock").exists());
        assert!(!root.join("host-001/endpoints.json").exists());
        std::fs::remove_dir_all(root).unwrap();
    }
    #[test]
    fn atlas_byte_budget_evicts_before_publication_and_busy_reservations_fail_closed() {
        let root = root();
        let old = root.join("old.test");
        std::fs::create_dir(&old).unwrap();
        File::create(old.join("endpoints.json"))
            .unwrap()
            .set_len(ATLAS_BYTES)
            .unwrap();
        let current = root.join("new.test");
        std::fs::create_dir(&current).unwrap();
        atlas(&root, &current).unwrap();
        assert!(!old.join("endpoints.json").exists());
        let mut guards = vec![];
        for i in 0..4 {
            let dir = root.join(format!("active-{i}"));
            std::fs::create_dir(&dir).unwrap();
            guards.push(try_lock(&dir.join(".compile.lock")).unwrap().unwrap());
        }
        assert!(atlas(&root, &current)
            .unwrap_err()
            .to_string()
            .contains("active"));
        std::fs::remove_dir_all(root).unwrap();
    }
    #[test]
    fn catalog_caps_entry_count_and_serialized_bytes() {
        let mut rows: Vec<_> = (0..600)
            .map(|i| serde_json::json!({"id":i,"sample":"x".repeat(20_000)}))
            .collect();
        catalog(&mut rows, true).unwrap();
        assert!(
            rows.len() <= 512
                && serde_json::to_vec_pretty(&rows).unwrap().len()
                    <= webjit_program::sdk::ATLAS_BYTES
        );
        assert_eq!(rows.last().unwrap()["id"], 599);
        let mut huge = vec![serde_json::json!({"sample":"x".repeat(512*1024+1)})];
        catalog(&mut huge, false).unwrap();
        assert!(huge.is_empty());
    }
    #[test]
    fn host_catalog_lru_preserves_a_recent_old_endpoint_and_its_original_order() {
        let mut rows: Vec<_> = (0..513)
            .map(|i| serde_json::json!({"id":format!("e_{i}")}))
            .collect();
        let mut recent: Vec<_> = (1..513).map(|i| format!("e_{i}")).collect();
        recent.push("e_0".into());
        catalog_lru(&mut rows, &recent).unwrap();
        assert_eq!(rows.len(), 512);
        assert_eq!(rows[0]["id"], "e_0");
        assert!(!rows.iter().any(|e| e["id"] == "e_1"));
    }
    #[test]
    fn disabled_gc_expires_obsolete_variants_without_reenabling_current_contracts() {
        let root = root();
        let dir = root.join("disabled");
        std::fs::create_dir(&dir).unwrap();
        for id in ["e_current", "e_old"] {
            let path = dir.join(format!("{id}-https-443.json"));
            std::fs::write(&path, "{}").unwrap();
            old(&path);
        }
        disabled(&root, &[serde_json::json!({"id":"e_current"})]).unwrap();
        assert!(dir.join("e_current-https-443.json").exists());
        assert!(!dir.join("e_old-https-443.json").exists());
        let future = dir.join("e_future-https-443.json");
        std::fs::write(&future, r#"{"format_version":99}"#).unwrap();
        old(&future);
        assert!(disabled(&root, &[]).is_err());
        assert_eq!(
            std::fs::read_to_string(&future).unwrap(),
            r#"{"format_version":99}"#
        );
        std::fs::remove_dir_all(root).unwrap();
    }
}
