use crate::digest;
use anyhow::{ensure, Context, Result};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{
    collections::BTreeSet,
    path::Path,
    time::{Duration, Instant},
};
use url::Url;
use webjit_cdp::transport::{self, Session, BODY_LIMIT};
use webjit_core::storage::{create_private_dir, read_json_bounded, write_private_atomic};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Script {
    pub url: String,
    /// Decoded size observed from Network.dataReceived, not compressed transfer size.
    pub decoded_bytes: u64,
    /// Current Network.responseReceived validator. No validator means no cache reuse.
    pub etag: Option<String>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Bundle {
    pub url: String,
    pub etag: Option<String>,
    pub source: String,
    pub cached: bool,
}
#[derive(Clone, Debug)]
pub struct Limits {
    pub top_n: usize,
    pub total_bytes: usize,
    pub bundle_bytes: usize,
    pub deadline: Duration,
}
impl Default for Limits {
    fn default() -> Self {
        Self {
            top_n: 12,
            total_bytes: 16 * 1024 * 1024,
            bundle_bytes: 8 * 1024 * 1024,
            deadline: Duration::from_secs(45),
        }
    }
}
#[derive(Debug, Default, Serialize, Deserialize)]
pub struct FetchReport {
    pub bundles: Vec<Bundle>,
    /// Decoded response bytes returned by the shared engine, including rejected bodies.
    pub fetched_bytes: usize,
    /// Worst-case decoded bytes reserved, including the engine's one read retry.
    pub reserved_bytes: usize,
    pub analysed_bytes: usize,
    pub errors: Vec<String>,
}

pub(crate) fn directory(atlas: &Path, page: &str) -> Result<std::path::PathBuf> {
    let host = webjit_core::url::site_key_for_url(&webjit_core::url::parse_http_url(page)?)?;
    let path = atlas.join(host).join("bundles");
    create_private_dir(&path)?;
    Ok(path)
}

/// Fetch only observed scripts from the page and explicitly approved application CDN origins.
/// Range requests reuse the shared process HTTP engine; no second HTTP implementation.
pub async fn fetch_bundles(
    session: &impl Session,
    page: &str,
    scripts: &[Script],
    cdn_origins: &[String],
    atlas: &Path,
    limits: &Limits,
) -> Result<FetchReport> {
    ensure!(
        limits.top_n <= 64
            && limits.bundle_bytes <= 8 * 1024 * 1024
            && limits.total_bytes <= 64 * 1024 * 1024,
        "bundle limits exceed hard caps; use at most 64 scripts, 8 MiB per script and 64 MiB total"
    );
    let session = crate::PublicSession(session);
    let base = webjit_core::url::parse_http_url(page)?;
    let mut origins = vec![base.origin().ascii_serialization()];
    for origin in cdn_origins {
        let u = webjit_core::url::parse_http_url(origin)?;
        ensure!(
            origin == &u.origin().ascii_serialization(),
            "CDN allowlist needs exact origins; remove paths and trailing slashes"
        );
        origins.push(origin.clone());
    }
    let dir = directory(atlas, page)?;
    let mut seen = BTreeSet::new();
    let mut scripts: Vec<_> = scripts
        .iter()
        .filter(|s| {
            Url::parse(&s.url).is_ok_and(|u| transport::permitted(&u, &origins))
                && seen.insert(s.url.clone())
        })
        .collect();
    scripts.sort_by(|a, b| {
        b.decoded_bytes
            .cmp(&a.decoded_bytes)
            .then(a.url.cmp(&b.url))
    });
    let mut report = FetchReport::default();
    let started = Instant::now();
    for script in scripts.into_iter().take(limits.top_n) {
        if started.elapsed() >= limits.deadline {
            report.errors.push(
                "bundle fetch deadline reached; increase the deadline to inspect more scripts"
                    .into(),
            );
            break;
        }
        let cache = dir.join(format!(
            "{}.json",
            digest(&format!(
                "{}\n{}",
                script.url,
                script.etag.as_deref().unwrap_or("")
            ))
        ));
        if script.etag.is_some() {
            if let Some(mut bundle) =
                read_json_bounded::<Bundle>(&cache, (limits.bundle_bytes * 6 + 8192) as u64)?
            {
                if bundle.url == script.url
                    && bundle.etag == script.etag
                    && bundle.source.len() <= limits.bundle_bytes
                    && report.analysed_bytes + bundle.source.len() <= limits.total_bytes
                {
                    bundle.cached = true;
                    report.analysed_bytes += bundle.source.len();
                    report.bundles.push(bundle);
                    continue;
                }
            }
        }
        let result = async {
            let mut source = String::new();
            let mut offset = 0;
            let mut boundary_extra = 0;
            let chunk = BODY_LIMIT / 2;
            loop {
                // Even a range-ignoring server may return a full engine-sized body.
                ensure!(
                    report.reserved_bytes + 2 * BODY_LIMIT <= limits.total_bytes
                        && report.analysed_bytes + source.len() + chunk <= limits.total_bytes,
                    "bundle byte budget exhausted; increase the total cap"
                );
                report.reserved_bytes += 2 * BODY_LIMIT;
                let requested = chunk + boundary_extra;
                let mut headers = json!({"range":format!("bytes={offset}-{}",offset+requested-1)});
                if let Some(etag) = script.etag.as_ref().filter(|e| !e.starts_with("W/")) {
                    headers["if-match"] = json!(etag);
                }
                let response=transport::execute(&session,&script.url,"GET",Value::Null,headers,|url,method,_|{
                    if method!="GET" || !Url::parse(url).is_ok_and(|u|transport::permitted(&u,&origins)) {Err("bundle redirect left the approved origins; approve the application's CDN explicitly".into())}else{Ok(false)}
                },origins.clone(),json!({"timeout_ms":5000,"page_origin":base.origin().ascii_serialization()})).await.map_err(anyhow::Error::msg)?;
                let bytes = response["bytes_read"].as_u64().unwrap_or(0) as usize;
                report.fetched_bytes += bytes;
                let status = response["status"].as_u64().unwrap_or(0);
                if status == 416 && offset > 0 {
                    break;
                }
                ensure!(
                    matches!(status, 200 | 206),
                    "bundle HTTP {status}; revisit the page for fresh script URLs and validators"
                );
                if status == 206
                    && response["encoding_errors"] == true
                    && bytes == requested
                    && boundary_extra < 3
                {
                    // Re-fetch from the same aligned start, extending across a split UTF-8 scalar.
                    boundary_extra += 1;
                    continue;
                }
                ensure!(response["truncated"] != true,
                    "bundle response exceeded the shared transport's 1 MiB decoded limit; require server range support or raise the shared limit in a follow-up");
                ensure!(response["encoding_errors"] != true,
                    "bundle response remains undecodable after boundary retries; inspect its charset and retain it unparsed");
                let text = response["body"]
                    .as_str()
                    .context("bundle response is not text; check the script MIME type")?;
                ensure!(
                    source.len() + text.len() <= limits.bundle_bytes,
                    "bundle exceeds configured byte cap; increase the per-bundle limit"
                );
                source.push_str(text);
                if status == 200 || bytes < requested {
                    break;
                }
                ensure!(
                    script.etag.as_ref().is_some_and(|e| !e.starts_with("W/")),
                    "multi-range bundle has no ETag; cannot safely combine changing responses"
                );
                ensure!(
                    bytes == requested,
                    "server ignored requested range size; retain the bundle unparsed"
                );
                offset += bytes;
                boundary_extra = 0;
            }
            ensure!(
                report.analysed_bytes + source.len() <= limits.total_bytes,
                "bundle analysis budget exhausted; increase the total cap"
            );
            Ok::<_, anyhow::Error>(Bundle {
                url: script.url.clone(),
                etag: script.etag.clone(),
                source,
                cached: false,
            })
        };
        match tokio::time::timeout(limits.deadline.saturating_sub(started.elapsed()), result).await
        {
            Ok(Ok(bundle)) => {
                if bundle.etag.is_some() {
                    write_private_atomic(&cache, &serde_json::to_vec(&bundle)?)?;
                }
                report.analysed_bytes += bundle.source.len();
                report.bundles.push(bundle);
            }
            Ok(Err(e)) => report.errors.push(format!("{}: {e:#}", script.url)),
            Err(_) => {
                report.errors.push(format!(
                    "{}: fetch deadline; retry with a larger deadline",
                    script.url
                ));
                break;
            }
        }
    }
    Ok(report)
}
