//! Deterministic static-link traversal: same-origin GETs, no scripts or form actions.
use crate::{ingest, label};
use anyhow::{ensure, Context, Result};
use scraper::{Html, Selector};
use serde_json::{json, Value};
use std::{collections::BTreeSet, path::Path, time::Duration};
use url::Url;

pub fn safe_link(raw: &str, text: &str, origin: &str) -> bool {
    let (Ok(u), Ok(o)) = (Url::parse(raw), Url::parse(origin)) else {
        return false;
    };
    matches!(u.scheme(), "http" | "https")
        && u.origin() == o.origin()
        && u.username().is_empty()
        && u.password().is_none()
        && !label::denied(&format!("{} {} {text}", u.path(), u.query().unwrap_or("")))
}

pub async fn explore(origin: &str, atlas: &Path) -> Result<Value> {
    let u = Url::parse(origin)?;
    ensure!(
        safe_link(u.as_str(), "", origin),
        "unsafe exploration URL; use a public read-only HTTP(S) page"
    );
    let root = u.origin().ascii_serialization();
    let client = reqwest::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .timeout(Duration::from_secs(5))
        .build()?;
    let mut pending = BTreeSet::from([u.to_string()]);
    let mut seen = BTreeSet::new();
    let mut records = vec![];
    let mut errors = vec![];
    // Every response, including redirects and failures, consumes a slot.
    for _ in 0..16 {
        let Some(url) = pending.pop_first() else {
            break;
        };
        if !seen.insert(url.clone()) {
            continue;
        }
        let work = async {
            let mut response = client.get(&url).send().await?;
            if response.status().is_redirection() {
                if let Some(location) = response
                    .headers()
                    .get("location")
                    .and_then(|v| v.to_str().ok())
                {
                    let next = Url::parse(&url)?.join(location)?;
                    if safe_link(next.as_str(), "", &root)
                        && !seen.contains(next.as_str())
                        && pending.len() < 64
                    {
                        pending.insert(next.to_string());
                    }
                }
                return Ok::<_, anyhow::Error>(());
            }
            ensure!(
                response.content_length().unwrap_or(0) <= webjit_cdp::recording::BODY_LIMIT,
                "exploration response exceeds 1 MiB"
            );
            let status = response.status().as_u16();
            let mime = response
                .headers()
                .get("content-type")
                .and_then(|v| v.to_str().ok())
                .unwrap_or("")
                .to_owned();
            let mut bytes = vec![];
            while let Some(chunk) = response.chunk().await? {
                ensure!(
                    bytes.len() + chunk.len() <= webjit_cdp::recording::BODY_LIMIT as usize,
                    "exploration response exceeds 1 MiB"
                );
                bytes.extend_from_slice(&chunk);
            }
            let body = String::from_utf8(bytes).context("exploration response is not UTF-8")?;
            if mime.contains("html") {
                let document = Html::parse_document(&body);
                for node in document.select(&Selector::parse("a[href]").unwrap()) {
                    let Ok(mut next) =
                        Url::parse(&url)?.join(node.value().attr("href").unwrap_or(""))
                    else {
                        continue;
                    };
                    next.set_fragment(None);
                    if safe_link(next.as_str(), &node.text().collect::<String>(), &root)
                        && !seen.contains(next.as_str())
                        && pending.len() < 64
                    {
                        pending.insert(next.to_string());
                    }
                }
            }
            records.push(json!({"origin":root,"action":{"kind":"explore","target":url},
                "request":{"url":url,"method":"GET","headers":{},"post_data":null,"resource_type":"Document"},
                "response":{"status":status,"mime":mime,"body":body,"body_truncated":false}}));
            Ok(())
        };
        match tokio::time::timeout(Duration::from_secs(5), work).await {
            Ok(Ok(())) => {}
            error => errors.push(json!({"url":url,"error":format!("{error:?}")})),
        }
    }
    let dest = atlas.join(u.host_str().context("missing host")?);
    ingest::private_dir(&dest)?;
    let _lock = ingest::lock(&dest.join(".compile.lock"), false).await?;
    crate::retention::atlas(atlas, &dest)?;
    let compilation = ingest::compile_host(&records, &dest).await?;
    Ok(
        json!({"status":if errors.is_empty(){"complete"}else{"partial"},"origin":root,"pages_loaded":records.len(),"requests":seen.len(),"errors":errors,"compilation":compilation,"endpoints_after":compilation["endpoints"],"transport":"static GET; scripts disabled"}),
    )
}
