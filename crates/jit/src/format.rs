//! Compiler metadata ABI. Unversioned arrays/wrappers are migrated only after validation.
use anyhow::{ensure, Context, Result};
use serde_json::{json, Value};
use std::{collections::HashSet, path::Path};
pub(crate) const VERSION: u64 = 1;
pub(crate) const SDK_ABI: u64 = 1;

// A detached envelope keeps the payload readable by existing SDK/graph readers.
// Both files form the versioned catalog; generated Python is a derived export.
pub(crate) fn descriptor(path: &Path) -> Result<Value> {
    let value = crate::ingest::read_json(
        path,
        json!({"format_version": VERSION, "sdk_abi": SDK_ABI, "metadata": "endpoints.json"}),
    )?;
    ensure!(value.is_object() && value["format_version"] == VERSION && value["sdk_abi"] == SDK_ABI && value["metadata"] == "endpoints.json",
        "{} has an unsupported catalog format or SDK ABI; upgrade webjit or move the original catalog aside and recompile", path.display());
    Ok(value)
}
fn versions(value: &Value) -> Result<()> {
    for (field, expected) in [("format_version", VERSION), ("sdk_abi", SDK_ABI)] {
        if let Some(v) = value.get(field) {
            ensure!(
                v.as_u64() == Some(expected),
                "unsupported {field} {v}; upgrade webjit or move this catalog aside and recompile"
            );
        }
    }
    Ok(())
}
pub(crate) fn catalog(value: Value, path: &Path, shared: bool) -> Result<Vec<Value>> {
    (|| {
        versions(&value)?;
        let rows = value.as_array().or_else(|| value.get("endpoints").and_then(Value::as_array))
            .context("expected an endpoint array or versioned {endpoints: [...]} envelope")?;
        endpoints(rows, shared)?;
        if let Some(origins) = value.get("origins") {
            ensure!(origins.as_array().is_some_and(|a| a.iter().all(Value::is_string)), "origins must be an array of strings");
        }
        let mut rows = rows.clone();
        if let Some(origins) = value.get("origins").and_then(Value::as_array) {
            for row in &mut rows {
                let mut grants = crate::array(&row["observed_origins"]).to_vec();
                for origin in origins { if !grants.contains(origin) { grants.push(origin.clone()); } }
                row["observed_origins"] = json!(grants);
            }
        }
        Ok(rows)
    })().with_context(|| format!("invalid catalog {}; inspect the indexed entry or move the original aside and recompile", path.display()))
}
pub(crate) fn endpoints(rows: &[Value], shared: bool) -> Result<()> {
    let mut ids = HashSet::new();
    for (index, e) in rows.iter().enumerate() {
        (|| {
            ensure!(e.is_object(), "endpoint must be an object");
            versions(e)?;
            for key in ["id", "template", "method"] {
                ensure!(e[key].is_string(), "{key} must be a string");
            }
            let id = crate::string(&e["id"]);
            ensure!(
                !id.is_empty() && id.chars().all(|c| c.is_ascii_alphanumeric() || c == '_'),
                "invalid endpoint id"
            );
            ensure!(ids.insert(id), "duplicate endpoint id {id}");
            if !shared {
                let origin = url::Url::parse(crate::string(&e["origin"]))
                    .context("origin must be an HTTP(S) URL")?;
                ensure!(
                    matches!(origin.scheme(), "http" | "https")
                        && origin.host_str().is_some()
                        && origin.username().is_empty()
                        && origin.password().is_none(),
                    "origin must be an HTTP(S) URL without credentials"
                );
            }
            crate::ingest::checked_route_pattern(crate::string(&e["template"]))?;
            validate_schema(&e["response_schema"], 0)?;
            let params = e["params"].as_array().context("params must be an array")?;
            for (i, p) in params.iter().enumerate() {
                ensure!(
                    p.is_object()
                        && p["name"].is_string()
                        && p["location"].is_string()
                        && p["type"].is_string(),
                    "params[{i}] must be an object with string name, location and type"
                );
            }
            for key in [
                "examples",
                "response_samples",
                "triggered_by",
                "observed_origins",
                "pagination_observations",
            ] {
                ensure!(
                    e.get(key).is_none_or(|v| v.is_null() || v.is_array()),
                    "{key} must be an array"
                );
            }
            for (i, q) in crate::array(&e["examples"]).iter().enumerate() {
                ensure!(q.is_object(), "examples[{i}] must be an object");
                ensure!(
                    q.get("headers")
                        .is_none_or(|v| v.is_null() || v.is_object()),
                    "examples[{i}].headers must be an object"
                );
            }
            ensure!(
                e["graphql"].is_null() || e["graphql"].is_object(),
                "graphql must be an object or null"
            );
            Ok(())
        })()
        .with_context(|| format!("endpoint[{index}]"))?;
    }
    Ok(())
}
pub(crate) fn record(row: &Value) -> Result<()> {
    ensure!(row.is_object(), "record must be an object");
    for part in ["request", "response"] {
        ensure!(row[part].is_object(), "{part} must be an object");
        ensure!(
            row[part]
                .get("headers")
                .is_none_or(|v| v.is_null() || v.is_object()),
            "{part}.headers must be an object"
        );
    }
    ensure!(
        row["request"]["url"].is_string() && row["request"]["method"].is_string(),
        "request needs string url and method"
    );
    let url =
        url::Url::parse(crate::string(&row["request"]["url"])).context("invalid request URL")?;
    ensure!(
        matches!(url.scheme(), "http" | "https") && url.host_str().is_some(),
        "request URL must be HTTP(S)"
    );
    crate::ingest::checked_route_pattern(url.path())?;
    ensure!(
        row["response"]["status"].as_u64().is_some(),
        "response.status must be an unsigned integer"
    );
    for (part, key) in [("response", "body"), ("request", "post_data")] {
        ensure!(
            row[part][key].is_null() || row[part][key].is_string(),
            "{part}.{key} must be a string or null"
        );
    }
    Ok(())
}
pub(crate) fn identities(path: &Path) -> Result<Value> {
    let mut value = crate::ingest::read_json(path, json!({}))?;
    (|| {
        ensure!(value.is_object(), "platform identities must be an object");
        versions(&value)?;
        for (origin, identity) in value.as_object().unwrap() {
            if matches!(origin.as_str(), "format_version" | "sdk_abi") {
                continue;
            }
            ensure!(
                identity.is_object(),
                "identity for {origin} must be an object"
            );
        }
        Ok(())
    })()
    .with_context(|| {
        format!(
            "invalid {}; move the original aside and re-observe the page",
            path.display()
        )
    })?;
    value["format_version"] = json!(VERSION);
    Ok(value)
}

fn validate_schema(value: &Value, depth: usize) -> Result<()> {
    ensure!(
        depth <= 64 && value.is_object(),
        "response_schema must contain objects with depth at most 64"
    );
    let valid_type = |v: &Value| {
        v.as_str().is_some_and(|s| {
            matches!(
                s,
                "null" | "boolean" | "object" | "array" | "number" | "integer" | "string"
            )
        })
    };
    if let Some(typ) = value.get("type") {
        ensure!(
            valid_type(typ) || typ.as_array().is_some_and(|a| a.iter().all(valid_type)),
            "response_schema.type must be a valid type or array of types"
        );
    }
    if let Some(props) = value.get("properties") {
        for child in props
            .as_object()
            .context("response_schema.properties must be an object")?
            .values()
        {
            validate_schema(child, depth + 1)?;
        }
    }
    if let Some(items) = value.get("items") {
        validate_schema(items, depth + 1)?;
    }
    if let Some(choices) = value.get("anyOf") {
        for choice in choices
            .as_array()
            .context("response_schema.anyOf must be an array")?
        {
            validate_schema(choice, depth + 1)?;
        }
    }
    Ok(())
}

pub(crate) fn write_identities(path: &Path, identities: &mut Value) -> Result<()> {
    // The origin-keyed shape stays compatible with current readers. Keep a
    // bounded insertion order; the current origin is moved to the tail by callers.
    loop {
        let bytes = serde_json::to_string_pretty(identities)?;
        if identities.as_object().unwrap().len() <= 21 && bytes.len() <= 512 * 1024 {
            return crate::ingest::atomic(path, &bytes);
        }
        let key = identities.as_object().unwrap().keys().find(|key| key.as_str() != "format_version").cloned()
            .context("identity envelope exceeds the compiler budget; move it aside and re-observe the page")?;
        identities.as_object_mut().unwrap().shift_remove(&key);
    }
}
pub(crate) fn set_identity(identities: &mut Value, origin: &str, identity: Value) {
    identities.as_object_mut().unwrap().shift_remove(origin);
    identities[origin] = identity;
}
