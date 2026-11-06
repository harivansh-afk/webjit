use crate::*;
use fs2::FileExt;
use serde::de::DeserializeOwned;
use std::{
    collections::BTreeMap,
    fs::{self, OpenOptions},
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
};

const HALF_LIFE_SECONDS: f64 = 30.0 * 86400.0;
#[derive(Clone, Debug, Serialize, Deserialize)]
struct Observation {
    contribution: f64,
    updated_at: u64,
}
impl Observation {
    fn value(&self, time: u64) -> f64 {
        self.contribution
            * 2.0_f64.powf(-(time.saturating_sub(self.updated_at) as f64) / HALF_LIFE_SECONDS)
    }
}
#[derive(Default, Serialize, Deserialize)]
struct State {
    hosts: BTreeMap<String, BTreeMap<String, Observation>>,
    platforms: BTreeMap<String, BTreeMap<String, Observation>>,
}
/// Disk-backed per-host/platform contribution estimates. Missing evidence uses the
/// census prior. No answer text, row values or task contents enter the weight file.
pub struct Weights {
    atlas: PathBuf,
}
impl Weights {
    pub fn open(atlas: impl AsRef<Path>) -> Self {
        Self {
            atlas: atlas.as_ref().to_owned(),
        }
    }
    pub fn credit(&self, source: Source, host: &str, platform: &str, ok: bool) -> Result<()> {
        self.credit_at(source, host, platform, ok, now())
    }
    fn credit_at(
        &self,
        source: Source,
        host: &str,
        platform: &str,
        ok: bool,
        time: u64,
    ) -> Result<()> {
        anyhow::ensure!(
            !host.is_empty() && !platform.is_empty(),
            "credit needs host and platform provenance; use the emitted function provenance"
        );
        // URLs are never answer-bearing. A grounding caller cannot promote them.
        if source == Source::Sitemap {
            return Ok(());
        }
        update_json::<State, _>(&self.atlas.join("source-weights.json"), |state| {
            for observations in [
                state.hosts.entry(host.into()).or_default(),
                state.platforms.entry(platform.into()).or_default(),
            ] {
                let old = observations
                    .get(source.name())
                    .map(|v| v.value(time))
                    .unwrap_or(1.0);
                observations.insert(
                    source.name().into(),
                    Observation {
                        contribution: 0.9 * old + if ok { 0.1 } else { 0.0 },
                        updated_at: time,
                    },
                );
            }
            Ok(())
        })
    }
    pub fn weight(&self, source: Source, host: &str, platform: &str) -> Result<f64> {
        self.weight_at(source, host, platform, now())
    }
    fn weight_at(&self, source: Source, host: &str, platform: &str, time: u64) -> Result<f64> {
        let state: State = read_json(&self.atlas.join("source-weights.json"))?;
        Ok(weight(&state, source, host, platform, time))
    }
    /// URL-scoped snapshots only. Returns owned briefs so the consumer can merge them
    /// with AX/network entries without coupling source storage to program internals.
    pub fn rank(&self, url: &str) -> Result<Vec<(FunctionBrief, f64)>> {
        let url = http_url(url)?;
        let host = url.host_str().unwrap();
        let catalog: BTreeMap<String, Vec<FunctionBrief>> =
            read_json(&self.atlas.join(host).join("sources.json"))?;
        let state: State = read_json(&self.atlas.join("source-weights.json"))?;
        let mut out: Vec<_> = catalog
            .get(url.as_str())
            .into_iter()
            .flatten()
            .cloned()
            .map(|f| {
                let mut w = weight(
                    &state,
                    f.provenance.source,
                    &f.provenance.host,
                    &f.provenance.platform,
                    now(),
                );
                if !f.discovery_only {
                    w *= f.answer_weight / f.provenance.source.prior();
                }
                (f, w)
            })
            .collect();
        out.sort_by(|a, b| b.1.total_cmp(&a.1).then_with(|| a.0.name.cmp(&b.0.name)));
        Ok(out)
    }
}
fn weight(state: &State, source: Source, host: &str, platform: &str, time: u64) -> f64 {
    let h = state
        .hosts
        .get(host)
        .and_then(|m| m.get(source.name()))
        .map(|v| v.value(time))
        .unwrap_or(1.0);
    let p = state
        .platforms
        .get(platform)
        .and_then(|m| m.get(source.name()))
        .map(|v| v.value(time))
        .unwrap_or(1.0);
    source.prior() * (h * p).sqrt()
}
/// Grounding hook: call once per attempted grounding; false for unused/rejected rows.
pub fn credit(source: Source, host: &str, platform: &str, ok: bool) -> Result<()> {
    Weights::open(webjit_core::atlas_dir()).credit(source, host, platform, ok)
}
pub fn rank(url: &str) -> Result<Vec<(FunctionBrief, f64)>> {
    Weights::open(webjit_core::atlas_dir()).rank(url)
}
fn read_json<T: DeserializeOwned + Default>(path: &Path) -> Result<T> {
    match fs::read(path) {
        Ok(bytes) => {
            anyhow::ensure!(
                bytes.len() <= 32 * MAX_BYTES,
                "source store exceeds 32 MiB; prune old page snapshots"
            );
            serde_json::from_slice(&bytes).with_context(|| {
                format!(
                    "invalid source store {}; restore or remove this file",
                    path.display()
                )
            })
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(T::default()),
        Err(e) => Err(e)
            .with_context(|| format!("cannot read {}; check atlas permissions", path.display())),
    }
}
/// Serialize read-modify-write across processes and rename atomically. Lock files are
/// intentionally stable; removing one would let different processes lock different inodes.
pub(crate) fn update_json<
    T: DeserializeOwned + Serialize + Default,
    F: FnOnce(&mut T) -> Result<()>,
>(
    path: &Path,
    update: F,
) -> Result<()> {
    let parent = path
        .parent()
        .context("source store has no parent directory")?;
    fs::create_dir_all(parent)?;
    let lock = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(path.with_extension("lock"))?;
    lock.lock_exclusive()
        .context("cannot lock source store; check atlas permissions")?;
    let mut state: T = read_json(path)?;
    update(&mut state)?;
    let bytes = serde_json::to_vec_pretty(&state)?;
    anyhow::ensure!(
        bytes.len() <= 32 * MAX_BYTES,
        "source store exceeds 32 MiB; prune old page snapshots"
    );
    static SEQ: AtomicU64 = AtomicU64::new(0);
    let tmp = path.with_extension(format!(
        "{}-{}.tmp",
        std::process::id(),
        SEQ.fetch_add(1, Ordering::Relaxed)
    ));
    let result = (|| -> Result<()> {
        use std::{io::Write, os::unix::fs::OpenOptionsExt};
        let mut file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(&tmp)?;
        file.write_all(&bytes)?;
        file.sync_all()?;
        fs::rename(&tmp, path)?;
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
    fn contribution_decay_host_platform_and_reload() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../.local/tmp")
            .join(format!("webjit-source-weights-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let weights = Weights::open(&root);
        let s = Source::Hydration;
        assert_eq!(weights.weight_at(s, "a.test", "next", 0).unwrap(), 1.0);
        weights.credit_at(s, "a.test", "next", false, 0).unwrap();
        assert!((weights.weight_at(s, "a.test", "next", 0).unwrap() - 0.9).abs() < 1e-9);
        assert!((weights.weight_at(s, "b.test", "next", 0).unwrap() - 0.9_f64.sqrt()).abs() < 1e-9);
        assert_eq!(weights.weight_at(s, "b.test", "nuxt", 0).unwrap(), 1.0);
        weights.credit_at(s, "a.test", "next", true, 0).unwrap();
        assert!(
            (Weights::open(&root)
                .weight_at(s, "a.test", "next", 0)
                .unwrap()
                - 0.91)
                .abs()
                < 1e-9
        );
        assert!(
            (weights
                .weight_at(s, "a.test", "next", HALF_LIFE_SECONDS as u64)
                .unwrap()
                - 0.455)
                .abs()
                < 1e-9
        );
        weights
            .credit_at(Source::Sitemap, "a.test", "next", true, 0)
            .unwrap();
        assert_eq!(
            weights
                .weight_at(Source::Sitemap, "a.test", "next", 0)
                .unwrap(),
            0.5
        );
        fs::write(root.join("source-weights.json"), "broken").unwrap();
        assert!(weights.credit_at(s, "a.test", "next", true, 0).is_err());
        assert_eq!(
            fs::read_to_string(root.join("source-weights.json")).unwrap(),
            "broken"
        );
        fs::remove_dir_all(root).unwrap();
    }
}
