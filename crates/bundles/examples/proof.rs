//! Explicit live proof only. WEBJIT_CDP must be an isolated owned Chromium, never 19222.
use anyhow::{ensure, Context, Result};
use serde_json::{json, Value};
use std::{
    collections::{BTreeMap, BTreeSet},
    io::Write,
    path::PathBuf,
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};
use webjit_bundles::{analyse, fetch_bundles, verify, Limits, Script};
use webjit_cdp::Browser;
#[tokio::main]
async fn main() -> Result<()> {
    let endpoint = std::env::var("WEBJIT_CDP")
        .context("start an isolated owned browser and set WEBJIT_CDP")?;
    let u = url::Url::parse(&endpoint)?;
    ensure!(
        u.host_str() == Some("127.0.0.1") && u.port().is_some_and(|p| p != 19222),
        "use an isolated loopback browser, never port 19222"
    );
    let sites: Vec<String> = std::env::args().skip(1).collect();
    ensure!(!sites.is_empty(), "pass census start URLs to inspect");
    let census: Vec<Value> = std::fs::read_to_string("bench/results/census/sites.jsonl")?
        .lines()
        .map(serde_json::from_str)
        .collect::<std::result::Result<_, _>>()?;
    for site in &sites {
        ensure!(
            census.iter().any(|r| r["url"] == *site
                && r["load_status"] == "loaded"
                && r["sources"]["js_hints"]["present"] == true),
            "{site} was not a normally loaded js_hints census site"
        );
    }
    let browser = Browser::connect(&endpoint).await?;
    let out = PathBuf::from(".local/bundles-live");
    std::fs::create_dir_all(&out)?;
    let mut file = std::fs::File::create(out.join("sites.jsonl"))?;
    let version = browser
        .conn
        .send("Browser.getVersion", json!({}), None)
        .await?;
    std::fs::write(
        out.join("run.json"),
        serde_json::to_vec_pretty(
            &json!({"browser":version,"cdp":endpoint,"limits":{"scripts":12,"total_bytes":16777216,"bundle_bytes":8388608},"sites":sites}),
        )?,
    )?;
    for site in sites {
        let start = Instant::now();
        let context = browser
            .conn
            .send(
                "Target.createBrowserContext",
                json!({"disposeOnDetach":true}),
                None,
            )
            .await?;
        let context = context["browserContextId"].as_str().context("context id")?;
        let work = async {
            let target = browser
                .conn
                .send(
                    "Target.createTarget",
                    json!({"url":"about:blank","background":true,"browserContextId":context}),
                    None,
                )
                .await?;
            let page = browser
                .attach(target["targetId"].as_str().context("target id")?)
                .await?;
            page.cmd("Network.setCacheDisabled", json!({"cacheDisabled":true}))
                .await?;
            let (mut events, session) = page.events();
            let observed = Arc::new(Mutex::new(BTreeMap::<String, Script>::new()));
            let captured = observed.clone();
            let main_status = Arc::new(Mutex::new(0u64));
            let status = main_status.clone();
            let recorder = tokio::spawn(async move {
                let mut ids = BTreeMap::<String, String>::new();
                loop {
                    match events.recv().await {
                        Ok(e) if e.session.as_deref() == Some(&session) => {
                            let p = &e.params;
                            let id = p["requestId"].as_str().unwrap_or("");
                            if e.method == "Network.requestWillBeSent" && p["type"] == "Script" {
                                let url = p["request"]["url"].as_str().unwrap_or("").to_owned();
                                ids.insert(id.into(), url.clone());
                                captured
                                    .lock()
                                    .unwrap()
                                    .entry(url.clone())
                                    .or_insert(Script {
                                        url,
                                        decoded_bytes: 0,
                                        etag: None,
                                    });
                            }
                            if e.method == "Network.responseReceived" {
                                if p["type"] == "Document" {
                                    *status.lock().unwrap() =
                                        p["response"]["status"].as_u64().unwrap_or(0);
                                }
                                if let Some(url) = ids.get(id) {
                                    let mut data = captured.lock().unwrap();
                                    if let Some(script) = data.get_mut(url) {
                                        script.etag = p["response"]["headers"]
                                            .as_object()
                                            .and_then(|h| {
                                                h.iter()
                                                    .find(|(k, _)| k.eq_ignore_ascii_case("etag"))
                                            })
                                            .and_then(|(_, v)| v.as_str())
                                            .map(str::to_owned);
                                    }
                                }
                            }
                            if e.method == "Network.dataReceived" {
                                if let Some(url) = ids.get(id) {
                                    if let Some(script) = captured.lock().unwrap().get_mut(url) {
                                        script.decoded_bytes +=
                                            p["dataLength"].as_u64().unwrap_or(0);
                                    }
                                }
                            }
                        }
                        Ok(_) => {}
                        Err(tokio::sync::broadcast::error::RecvError::Lagged(_)) => {}
                        Err(_) => break,
                    }
                }
            });
            let nav = tokio::time::timeout(
                Duration::from_secs(20),
                page.cmd("Page.navigate", json!({"url":site})),
            )
            .await;
            let loaded = async {
                for _ in 0..80 {
                    if page.eval("document.readyState==='complete' && document.body.innerText.length>100").await?.as_bool()==Some(true){return Ok::<_,anyhow::Error>(());}
                    tokio::time::sleep(Duration::from_millis(200)).await;
                }
                Ok(())
            };
            let _ = tokio::time::timeout(Duration::from_secs(18), loaded).await;
            tokio::time::sleep(Duration::from_secs(2)).await;
            recorder.abort();
            let _ = recorder.await;
            let snapshot=page.eval("({url:location.href,title:document.title,text:document.body.innerText.slice(0,2000),scripts:Array.from(document.scripts).map(s=>s.src).filter(Boolean)})").await?;
            let page_url = snapshot["url"].as_str().context("page url")?;
            let origin = url::Url::parse(page_url)?.origin().ascii_serialization();
            let mut scripts = observed.lock().unwrap().clone();
            for url in snapshot["scripts"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(Value::as_str)
            {
                scripts.entry(url.into()).or_insert(Script {
                    url: url.into(),
                    decoded_bytes: 0,
                    etag: None,
                });
            }
            // Application CDN origins are explicit input; third-party trackers are never approved.
            let cdns: Vec<String> = std::env::var("BUNDLES_CDN_ORIGINS")
                .unwrap_or_default()
                .split(',')
                .filter(|s| !s.is_empty())
                .map(str::to_owned)
                .collect();
            let scripts: Vec<_> = scripts
                .into_values()
                .filter(|s| {
                    url::Url::parse(&s.url).is_ok_and(|u| {
                        u.origin().ascii_serialization() == origin
                            || cdns.contains(&u.origin().ascii_serialization())
                    })
                })
                .collect();
            let fetch_start = Instant::now();
            let fetched = fetch_bundles(
                &page,
                page_url,
                &scripts,
                &cdns,
                &out.join("atlas"),
                &Limits::default(),
            )
            .await?;
            let fetch_ms = fetch_start.elapsed().as_millis();
            let parse_start = Instant::now();
            let mut candidates = vec![];
            let mut parse_errors = vec![];
            for b in &fetched.bundles {
                match analyse(&b.url, &b.source) {
                    Ok(c) => candidates.extend(c),
                    Err(e) => parse_errors.push(format!("{}: {e:#}", b.url)),
                }
            }
            candidates.sort_by(|a, b| {
                b.confidence
                    .total_cmp(&a.confidence)
                    .then(a.url_template.cmp(&b.url_template))
            });
            let mut seen = BTreeSet::new();
            candidates.retain(|c| {
                seen.insert((
                    c.method.clone(),
                    c.url_template.clone(),
                    c.graphql.to_string(),
                ))
            });
            candidates.truncate(4096);
            let parse_ms = parse_start.elapsed().as_millis();
            let count = candidates.len();
            let verify_start = Instant::now();
            let report = verify(
                &page,
                page_url,
                candidates,
                &BTreeMap::new(),
                &out.join("atlas"),
                24,
            )
            .await?;
            let verify_ms = verify_start.elapsed().as_millis();
            let example = report.verified.first().map(|v| {
                format!(
                    "site.{}({}) -> {:?}",
                    v.function.name,
                    v.function
                        .signature
                        .params
                        .iter()
                        .map(|p| format!("{}:{}", p.name, p.r#type.python()))
                        .collect::<Vec<_>>()
                        .join(", "),
                    v.function.returns
                )
            });
            let status = *main_status.lock().unwrap();
            let text = snapshot["text"].as_str().unwrap_or("").to_ascii_lowercase();
            let normal = (200..300).contains(&status)
                && text.len() > 100
                && ![
                    "verify you are human",
                    "access denied",
                    "just a moment...",
                    "captcha",
                ]
                .iter()
                .any(|s| text.contains(s));
            let host = webjit_core::url::site_key_for_url(&url::Url::parse(page_url)?)?;
            std::fs::write(
                out.join(format!("{host}-discovery.json")),
                serde_json::to_vec_pretty(&report)?,
            )?;
            Ok::<_, anyhow::Error>(
                json!({"site":site,"page":page_url,"title":snapshot["title"],"loaded_normally":normal,"status":status,"navigation":format!("{nav:?}"),"observed_scripts":scripts,"bundles":fetched.bundles.len(),"bundle_bytes":fetched.analysed_bytes,"fetched_bytes":fetched.fetched_bytes,"fetch_errors":fetched.errors,"parse_errors":parse_errors,"candidates":count,"verified":report.verified.len(),"example":example,"fetch_ms":fetch_ms,"parse_ms":parse_ms,"verify_ms":verify_ms}),
            )
        };
        let result = tokio::time::timeout(Duration::from_secs(125), work).await;
        browser
            .conn
            .send(
                "Target.disposeBrowserContext",
                json!({"browserContextId":context}),
                None,
            )
            .await?;
        let mut row = match result {
            Ok(Ok(v)) => v,
            other => json!({"site":site,"error":format!("{other:?}")}),
        };
        row["elapsed_ms"] = json!(start.elapsed().as_millis());
        writeln!(file, "{row}")?;
        file.flush()?;
        println!("{row}");
    }
    Ok(())
}
