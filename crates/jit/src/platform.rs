//! Platform atlas publication. Shared entries contain no source origin or session headers.
use crate::{array, format, ingest, retention, schema, string};
use anyhow::Result;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{collections::BTreeSet, path::Path};

pub use webjit_program::sdk::fingerprint;

/// Bind platform functions before ingestion, using only the current document's evidence.
/// This writes identity metadata, never publishes endpoints or invokes a provider.
pub async fn observe_at(root: &Path, url: &str, records: &[Value]) -> Result<Value> {
    let parsed = url::Url::parse(url)?;
    if !matches!(parsed.scheme(), "http" | "https")
        || std::env::var("WEBJIT_JIT").as_deref() == Ok("0")
    {
        return Ok(Value::Null);
    }
    let origin = parsed.origin().ascii_serialization();
    let identity = fingerprint(records, &origin);
    let dest = root.join(
        parsed
            .host_str()
            .ok_or_else(|| anyhow::anyhow!("platform URL needs a host"))?,
    );
    ingest::private_dir(&dest)?;
    let Some(_lock) = ingest::lock(&dest.join(".compile.lock"), true).await? else {
        return Ok(identity);
    };
    retention::atlas(root, &dest)?;
    let mut identities = format::identities(&dest.join("platform.json"))?;
    if !identity["id"].is_null() || identity["conflicted"] == true || identities[&origin].is_null()
    {
        format::set_identity(&mut identities, &origin, identity.clone());
        format::write_identities(&dest.join("platform.json"), &mut identities)?;
    }
    Ok(identity)
}

pub async fn publish(records: &[Value], endpoints: &[Value], dest: &Path) -> Result<Value> {
    let mut origins = BTreeSet::new();
    for r in records {
        if let Ok(u) = url::Url::parse(string(&r["origin"])) {
            if dest.file_name().and_then(|n| n.to_str()) == u.host_str() {
                origins.insert(u.origin().ascii_serialization());
            }
        }
    }
    let mut identities = format::identities(&dest.join("platform.json"))?;
    for origin in origins {
        let mut identity = fingerprint(records, &origin);
        // API-only incremental visits can have less evidence than the original document.
        // Preserve a trusted identity unless positive evidence replaces or conflicts with it.
        if identity["id"].is_null()
            && identity["conflicted"] != true
            && !identities[&origin]["id"].is_null()
        {
            identity = identities[&origin].clone();
        }
        format::set_identity(&mut identities, &origin, identity.clone());
        let Some(id) = identity["id"].as_str() else {
            continue;
        };
        let dir = dest.parent().unwrap().join(".platforms").join(id);
        ingest::private_dir(&dir)?;
        let _lock = ingest::lock(&dir.join(".compile.lock"), false).await?;
        retention::atlas(&dest.parent().unwrap().join(".platforms"), &dir)?;
        let path = dir.join("endpoints.json");
        let descriptor = format::descriptor(&dir.join("format.json"))?;
        let old = ingest::read_json(&path, json!([]))?;
        let mut shared = format::catalog(old, &path, true)?;
        for e in &mut shared {
            public_entry(e);
        }
        for e in endpoints.iter().filter(|e| {
            e["generated"] == true
                && e["origin"] == origin
                && e["method"] == "GET"
                && e["response_format"] == "json"
                && records
                    .iter()
                    .any(|r| crate::template::successful(r) && ingest::matches(e, r))
        }) {
            let selectors: Vec<_> = array(&e["params"])
                .iter()
                .filter(|p| {
                    matches!(
                        string(&p["name"]),
                        "action"
                            | "list"
                            | "prop"
                            | "meta"
                            | "format"
                            | "formatversion"
                            | "rest_route"
                    )
                })
                .map(|p| json!([p["name"], p["example"]]))
                .collect();
            let key = crate::sorted_json(&json!([
                id,
                e["template"],
                e["method"],
                e["graphql"],
                selectors,
                e["row_path"]
            ]));
            let token = format!("p_{:x}", Sha256::digest(key.as_bytes()));
            let mut entry = json!({});
            for k in [
                "template",
                "method",
                "params",
                "body",
                "graphql",
                "response_schema",
                "response_format",
                "row_path",
                "row_fields",
                "function",
                "signature",
                "generated",
            ] {
                entry[k] = e[k].clone();
            }
            if let Some(schema) = entry["response_schema"].as_object_mut() {
                schema.shift_remove("$schema");
            }
            entry["id"] = json!(token);
            entry["platform"] = json!(id);
            entry["docstring"] = json!(format!(
                "{}: GET {} (bound to the current origin).",
                id,
                string(&e["template"])
            ));
            public_entry(&mut entry);
            entry["format_version"] = json!(format::VERSION);
            entry["sdk_abi"] = json!(format::SDK_ABI);
            if let Some(index) = shared.iter().position(|p| p["id"] == entry["id"]) {
                // Keep the first published function and argument ABI across hosts.
                let mut previous = shared.remove(index);
                previous["response_schema"] =
                    schema::merge(&previous["response_schema"], &entry["response_schema"]);
                previous["format_version"] = json!(format::VERSION);
                previous["sdk_abi"] = json!(format::SDK_ABI);
                shared.push(previous);
            } else {
                // A newly observed row path supersedes the old schema variant of
                // the same request contract. Retain its first callable ABI.
                if let Some(index) = shared.iter().position(|old| same_request(old, &entry)) {
                    let previous = shared.remove(index);
                    for field in ["function", "signature"] {
                        entry[field] = previous[field].clone();
                    }
                    for (new, old) in entry["params"]
                        .as_array_mut()
                        .unwrap()
                        .iter_mut()
                        .zip(array(&previous["params"]))
                    {
                        if let Some(name) = old.get("python_name") {
                            new["python_name"] = name.clone();
                        }
                    }
                }
                let name = string(&entry["function"]).to_owned();
                if shared.iter().any(|p| p["function"] == name) {
                    let unique = format!("{name}_{}", &token[2..10]);
                    entry["signature"] =
                        json!(string(&entry["signature"]).replacen(&name, &unique, 1));
                    entry["function"] = json!(unique);
                }
                shared.push(entry);
            }
        }
        // Stable order is the least-recently-published order. Refreshes move to the tail.
        retention::catalog(&mut shared, false)?;
        ingest::atomic(
            &dir.join("format.json"),
            &serde_json::to_string_pretty(&descriptor)?,
        )?;
        ingest::atomic(
            &dir.join("endpoints.json"),
            &serde_json::to_string_pretty(&shared)?,
        )?;
    }
    if !identities.as_object().unwrap().is_empty() {
        format::write_identities(&dest.join("platform.json"), &mut identities)?;
    }
    Ok(identities)
}

fn public_entry(entry: &mut Value) {
    crate::privacy::scrub(entry);
    if let Some(params) = entry["params"].as_array_mut() {
        for p in params {
            // Only fixed protocol selectors are shared across hosts. User examples
            // never belong in a public platform contract.
            if !matches!(
                string(&p["name"]),
                "action" | "list" | "prop" | "meta" | "format" | "formatversion" | "rest_route"
            ) {
                p.as_object_mut().unwrap().shift_remove("example");
            }
        }
    }
}

fn same_request(a: &Value, b: &Value) -> bool {
    let params = |e: &Value| {
        array(&e["params"])
            .iter()
            .map(|p| json!([p["name"], p["location"], p["type"], p.get("example")]))
            .collect::<Vec<_>>()
    };
    a["template"] == b["template"]
        && a["method"] == b["method"]
        && a["graphql"] == b["graphql"]
        && params(a) == params(b)
}
