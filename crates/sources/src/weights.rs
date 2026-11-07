use crate::store::{lock, read, valid_key, write, RETENTION_SECONDS};
use crate::*;
use anyhow::ensure;
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
};

const HALF_LIFE_SECONDS: f64 = 30.0 * 86400.0;
const MAX_KEYS: usize = 4096;
const MAX_WEIGHT_BYTES: usize = 2 * MAX_BYTES;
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
#[derive(Serialize, Deserialize)]
struct State {
    version: u32,
    hosts: BTreeMap<String, BTreeMap<String, Observation>>,
    platforms: BTreeMap<String, BTreeMap<String, Observation>>,
}
impl Default for State {
    fn default() -> Self {
        Self {
            version: 1,
            hosts: BTreeMap::new(),
            platforms: BTreeMap::new(),
        }
    }
}
/// Immutable priors for a whole retrieval. No disk IO occurs in `weight`.
pub struct WeightSnapshot {
    state: State,
    time: u64,
}
impl WeightSnapshot {
    pub fn weight(&self, source: Source, host: &str, platform: &str) -> f64 {
        let observation = |map: &BTreeMap<String, BTreeMap<String, Observation>>, key: &str| {
            map.get(key)
                .and_then(|m| m.get(source.name()))
                .map(|v| v.value(self.time))
                .unwrap_or(1.0)
        };
        source.prior()
            * (observation(&self.state.hosts, host) * observation(&self.state.platforms, platform))
                .sqrt()
    }
}
/// Source priors with optional imported historical observations. Production does not
/// award credit: these are ranking hints, never learned grounding or confidence scores.
pub struct Weights {
    atlas: PathBuf,
}
impl Weights {
    pub fn open(atlas: impl AsRef<Path>) -> Self {
        Self {
            atlas: atlas.as_ref().to_owned(),
        }
    }
    /// Exactly one bounded weights read, under a nonblocking stable lock. Migrate the
    /// known unversioned envelope and remove expired keys before applying count/byte caps.
    pub fn snapshot(&self) -> Result<WeightSnapshot> {
        self.snapshot_at(now())
    }
    fn snapshot_at(&self, time: u64) -> Result<WeightSnapshot> {
        let path = self.atlas.join("source-weights.json");
        let _lock = lock(&path.with_extension("lock"))?;
        let value: Option<Value> = read(&path)?;
        let Some(mut value) = value else {
            return Ok(WeightSnapshot {
                state: State::default(),
                time,
            });
        };
        let legacy = value.get("version").is_none();
        ensure!(
            value.is_object(),
            "invalid weights envelope in {}; restore a backup or export and remove it",
            path.display()
        );
        if legacy {
            value["version"] = Value::from(1);
        }
        ensure!(value["version"].as_u64() == Some(1), "unsupported source weights version in {}; upgrade webjit or export and remove it to reset priors", path.display());
        let mut state: State = serde_json::from_value(value).with_context(|| {
            format!(
                "invalid weights in {}; restore a backup or export and remove it",
                path.display()
            )
        })?;
        let mut changed = legacy;
        for map in [&mut state.hosts, &mut state.platforms] {
            for (key, observations) in map.iter() {
                ensure!(
                    valid_key(key) && observations.len() <= 3,
                    "invalid weights provenance in {}; export and remove it to reset priors",
                    path.display()
                );
                for (source, obs) in observations {
                    ensure!(matches!(source.as_str(), "hydration" | "json_ld" | "sitemap") && obs.contribution.is_finite() && (0.0..=1.0).contains(&obs.contribution) && obs.updated_at <= time.saturating_add(86400), "invalid numeric weight or timestamp in {}; export and remove it to reset priors", path.display());
                }
            }
            for observations in map.values_mut() {
                let before = observations.len();
                observations
                    .retain(|_, obs| time.saturating_sub(obs.updated_at) <= RETENTION_SECONDS);
                changed |= before != observations.len();
            }
            let before = map.len();
            map.retain(|_, observations| !observations.is_empty());
            changed |= before != map.len();
            if map.len() > MAX_KEYS {
                let mut keys: Vec<_> = map
                    .iter()
                    .map(|(key, obs)| (updated_at(obs), key.clone()))
                    .collect();
                keys.sort();
                for (_, key) in keys.into_iter().take(map.len() - MAX_KEYS) {
                    map.remove(&key);
                }
                changed = true;
            }
        }
        let mut oldest: Vec<_> = state
            .hosts
            .iter()
            .map(|(key, obs)| (updated_at(obs), false, key.clone()))
            .chain(
                state
                    .platforms
                    .iter()
                    .map(|(key, obs)| (updated_at(obs), true, key.clone())),
            )
            .collect();
        oldest.sort();
        let mut oldest = oldest.into_iter();
        let bytes = loop {
            let bytes = serde_json::to_vec(&state)?;
            if bytes.len() <= MAX_WEIGHT_BYTES {
                break bytes;
            }
            // Evict oldest keys in small batches; a near-limit legacy file must
            // not trigger a full serialization/linear scan for each removed key.
            let batch = ((state.hosts.len() + state.platforms.len()) / 8).max(1);
            for (_, platform, key) in oldest.by_ref().take(batch) {
                if platform {
                    state.platforms.remove(&key);
                } else {
                    state.hosts.remove(&key);
                }
            }
            changed = true;
        };
        if changed {
            write(&path, &bytes)?;
        }
        Ok(WeightSnapshot { state, time })
    }
    /// Rank URL-scoped snapshots with one immutable set of priors.
    pub fn rank(&self, url: &str) -> Result<Vec<(FunctionBrief, f64)>> {
        let functions = crate::snapshots(&self.atlas, url)?;
        let snapshot = self.snapshot()?;
        let mut out: Vec<_> = functions
            .into_iter()
            .map(|f| {
                let mut weight = snapshot.weight(
                    f.provenance.source,
                    &f.provenance.host,
                    &f.provenance.platform,
                );
                if !f.discovery_only {
                    weight *= f.answer_weight / f.provenance.source.prior();
                }
                (f, weight)
            })
            .collect();
        out.sort_by(|a, b| b.1.total_cmp(&a.1).then_with(|| a.0.name.cmp(&b.0.name)));
        Ok(out)
    }
}
fn updated_at(observations: &BTreeMap<String, Observation>) -> u64 {
    observations
        .values()
        .map(|o| o.updated_at)
        .max()
        .unwrap_or(0)
}
pub fn rank(url: &str) -> Result<Vec<(FunctionBrief, f64)>> {
    Weights::open(webjit_core::atlas_dir()).rank(url)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::tests::Temp;
    use serde_json::json;
    use std::fs;
    #[test]
    fn legacy_weights_decay_migrate_gc_and_snapshot_never_rereads() {
        let temp = Temp::new();
        let path = temp.0.join("source-weights.json");
        fs::write(
            &path,
            serde_json::to_vec(&json!({
                "hosts":{"a.test":{"hydration":{"contribution":0.9,"updated_at":0}}}, "platforms":{}
            }))
            .unwrap(),
        )
        .unwrap();
        let weights = Weights::open(&temp.0);
        let snapshot = weights.snapshot_at(HALF_LIFE_SECONDS as u64).unwrap();
        assert!(
            (snapshot.weight(Source::Hydration, "a.test", "next") - 0.45_f64.sqrt()).abs() < 1e-9
        );
        assert_eq!(read::<Value>(&path).unwrap().unwrap()["version"], 1);
        fs::write(&path, "broken").unwrap();
        for _ in 0..100 {
            assert!(snapshot.weight(Source::Hydration, "a.test", "next") < 1.0);
        }
        assert!(weights.snapshot().is_err());
        let mut hosts = serde_json::Map::new();
        for i in 0..MAX_KEYS + 2 {
            hosts.insert(
                format!("h{i:04}.test"),
                json!({"hydration":{"contribution":0.5,"updated_at":now()}}),
            );
        }
        hosts.insert(
            "expired.test".into(),
            json!({"hydration":{"contribution":0.5,"updated_at":0}}),
        );
        fs::write(
            &path,
            serde_json::to_vec(&json!({"hosts":hosts,"platforms":{}})).unwrap(),
        )
        .unwrap();
        let state = weights.snapshot().unwrap();
        assert_eq!(state.state.hosts.len(), MAX_KEYS);
        assert!(!state.state.hosts.contains_key("expired.test"));
        assert_eq!(
            state.weight(Source::Hydration, "expired.test", "missing"),
            1.0
        );
        assert!(fs::metadata(path).unwrap().len() <= MAX_WEIGHT_BYTES as u64);
    }
    #[test]
    fn weights_gc_evicts_before_serialized_byte_cap() {
        let temp = Temp::new();
        let path = temp.0.join("source-weights.json");
        let mut map = serde_json::Map::new();
        for i in 0..MAX_KEYS {
            let key = format!("h{i:04}{}", "x".repeat(245));
            map.insert(
                key,
                json!({"hydration":{"contribution":0.5,"updated_at":now()}}),
            );
        }
        let value = json!({"version":1,"hosts":map,"platforms":map});
        fs::write(&path, serde_json::to_vec(&value).unwrap()).unwrap();
        assert!(fs::metadata(&path).unwrap().len() > MAX_WEIGHT_BYTES as u64);
        let weights = Weights::open(&temp.0).snapshot().unwrap();
        assert!(weights.state.hosts.len() + weights.state.platforms.len() < MAX_KEYS * 2);
        assert!(fs::metadata(path).unwrap().len() <= MAX_WEIGHT_BYTES as u64);
    }

    #[test]
    fn future_invalid_and_bad_provenance_weights_reject_without_rewriting() {
        let temp = Temp::new();
        let path = temp.0.join("source-weights.json");
        for value in [
            json!({"version":2,"hosts":{},"platforms":{}}),
            json!(42),
            json!({"hosts":{"../bad":{"hydration":{"contribution":0.5,"updated_at":0}}},"platforms":{}}),
            json!({"hosts":{"ok":{"hydration":{"contribution":2.0,"updated_at":0}}},"platforms":{}}),
            json!({"hosts":{"ok":{"unknown":{"contribution":0.5,"updated_at":0}}},"platforms":{}}),
            json!({"hosts":{"ok":{"hydration":{"contribution":0.5,"updated_at":u64::MAX}}},"platforms":{}}),
        ] {
            let bytes = serde_json::to_vec(&value).unwrap();
            fs::write(&path, &bytes).unwrap();
            assert!(Weights::open(&temp.0).snapshot().is_err());
            assert_eq!(fs::read(&path).unwrap(), bytes);
        }
    }
}
