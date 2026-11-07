//! First-visit compilation. No executor, subprocess, network, or runtime is needed.
use crate::{array, ingest, string};
use serde_json::{json, Value};
use std::{
    os::{fd::AsRawFd, unix::fs::OpenOptionsExt},
    path::Path,
};

/// Budgets cover scanning as well as cloning/parsing. Incomplete bodies are skipped.
pub const SCAN_RECORDS: usize = 256;
pub const COMPILE_RECORDS: usize = 24;
pub const BODY_BYTES: usize = 512 * 1024;
pub const RECORD_BODY_BYTES: usize = 384 * 1024;

#[derive(Clone, Debug, PartialEq)]
pub struct FunctionBrief {
    pub id: String,
    pub name: String,
    pub signature: String,
    pub row_fields: Vec<Value>,
    pub example: String,
}
fn bounded(records: &[Value], url: &url::Url) -> Vec<Value> {
    let mut bytes = 0;
    let mut selected = vec![];
    for row in records.iter().rev().take(SCAN_RECORDS) {
        let page = string(&row["origin"]);
        let page = if page.is_empty() {
            string(&row["page_url"])
        } else {
            page
        };
        if !url::Url::parse(page).is_ok_and(|p| p.origin() == url.origin()) {
            continue;
        }
        let body = row["response"]["body"].as_str().unwrap_or("");
        if body.is_empty()
            || row["response"]["body_truncated"] == true
            || !(200..300).contains(&row["response"]["status"].as_u64().unwrap_or(0))
        {
            continue;
        }
        let size = body.len() + row["request"]["post_data"].as_str().map_or(0, str::len);
        if size > RECORD_BODY_BYTES || bytes + size > BODY_BYTES {
            continue;
        }
        bytes += size;
        if crate::format::record(row).is_err() {
            continue;
        }
        let mut row = row.clone();
        for part in ["request", "response"] {
            row[part]["headers"] = webjit_cdp::recording::redact(&row[part]["headers"]);
        }
        // HTML lifting dominates compilation cost: do it once, not once per classifier.
        if crate::template::is_ssr(&row) && row["response"]["body_truncated"] != true {
            if let Ok(lift) = crate::ssr::lift_html(
                string(&row["response"]["body"]),
                string(&row["request"]["url"]),
            ) {
                row["response"]["body_lifted"] = lift;
                row["response"]["body_lifted_format"] = json!("webjit-main-v1");
            }
        }
        selected.push(row);
        if selected.len() == COMPILE_RECORDS {
            break;
        }
    }
    selected.reverse();
    selected
}
/// Explicit-root variant for isolated callers/tests. Writes use the ingest ABI and host lock.
pub fn inline_functions_at(root: &Path, records: &[Value], url: &str) -> Vec<FunctionBrief> {
    if std::env::var("WEBJIT_JIT").as_deref() == Ok("0") {
        return vec![];
    }
    let Ok(parsed) = url::Url::parse(url) else {
        return vec![];
    };
    if !matches!(parsed.scheme(), "http" | "https") {
        return vec![];
    }
    let Ok(host) = webjit_core::url::site_key_for_url(&parsed) else {
        return vec![];
    };
    let dest = root.join(host);
    if std::fs::metadata(dest.join("endpoints.json")).is_ok_and(|m| m.len() > 8 * 1024 * 1024) {
        eprintln!(
            "inline JIT: oversized atlas skipped; browser actions remain available and move the original aside and recompile this host"
        );
        return vec![];
    }
    let rows = bounded(records, &parsed);
    let compile = || -> anyhow::Result<()> {
        if rows.is_empty() {
            return Ok(());
        }
        ingest::private_dir(&dest)?;
        let lock = std::fs::OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .mode(0o600)
            .open(dest.join(".compile.lock"))?;
        if unsafe { libc::flock(lock.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) } != 0 {
            return Ok(());
        }
        // An atlas is bounded too. Leave corrupt/oversized history to detached repair.
        if std::fs::metadata(dest.join("endpoints.json")).is_ok_and(|m| m.len() > 8 * 1024 * 1024) {
            return Ok(());
        }
        crate::retention::atlas(root, &dest)?;
        ingest::compile_host_local(&rows, &dest)?;
        let mut identities = crate::format::identities(&dest.join("platform.json"))?;
        let origin = parsed.origin().ascii_serialization();
        let identity = crate::platform::fingerprint(&rows, &origin);
        if !identity["id"].is_null()
            || identity["conflicted"] == true
            || identities[&origin].is_null()
        {
            crate::format::set_identity(&mut identities, &origin, identity);
        }
        crate::format::write_identities(&dest.join("platform.json"), &mut identities)?;
        Ok(())
    };
    if let Err(error) = compile() {
        eprintln!("inline JIT: {error}; detached ingest can refine this host");
    }
    let sdk = webjit_program::sdk::Sdk::load(root, url).ok().flatten();
    let mut endpoints: Vec<_> = sdk.into_iter().flat_map(|s| s.endpoints).collect();
    endpoints.sort_by_key(|e| e["program_fetch"] != true);
    endpoints
        .into_iter()
        .filter(|e| e["generated"] == true)
        .map(|e| FunctionBrief {
            id: string(&e["id"]).into(),
            name: string(&e["function"]).into(),
            signature: string(&e["signature"]).into(),
            row_fields: array(&e["row_fields"]).to_vec(),
            example: format!(
                "site.{}({})",
                string(&e["function"]),
                array(&e["params"])
                    .iter()
                    .map(|p| format!(
                        "{}={}",
                        string(&p["python_name"]),
                        crate::naming::repr(
                            &crate::pagination::cast(&p["example"], string(&p["type"]))
                                .unwrap_or(p["example"].clone())
                        )
                    ))
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
        })
        .collect()
}
/// Successful program traffic must not be lost when detached passive ingest
/// owns the host lock. Use that same compiler and wait asynchronously for it.
pub async fn compile_program_fetches(records: &[Value], url: &str) -> anyhow::Result<()> {
    if std::env::var("WEBJIT_JIT").as_deref() == Ok("0") {
        return Ok(());
    }
    let parsed = url::Url::parse(url)?;
    let root = webjit_program::sdk::atlas_root();
    let dest = root.join(
        parsed
            .host_str()
            .ok_or_else(|| anyhow::anyhow!("program fetch has no host"))?,
    );
    let rows = bounded(records, &parsed);
    if rows.is_empty() {
        return Ok(());
    }
    ingest::private_dir(&dest)?;
    let _lock = ingest::lock(&dest.join(".compile.lock"), false).await?;
    crate::retention::atlas(&root, &dest)?;
    ingest::compile_host(&rows, &dest).await?;
    Ok(())
}

pub fn inline_functions(records: &[Value], url: &str) -> Vec<FunctionBrief> {
    inline_functions_at(&webjit_program::sdk::atlas_root(), records, url)
}
pub fn brief_section_at(root: &Path, url: &str, records: &[Value], max_chars: usize) -> String {
    let functions = inline_functions_at(root, records, url);
    let mut out = String::new();
    for f in functions {
        let mut fields: Vec<_> = f.row_fields.iter().collect();
        fields.sort_by_key(|r| match string(&r["name"]) {
            "title" | "name" => 0,
            "id" => 1,
            "created_at" => 2,
            _ => 3,
        });
        let fields = fields
            .into_iter()
            .take(6)
            .map(|r| format!("{}:{}", string(&r["name"]), string(&r["type"])))
            .collect::<Vec<_>>()
            .join(",");
        let fields = format!(
            "{fields}{}",
            if f.row_fields.len() > 6 { ",..." } else { "" }
        );
        let line = format!(
            "\n  site.{}; rows {{{fields}}}; e.g. {}",
            f.signature, f.example
        );
        if out.chars().count() + line.chars().count() + if out.is_empty() { 4 } else { 0 }
            > max_chars
        {
            continue;
        }
        if out.is_empty() {
            out.push_str("sdk:");
        }
        out.push_str(&line);
    }
    out
}
pub fn brief_section(url: &str, records: &[Value], max_chars: usize) -> String {
    brief_section_at(&webjit_program::sdk::atlas_root(), url, records, max_chars)
}
