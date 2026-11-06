//! Platform atlas publication. Shared entries contain no source origin or session headers.
use crate::{array, ingest, schema, string};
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
    let mut identities = ingest::read_json(&dest.join("platform.json"), json!({}))?;
    if !identity["id"].is_null() || identity["conflicted"] == true || identities[&origin].is_null()
    {
        identities[&origin] = identity.clone();
        ingest::atomic(
            &dest.join("platform.json"),
            &serde_json::to_string_pretty(&identities)?,
        )?;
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
    let mut identities = ingest::read_json(&dest.join("platform.json"), json!({}))?;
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
        identities[&origin] = identity.clone();
        let Some(id) = identity["id"].as_str() else {
            continue;
        };
        let dir = dest.parent().unwrap().join(".platforms").join(id);
        ingest::private_dir(&dir)?;
        let _lock = ingest::lock(&dir.join(".compile.lock"), false).await?;
        let old = ingest::read_json(&dir.join("endpoints.json"), json!([]))?;
        let mut shared = array(&old).to_vec();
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
            if let Some(previous) = shared.iter_mut().find(|p| p["id"] == entry["id"]) {
                // Keep the first published function and argument ABI across hosts.
                previous["response_schema"] =
                    schema::merge(&previous["response_schema"], &entry["response_schema"]);
            } else {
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
        shared.sort_by(|a, b| string(&a["id"]).cmp(string(&b["id"])));
        ingest::atomic(
            &dir.join("endpoints.json"),
            &serde_json::to_string_pretty(&shared)?,
        )?;
    }
    if !identities.as_object().unwrap().is_empty() {
        ingest::atomic(
            &dest.join("platform.json"),
            &serde_json::to_string_pretty(&identities)?,
        )?;
    }
    Ok(identities)
}
