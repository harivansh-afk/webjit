use serde_json::Value;
/// Identify software using only passive, same-origin visit evidence. Confidence is a
/// deterministic score (0..100), not a statistical probability. Conflicts fail closed.
pub fn fingerprint(records: &[Value], origin: &str) -> Value {
    use std::collections::{BTreeMap, BTreeSet};
    let mut hints: BTreeMap<&str, BTreeMap<String, u64>> = BTreeMap::new();
    let mut hint = |id: &'static str, score: u64, evidence: String| {
        hints.entry(id).or_default().insert(evidence, score);
    };
    let products = [
        ("mediawiki", "mediawiki"),
        ("discourse", "discourse"),
        ("wordpress", "wordpress"),
        ("shopify", "shopify"),
        ("gitlab", "gitlab"),
        ("mastodon", "mastodon"),
        ("lemmy", "lemmy"),
        ("canvas", "canvas lms"),
        ("moodle", "moodle"),
        ("ghost", "ghost"),
        ("jira-cloud", "jira"),
        ("confluence-cloud", "confluence"),
        ("zendesk", "zendesk"),
        ("greenhouse", "greenhouse"),
        ("lever", "lever"),
    ];
    let tags = regex::Regex::new(r"(?is)<meta\b[^>]*>").unwrap();
    let attrs = regex::Regex::new(r#"(?i)\b(name|content)\s*=\s*["']([^"']*)["']"#).unwrap();
    let scripts = regex::Regex::new(r#"(?is)<script\b[^>]*\bsrc\s*=\s*["']([^"']+)["']"#).unwrap();
    for r in records {
        let Ok(u) = url::Url::parse(r["request"]["url"].as_str().unwrap_or("")) else {
            continue;
        };
        if u.origin().ascii_serialization() != origin
            || !(200..300).contains(&r["response"]["status"].as_u64().unwrap_or(0))
        {
            continue;
        }
        if let Some(headers) = r["response"]["headers"].as_object() {
            for (name, value) in headers {
                let name = name.to_ascii_lowercase();
                if matches!(name.as_str(), "x-powered-by" | "x-generator" | "server") {
                    let value = value.as_str().unwrap_or("").to_ascii_lowercase();
                    for (id, marker) in products {
                        if value
                            .split(|c: char| !c.is_ascii_alphanumeric())
                            .collect::<Vec<_>>()
                            .windows(marker.split_whitespace().count())
                            .any(|w| w.join(" ") == marker)
                        {
                            hint(id, 95, format!("header:{name}:{marker}"));
                        }
                    }
                }
                if name == "x-discourse-route" {
                    hint("discourse", 95, "header:x-discourse-route".into());
                }
                if name == "x-shopify-stage" {
                    hint("shopify", 95, "header:x-shopify-stage".into());
                }
                if name == "x-gitlab-meta" {
                    hint("gitlab", 95, "header:x-gitlab-meta".into());
                }
            }
        }
        let body = r["response"]["body"].as_str().unwrap_or("");
        if r["response"]["mime"]
            .as_str()
            .unwrap_or("")
            .contains("html")
        {
            // Only inspect tags: arbitrary article text mentioning a product is not evidence.
            for tag in tags.find_iter(body) {
                let a: BTreeMap<_, _> = attrs
                    .captures_iter(tag.as_str())
                    .map(|c| (c[1].to_ascii_lowercase(), c[2].to_ascii_lowercase()))
                    .collect();
                if a.get("name").is_some_and(|n| n == "generator") {
                    for (id, marker) in products {
                        if a.get("content").is_some_and(|v| {
                            v == marker
                                || v.starts_with(&format!("{marker} "))
                                || v.starts_with(&format!("{marker}/"))
                        }) {
                            hint(id, 99, format!("meta:generator:{marker}"));
                        }
                    }
                }
            }
            for c in scripts.captures_iter(body) {
                let src = c[1].to_ascii_lowercase();
                for (id, marker) in [
                    ("discourse", "discourse-"),
                    ("mediawiki", "/w/load.php"),
                    ("wordpress", "/wp-includes/"),
                    ("shopify", "cdn.shopify.com/"),
                    ("gitlab", "/assets/webpack/"),
                    ("moodle", "/lib/javascript.php"),
                ] {
                    if src.contains(marker) {
                        hint(id, 80, format!("script:{marker}"));
                    }
                }
            }
        }
        let path = u.path();
        for (id, marker) in [
            ("discourse", "/assets/discourse-"),
            ("wordpress", "/wp-includes/"),
            ("moodle", "/lib/javascript.php"),
        ] {
            if path.contains(marker) {
                hint(id, 80, format!("script:{marker}"));
            }
        }
        for (id, matched, score) in [
            (
                "mediawiki",
                path == "/api.php"
                    || path.ends_with("/w/api.php")
                    || path.starts_with("/w/rest.php/")
                    || path.starts_with("/rest.php/"),
                92,
            ),
            ("wordpress", path.starts_with("/wp-json/"), 95),
            ("gitlab", path.starts_with("/api/v4/"), 65),
            (
                "mastodon",
                path == "/api/v1/instance" || path == "/api/v2/instance",
                75,
            ),
            ("discourse", path == "/latest.json", 75),
            ("shopify", path == "/products.json", 65),
            ("canvas", path.starts_with("/api/v1/courses"), 70),
            ("moodle", path == "/lib/ajax/service.php", 90),
            ("ghost", path.starts_with("/ghost/api/content/"), 95),
            (
                "lemmy",
                path.starts_with("/api/v3/") || path.starts_with("/api/v4/site"),
                50,
            ),
            ("jira-cloud", path.starts_with("/rest/api/3/"), 75),
            ("confluence-cloud", path.starts_with("/wiki/api/v2/"), 75),
            ("zendesk", path.starts_with("/api/v2/help_center/"), 95),
            ("greenhouse", path.starts_with("/v1/boards/"), 70),
            ("lever", path.starts_with("/v0/postings/"), 70),
        ] {
            if matched {
                hint(id, score, format!("path:{path}"));
            }
        }
        let j: Value = serde_json::from_str(body).unwrap_or(Value::Null);
        let first = j.as_array().and_then(|a| a.first()).unwrap_or(&j);
        for (id, matched) in [
            (
                "gitlab",
                first["path_with_namespace"].is_string()
                    && first["namespace"].is_object()
                    && first["web_url"].is_string(),
            ),
            (
                "canvas",
                first["course_code"].is_string()
                    && first["workflow_state"].is_string()
                    && first["enrollment_term_id"].is_number(),
            ),
            (
                "moodle",
                j["siteurl"].is_string() && j["sitename"].is_string() && j["functions"].is_array(),
            ),
            (
                "ghost",
                j["posts"]
                    .as_array()
                    .and_then(|a| a.first())
                    .is_some_and(|p| {
                        p["uuid"].is_string()
                            && p["slug"].is_string()
                            && p.get("feature_image").is_some()
                    })
                    && j["meta"]["pagination"].is_object(),
            ),
            (
                "mediawiki",
                j["query"]["searchinfo"].is_object() && j["query"]["search"].is_array()
                    || j["batchcomplete"].is_string() && j["query"].is_object(),
            ),
            (
                "discourse",
                j["topic_list"]["topics"].is_array() && j["users"].is_array(),
            ),
            (
                "wordpress",
                j["namespaces"].is_array() && j["routes"].is_object() && j["url"].is_string(),
            ),
            (
                "mastodon",
                j["uri"].is_string() && j["version"].is_string() && j["configuration"].is_object(),
            ),
            (
                "lemmy",
                j["site_view"]["site"].is_object() && j["version"].is_string(),
            ),
            (
                "shopify",
                j["products"].as_array().is_some_and(|p| {
                    p.first().is_some_and(|p| {
                        p["handle"].is_string()
                            && p["variants"].is_array()
                            && p["vendor"].is_string()
                    })
                }),
            ),
        ] {
            if matched {
                hint(id, 97, format!("json:{id}"));
            }
        }
    }
    let mut ranked: Vec<_> = hints
        .into_iter()
        .map(|(id, evidence)| {
            let score = evidence.values().copied().max().unwrap_or(0);
            let categories: BTreeSet<_> = evidence
                .keys()
                .filter_map(|s| s.split(':').next())
                .collect();
            (
                id,
                (score + (categories.len().saturating_sub(1) as u64 * 10)).min(100),
                evidence.keys().cloned().collect::<Vec<_>>(),
            )
        })
        .collect();
    ranked.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(b.0)));
    if let Some((id, score, evidence)) = ranked.first() {
        let trusted = *score >= 90 && !ranked.iter().skip(1).any(|r| r.1 >= 90);
        return serde_json::json!({"id":if trusted {Some(id)} else {None}, "confidence":score, "evidence":evidence, "conflicted":ranked.iter().filter(|r| r.1 >= 90).count() > 1});
    }
    serde_json::json!({"id":null,"confidence":0,"evidence":[]})
}
