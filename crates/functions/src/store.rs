use crate::*;
use anyhow::{ensure, Context, Result};
use serde_json::{json, Value};
use std::os::{
    fd::AsRawFd,
    unix::fs::{OpenOptionsExt, PermissionsExt},
};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs::{File, OpenOptions},
    path::{Path, PathBuf},
};
use webjit_core::storage::{create_private_dir, read_json_bounded, write_private_atomic};

#[derive(Clone, Copy, Debug)]
pub struct Limits {
    pub functions: usize,
    pub bytes: u64,
}
impl Default for Limits {
    fn default() -> Self {
        Self {
            functions: 5000,
            bytes: 16 * 1024 * 1024,
        }
    }
}
pub struct Store {
    root: PathBuf,
    limits: Limits,
}
#[derive(Debug, Default)]
pub struct ImportReport {
    pub imported: usize,
    pub unproven: usize,
}
struct Lock(File);
impl Drop for Lock {
    fn drop(&mut self) {
        unsafe {
            libc::flock(self.0.as_raw_fd(), libc::LOCK_UN);
        }
    }
}
fn lock(path: &Path) -> Result<Lock> {
    let file = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .mode(0o600)
        .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
        .open(path)
        .with_context(|| format!("cannot open {}; check ownership and retry", path.display()))?;
    ensure!(
        file.metadata()?.is_file(),
        "lock {} is not a file; move it aside and retry",
        path.display()
    );
    file.set_permissions(std::fs::Permissions::from_mode(0o600))?;
    ensure!(
        unsafe { libc::flock(file.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) } == 0,
        "function store lock {} is busy or unavailable; retry after the other operation finishes",
        path.display()
    );
    Ok(Lock(file))
}
pub(crate) fn scope_key(scope: &Scope) -> Result<&str> {
    let key = match scope {
        Scope::Host(k) | Scope::Platform(k) => k.as_str(),
    };
    ensure!(
        !key.is_empty()
            && key.len() <= 253
            && !key.starts_with('.')
            && key
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-' | b'_')),
        "invalid function scope {key:?}; supply a canonical host or platform id"
    );
    if let Scope::Host(_) = scope {
        if let Some(hex) = key.strip_prefix("ipv6_") {
            ensure!(
                hex.len() == 32
                    && hex
                        .bytes()
                        .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase()),
                "invalid IPv6 host key; use core::url::site_key"
            );
        } else {
            ensure!(
                webjit_core::url::site_key(&format!("https://{key}"))? == key,
                "noncanonical function host; use core::url::site_key"
            );
        }
    }
    Ok(key)
}
impl Store {
    pub fn open(root: impl AsRef<Path>) -> Self {
        Self {
            root: root.as_ref().to_owned(),
            limits: Limits::default(),
        }
    }
    pub fn with_limits(mut self, limits: Limits) -> Self {
        self.limits = limits;
        self
    }
    fn dir(&self, scope: &Scope) -> Result<PathBuf> {
        let key = scope_key(scope)?;
        Ok(match scope {
            Scope::Host(_) => self.root.join(key),
            Scope::Platform(_) => self.root.join(".platforms").join(key),
        })
    }
    pub fn load(&self, scope: &Scope) -> Result<Document> {
        let path = self.dir(scope)?.join("functions.json");
        // Refuse symlinked ancestors, without mutating a read-only/missing store.
        for p in path.ancestors() {
            match std::fs::symlink_metadata(p) {
                Ok(m) => ensure!(
                    !m.file_type().is_symlink(),
                    "{} is a symlink; use a real atlas directory",
                    p.display()
                ),
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
                Err(e) => return Err(e.into()),
            }
        }
        let value: Option<Value> = read_json_bounded(&path, self.limits.bytes)?;
        let Some(value) = value else {
            return Ok(Document::default());
        };
        ensure!(value["format_version"].as_u64()==Some(u64::from(FORMAT_VERSION)),"unsupported functions format in {}; upgrade webjit or move the original aside and re-ingest",path.display());
        let doc: Document = serde_json::from_value(value).with_context(|| {
            format!(
                "invalid functions in {}; preserve it and re-ingest the original inputs",
                path.display()
            )
        })?;
        ensure!(
            doc.functions.len() <= self.limits.functions,
            "too many functions in {}; increase the configured cap or prune it",
            path.display()
        );
        let mut ids = BTreeSet::new();
        for f in &doc.functions {
            f.validate()?;
            ensure!(
                f.scope == *scope && ids.insert(&f.id),
                "mismatched scope or duplicate id in {}; preserve it and re-ingest",
                path.display()
            );
        }
        Ok(doc)
    }
    pub fn upsert(&self, f: Function) -> Result<()> {
        f.validate()?;
        ensure!(
            self.limits.functions > 0
                && serde_json::to_vec_pretty(&Document {
                    format_version: FORMAT_VERSION,
                    functions: vec![f.clone()]
                })?
                .len() as u64
                    <= self.limits.bytes,
            "function exceeds retention limits; increase the cap or shorten the function"
        );
        self.update(
            &f.scope.clone(),
            |doc| {
                if let Some(old) = doc.functions.iter_mut().find(|old| old.id == f.id) {
                    let stats = old.stats.clone();
                    let disabled = old.disabled_on_hosts.clone();
                    let linked = old.evidence_linked;
                    let named = old.named;
                    let name = old.name.clone();
                    *old = f;
                    old.stats = stats;
                    old.disabled_on_hosts = disabled;
                    old.evidence_linked |= linked;
                    old.named |= named;
                    if named {
                        old.name = name;
                    }
                } else {
                    doc.functions.push(f);
                }
                Ok(())
            },
            true,
        )
    }
    /// Counts calls, including failures, and updates LRU atomically under the scope lock.
    pub fn record(&self, scope: &Scope, id: &str, success: bool, timestamp: u64) -> Result<()> {
        self.update(
            scope,
            |doc| {
                let f = doc
                    .functions
                    .iter_mut()
                    .find(|f| f.id == id)
                    .context("unknown function id; reload the function catalog")?;
                f.stats.uses = f.stats.uses.saturating_add(1);
                f.stats.last_used = Some(f.stats.last_used.unwrap_or(0).max(timestamp));
                if success {
                    f.stats.successes = f.stats.successes.saturating_add(1);
                    f.stats.last_success = Some(f.stats.last_success.unwrap_or(0).max(timestamp));
                } else {
                    f.stats.failures = f.stats.failures.saturating_add(1);
                }
                Ok(())
            },
            false,
        )
    }
    /// Persist the transport that actually passed its live contract.
    pub fn remember_tier(&self, scope: &Scope, id: &str, tier: &str) -> Result<()> {
        ensure!(
            matches!(tier, "process" | "page" | "program" | "http"),
            "invalid function tier; reload the catalog"
        );
        self.update(
            scope,
            |doc| {
                let f = doc
                    .functions
                    .iter_mut()
                    .find(|f| f.id == id)
                    .context("unknown function; reload the catalog")?;
                f.stats.tier = Some(tier.into());
                Ok(())
            },
            false,
        )
    }
    /// Every function in the atlas. Directories whose name is not a canonical
    /// scope key (for example `www.host` written by an earlier release) are
    /// skipped rather than failing every catalog-wide operation.
    pub fn all(&self) -> Result<Vec<Function>> {
        let mut out = Vec::new();
        for dir in directories(&self.root)? {
            let scope = Scope::Host(dir.file_name().unwrap().to_string_lossy().into());
            if scope_key(&scope).is_err() {
                continue;
            }
            out.extend(self.load(&scope)?.functions);
        }
        for dir in directories(&self.root.join(".platforms"))? {
            let scope = Scope::Platform(dir.file_name().unwrap().to_string_lossy().into());
            if scope_key(&scope).is_err() {
                continue;
            }
            out.extend(self.load(&scope)?.functions);
        }
        Ok(out)
    }
    fn update(
        &self,
        scope: &Scope,
        change: impl FnOnce(&mut Document) -> Result<()>,
        evict: bool,
    ) -> Result<()> {
        let dir = self.dir(scope)?;
        create_private_dir(&self.root)?;
        if matches!(scope, Scope::Platform(_)) {
            create_private_dir(&self.root.join(".platforms"))?;
        }
        create_private_dir(&dir)?;
        let _lock = lock(&dir.join(".functions.lock"))?;
        let mut doc = self.load(scope)?;
        change(&mut doc)?;
        for f in &doc.functions {
            f.validate()?;
            scope_key(&f.scope)?;
        }
        doc.functions.sort_by(|a, b| {
            let recent = |f: &Function| {
                f.stats
                    .last_used
                    .or(f.stats.last_success)
                    .unwrap_or(f.stats.created)
            };
            recent(b)
                .cmp(&recent(a))
                .then(b.stats.uses.cmp(&a.stats.uses))
                .then(a.id.cmp(&b.id))
        });
        if evict {
            doc.functions.truncate(self.limits.functions);
        }
        ensure!(
            doc.functions.len() <= self.limits.functions,
            "function cap would discard imported functions; raise the cap before importing"
        );
        let bytes = loop {
            let bytes = serde_json::to_vec_pretty(&doc)?;
            if bytes.len() as u64 <= self.limits.bytes {
                break bytes;
            }
            ensure!(evict && doc.functions.len()>1,"function data exceeds the byte cap; raise the cap or shorten the source before importing");
            doc.functions.pop();
        };
        doc.functions.sort_by(|a, b| a.id.cmp(&b.id));
        // Serialize after deterministic disk ordering.
        drop(bytes);
        write_private_atomic(
            &dir.join("functions.json"),
            &serde_json::to_vec_pretty(&doc)?,
        )
    }
    /// Load only the current host and its trusted platform, or published platform
    /// descriptors for an unknown host. No IO takes place during Catalog::rank.
    pub fn catalog(&self, url: &str) -> Result<Catalog> {
        let parsed = webjit_core::url::parse_http_url(url)?;
        let host = webjit_core::url::site_key_for_url(&parsed)?;
        let mut functions = self.load(&Scope::Host(host.clone()))?.functions;
        let path = self.root.join(&host).join("platform.json");
        let identities: Option<Value> = read_json_bounded(&path, 512 * 1024)?;
        let identity = identities
            .as_ref()
            .and_then(|v| v.get(parsed.origin().ascii_serialization()));
        let platform = identity
            .filter(|v| v["conflicted"] != true)
            .and_then(|v| v["id"].as_str());
        let mut platforms = BTreeMap::new();
        if let Some(p) = platform {
            functions.extend(self.load(&Scope::Platform(p.into()))?.functions);
            platforms.insert(host, p.to_string());
        } else if functions.is_empty() {
            for dir in directories(&self.root.join(".platforms"))? {
                let scope =
                    Scope::Platform(dir.file_name().unwrap().to_string_lossy().into_owned());
                functions.extend(
                    self.load(&scope)?
                        .functions
                        .into_iter()
                        .filter(|f| f.kind == Kind::Published),
                );
            }
        }
        let mut catalog = Catalog::new(functions, platforms)?;
        // Priors are read once; ranking remains pure and deterministic at snapshot time.
        catalog.apply_source_weights(&sources::Weights::open(&self.root).snapshot()?, url)?;
        Ok(catalog)
    }
    /// Idempotent, non-destructive registry migration. All files are staged before
    /// writing; malformed/future entries abort explicitly. Originals remain untouched.
    pub fn import_registry(&self, root: impl AsRef<Path>) -> Result<ImportReport> {
        let mut grouped: BTreeMap<Scope, Vec<Function>> = BTreeMap::new();
        let mut report = ImportReport::default();
        for dir in directories(root.as_ref())? {
            for entry in std::fs::read_dir(&dir)? {
                let path = entry?.path();
                if path.extension().is_none_or(|e| e != "json") {
                    continue;
                }
                let raw: Value = read_json_bounded(&path, 256 * 1024)?
                    .context("registry entry disappeared; retry the import")?;
                let mut f = legacy(&raw).with_context(|| {
                    format!(
                        "cannot import {}; preserve the original and repair its metadata",
                        path.display()
                    )
                })?;
                // Stable identity is the legacy file name, not mutable counters/evidence.
                f.id = id(&(dir.file_name(), path.file_name()));
                report.imported += 1;
                report.unproven += usize::from(!f.contract.proven);
                grouped.entry(f.scope.clone()).or_default().push(f);
            }
        }
        // Preflight every scope so ordinary cap errors cannot cause partial import.
        for (scope, incoming) in &grouped {
            let mut doc = self.load(scope)?;
            merge_import(&mut doc, incoming);
            ensure!(doc.functions.len()<=self.limits.functions && serde_json::to_vec_pretty(&doc)?.len() as u64<=self.limits.bytes,"registry import exceeds function retention limits; increase limits before importing so no capabilities are lost");
        }
        for (scope, incoming) in grouped {
            self.update(
                &scope,
                |doc| {
                    merge_import(doc, &incoming);
                    Ok(())
                },
                false,
            )?;
        }
        Ok(report)
    }
}
fn merge_import(doc: &mut Document, incoming: &[Function]) {
    for f in incoming {
        if !doc.functions.iter().any(|old| old.id == f.id) {
            doc.functions.push(f.clone());
        }
    }
}
fn directories(root: &Path) -> Result<Vec<PathBuf>> {
    let entries = match std::fs::read_dir(root) {
        Ok(e) => e,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(vec![]),
        Err(e) => return Err(e.into()),
    };
    let mut paths = vec![];
    for e in entries {
        let e = e?;
        if e.file_name().to_string_lossy().starts_with('.') {
            continue;
        }
        ensure!(
            !e.file_type()?.is_symlink(),
            "symlink in {}; move it aside before importing",
            root.display()
        );
        if e.file_type()?.is_dir() {
            paths.push(e.path());
        }
    }
    paths.sort();
    Ok(paths)
}
fn legacy(raw: &Value) -> Result<Function> {
    ensure!(raw.is_object(), "registry entry must be an object");
    for (key, max) in [
        ("schema_version", 1),
        ("evidence_version", 1),
        ("contract_version", 4),
    ] {
        ensure!(
            raw.get(key)
                .is_none_or(|v| v.as_u64().is_some_and(|n| n <= max)),
            "future/invalid registry {key}; upgrade webjit before importing"
        );
    }
    let host = raw["site"].as_str().context("registry entry lacks site")?;
    scope_key(&Scope::Host(host.into()))?;
    let task = raw["goal_template"]
        .as_str()
        .context("registry entry lacks goal_template")?;
    let source = raw["program"]
        .as_str()
        .context("registry entry lacks program")?;
    let proof: BTreeMap<String, String> = raw
        .get("proof_summary")
        .filter(|v| !v.is_null())
        .map(|v| serde_json::from_value(v.clone()))
        .transpose()?
        .unwrap_or_default();
    let slots = raw["params"]
        .as_object()
        .context("registry entry params must be an object")?
        .iter()
        .map(|(name, value)| Param {
            name: name.clone(),
            r#type: Type::Str,
            default: Some(value.clone()),
            slot: Some(Slot {
                literal: json!(format!("{{{name}}}")),
            }),
        })
        .collect();
    let writes: Vec<WriteKind> = raw
        .get("writes")
        .map(|v| serde_json::from_value(v.clone()))
        .transpose()?
        .unwrap_or_else(|| vec![WriteKind::Unknown]);
    let mut post = vec![];
    for key in proof.keys() {
        if let Some(value) = key.strip_prefix("__webjit_write_contracts:") {
            post = serde_json::from_str(value).context("invalid legacy effect contract")?;
        }
    }
    let proven = raw["schema_version"] == 1
        && raw["evidence_version"] == 1
        && raw["contract_version"] == 4
        && raw["language"] == "py"
        && webjit_program::runtime_replay_eligible(&proof)
        && proof
            .iter()
            .all(|(k, v)| !k.is_empty() && matches!(v.as_str(), "read" | "guard"))
        && !writes.contains(&WriteKind::Unknown)
        && (writes.is_empty()
            || (!post.is_empty()
                && post.iter().all(|effect: &Value| {
                    (effect["identity"].is_string()
                        || effect["identity"].is_object()
                        || effect["identity"].is_array())
                        && !effect["effect"].is_null()
                })));
    let created = raw["created"]
        .as_str()
        .and_then(|s| s.strip_prefix("unix:"))
        .and_then(|s| s.parse().ok())
        .unwrap_or(0);
    let successes = raw["ok"].as_u64().unwrap_or(0);
    let failures = raw["fail"].as_u64().unwrap_or(0);
    let f = Function {
        id: id(raw),
        name: crate::types::snake(&format!(
            "{}_{}",
            task.split_whitespace()
                .filter(|w| !w.contains("://"))
                .collect::<Vec<_>>()
                .join(" "),
            proof
                .iter()
                .filter(|(_, v)| v.as_str() == "read")
                .map(|(k, _)| k.as_str())
                .collect::<Vec<_>>()
                .join("_")
        )),
        named: false,
        evidence_linked: false,
        kind: Kind::Program,
        scope: Scope::Host(host.into()),
        signature: Signature { params: slots },
        returns: Returns::Scalar(Type::Any),
        docstring: Docstring {
            summary: task.split_whitespace().collect::<Vec<_>>().join(" "),
            task: task.into(),
        },
        sample: None,
        contract: Contract {
            pre_guards: proof,
            post_effect: post,
            write_kinds: writes,
            idempotency: Idempotency::Unknown,
            proven,
        },
        stats: Stats {
            successes,
            failures,
            created,
            last_success: None,
            uses: successes.saturating_add(failures),
            last_used: None,
            tier: None,
        },
        origin: Origin::Program {
            source: source.into(),
            evidence: raw["proof_summary"].clone(),
            effect_reports: vec![],
            registry: Some(raw.clone()),
        },
        page_types: BTreeSet::new(),
        disabled_on_hosts: BTreeSet::new(),
        source_weight: 1.0,
        replay_blocked: None,
    };
    f.validate()?;
    Ok(f)
}
