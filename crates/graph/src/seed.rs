use crate::*;
use anyhow::{ensure, Context, Result};
use scraper::{ElementRef, Html, Selector};
use serde_json::json;
use std::{
    collections::{BTreeMap, BTreeSet, VecDeque},
    path::Path,
    time::{Duration, Instant},
};
use url::Url;
use webjit_core::{Node, Tree};

#[derive(Debug, Serialize, Deserialize)]
pub struct SeedReport {
    pub platform: String,
    pub origin: String,
    pub requests: usize,
    pub pages: usize,
    pub page_types: usize,
    pub transitions: usize,
    pub errors: Vec<String>,
    pub transport: String,
}
fn selector(s: &str) -> Selector {
    Selector::parse(s).unwrap()
}
fn canonical(mut url: Url) -> Url {
    let mut pairs: Vec<_> = url
        .query_pairs()
        .map(|(k, v)| (k.into_owned(), v.into_owned()))
        .collect();
    pairs.sort();
    url.set_query(None);
    url.set_fragment(None);
    if !pairs.is_empty() {
        url.query_pairs_mut().extend_pairs(pairs);
    }
    url
}
/// Static HTML has the same typed role vocabulary as the browser lift. This never
/// executes scripts; wrappers and text are excluded from the structural projection.
pub fn tree_from_html(raw: &str, body: &str) -> Tree {
    fn node(
        e: ElementRef<'_>,
        base: &Url,
        counter: &mut u64,
        depth: usize,
        partial: &mut bool,
    ) -> Option<Node> {
        if depth > 128 || *counter >= 50_000 {
            *partial = true;
            return None;
        }
        let tag = e.value().name();
        if matches!(tag, "script" | "style" | "noscript" | "template" | "head")
            || e.value().attr("hidden").is_some()
        {
            return None;
        }
        let role = e.value().attr("role").unwrap_or(match tag {
            "main" => "main",
            "article" => "article",
            "nav" => "navigation",
            "header" => "banner",
            "footer" => "contentinfo",
            "aside" => "complementary",
            "form" => "form",
            "a" => "link",
            "button" => "button",
            "select" => "combobox",
            "option" => "option",
            "textarea" => "textbox",
            "input" => "textbox",
            "ul" | "ol" => "list",
            "li" => "listitem",
            "table" => "table",
            "thead" | "tbody" | "tfoot" => "rowgroup",
            "tr" => "row",
            "td" | "th" => "cell",
            "p" => "paragraph",
            "img" => "image",
            "h1" | "h2" | "h3" | "h4" => "heading",
            _ => "generic",
        });
        if tag == "input" && e.value().attr("type") == Some("hidden") {
            return None;
        }
        let role = if tag == "input" && e.value().attr("role").is_none() {
            match e.value().attr("type").unwrap_or("text") {
                "search" => "searchbox",
                "checkbox" => "checkbox",
                "radio" => "radio",
                "number" => "spinbutton",
                "range" => "slider",
                "button" | "submit" | "reset" => "button",
                _ => role,
            }
        } else {
            role
        };
        let mut name = e
            .value()
            .attr("aria-label")
            .or_else(|| e.value().attr("placeholder"))
            .unwrap_or("")
            .to_string();
        if name.is_empty() && matches!(tag, "input" | "select") {
            name = e.value().attr("name").unwrap_or("").into();
        }
        if matches!(name.as_str(), "search" | "s" | "q") {
            name = "Search".into();
        }
        if name.is_empty() && matches!(role, "link" | "button" | "heading") {
            name = e
                .text()
                .collect::<String>()
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" ");
        }
        *counter += 1;
        let id = *counter;
        Some(Node {
            r#ref: id,
            role: role.into(),
            name,
            href: e
                .value()
                .attr("href")
                .and_then(|h| base.join(h).ok())
                .map(|u| u.to_string()),
            children: e
                .children()
                .filter_map(|c| {
                    if let Some(e) = ElementRef::wrap(c) {
                        return node(e, base, counter, depth + 1, partial);
                    }
                    let text = c.value().as_text()?.trim();
                    if text.is_empty() {
                        return None;
                    }
                    if *counter >= 50_000 {
                        *partial = true;
                        return None;
                    }
                    *counter += 1;
                    Some(Node {
                        r#ref: *counter,
                        role: "text".into(),
                        name: text.into(),
                        ..Default::default()
                    })
                })
                .collect(),
            ..Default::default()
        })
    }
    let document = Html::parse_document(body);
    let u = Url::parse(raw).expect("tree_from_html requires an HTTP URL");
    let mut partial = false;
    let mut root = node(document.root_element(), &u, &mut 0, 0, &mut partial).unwrap_or_default();
    if partial {
        root.states.push("partial".into());
    }
    Tree {
        url: raw.into(),
        title: document
            .select(&selector("title"))
            .next()
            .map(|e| e.text().collect())
            .unwrap_or_default(),
        root,
    }
}
fn links(tree: &Tree, body: &str, origin: &str, platform: &str) -> Vec<(String, Action)> {
    let mut out = Vec::new();
    let base = Url::parse(&tree.url).unwrap();
    // Search probes precede links, so a dense homepage cannot exhaust the budget
    // before the reusable search transition has been observed.
    let doc = Html::parse_document(body);
    for form in doc.select(&selector("form")) {
        if !form
            .value()
            .attr("method")
            .unwrap_or("get")
            .eq_ignore_ascii_case("get")
        {
            continue;
        }
        let Ok(mut target) = base.join(form.value().attr("action").unwrap_or(&tree.url)) else {
            continue;
        };
        let inputs: Vec<_> = form.select(&selector("input[name]")).collect();
        let Some(search) = inputs
            .iter()
            .find(|e| matches!(e.value().attr("name"), Some("search" | "s" | "q")))
        else {
            continue;
        };
        let field = search.value().attr("name").unwrap();
        {
            let mut q = target.query_pairs_mut();
            for input in &inputs {
                let name = input.value().attr("name").unwrap();
                if name == field {
                    q.append_pair(
                        name,
                        if platform == "mediawiki" {
                            "Rust language history"
                        } else {
                            "Rust"
                        },
                    );
                } else if input.value().attr("type") == Some("hidden") {
                    q.append_pair(name, input.value().attr("value").unwrap_or(""));
                }
            }
        }
        let target = canonical(target);
        if webjit_jit::explore::safe_link(target.as_str(), "search", origin) {
            out.push((
                target.to_string(),
                Action {
                    setup: Vec::new(),
                    kind: "fill".into(),
                    role: if search.value().attr("type") == Some("search") {
                        "searchbox"
                    } else {
                        "textbox"
                    }
                    .into(),
                    name_template: "Search".into(),
                    slot: Some("query".into()),
                    submit: true,
                    index: 0,
                },
            ));
        }
    }
    // Known result headings precede navigation, filter and pagination links.
    for link in doc.select(&selector(
        ".mw-search-result-heading a[href], .wp-block-post-title a[href]",
    )) {
        let Ok(next) = base.join(link.value().attr("href").unwrap_or("")) else {
            continue;
        };
        let next = canonical(next);
        if webjit_jit::explore::safe_link(next.as_str(), &link.text().collect::<String>(), origin) {
            out.push((
                next.to_string(),
                Action {
                    setup: Vec::new(),
                    kind: "click".into(),
                    role: "link".into(),
                    name_template: "{title}".into(),
                    slot: Some("title".into()),
                    submit: false,
                    index: 0,
                },
            ));
        }
    }
    let content = tree
        .root
        .walk()
        .find(|n| n.role == "main")
        .unwrap_or(&tree.root);
    for n in content.walk().filter(|n| n.role == "link") {
        let Some(raw) = &n.href else { continue };
        let Ok(u) = Url::parse(raw) else { continue };
        let u = canonical(u);
        if webjit_jit::explore::safe_link(u.as_str(), &n.name, origin) {
            out.push((
                u.to_string(),
                Action {
                    setup: Vec::new(),
                    kind: "click".into(),
                    role: "link".into(),
                    name_template: "{title}".into(),
                    slot: Some("title".into()),
                    submit: false,
                    index: 0,
                },
            ));
        }
    }
    out
}
/// Bounded static exploration: 30 GET attempts including redirects/failures,
/// 1 MiB decoded bytes/response, five seconds/request, 120 seconds overall.
/// Same-origin and denied-operation policy is the existing JIT exploration rule.
pub async fn seed(atlas: &Path, platform: &str, start_url: &str) -> Result<SeedReport> {
    seed_with_policy(
        atlas,
        platform,
        start_url,
        30,
        Duration::from_secs(120),
        |_| true,
    )
    .await
}

/// Same seed traversal with a smaller caller budget and an additional URL policy.
/// The policy is applied before requests, including every redirect and discovery URL.
pub async fn seed_with_policy(
    atlas: &Path,
    platform: &str,
    start_url: &str,
    max_requests: usize,
    budget: Duration,
    allow: impl Fn(&str) -> bool,
) -> Result<SeedReport> {
    let start = Url::parse(start_url)?;
    ensure!(
        webjit_jit::explore::safe_link(start.as_str(), "", start_url) && allow(start.as_str()),
        "unsafe graph seed URL; use a public read-only HTTP(S) page"
    );
    let origin = start.origin().ascii_serialization();
    let store = Store::open(atlas);
    // Validate platform before constructing atlas paths.
    store.load(platform)?;
    let client = reqwest::Client::builder()
        .user_agent(
            "webjit/0.1 (read-only platform graph seed; https://github.com/harivansh-afk/webjit)",
        )
        .redirect(reqwest::redirect::Policy::none())
        .timeout(Duration::from_secs(5))
        .build()?;
    let mut pending = VecDeque::from([start.to_string()]);
    let mut queued = BTreeSet::from([start.to_string()]);
    let mut pages = BTreeMap::new();
    let mut candidates = Vec::new();
    let mut redirects = BTreeMap::new();
    let mut records = Vec::new();
    let mut report = SeedReport {
        platform: platform.into(),
        origin: origin.clone(),
        requests: 0,
        pages: 0,
        page_types: 0,
        transitions: 0,
        errors: Vec::new(),
        transport: "static same-origin GET; scripts disabled".into(),
    };
    let deadline = Instant::now() + budget.min(Duration::from_secs(120));
    let mut verified = false;
    let mut discovery = BTreeSet::new();
    while report.requests < max_requests.min(30) && Instant::now() < deadline {
        let Some(raw) = pending.pop_front() else {
            break;
        };
        if !allow(&raw) {
            continue;
        }
        report.requests += 1;
        let work = async {
            let mut response = client.get(&raw).send().await?;
            if response.status().is_redirection() {
                let next = Url::parse(&raw)?.join(
                    response
                        .headers()
                        .get("location")
                        .context("redirect has no location")?
                        .to_str()?,
                )?;
                ensure!(
                    webjit_jit::explore::safe_link(next.as_str(), "", &origin)
                        && allow(next.as_str()),
                    "redirect left the allowed read-only origin"
                );
                redirects.insert(raw.clone(), next.to_string());
                if queued.insert(next.to_string()) {
                    pending.push_front(next.to_string());
                }
                return Ok::<_, anyhow::Error>(());
            }
            ensure!(response.status().is_success(), "HTTP {}", response.status());
            let status = response.status().as_u16();
            let mime = response
                .headers()
                .get("content-type")
                .and_then(|v| v.to_str().ok())
                .unwrap_or("")
                .to_string();
            ensure!(
                mime.contains("html") || discovery.contains(&raw) && mime.contains("json"),
                "not HTML or an advertised JSON discovery endpoint"
            );
            ensure!(
                response.content_length().unwrap_or(0) <= 1024 * 1024,
                "response exceeds 1 MiB"
            );
            let headers: serde_json::Map<_, _> = response
                .headers()
                .iter()
                .filter_map(|(k, v)| v.to_str().ok().map(|v| (k.to_string(), json!(v))))
                .collect();
            let mut bytes = Vec::new();
            while let Some(chunk) = response.chunk().await? {
                ensure!(
                    bytes.len() + chunk.len() <= 1024 * 1024,
                    "response exceeds 1 MiB"
                );
                bytes.extend_from_slice(&chunk);
            }
            let body = String::from_utf8(bytes).context("page is not UTF-8")?;
            let record = json!({"origin":origin,"page_url":raw,"request":{"url":raw,"method":"GET","headers":{},"resource_type":"Document"},"response":{"status":status,"mime":mime,"headers":headers,"body":body,"body_truncated":false}});
            let identity =
                webjit_jit::platform::fingerprint(std::slice::from_ref(&record), &origin);
            ensure!(
                identity["conflicted"] != true
                    && (identity["id"].is_null() || identity["id"] == platform),
                "page platform conflicts with requested platform"
            );
            if identity["id"] == platform {
                verified = true;
            }
            if !mime.contains("html") {
                records.push(record);
                return Ok(());
            }
            // Some WordPress themes omit generator/script hints. Follow only its
            // advertised API index, so the existing fingerprint sees a real GET.
            let doc = Html::parse_document(&body);
            for link in doc.select(&selector("link[rel='https://api.w.org/'][href]")) {
                if let Ok(next) = Url::parse(&raw)?.join(link.value().attr("href").unwrap_or("")) {
                    if webjit_jit::explore::safe_link(next.as_str(), "", &origin)
                        && allow(next.as_str())
                        && queued.insert(next.to_string())
                    {
                        discovery.insert(next.to_string());
                        pending.push_front(next.to_string());
                    }
                }
            }
            let tree = tree_from_html(&raw, &body);
            ensure!(
                !tree.root.states.iter().any(|s| s == "partial"),
                "HTML tree exceeds 50,000 nodes or depth 128"
            );
            ensure!(
                blocked_page(&tree).is_none(),
                "page contains a challenge or access wall"
            );
            let search_results = page_type(&tree, Some(platform)).label == "search results";
            let mut outgoing: Vec<_> = links(&tree, &body, &origin, platform)
                .into_iter()
                .take(128)
                .collect();
            if search_results {
                outgoing.reverse();
            }
            for (next, action) in outgoing {
                if !allow(&next) {
                    continue;
                }
                if candidates.len() < 4096 {
                    candidates.push((raw.clone(), next.clone(), action));
                }
                if (search_results || pending.len() < 128) && queued.insert(next.clone()) {
                    if search_results {
                        if pending.len() >= 128 {
                            pending.pop_back();
                        }
                        pending.push_front(next);
                    } else {
                        pending.push_back(next);
                    }
                }
            }
            pages.insert(raw.clone(), tree);
            records.push(record);
            Ok(())
        };
        match tokio::time::timeout(
            Duration::from_secs(5).min(deadline.saturating_duration_since(Instant::now())),
            work,
        )
        .await
        {
            Ok(Ok(())) => {}
            Ok(Err(e)) => report.errors.push(format!("{raw}: {e}")),
            Err(_) => report.errors.push(format!("{raw}: GET deadline exceeded")),
        }
    }
    ensure!(
        verified && !pages.is_empty(),
        "no fingerprinted {platform} pages loaded: {}; try another public platform host",
        report.errors.join("; ")
    );
    let dest = atlas.join(start.host_str().unwrap());
    webjit_jit::ingest::private_dir(&dest)?;
    let lock = webjit_jit::ingest::lock(&dest.join(".compile.lock"), false).await?;
    webjit_jit::ingest::compile_host(&records, &dest).await?;
    drop(lock);
    let mut types = BTreeMap::new();
    for (raw, tree) in &pages {
        types.insert(raw.clone(), store.observe(tree, Some(platform), &records)?);
    }
    for (from, mut to, action) in candidates {
        for _ in 0..8 {
            if let Some(next) = redirects.get(&to) {
                to = next.clone();
            } else {
                break;
            }
        }
        if let (Some(a), Some(b)) = (types.get(&from), types.get(&to)) {
            if a.id != b.id {
                store.transition(
                    start.host_str().unwrap(),
                    Some(platform),
                    a,
                    b,
                    action,
                    "static_get",
                )?;
                report.transitions += 1;
            }
        }
    }
    report.pages = pages.len();
    report.page_types = types.values().map(|p| &p.id).collect::<BTreeSet<_>>().len();
    Ok(report)
}
