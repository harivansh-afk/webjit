//! Live, provider-free probe. WEBJIT_CDP must point at a disposable browser.
//! cargo run --release -p webjit --example latency -- 5 > .local/latency.jsonl
//! One unmeasured warm-up per case; nearest-rank p50/p90, milliseconds.
#[path = "../src/profile.rs"]
mod profile;
#[allow(dead_code)]
#[path = "../src/surface.rs"]
mod surface;

use anyhow::Result;
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::time::Instant;
use surface::ChromeSurface;
use webjit_cdp::Browser;
use webjit_core::Surface;

const CASES: &[(&str, &str, Option<&str>)] = &[
    (
        "mdn",
        "https://developer.mozilla.org/en-US/docs/Web/JavaScript",
        None,
    ),
    ("books", "https://books.toscrape.com/", None),
    (
        "dropdown",
        "https://the-internet.herokuapp.com/dropdown",
        None,
    ),
    ("hn", "https://news.ycombinator.com/", None),
    (
        "wiki",
        "https://en.wikipedia.org/wiki/Rust_(programming_language)",
        None,
    ),
    ("github", "https://github.com/rust-lang/rust", None),
    ("html", "https://html.spec.whatwg.org/", None),
    (
        "checkbox-click",
        "https://the-internet.herokuapp.com/checkboxes",
        Some("input[type=checkbox]"),
    ),
    ("books-link", "https://books.toscrape.com/", Some("h3 a")),
];

async fn run(browser: &Browser, url: &str, selector: Option<&str>) -> Result<Value> {
    let target = browser.new_target("about:blank", true).await?;
    let result = async {
        let start = Instant::now();
        let s = ChromeSurface::attach(browser, &target, false).await?;
        let attach = start.elapsed().as_secs_f64() * 1000.;
        let start = Instant::now();
        s.navigate(url).await?;
        let navigate = start.elapsed().as_secs_f64() * 1000.;
        let start = Instant::now();
        let quiet = s.settle().await?;
        let settle = start.elapsed().as_secs_f64() * 1000.;
        let start = Instant::now();
        let tree = s.tree().await?;
        let lift = start.elapsed().as_secs_f64() * 1000.;
        let start = Instant::now();
        let brief = webjit_lift::compact(&tree, 1200, false);
        let compact = start.elapsed().as_secs_f64() * 1000.;
        let mut row = json!({"attach":attach,"navigate":navigate,"settle":settle,
            "lift":lift,"compact":compact,"readiness_total":s.settle_time_ms(),"total":navigate+settle+lift+compact,
            "quiet":quiet,"brief_bytes":brief.len(),"nodes":tree.root.walk().count(),"url":tree.url,"title":tree.title});
        if let Some(selector) = selector {
            let r = s.find_css(selector).await?[0];
            let before = s.settle_time_ms().unwrap();
            let start = Instant::now();
            let effect = s.click(r).await?;
            row["click_total"] = json!(start.elapsed().as_secs_f64()*1000.);
            row["click_settle"] = json!(s.settle_time_ms().unwrap()-before);
            let start = Instant::now();
            let tree = s.tree().await?;
            row["click_lift"] = json!(start.elapsed().as_secs_f64()*1000.);
            row["click_brief_bytes"] = json!(webjit_lift::compact(&tree,1200,false).len());
            row["effect"] = serde_json::to_value(effect)?;
        }
        Ok::<_,anyhow::Error>(row)
    }.await;
    browser.close_target(&target).await?;
    result
}

#[tokio::main]
async fn main() -> Result<()> {
    let n: usize = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "5".into())
        .parse()?;
    anyhow::ensure!(n > 0, "N must be positive");
    let browser = Browser::connect(&std::env::var("WEBJIT_CDP")?).await?;
    println!(
        "{}",
        json!({"browser":browser.conn.send("Browser.getVersion",json!({}),None).await?,"n":n,"budget_tokens":1200})
    );
    let filter = std::env::args().nth(2);
    for &(name, url, selector) in CASES {
        if filter.as_deref().is_some_and(|f| f != name) {
            continue;
        }
        let mut samples: BTreeMap<String, Vec<f64>> = BTreeMap::new();
        for i in 0..=n {
            match run(&browser, url, selector).await {
                Ok(row) => {
                    if i > 0 {
                        for (k, v) in row.as_object().unwrap() {
                            if let Some(v) = v.as_f64() {
                                samples.entry(k.clone()).or_default().push(v);
                            }
                        }
                    }
                    println!("{}", json!({"case":name,"run":i,"sample":row}));
                }
                Err(e) => println!("{}", json!({"case":name,"run":i,"error":format!("{e:#}")})),
            }
        }
        let summary: BTreeMap<_, _> = samples
            .into_iter()
            .map(|(k, mut v)| {
                v.sort_by(f64::total_cmp);
                let rank = |p: f64| v[((v.len() as f64 * p).ceil() as usize).saturating_sub(1)];
                (k, json!({"p50":rank(0.5),"p90":rank(0.9),"n":v.len()}))
            })
            .collect();
        println!("{}", json!({"case":name,"summary":summary}));
    }
    Ok(())
}
