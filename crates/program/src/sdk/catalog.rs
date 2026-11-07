use super::*;
fn host_dir(root: &Path, url: &url::Url) -> Result<std::path::PathBuf, String> {
    let host = webjit_core::url::site_key_for_url(url).map_err(|e| e.to_string())?;
    let canonical = root.join(host);
    let raw = url.host_str().ok_or("site URL needs a host")?;
    // Read legacy aliases without destroying them. New compiler output always
    // uses the canonical key; never mix exact-origin transport grants.
    let legacy = root.join(raw);
    Ok(
        if canonical.join("endpoints.json").exists() || !legacy.join("endpoints.json").exists() {
            canonical
        } else {
            legacy
        },
    )
}
impl Sdk {
    pub fn load(root: &Path, url: &str) -> Result<Option<Self>, String> {
        if let Ok(parsed) = url::Url::parse(url) {
            if matches!(parsed.scheme(), "http" | "https") && parsed.host_str().is_some() {
                let path = host_dir(root, &parsed)?.join("endpoints.json");
                if std::fs::metadata(&path).is_ok_and(|m| m.len() > ATLAS_BYTES as u64) {
                    eprintln!(
                        "SDK skipped: {} exceeds 8 MiB; recompile this host from fresh recordings",
                        path.display()
                    );
                    return Ok(None);
                }
            }
        }
        Self::load_inner(root, url)
    }

    fn load_inner(root: &Path, url: &str) -> Result<Option<Self>, String> {
        let Ok(url) = url::Url::parse(url) else {
            return Ok(None);
        };
        if !matches!(url.scheme(), "http" | "https") {
            return Ok(None);
        }
        let Some(host) = url.host_str() else {
            return Ok(None);
        };
        let dir = host_dir(root, &url)?;
        validate_descriptor(&dir)?;
        let mut endpoints = Vec::new();
        let mut origins = vec![url.origin().ascii_serialization()];
        if dir.join("sdk.py").is_file() {
            if !dir.join("sdk_monty.py").exists() && !dir.join("sdk.monty.py").exists() {
                return Err(format!("SDK {host}: missing Monty target"));
            }
            let metadata = read_optional(&dir.join("endpoints.json"))?;
            endpoints = endpoints_from(&metadata, &dir.join("endpoints.json"))?;
            origins.extend(atlas_origins(&metadata));
        }
        origins.sort();
        origins.dedup();
        for e in &mut endpoints {
            e["observed_origins"] = serde_json::json!(origins);
            let id = e["id"].as_str().unwrap_or("");
            if !id.is_empty() && id.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
                let endpoint_url = url::Url::parse(e["origin"].as_str().unwrap_or(""))
                    .unwrap_or_else(|_| url.clone());
                let disabled = dir.join("disabled").join(format!(
                    "{id}-{}-{}.json",
                    endpoint_url.scheme(),
                    endpoint_url.port_or_known_default().unwrap_or(0)
                ));
                if !read_disabled(&disabled)?[e["origin"].as_str().unwrap_or("")].is_null() {
                    e["generated"] = serde_json::json!(false);
                }
                e["_disabled_file"] = serde_json::json!(disabled);
            }
        }
        let identities = read_optional(&dir.join("platform.json"))?;
        validate_map(&identities, &dir.join("platform.json"), false)?;
        let identity = &identities[url.origin().ascii_serialization()];
        if let Some(platform) = identity["id"].as_str().filter(|id| {
            !id.is_empty()
                && id.chars().all(|c| c.is_ascii_lowercase() || c == '-')
                && identity["confidence"].as_u64().unwrap_or(0) >= 90
        }) {
            let shared_dir = root.join(".platforms").join(platform);
            validate_descriptor(&shared_dir)?;
            let shared_path = shared_dir.join("endpoints.json");
            let shared = read_optional(&shared_path)?;
            let shared = if shared.is_null() {
                Vec::new()
            } else {
                endpoints_from(&shared, &shared_path)?
            };
            for e in &shared {
                if e["generated"] != true
                    || e["method"] != "GET"
                    || e["response_format"] != "json"
                    || endpoints
                        .iter()
                        .any(|h| h["function"] == e["function"] || h["id"] == e["id"])
                {
                    continue;
                }
                let id = e["id"].as_str().unwrap_or("");
                if id.is_empty() || !id.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
                    continue;
                }
                let disabled = dir.join("disabled").join(format!(
                    "{id}-{}-{}.json",
                    url.scheme(),
                    url.port_or_known_default().unwrap_or(0)
                ));
                let failures = read_disabled(&disabled)?;
                if !failures[url.origin().ascii_serialization()].is_null() {
                    continue;
                }
                let mut bound = e.clone();
                bound["origin"] = serde_json::json!(url.origin().ascii_serialization());
                bound["page_origin"] = bound["origin"].clone();
                bound["observed_origins"] = serde_json::json!(origins);
                // Never import headers, source-host examples, or source-host origin grants.
                bound["examples"] = serde_json::json!([]);
                bound["platform"] = serde_json::json!(platform);
                bound["_disabled_file"] = serde_json::json!(disabled);
                endpoints.push(bound);
            }
        }
        if endpoints.is_empty() {
            return Ok(None);
        }
        let source = prelude(&endpoints)?;
        Ok(Some(Self { source, endpoints }))
    }
    pub fn from_user_dir(url: &str) -> Result<Option<Self>, String> {
        let root = webjit_core::atlas_dir();
        Self::load(&root, url)
    }
    /// Origin policy is independent of whether SDK execution is enabled.
    pub fn origins_from_user_dir(url: &str) -> Vec<String> {
        let Ok(url) = url::Url::parse(url) else {
            return vec![];
        };
        let root = webjit_core::atlas_dir();
        let Ok(dir) = host_dir(&root, &url) else {
            return vec![];
        };
        if validate_descriptor(&dir).is_err() {
            return vec![];
        }
        let path = dir.join("endpoints.json");
        read_optional(&path)
            .ok()
            .and_then(|value| {
                endpoints_from(&value, &path).ok()?;
                Some(atlas_origins(&value))
            })
            .unwrap_or_default()
    }
    pub fn allowed_origins(&self) -> Vec<String> {
        let mut origins: Vec<_> = self
            .endpoints
            .iter()
            .flat_map(|e| e["observed_origins"].as_array().into_iter().flatten())
            .filter_map(|v| v.as_str().map(str::to_owned))
            .collect();
        origins.sort();
        origins.dedup();
        origins
    }
}
pub(super) fn read_optional(path: &Path) -> Result<Value, String> {
    use std::io::Read;
    match std::fs::File::open(path) {
        Ok(file) => {
            let mut bytes = Vec::new();
            file.take((ATLAS_BYTES + 1) as u64)
                .read_to_end(&mut bytes)
                .map_err(|e| format!("{}: {e}", path.display()))?;
            if bytes.len() > ATLAS_BYTES {
                return Err(format!(
                    "{}: atlas metadata exceeds 8 MiB; recompile this host from fresh recordings",
                    path.display()
                ));
            }
            let value: Value = serde_json::from_slice(&bytes).map_err(|e| format!("{}: invalid SDK JSON: {e}; preserve this file and recompile the host from fresh recordings", path.display()))?;
            if value.is_null() {
                return Err(malformed(path, "$", "expected metadata, found null"));
            }
            Ok(value)
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Value::Null),
        Err(e) => Err(format!("{}: {e}", path.display())),
    }
}
/// Matches the compiler's host lock, then a stable endpoint lock. Never unlink locks.
/// Ingestion owns the host lock; all re-enable callers must also use lock_disable_marker.
pub(super) fn disable_platform(path: &Path, origin: &str, reason: &str) -> Result<(), String> {
    use std::{
        io::Write,
        os::unix::fs::{OpenOptionsExt, PermissionsExt},
    };
    let parent = path
        .parent()
        .ok_or("missing disable directory; recompile this host")?;
    std::fs::create_dir_all(parent)
        .map_err(|e| format!("{}: {e}; check atlas permissions", parent.display()))?;
    // Adapters/tests may supply a marker outside the atlas disabled/ directory.
    let host = if parent.file_name().is_some_and(|n| n == "disabled") {
        parent.parent().unwrap_or(parent)
    } else {
        parent
    };
    let _host_lock = open_lock(&host.join(".compile.lock"))?;
    let _endpoint_lock = lock_disable_marker(path)?;
    let mut failures = read_disabled(path)?;
    if failures.is_null() {
        failures = serde_json::json!({});
    }
    failures
        .as_object_mut()
        .ok_or("SDK disabled state must be an object; recompile this host")?
        .insert(origin.to_owned(), serde_json::json!(reason));
    let bytes = serde_json::to_vec_pretty(&failures).map_err(|e| e.to_string())?;
    if bytes.len() > ATLAS_BYTES {
        return Err(format!(
            "{}: disabled SDK state exceeds 8 MiB; recompile this host",
            path.display()
        ));
    }
    static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let tmp = path.with_extension(format!(
        "{}-{}.tmp",
        std::process::id(),
        NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
    ));
    let mut created = false;
    let result = (|| -> std::io::Result<()> {
        let mut output = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(&tmp)?;
        created = true;
        output.set_permissions(std::fs::Permissions::from_mode(0o600))?;
        output.write_all(&bytes)?;
        output.sync_all()?;
        std::fs::rename(&tmp, path)?;
        std::fs::File::open(parent)?.sync_all()
    })();
    if created && result.is_err() {
        let _ = std::fs::remove_file(&tmp);
    }
    result.map_err(|e| {
        format!(
            "{}: cannot save disabled SDK state: {e}; check atlas permissions and retry",
            path.display()
        )
    })
}

pub(super) fn read_disabled(path: &Path) -> Result<Value, String> {
    let value = read_optional(path)?;
    validate_map(&value, path, true)?;
    Ok(value)
}

fn malformed(path: &Path, at: &str, reason: &str) -> String {
    format!("{}: invalid SDK metadata at {at}: {reason}; preserve this file and recompile the host from fresh recordings", path.display())
}
// Compiler ABI: format.json is the detached envelope; maps, wrapped catalogs
// and shared endpoint records may also carry these version fields. Missing
// fields on legacy payloads are valid, but present fields must be known integers.
fn validate_versions(value: &Value, path: &Path, at: &str) -> Result<(), String> {
    for field in ["format_version", "sdk_abi"] {
        if let Some(version) = value.get(field) {
            if version.as_u64() != Some(1) {
                return Err(malformed(
                    path,
                    &format!("{at}.{field}"),
                    "unsupported format version or SDK ABI; expected 1",
                ));
            }
        }
    }
    Ok(())
}

fn validate_descriptor(dir: &Path) -> Result<(), String> {
    let path = dir.join("format.json");
    let descriptor = read_optional(&path)?;
    if descriptor.is_null() {
        return Ok(()); // Legacy catalogs have no detached descriptor.
    }
    validate_versions(&descriptor, &path, "$")?;
    if !descriptor.is_object()
        || descriptor["format_version"].as_u64() != Some(1)
        || descriptor["sdk_abi"].as_u64() != Some(1)
        || descriptor["metadata"] != "endpoints.json"
    {
        return Err(malformed(
            &path,
            "$",
            "expected format_version=1, sdk_abi=1 and metadata=endpoints.json",
        ));
    }
    Ok(())
}

fn validate_map(value: &Value, path: &Path, disabled: bool) -> Result<(), String> {
    if value.is_null() {
        return Ok(());
    }
    let entries = value
        .as_object()
        .ok_or_else(|| malformed(path, "$", "expected an origin map"))?;
    validate_versions(value, path, "$")?;
    for (origin, v) in entries {
        if matches!(origin.as_str(), "format_version" | "sdk_abi") {
            continue;
        }
        if disabled && !v.is_string() || !disabled && !v.is_object() {
            return Err(malformed(
                path,
                origin,
                if disabled {
                    "expected a disable reason string"
                } else {
                    "expected a platform identity object"
                },
            ));
        }
    }
    Ok(())
}

pub(super) fn endpoints_from(metadata: &Value, path: &Path) -> Result<Vec<Value>, String> {
    validate_versions(metadata, path, "$")?;
    if let Some(version) = metadata.get("version") {
        if version.as_u64() != Some(1) {
            return Err(malformed(path, "version", "unsupported format version"));
        }
    }
    if let Some(origins) = metadata.get("origins") {
        if !origins
            .as_array()
            .is_some_and(|a| a.iter().all(Value::is_string))
        {
            return Err(malformed(path, "origins", "expected origin strings"));
        }
    }
    let endpoints = metadata
        .as_array()
        .or_else(|| metadata.get("endpoints").and_then(Value::as_array))
        .ok_or_else(|| {
            malformed(
                path,
                "$",
                "expected an endpoint array or an object containing endpoints",
            )
        })?;
    validate_endpoints(endpoints, path)?;
    Ok(endpoints.clone())
}

pub(super) fn validate_endpoints(endpoints: &[Value], path: &Path) -> Result<(), String> {
    if endpoints.len() > 4096 {
        return Err(malformed(path, "endpoints", "more than 4096 endpoints"));
    }
    for (i, endpoint) in endpoints.iter().enumerate() {
        let at = format!("endpoints[{i}]");
        let object = endpoint
            .as_object()
            .ok_or_else(|| malformed(path, &at, "expected an endpoint object"))?;
        validate_versions(endpoint, path, &at)?;
        if object.get("generated").is_some_and(|v| !v.is_boolean()) {
            return Err(malformed(path, &at, "generated must be a boolean"));
        }
        for key in ["origins", "observed_origins"] {
            if let Some(origins) = object.get(key) {
                if !origins
                    .as_array()
                    .is_some_and(|a| a.iter().all(Value::is_string))
                {
                    return Err(malformed(
                        path,
                        &format!("{at}.{key}"),
                        "expected origin strings",
                    ));
                }
            }
        }
        if endpoint["generated"] != true {
            continue;
        }
        for key in ["id", "function", "method", "template"] {
            let Some(text) = endpoint[key].as_str().filter(|s| !s.is_empty()) else {
                return Err(malformed(
                    path,
                    &format!("{at}.{key}"),
                    "expected a nonempty string",
                ));
            };
            if text.len() > 16 * 1024 {
                return Err(malformed(
                    path,
                    &format!("{at}.{key}"),
                    "string exceeds 16 KiB",
                ));
            }
        }
        if !super::prelude::identifier(endpoint["function"].as_str().unwrap_or("")) {
            return Err(malformed(
                path,
                &format!("{at}.function"),
                "expected a Python identifier",
            ));
        }
        let id = endpoint["id"].as_str().unwrap_or("");
        if !id.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
            return Err(malformed(
                path,
                &format!("{at}.id"),
                "expected an alphanumeric endpoint ID",
            ));
        }
        for key in ["response_schema", "graphql"] {
            if let Some(value) = endpoint.get(key).filter(|v| !v.is_null()) {
                if !value.is_object() {
                    return Err(malformed(
                        path,
                        &format!("{at}.{key}"),
                        "expected an object",
                    ));
                }
            }
        }
        if let Some(examples) = endpoint.get("examples") {
            if !examples
                .as_array()
                .is_some_and(|a| a.iter().all(Value::is_object))
            {
                return Err(malformed(
                    path,
                    &format!("{at}.examples"),
                    "expected request objects",
                ));
            }
        }
        if let Some(origin) = endpoint.get("origin") {
            if !origin.as_str().is_some_and(|raw| {
                url::Url::parse(raw).is_ok_and(|u| {
                    matches!(u.scheme(), "http" | "https")
                        && u.username().is_empty()
                        && u.password().is_none()
                })
            }) {
                return Err(malformed(
                    path,
                    &format!("{at}.origin"),
                    "expected a credential-free HTTP(S) origin",
                ));
            }
        }
        let params = endpoint["params"]
            .as_array()
            .filter(|a| a.len() <= 128)
            .ok_or_else(|| {
                malformed(
                    path,
                    &format!("{at}.params"),
                    "expected at most 128 parameters",
                )
            })?;
        let mut names = std::collections::HashSet::new();
        for (j, param) in params.iter().enumerate() {
            if !param.is_object()
                || ["name", "python_name", "type", "location"]
                    .iter()
                    .any(|key| !param[*key].is_string())
            {
                return Err(malformed(
                    path,
                    &format!("{at}.params[{j}]"),
                    "expected a parameter object with string name, python_name, type and location",
                ));
            }
            let name = param["python_name"].as_str().unwrap_or("");
            if !super::prelude::identifier(name) || !names.insert(name) {
                return Err(malformed(
                    path,
                    &format!("{at}.params[{j}].python_name"),
                    "expected a unique Python identifier",
                ));
            }
        }
    }
    Ok(())
}

/// Stable per-endpoint lock shared with atlas compilation. Hold the host's
/// .compile.lock first when compiling, then hold this guard while disabling or
/// re-enabling the marker. Never delete the returned lock file, even on cleanup.
pub fn lock_disable_marker(path: &Path) -> Result<std::fs::File, String> {
    let parent = path
        .parent()
        .ok_or("missing disable directory; recompile this host")?;
    std::fs::create_dir_all(parent)
        .map_err(|e| format!("{}: {e}; check atlas permissions", parent.display()))?;
    open_lock(&path.with_extension("lock"))
}
fn open_lock(path: &Path) -> Result<std::fs::File, String> {
    use std::os::unix::fs::OpenOptionsExt;
    let file = std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .mode(0o600)
        .open(path)
        .map_err(|e| format!("{}: {e}; check atlas permissions", path.display()))?;
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(2);
    loop {
        match file.try_lock() {
            Ok(()) => break,
            Err(std::fs::TryLockError::WouldBlock) if std::time::Instant::now() < deadline => {
                std::thread::sleep(std::time::Duration::from_millis(5))
            }
            Err(e) => {
                return Err(format!(
                    "{}: cannot lock SDK state: {e}; retry after compilation finishes",
                    path.display()
                ))
            }
        }
    }
    Ok(file)
}

#[cfg(test)]
mod tests {
    use super::*;
    struct Atlas(std::path::PathBuf);
    impl Atlas {
        fn new() -> Self {
            static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
            let root = std::env::temp_dir().join(format!(
                "webjit-sdk-catalog-{}-{}-{}",
                std::process::id(),
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap()
                    .as_nanos(),
                NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
            ));
            std::fs::create_dir_all(root.join("example.com")).unwrap();
            for name in ["sdk.py", "sdk.monty.py"] {
                std::fs::write(root.join("example.com").join(name), "# fixture").unwrap();
            }
            std::fs::write(
                root.join("example.com/endpoints.json"),
                include_str!("../../tests/fixtures/endpoints.json"),
            )
            .unwrap();
            Self(root)
        }
    }
    impl Drop for Atlas {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn versioned_atlas() -> Atlas {
        let atlas = Atlas::new();
        let descriptor =
            serde_json::json!({"format_version":1,"sdk_abi":1,"metadata":"endpoints.json"});
        let shared_dir = atlas.0.join(".platforms/wordpress");
        std::fs::create_dir_all(&shared_dir).unwrap();
        for dir in [atlas.0.join("example.com"), shared_dir.clone()] {
            std::fs::write(dir.join("format.json"), descriptor.to_string()).unwrap();
        }
        std::fs::write(
            atlas.0.join("example.com/platform.json"),
            serde_json::json!({"format_version":1,"sdk_abi":1,"https://example.com":{"id":"wordpress","confidence":100}}).to_string(),
        ).unwrap();
        let endpoints: Value =
            serde_json::from_str(include_str!("../../tests/fixtures/endpoints.json")).unwrap();
        let mut shared = endpoints[0].clone();
        for key in ["origin", "page_origin", "observed_origins"] {
            shared.as_object_mut().unwrap().remove(key);
        }
        shared["id"] = serde_json::json!("p_test");
        shared["function"] = serde_json::json!("shared_items");
        shared["response_format"] = serde_json::json!("json");
        shared["format_version"] = serde_json::json!(1);
        shared["sdk_abi"] = serde_json::json!(1);
        std::fs::write(
            shared_dir.join("endpoints.json"),
            serde_json::json!([shared]).to_string(),
        )
        .unwrap();
        atlas
    }

    #[test]
    fn compiler_versioned_catalogs_preserve_host_and_shared_functions() {
        let atlas = versioned_atlas();
        let path = atlas.0.join("example.com/endpoints.json");
        let endpoints = read_optional(&path).unwrap();
        for payload in [
            endpoints.clone(),
            serde_json::json!({"format_version":1,"sdk_abi":1,"endpoints":endpoints,"origins":["https://api.example.com"]}),
        ] {
            let bytes = payload.to_string();
            std::fs::write(&path, &bytes).unwrap();
            let sdk = Sdk::load(&atlas.0, "https://example.com").unwrap().unwrap();
            assert_eq!(sdk.endpoints.len(), 2);
            assert!(sdk.source.contains("def search_e_test("));
            assert!(sdk.source.contains("def shared_items("));
            if payload.is_object() {
                assert!(sdk
                    .allowed_origins()
                    .contains(&"https://api.example.com".into()));
            }
            assert_eq!(std::fs::read_to_string(&path).unwrap(), bytes);
        }
        let marker = atlas.0.join("example.com/disabled/e_test-https-443.json");
        std::fs::create_dir_all(marker.parent().unwrap()).unwrap();
        std::fs::write(&marker, serde_json::json!({"format_version":1,"sdk_abi":1,"https://example.com":"schema drift"}).to_string()).unwrap();
        let sdk = Sdk::load(&atlas.0, "https://example.com").unwrap().unwrap();
        assert!(sdk.endpoint("e_test").is_err());
        assert!(sdk.endpoint("p_test").is_ok());
        disable_platform(&marker, "https://example.com", "new drift").unwrap();
        assert_eq!(read_disabled(&marker).unwrap()["format_version"], 1);
    }

    #[test]
    fn atlas_versions_reject_future_and_malformed_metadata_without_rewriting() {
        let fixture: Value =
            serde_json::from_str(include_str!("../../tests/fixtures/endpoints.json")).unwrap();
        let mut future_entry = fixture[0].clone();
        future_entry["sdk_abi"] = serde_json::json!(2);
        // Version checks must apply even to records that will not be generated.
        future_entry["generated"] = serde_json::json!(false);
        for (name, value) in [
            (
                "example.com/platform.json",
                serde_json::json!({"format_version":2}),
            ),
            (
                "example.com/platform.json",
                serde_json::json!({"format_version":1,"sdk_abi":"1"}),
            ),
            (
                "example.com/platform.json",
                serde_json::json!({"format_version":1,"https://example.com":42}),
            ),
            (
                "example.com/platform.json",
                serde_json::json!({"format_version":1,"unknown_metadata":42}),
            ),
            (
                "example.com/format.json",
                serde_json::json!({"format_version":1,"sdk_abi":2,"metadata":"endpoints.json"}),
            ),
            (
                "example.com/format.json",
                serde_json::json!({"format_version":1,"sdk_abi":1,"metadata":"other.json"}),
            ),
            (
                "example.com/format.json",
                serde_json::json!({"format_version":1,"metadata":"endpoints.json"}),
            ),
            (
                "example.com/endpoints.json",
                serde_json::json!({"format_version":null,"endpoints":[]}),
            ),
            (
                "example.com/endpoints.json",
                serde_json::json!([future_entry.clone()]),
            ),
            (
                ".platforms/wordpress/format.json",
                serde_json::json!({"format_version":2,"sdk_abi":1,"metadata":"endpoints.json"}),
            ),
            (
                ".platforms/wordpress/endpoints.json",
                serde_json::json!([future_entry]),
            ),
            (
                "example.com/disabled/e_test-https-443.json",
                serde_json::json!({"format_version":2}),
            ),
            (
                "example.com/disabled/e_test-https-443.json",
                serde_json::json!({"format_version":1,"https://example.com":42}),
            ),
        ] {
            let atlas = versioned_atlas();
            let path = atlas.0.join(name);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            let bytes = value.to_string();
            std::fs::write(&path, &bytes).unwrap();
            let error = Sdk::load(&atlas.0, "https://example.com").unwrap_err();
            assert!(error.contains(&path.display().to_string()), "{error}");
            assert!(error.contains("recompile"), "{error}");
            assert_eq!(std::fs::read_to_string(&path).unwrap(), bytes);
        }
    }

    #[test]
    fn malformed_catalogs_return_context_without_modifying_originals() {
        let atlas = Atlas::new();
        let file = atlas.0.join("example.com/endpoints.json");
        for (data, location) in [
            ("[42]", "endpoints[0]"),
            ("42", "$"),
            ("null", "$"),
            ("{\"endpoints\":42}", "$"),
            ("{\"version\":999,\"endpoints\":[]}", "version"),
            ("[{\"generated\":true,\"params\":false}]", "endpoints[0].id"),
            ("{", "invalid SDK JSON"),
        ] {
            std::fs::write(&file, data).unwrap();
            let error = Sdk::load(&atlas.0, "https://example.com").unwrap_err();
            assert!(error.contains(&file.display().to_string()), "{error}");
            assert!(error.contains(location), "{error}");
            assert!(error.contains("recompile"), "{error}");
            assert_eq!(std::fs::read_to_string(&file).unwrap(), data);
        }
    }

    #[test]
    fn malformed_platform_and_disable_maps_are_errors() {
        let atlas = Atlas::new();
        let platform = atlas.0.join("example.com/platform.json");
        std::fs::write(&platform, "[42]").unwrap();
        let error = Sdk::load(&atlas.0, "https://example.com").unwrap_err();
        assert!(error.contains("platform.json"), "{error}");
        std::fs::remove_file(platform).unwrap();
        let file = atlas.0.join("example.com/disabled/e_test-https-443.json");
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(&file, "[42]").unwrap();
        let error = Sdk::load(&atlas.0, "https://example.com").unwrap_err();
        assert!(error.contains("e_test-https-443.json"), "{error}");
        assert!(disable_platform(&file, "https://example.com", "drift").is_err());
        assert_eq!(std::fs::read_to_string(&file).unwrap(), "[42]");
    }

    #[test]
    fn bounded_catalog_reader_and_record_count_preserve_input() {
        let atlas = Atlas::new();
        let file = atlas.0.join("example.com/endpoints.json");
        let output = std::fs::File::create(&file).unwrap();
        output.set_len((ATLAS_BYTES + 1) as u64).unwrap();
        assert!(read_optional(&file).unwrap_err().contains("exceeds 8 MiB"));
        assert_eq!(output.metadata().unwrap().len(), (ATLAS_BYTES + 1) as u64);
        assert!(
            endpoints_from(&serde_json::json!(vec![serde_json::json!({}); 4097]), &file)
                .unwrap_err()
                .contains("4096")
        );
        let mut endpoints: Value =
            serde_json::from_str(include_str!("../../tests/fixtures/endpoints.json")).unwrap();
        endpoints[0]["params"] = serde_json::json!([42]);
        assert!(endpoints_from(&endpoints, &file)
            .unwrap_err()
            .contains("params[0]"));
    }

    #[test]
    fn disable_writer_child() {
        let Ok(path) = std::env::var("WEBJIT_TEST_DISABLE_MARKER") else {
            return;
        };
        let origin = std::env::var("WEBJIT_TEST_DISABLE_ORIGIN").unwrap();
        disable_platform(Path::new(&path), &origin, "schema changed").unwrap();
    }

    #[test]
    fn concurrent_processes_preserve_disable_reasons_and_stable_locks() {
        use std::os::unix::fs::{MetadataExt, PermissionsExt};
        let atlas = Atlas::new();
        let file = atlas.0.join("example.com/disabled/e_test-https-443.json");
        let mut children: Vec<_> = (0..8)
            .map(|i| {
                std::process::Command::new(std::env::current_exe().unwrap())
                    .args([
                        "--exact",
                        "sdk::catalog::tests::disable_writer_child",
                        "--test-threads=1",
                    ])
                    .env("WEBJIT_TEST_DISABLE_MARKER", &file)
                    .env(
                        "WEBJIT_TEST_DISABLE_ORIGIN",
                        format!("https://site-{i}.test"),
                    )
                    .stdout(std::process::Stdio::piped())
                    .stderr(std::process::Stdio::piped())
                    .spawn()
                    .unwrap()
            })
            .collect();
        for child in children.drain(..) {
            let output = child.wait_with_output().unwrap();
            assert!(
                output.status.success(),
                "{}",
                String::from_utf8_lossy(&output.stderr)
            );
        }
        assert_eq!(read_disabled(&file).unwrap().as_object().unwrap().len(), 8);
        assert_eq!(
            std::fs::metadata(&file).unwrap().permissions().mode() & 0o777,
            0o600
        );
        let lock = file.with_extension("lock");
        let inode = std::fs::metadata(&lock).unwrap().ino();
        // Re-enable under the compiler's host lock, then disable again. Locks survive both.
        let host_lock = std::fs::OpenOptions::new()
            .read(true)
            .write(true)
            .open(atlas.0.join("example.com/.compile.lock"))
            .unwrap();
        host_lock.lock().unwrap();
        let endpoint_lock = lock_disable_marker(&file).unwrap();
        std::fs::remove_file(&file).unwrap();
        drop(endpoint_lock);
        drop(host_lock);
        disable_platform(&file, "https://fresh.test", "fresh drift").unwrap();
        assert_eq!(std::fs::metadata(lock).unwrap().ino(), inode);
        assert_eq!(
            read_disabled(&file).unwrap(),
            serde_json::json!({"https://fresh.test":"fresh drift"})
        );
    }
}
