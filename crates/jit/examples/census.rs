//! Read-only live census; no product changes, task execution, credentials, or models.
//! Start an isolated owned stock browser (see REPORT.md), set WEBJIT_JIT=0 and WEBJIT_CDP.
//! cargo run --release -p webjit-jit --example census
use anyhow::{ensure, Context, Result};
use regex::Regex;
use reqwest::{Client, Url};
use serde_json::{json, Value};
use std::{
    collections::{BTreeMap, BTreeSet},
    io::Write,
    sync::{Arc, Mutex},
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};
use tokio::{task::JoinSet, time::timeout};
use webjit_cdp::{Browser, Page};

const SAMPLE: usize = 65536;
const BODY: usize = 1024 * 1024;
const SOURCES: &[&str] = &[
    "network",
    "hydration",
    "json_ld",
    "microdata_rdfa",
    "meta",
    "robots",
    "sitemap",
    "feeds",
    "api_specs",
    "well_known",
    "forms",
    "dom",
    "accessibility",
    "js_hints",
];
fn s(v: &Value) -> &str {
    v.as_str().unwrap_or("")
}
fn arr(v: &Value) -> &[Value] {
    v.as_array().map(Vec::as_slice).unwrap_or(&[])
}
fn clip(text: &str, limit: usize) -> &str {
    let mut n = text.len().min(limit);
    while !text.is_char_boundary(n) {
        n -= 1;
    }
    &text[..n]
}
fn source() -> Value {
    json!({"present":false,"count":0,"bytes":0,"sample":"","items":[],"errors":[],"status":"measured"})
}
fn add(src: &mut Value, text: &str, item: Value) {
    src["present"] = json!(true);
    src["count"] = json!(src["count"].as_u64().unwrap_or(0) + 1);
    src["bytes"] = json!(src["bytes"].as_u64().unwrap_or(0) + text.len() as u64);
    src["sample"] = json!(clip(
        &format!("{}\n{}", s(&src["sample"]), clip(text, 16384)),
        SAMPLE
    ));
    src["items"].as_array_mut().unwrap().push(item);
}
fn error(src: &mut Value, text: String) {
    src["status"] = json!("partial");
    src["errors"].as_array_mut().unwrap().push(json!(text));
}
fn arrays(v: &Value) -> Vec<Value> {
    let mut out = vec![];
    let mut check = |p: String, v: &Value| {
        if let Some(a) = v.as_array() {
            out.push(json!({"path":p,"rows":a.len(),"object_rows":a.iter().filter(|v|v.is_object()).count(),"first_row_fields":a.first().and_then(Value::as_object).map(|o|o.keys().collect::<Vec<_>>())}));
        }
    };
    check("$".into(), v);
    if let Some(o) = v.as_object() {
        for (k, v) in o {
            check(format!("$.{k}"), v);
        }
    }
    out
}

// Host probes are separate from the page's observed network and never count HTML fallbacks.
async fn fetch(client: &Client, url: &str, query: bool) -> Value {
    let result = async {
        let mut request = client.get(url);
        if query {
            request=request.query(&[("query","query CensusIntrospection { __schema { queryType { name } types { name kind fields { name } } } }")]);
        }
        let mut response = request.send().await?;
        let status = response.status().as_u16();
        let mime = response
            .headers()
            .get("content-type")
            .and_then(|v| v.to_str().ok())
            .unwrap_or("")
            .to_string();
        let final_url = response.url().to_string();
        let mut bytes = Vec::new();
        let mut truncated = false;
        while let Some(chunk) = response.chunk().await? {
            let left = BODY.saturating_sub(bytes.len());
            bytes.extend_from_slice(&chunk[..chunk.len().min(left)]);
            if chunk.len() > left {
                truncated = true;
                break;
            }
        }
        let text = String::from_utf8_lossy(&bytes).to_string();
        Ok::<_, anyhow::Error>(
            json!({"url":url,"final_url":final_url,"status":status,"mime":mime,"bytes":bytes.len(),"truncated":truncated,"text":text}),
        )
    };
    match timeout(Duration::from_secs(4), result).await {
        Ok(Ok(v)) => v,
        Ok(Err(e)) => json!({"url":url,"error":format!("{e:#}")}),
        Err(_) => json!({"url":url,"error":"probe timeout (4 s)"}),
    }
}
fn success(v: &Value) -> bool {
    (200..300).contains(&v["status"].as_u64().unwrap_or(0))
}
fn probe_meta(v: &Value) -> Value {
    let mut v = v.clone();
    if let Some(text) = v.as_object_mut().unwrap().remove("text") {
        v["sample"] = json!(clip(s(&text), 1024));
    }
    v
}
async fn probes(client: Client, root: String) -> Value {
    let mut jobs = JoinSet::new();
    for (kind, path) in [
        ("robots", "/robots.txt"),
        ("sitemap", "/sitemap.xml"),
        ("api_specs", "/openapi.json"),
        ("api_specs", "/swagger.json"),
        ("api_specs", "/.well-known/openapi.json"),
        ("api_specs", "/.well-known/ai-plugin.json"),
        ("api_specs", "/.well-known/security.txt"),
        ("api_specs", "/.well-known/assetlinks.json"),
    ] {
        let client = client.clone();
        let url = format!("{root}{path}");
        jobs.spawn(async move { (kind, fetch(&client, &url, false).await) });
    }
    let mut out = json!({"robots":source(),"sitemap":source(),"api_specs":source(),"well_known":source(),"attempts":[]});
    let mut discovered = BTreeSet::new();
    while let Some(r) = jobs.join_next().await {
        let (kind, v) = r.unwrap();
        out["attempts"].as_array_mut().unwrap().push(probe_meta(&v));
        let text = s(&v["text"]);
        if !success(&v) {
            // 404/410 are a measured absence; other HTTP failures are inconclusive.
            if !matches!(v["status"].as_u64(), Some(404 | 410)) {
                error(&mut out[kind], probe_meta(&v).to_string());
                if s(&v["url"]).contains("/.well-known/") {
                    error(&mut out["well_known"], probe_meta(&v).to_string());
                }
            }
            continue;
        }
        let lower = text.trim_start().to_lowercase();
        let html = lower.starts_with("<!doctype html")
            || lower.starts_with("<html")
            || s(&v["mime"]).contains("text/html");
        if s(&v["url"]).contains("/.well-known/") && !html && !text.trim().is_empty() {
            add(&mut out["well_known"], text, probe_meta(&v));
        }
        let valid = match kind {
            "robots" => {
                !html
                    && text.lines().any(|l| {
                        ["user-agent:", "sitemap:", "disallow:", "allow:"]
                            .iter()
                            .any(|p| l.trim().to_lowercase().starts_with(p))
                    })
            }
            "sitemap" => !html && (lower.contains("<urlset") || lower.contains("<sitemapindex")),
            _ => serde_json::from_str::<Value>(text).ok().is_some_and(|j| {
                j.get("openapi").is_some()
                    || j.get("swagger").is_some()
                    || j.get("schema_version").is_some()
            }),
        };
        if valid {
            let mut meta = probe_meta(&v);
            if kind == "robots" {
                let urls: Vec<_> = text
                    .lines()
                    .filter_map(|l| {
                        l.split_once(':')
                            .filter(|(k, _)| k.trim().eq_ignore_ascii_case("sitemap"))
                            .map(|(_, v)| v.trim().to_string())
                    })
                    .collect();
                discovered.extend(urls.iter().cloned());
                meta["sitemaps"] = json!(urls);
            }
            if kind == "sitemap" {
                sitemap_meta(&mut meta, text);
            }
            add(&mut out[kind], text, meta);
        } else if !html && kind == "api_specs" && !text.trim().is_empty() {
            // Well-known documents are discovery artifacts, not automatically API specs.
            out["attempts"].as_array_mut().unwrap().last_mut().unwrap()["non_spec_document"] =
                json!(true);
        }
    }
    for url in discovered
        .into_iter()
        .filter(|u| u != &format!("{root}/sitemap.xml"))
        .take(2)
    {
        let Ok(parsed) = Url::parse(&url) else {
            continue;
        };
        if !matches!(parsed.scheme(), "http" | "https") {
            continue;
        }
        let v = fetch(&client, &url, false).await;
        let text = s(&v["text"]);
        out["attempts"].as_array_mut().unwrap().push(probe_meta(&v));
        if success(&v) && (text.contains("<urlset") || text.contains("<sitemapindex")) {
            let mut meta = probe_meta(&v);
            sitemap_meta(&mut meta, text);
            add(&mut out["sitemap"], text, meta);
        } else {
            error(&mut out["sitemap"], probe_meta(&v).to_string());
        }
    }
    out
}
fn sitemap_meta(meta: &mut Value, text: &str) {
    meta["url_count"] = json!(Regex::new(r"<(?:(?:\w+):)?url(?:\s|>)")
        .unwrap()
        .find_iter(text)
        .count());
    meta["sitemap_count"] = json!(Regex::new(r"<(?:(?:\w+):)?sitemap(?:\s|>)")
        .unwrap()
        .find_iter(text)
        .count());
    meta["loc_count"] = json!(Regex::new(r"<(?:(?:\w+):)?loc(?:\s|>)")
        .unwrap()
        .find_iter(text)
        .count());
}

#[derive(Default)]
struct Traffic {
    requests: BTreeMap<String, Value>,
    lost: u64,
    last: Option<Instant>,
}
async fn capture(
    page: Page,
    traffic: Arc<Mutex<Traffic>>,
    mut rx: tokio::sync::broadcast::Receiver<webjit_cdp::Event>,
) {
    loop {
        let event = match rx.recv().await {
            Ok(e) => e,
            Err(tokio::sync::broadcast::error::RecvError::Lagged(n)) => {
                traffic.lock().unwrap().lost += n;
                continue;
            }
            Err(_) => break,
        };
        if event.session.as_deref() != Some(&page.session) {
            continue;
        }
        let p = &event.params;
        let id = s(&p["requestId"]).to_string();
        let mut t = traffic.lock().unwrap();
        match event.method.as_str() {
            "Network.requestWillBeSent" => {
                if t.requests.len() < 4096 {
                    t.requests.insert(id,json!({"url":p["request"]["url"],"type":p["type"],"initiator":p["initiator"]["type"],"method":p["request"]["method"],"decoded_bytes":0}));
                    if matches!(s(&p["type"]), "Document" | "Script" | "XHR" | "Fetch") {
                        t.last = Some(Instant::now());
                    }
                }
            }
            "Network.responseReceived" => {
                if let Some(r) = t.requests.get_mut(&id) {
                    r["status"] = p["response"]["status"].clone();
                    r["mime"] = p["response"]["mimeType"].clone();
                    r["frame_id"] = p["frameId"].clone();
                }
            }
            "Network.dataReceived" => {
                if let Some(r) = t.requests.get_mut(&id) {
                    r["decoded_bytes"] = json!(
                        r["decoded_bytes"].as_u64().unwrap_or(0)
                            + p["dataLength"].as_u64().unwrap_or(0)
                    );
                }
            }
            "Network.loadingFinished" => {
                if let Some(r) = t.requests.get_mut(&id) {
                    r["finished"] = json!(true);
                    r["transfer_bytes"] = p["encodedDataLength"].clone();
                }
            }
            "Network.loadingFailed" => {
                if let Some(r) = t.requests.get_mut(&id) {
                    r["error"] = p["errorText"].clone();
                }
            }
            _ => {}
        }
    }
}
async fn collect_network(page: &Page, requests: &BTreeMap<String, Value>) -> Value {
    let mut out = source();
    out["rejected_items"] = json!([]);
    let mut jobs = JoinSet::new();
    let mut observed = 0;
    let mut observed_bytes = 0;
    for (id, r) in requests {
        if !matches!(s(&r["type"]), "Fetch" | "XHR") {
            continue;
        }
        if !(webjit_cdp::recording::json_mime(s(&r["mime"]))
            || s(&r["url"]).to_lowercase().contains("graphql"))
        {
            continue;
        }
        observed += 1;
        observed_bytes += r["decoded_bytes"].as_u64().unwrap_or(0);
        if jobs.len() >= 64
            || r["finished"] != true
            || r["decoded_bytes"].as_u64().unwrap_or(0) > BODY as u64
        {
            error(
                &mut out,
                format!(
                    "body skipped (incomplete, >1 MiB, or >64 responses): {}",
                    s(&r["url"])
                ),
            );
            continue;
        }
        let page = page.clone();
        let id = id.clone();
        let r = r.clone();
        jobs.spawn(async move {
            let body = timeout(
                Duration::from_secs(2),
                page.cmd("Network.getResponseBody", json!({"requestId":id})),
            )
            .await;
            (id, r, body)
        });
    }
    let mut results = vec![];
    while let Some(r) = jobs.join_next().await {
        results.push(r.unwrap());
    }
    results.sort_by(|a, b| a.0.cmp(&b.0));
    for (_, mut r, result) in results {
        match result {
            Ok(Ok(v)) if v["base64Encoded"] != true && s(&v["body"]).len() <= BODY => {
                let text = s(&v["body"]);
                match serde_json::from_str::<Value>(text) {
                    Ok(value) => {
                        r["row_arrays"] = json!(arrays(&value));
                        r["body_bytes"] = json!(text.len());
                        add(&mut out, text, r);
                    }
                    Err(e) => {
                        r["body_sample"] = json!(clip(text, 2048));
                        r["body_bytes"] = json!(text.len());
                        r["parse_error"] = json!(e.to_string());
                        out["rejected_items"]
                            .as_array_mut()
                            .unwrap()
                            .push(r.clone());
                        error(&mut out, format!("non-JSON body {}: {e}", s(&r["url"])));
                    }
                }
            }
            other => error(
                &mut out,
                format!(
                    "body unavailable {}: {}",
                    s(&r["url"]),
                    clip(&format!("{other:?}"), 200)
                ),
            ),
        }
    }
    out["observed_count"] = json!(observed);
    out["observed_decoded_bytes"] = json!(observed_bytes);
    out
}
async fn bundles(
    client: &Client,
    requests: &BTreeMap<String, Value>,
    dom_scripts: &Value,
) -> Value {
    let mut unique: BTreeMap<String, u64> = BTreeMap::new();
    for r in requests.values().filter(|r| r["type"] == "Script") {
        unique
            .entry(s(&r["url"]).to_string())
            .and_modify(|n| *n = (*n).max(r["decoded_bytes"].as_u64().unwrap_or(0)))
            .or_insert(r["decoded_bytes"].as_u64().unwrap_or(0));
    }
    for url in arr(dom_scripts) {
        unique.entry(s(url).to_string()).or_default();
    }
    let mut scripts: Vec<_> = unique.into_iter().collect();
    let count = scripts.len();
    scripts.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    let mut jobs = JoinSet::new();
    for (url, size) in scripts.iter().take(3) {
        let client = client.clone();
        let url = url.clone();
        let size = *size;
        jobs.spawn(async move { (size, fetch(&client, &url, false).await) });
    }
    let literals =
        Regex::new(r#"["']([^"'\r\n]{0,240}(?:/api/|graphql|\.json\?)[^"'\r\n]{0,240})["']"#)
            .unwrap();
    let mut out = source();
    out["script_count"] = json!(count);
    out["script_urls"] = json!(scripts);
    let mut results = vec![];
    while let Some(r) = jobs.join_next().await {
        results.push(r.unwrap());
    }
    results.sort_by(|a, b| b.0.cmp(&a.0).then(s(&a.1["url"]).cmp(s(&b.1["url"]))));
    for (size, v) in results {
        if !success(&v) || s(&v["mime"]).contains("text/html") {
            error(&mut out, probe_meta(&v).to_string());
            continue;
        }
        let text = s(&v["text"]);
        let matches: Vec<_> = literals
            .captures_iter(text)
            .map(|c| c[1].to_string())
            .collect();
        let mut meta = probe_meta(&v);
        meta["observed_decoded_bytes"] = json!(size);
        meta["hint_count"] = json!(matches.len());
        meta["api_literals"] = json!(matches.iter().filter(|s| s.contains("/api/")).count());
        meta["graphql_literals"] = json!(matches.iter().filter(|s| s.contains("graphql")).count());
        meta["json_query_literals"] =
            json!(matches.iter().filter(|s| s.contains(".json?")).count());
        // Sample endpoint literals rather than minified program text; bytes are scanned bytes.
        let before = out["bytes"].as_u64().unwrap_or(0);
        add(&mut out, &matches.join("\n"), meta);
        out["bytes"] = json!(before + text.len() as u64);
    }
    out["present"] = json!(arr(&out["items"])
        .iter()
        .any(|i| i["hint_count"].as_u64().unwrap_or(0) > 0));
    out
}

async fn inspect(page: &Page, task: &Value, row: Arc<Mutex<Value>>, client: Client) -> Result<()> {
    let started = Instant::now();
    let traffic = Arc::new(Mutex::new(Traffic::default()));
    let recorder = tokio::spawn(capture(
        page.clone(),
        traffic.clone(),
        page.conn.subscribe(),
    ));
    // Abort the event consumer even if the site's outer deadline cancels this future.
    struct Abort(tokio::task::JoinHandle<()>);
    impl Drop for Abort {
        fn drop(&mut self) {
            self.0.abort();
        }
    }
    let _recorder = Abort(recorder);
    let url = s(&task["start_url"]);
    let root = Url::parse(url)?.origin().ascii_serialization();
    let probe_future = probes(client.clone(), root);
    let visit = async {
        let navigation = timeout(
            Duration::from_secs(6),
            page.cmd("Page.navigate", json!({"url":url})),
        )
        .await;
        match navigation {
            Ok(Ok(v)) => {
                row.lock().unwrap()["navigation"] = v;
            }
            other => row.lock().unwrap()["navigation_error"] = json!(format!("{other:?}")),
        }
        loop {
            let elapsed = started.elapsed();
            let quiet = traffic
                .lock()
                .unwrap()
                .last
                .is_none_or(|t| t.elapsed() > Duration::from_millis(900));
            if elapsed > Duration::from_secs(9) || (elapsed > Duration::from_secs(3) && quiet) {
                break;
            }
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
        let _ = timeout(
            Duration::from_millis(600),
            page.cmd("Page.stopLoading", json!({})),
        )
        .await;
        let snapshot = timeout(Duration::from_secs(2), page.eval(include_str!("census.js"))).await;
        match snapshot {
            Ok(Ok(v)) => {
                let mut row = row.lock().unwrap();
                for (k, v) in v["sources"]
                    .as_object()
                    .context("DOM census returned no sources")?
                {
                    row["sources"][k] = v.clone();
                }
                for k in [
                    "url",
                    "title",
                    "ready_state",
                    "challenge_hint",
                    "script_urls",
                    "well_known_links",
                ] {
                    row[k] = v[k].clone();
                }
            }
            other => row.lock().unwrap()["snapshot_error"] = json!(format!("{other:?}")),
        }
        let ax = timeout(
            Duration::from_secs(2),
            page.cmd("Accessibility.getFullAXTree", json!({})),
        )
        .await;
        match ax {
            Ok(Ok(v)) => {
                let text = arr(&v["nodes"])
                    .iter()
                    .filter(|n| n["ignored"] != true)
                    .flat_map(|n| {
                        [
                            s(&n["name"]["value"]),
                            s(&n["value"]["value"]),
                            s(&n["description"]["value"]),
                        ]
                    })
                    .filter(|s| !s.is_empty())
                    .collect::<Vec<_>>()
                    .join("\n");
                let mut src = source();
                add(
                    &mut src,
                    &text,
                    json!({"nodes":arr(&v["nodes"]).len(),"semantic_bytes":text.len()}),
                );
                src["bytes"] = json!(v.to_string().len());
                src["sample"] = json!(clip(&text, SAMPLE));
                src["present"] = json!(!text.is_empty());
                row.lock().unwrap()["sources"]["accessibility"] = src;
            }
            other => error(
                &mut row.lock().unwrap()["sources"]["accessibility"],
                format!("{other:?}"),
            ),
        }
        Ok::<_, anyhow::Error>(())
    };
    let (probed, visited) = tokio::join!(probe_future, visit);
    visited?;
    {
        let mut row = row.lock().unwrap();
        for key in ["robots", "sitemap", "api_specs", "well_known"] {
            row["sources"][key] = probed[key].clone();
        }
        row["probe_attempts"] = probed["attempts"].clone();
    }
    let requests = traffic.lock().unwrap().requests.clone();
    {
        let mut row = row.lock().unwrap();
        row["network_events_lost"] = json!(traffic.lock().unwrap().lost);
        row["request_count"] = json!(requests.len());
        row["documents"] = json!(requests
            .values()
            .filter(|r| r["type"] == "Document")
            .collect::<Vec<_>>());
    }
    let dom_scripts = row.lock().unwrap()["script_urls"].clone();
    let extras = async {
        let mut out = source();
        let mut urls = BTreeSet::new();
        for r in requests.values() {
            if !matches!(s(&r["type"]), "XHR" | "Fetch") {
                continue;
            }
            if let Ok(mut u) = Url::parse(s(&r["url"])) {
                if u.path().to_lowercase().contains("graphql") {
                    u.set_query(None);
                    u.set_fragment(None);
                    urls.insert((u.to_string(), true));
                }
            }
        }
        for v in arr(&row.lock().unwrap()["well_known_links"]) {
            if let Ok(u) = Url::parse(s(v)) {
                if matches!(u.scheme(), "http" | "https") {
                    urls.insert((u.to_string(), false));
                }
            }
        }
        let mut jobs = JoinSet::new();
        for (url, gql) in urls.into_iter().take(6) {
            let client = client.clone();
            jobs.spawn(async move { (gql, fetch(&client, &url, gql).await) });
        }
        while let Some(r) = jobs.join_next().await {
            let (gql, v) = r?;
            let text = s(&v["text"]);
            let j = serde_json::from_str::<Value>(text).unwrap_or(Value::Null);
            let valid = if gql {
                !j["data"]["__schema"].is_null()
            } else {
                j.get("openapi").is_some()
                    || j.get("swagger").is_some()
                    || j.get("schema_version").is_some()
            };
            if success(&v) && valid {
                let mut meta = probe_meta(&v);
                meta["introspection"] = json!(gql);
                add(&mut out, text, meta);
            } else {
                error(&mut out, probe_meta(&v).to_string());
            }
        }
        Ok::<_, anyhow::Error>(out)
    };
    let (network, hints, extra) = tokio::join!(
        collect_network(page, &requests),
        bundles(&client, &requests, &dom_scripts),
        extras
    );
    let mut row = row.lock().unwrap();
    row["sources"]["network"] = network;
    row["sources"]["js_hints"] = hints;
    if let Ok(extra) = extra {
        for item in arr(&extra["items"]) {
            row["sources"]["api_specs"]["items"]
                .as_array_mut()
                .unwrap()
                .push(item.clone());
        }
        let a = &mut row["sources"]["api_specs"];
        a["count"] = json!(a["count"].as_u64().unwrap_or(0) + extra["count"].as_u64().unwrap_or(0));
        a["bytes"] = json!(a["bytes"].as_u64().unwrap_or(0) + extra["bytes"].as_u64().unwrap_or(0));
        a["present"] = json!(a["present"] == true || extra["present"] == true);
        a["sample"] = json!(clip(
            &format!("{}\n{}", s(&a["sample"]), s(&extra["sample"])),
            SAMPLE
        ));
        for e in arr(&extra["errors"]) {
            error(a, s(e).to_string());
        }
    }
    Ok(())
}

fn terms(goal: &str) -> BTreeSet<String> {
    let urls = Regex::new(r"https?://\S+").unwrap();
    let stop:BTreeSet<_>="a an the and or for to of in on at by with without from into is are was were be been being as it its this that these those i you your their them they we our what which who how where when why can could would should must may might do does did has have had not no only both all any each one then than also now use using go find show report open click select selected enter fill make set read browse check get take return give provide format label prefix include includes including excluding inspect wait start finish appears full first second three two latest primary final site page website task answer way need names name fields field text title titles count number value results result section button buttons link links box search sentence described documented shown logged current once twice option please us up out about more most such so if s t".split_whitespace().collect();
    Regex::new(r"[A-Za-z]+|[0-9]+(?:\.[0-9]+)*")
        .unwrap()
        .find_iter(&urls.replace_all(goal, " "))
        .map(|m| m.as_str().to_ascii_lowercase())
        .filter(|t| !stop.contains(t.as_str()))
        .collect()
}
fn coverage(row: &mut Value) {
    let keys = terms(s(&row["goal"]));
    row["key_terms"] = json!(keys);
    let token = Regex::new(r"[A-Za-z]+|[0-9]+(?:\.[0-9]+)*").unwrap();
    for key in SOURCES {
        let src = &mut row["sources"][key];
        let text = s(&src["sample"]).to_ascii_lowercase();
        let found: BTreeSet<_> = token.find_iter(&text).map(|m| m.as_str()).collect();
        let matched: Vec<_> = keys.iter().filter(|k| found.contains(k.as_str())).collect();
        src["coverage"] = json!({"matched_terms":matched,"total_terms":keys.len(),"fraction":if keys.is_empty(){0.0}else{matched.len() as f64/keys.len() as f64},"any":!matched.is_empty(),"half":!keys.is_empty()&&matched.len()*2>=keys.len(),"all":!keys.is_empty()&&matched.len()==keys.len()});
        src["sample_bytes"] = json!(text.len());
        src["sample_truncated"] =
            json!(src["bytes"].as_u64().unwrap_or(0) > s(&src["sample"]).len() as u64);
    }
}
async fn run(browser: Arc<Browser>, client: Client, task: Value) -> Value {
    let started = Instant::now();
    let mut initial = json!({"suite":task["suite"],"id":task["id"],"goal":task["goal"],"start_url":task["start_url"],"sources":{},"load_status":"unverified"});
    for key in SOURCES {
        initial["sources"][key] = source();
        initial["sources"][key]["status"] = json!("unmeasured");
    }
    let row = Arc::new(Mutex::new(initial));
    let mut context = None;
    let work = async {
        let created = browser
            .conn
            .send(
                "Target.createBrowserContext",
                json!({"disposeOnDetach":true}),
                None,
            )
            .await?;
        let id = s(&created["browserContextId"]).to_string();
        context = Some(id.clone());
        let target = browser
            .conn
            .send(
                "Target.createTarget",
                json!({"url":"about:blank","browserContextId":id,"background":true}),
                None,
            )
            .await?;
        let page = browser.attach(s(&target["targetId"])).await?;
        page.cmd("Network.setCacheDisabled", json!({"cacheDisabled":true}))
            .await?;
        inspect(&page, &task, row.clone(), client).await
    };
    match timeout(Duration::from_secs(19), work).await {
        Ok(Ok(())) => {}
        Ok(Err(e)) => row.lock().unwrap()["error"] = json!(format!("{e:#}")),
        Err(_) => row.lock().unwrap()["error"] = json!("site deadline (19 s work + 1 s cleanup)"),
    }
    if let Some(id) = context {
        if !matches!(
            timeout(
                Duration::from_millis(900),
                browser.conn.send(
                    "Target.disposeBrowserContext",
                    json!({"browserContextId":id}),
                    None
                )
            )
            .await,
            Ok(Ok(_))
        ) {
            row.lock().unwrap()["cleanup_error"] =
                json!("context disposal did not confirm within 900 ms");
        }
    }
    let mut row = row.lock().unwrap().clone();
    let docs = arr(&row["documents"]);
    let frame = &row["navigation"]["frameId"];
    let doc = docs
        .iter()
        .rev()
        .find(|d| &d["frame_id"] == frame)
        .or_else(|| docs.last());
    let status = doc.and_then(|d| d["status"].as_u64()).unwrap_or(0);
    row["http_status"] = json!(status);
    row["load_failure_reason"] = json!(if !row["navigation"]["errorText"].is_null() {
        format!("navigation error: {}", s(&row["navigation"]["errorText"]))
    } else if row["snapshot_error"].is_string() {
        format!(
            "DOM snapshot unavailable (2 s limit): {}",
            s(&row["snapshot_error"])
        )
    } else if row["sources"]["dom"]["present"] != true {
        format!(
            "empty DOM text after bounded load; title: {}; HTTP {status}",
            s(&row["title"])
        )
    } else if row["challenge_hint"] == true {
        format!(
            "challenge/block text detected; title: {}; HTTP {status}",
            s(&row["title"])
        )
    } else if status >= 400 {
        format!("HTTP {status}; title: {}", s(&row["title"]))
    } else if status == 0 {
        "main-document HTTP status unavailable".into()
    } else {
        String::new()
    });
    row["load_status"] = json!(if !row["navigation"]["errorText"].is_null()
        || row["snapshot_error"].is_string()
        || row["sources"]["dom"]["present"] != true
    {
        "failed"
    } else if row["challenge_hint"] == true {
        "challenge"
    } else if status >= 400 {
        "http_error"
    } else if status == 0 {
        "unverified"
    } else {
        "loaded"
    });
    row["elapsed_ms"] = json!(started.elapsed().as_millis());
    coverage(&mut row);
    row
}

#[tokio::main]
async fn main() -> Result<()> {
    ensure!(
        std::env::var("WEBJIT_JIT").as_deref() == Ok("0"),
        "set WEBJIT_JIT=0; census uses its own bounded recorder"
    );
    let endpoint = std::env::var("WEBJIT_CDP")
        .context("start an isolated owned stock Chromium, then set WEBJIT_CDP")?;
    let url = Url::parse(&endpoint)?;
    ensure!(
        url.host_str() == Some("127.0.0.1") && url.port().is_some_and(|p| p != 19222),
        "use an explicit isolated loopback CDP port; never 19222"
    );
    let out = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "bench/results/census".into());
    std::fs::create_dir_all(&out)?;
    let browser = Arc::new(Browser::connect(&endpoint).await?);
    let version = browser
        .conn
        .send("Browser.getVersion", json!({}), None)
        .await?;
    let client = Client::builder()
        .timeout(Duration::from_secs(4))
        .redirect(reqwest::redirect::Policy::limited(3))
        .user_agent("webjit-census/1 (read-only measurement)")
        .build()?;
    let mut tasks = vec![];
    let url_re = Regex::new(r"https?://[^\s]+")?;
    for (suite, path) in [
        ("omw-easy", "bench/omw-easy.json"),
        ("tasks", "bench/tasks.json"),
    ] {
        let input: Value = serde_json::from_slice(&std::fs::read(path)?)?;
        for task in arr(&input) {
            let mut task = task.clone();
            task["suite"] = json!(suite);
            let start = task["website"]
                .as_str()
                .map(str::to_owned)
                .or_else(|| {
                    url_re
                        .find(s(&task["goal"]))
                        .map(|m| m.as_str().trim_end_matches(['.', ',', ';']).to_string())
                })
                .context("task has no start URL")?;
            task["start_url"] = json!(start);
            tasks.push(task);
        }
    }
    let limit = std::env::var("CENSUS_LIMIT")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(tasks.len());
    tasks.truncate(limit);
    std::fs::write(
        format!("{out}/run.json"),
        serde_json::to_vec_pretty(
            &json!({"started_unix":SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs(),"browser":version,"cdp":endpoint,"tasks":tasks.len(),"concurrency":4,"site_budget_ms":20000,"sample_limit":SAMPLE,"per_item_sample_limit":16384,"body_limit":BODY,"probe_timeout_ms":4000,"recorder":"census-only; main frame session and same-process frames; no workers/OOPIF autoattach","revision":std::process::Command::new("git").args(["rev-parse","HEAD"]).output().ok().map(|o|String::from_utf8_lossy(&o.stdout).trim().to_string())}),
        )?,
    )?;
    // Only the isolated browser's initial blank target is closed; never attach to an existing site.
    for t in browser.targets().await? {
        ensure!(
            t.url == "about:blank",
            "isolated browser contains an existing page; stop it and start a clean owned browser"
        );
        browser.close_target(&t.id).await?;
    }
    let mut file = std::fs::File::create(format!("{out}/sites.jsonl"))?;
    let mut pending = tasks.into_iter();
    let mut jobs = JoinSet::new();
    let mut done = 0;
    loop {
        while jobs.len() < 4 {
            if let Some(task) = pending.next() {
                jobs.spawn(run(browser.clone(), client.clone(), task));
            } else {
                break;
            }
        }
        let Some(result) = jobs.join_next().await else {
            break;
        };
        let row = result?;
        writeln!(file, "{}", webjit_cdp::recording::jsonl(&row)?)?;
        file.flush()?;
        done += 1;
        eprintln!(
            "{done}: {} {} {} ({} ms)",
            s(&row["suite"]),
            s(&row["id"]),
            s(&row["load_status"]),
            row["elapsed_ms"]
        );
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn proxy_drops_urls_and_instructions_but_keeps_numbers() {
        assert_eq!(
            terms("Go to https://x.example/42 and Find Rust programming language 0.28.1."),
            ["0.28.1", "language", "programming", "rust"]
                .into_iter()
                .map(str::to_owned)
                .collect()
        );
        let mut row = json!({"goal":"Find Rust 42","sources":{}});
        for key in SOURCES {
            row["sources"][key] = source();
        }
        row["sources"]["dom"]["sample"] = json!("Trust 42");
        coverage(&mut row);
        assert_eq!(
            row["sources"]["dom"]["coverage"]["matched_terms"],
            json!(["42"])
        );
        assert_eq!(row["sources"]["dom"]["coverage"]["fraction"], json!(0.5));
        assert_eq!(row["sources"]["network"]["coverage"]["any"], false);
    }
    #[test]
    fn row_arrays_are_root_and_immediate_children_only() {
        let rows = arrays(&json!({"items":[{"id":1}],"nested":{"items":[1]}}));
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0]["path"], "$.items");
        assert_eq!(rows[0]["object_rows"], 1);
        assert_eq!(arrays(&json!([1, 2]))[0]["rows"], 2);
        let mut meta = json!({});
        sitemap_meta(
            &mut meta,
            "<urlset><url><loc>a</loc></url><url><loc>b</loc></url></urlset>",
        );
        assert_eq!(meta["url_count"], 2);
        assert_eq!(meta["sitemap_count"], 0);
        assert_eq!(meta["loc_count"], 2);
    }
    #[test]
    fn sample_is_bounded_and_not_selected_using_goal() {
        let mut src = source();
        add(&mut src, &"é".repeat(20000), json!({}));
        assert_eq!(s(&src["sample"]).len(), 16385);
        assert_eq!(src["bytes"], 40000);
        for _ in 0..8 {
            add(&mut src, &"x".repeat(20000), json!({}));
        }
        assert!(s(&src["sample"]).len() <= SAMPLE);
        assert_eq!(src["count"], 9);
    }
}
