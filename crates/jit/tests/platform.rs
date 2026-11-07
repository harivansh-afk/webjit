mod common;
use common::*;
use serde_json::{json, Value};
use webjit_jit::{ingest::compile_host, platform::fingerprint};
use webjit_program::sdk::{rows, Sdk};

fn page(origin: &str, generator: &str) -> Value {
    let mut r = record("/", json!({}));
    r["origin"] = json!(origin);
    r["request"]["url"] = json!(format!("{origin}/"));
    r["request"]["resource_type"] = json!("Document");
    r["response"]["mime"] = json!("text/html");
    r["response"]["body"] = json!(format!(
        "<meta content='{generator} 1.0' name='generator'><main>Welcome</main>"
    ));
    r
}
fn api(origin: &str, path: &str, data: Value) -> Value {
    let mut r = record(path, data);
    r["origin"] = json!(origin);
    r["request"]["url"] = json!(format!("{origin}{path}"));
    r
}
#[test]
fn passive_fingerprints_and_unknown_conflicts() {
    for (generator, id) in [
        ("MediaWiki", "mediawiki"),
        ("Discourse", "discourse"),
        ("WordPress", "wordpress"),
        ("Shopify", "shopify"),
        ("GitLab", "gitlab"),
        ("Mastodon", "mastodon"),
        ("Lemmy", "lemmy"),
        ("Canvas LMS", "canvas"),
        ("Moodle", "moodle"),
        ("Ghost", "ghost"),
        ("Jira", "jira-cloud"),
        ("Confluence", "confluence-cloud"),
        ("Zendesk", "zendesk"),
        ("Greenhouse", "greenhouse"),
        ("Lever", "lever"),
    ] {
        let r = page("https://a.test", generator);
        assert_eq!(fingerprint(&[r], "https://a.test")["id"], id);
    }
    for (path, payload, id) in [
        (
            "/w/api.php",
            json!({"query":{"searchinfo":{},"search":[]}}),
            "mediawiki",
        ),
        ("/api.php", json!({}), "mediawiki"),
        ("/wp-json/", json!({}), "wordpress"),
        (
            "/latest.json",
            json!({"users":[],"topic_list":{"topics":[]}}),
            "discourse",
        ),
        (
            "/products.json",
            json!({"products":[{"handle":"book","variants":[],"vendor":"a"}]}),
            "shopify",
        ),
        (
            "/api/v1/instance",
            json!({"uri":"a","version":"4","configuration":{}}),
            "mastodon",
        ),
        (
            "/api/v3/site",
            json!({"site_view":{"site":{}},"version":"1"}),
            "lemmy",
        ),
    ] {
        let r = api("https://a.test", path, payload);
        assert_eq!(fingerprint(&[r], "https://a.test")["id"], id);
    }
    let mut header = api("https://a.test", "/", json!({}));
    header["response"]["headers"] = json!({"X-Powered-By":"WordPress/6.9", "Server":"nginx"});
    assert_eq!(fingerprint(&[header], "https://a.test")["id"], "wordpress");
    let mut script = page("https://a.test", "unknown");
    script["response"]["body"] = json!("<script src='/assets/discourse-abc.js'></script>");
    let path = api("https://a.test", "/latest.json", json!({}));
    assert_eq!(
        fingerprint(&[script, path], "https://a.test")["id"],
        "discourse"
    );
    let conflict = [
        page("https://a.test", "Discourse"),
        page("https://a.test", "WordPress"),
    ];
    assert_eq!(fingerprint(&conflict, "https://a.test")["conflicted"], true);
    assert!(fingerprint(&conflict, "https://a.test")["id"].is_null());
    for r in [
        page("https://external.test", "Discourse"),
        api("https://a.test", "/api/v4/projects", json!([])),
        api("https://a.test", "/products.json", json!({})),
        page("https://a.test", "PHP"),
    ] {
        assert!(fingerprint(&[r], "https://a.test")["id"].is_null());
    }
    let mut failed = page("https://a.test", "Discourse");
    failed["response"]["status"] = json!(500);
    assert!(fingerprint(&[failed], "https://a.test")["id"].is_null());
    let mut r = page("https://a.test", "unknown");
    r["response"]["body"] = json!("<main>MediaWiki Discourse WordPress</main>");
    assert!(fingerprint(&[r], "https://a.test")["id"].is_null());
}

#[tokio::test]
async fn binds_union_host_precedence_and_host_local_disable() {
    let tmp = Temp::new();
    let root = &tmp.0;
    let a = "https://source.test";
    let b = "https://new.test:444";
    let rs = [
        page(a, "WordPress"),
        api(
            a,
            "/wp-json/wp/v2/search?search=rust",
            json!([{"id":1,"title":"Source"}]),
        ),
    ];
    compile_host(&rs, &root.join("source.test")).await.unwrap();
    // A completely new host contributes only its normal document, never an API sample.
    assert!(Sdk::load(root, b).unwrap().is_none());
    compile_host(&[page(b, "WordPress")], &root.join("new.test"))
        .await
        .unwrap();
    let shared_file = root.join(".platforms/wordpress/endpoints.json");
    let shared = std::fs::read_to_string(&shared_file).unwrap();
    assert!(!shared.contains("source.test"));
    let sdk = Sdk::load(root, b).unwrap().unwrap();
    let e = sdk
        .endpoints
        .iter()
        .find(|e| e["platform"] == "wordpress")
        .unwrap();
    assert_eq!(e["origin"], b);
    assert_eq!(sdk.allowed_origins(), [b]);
    assert!(sdk.source.contains("site = Site()"));
    let id = e["id"].as_str().unwrap();
    let target = format!("{b}/wp-json/wp/v2/search?search=fresh");
    assert!(sdk.authorize(id, &target, "GET").is_ok());
    for target in [
        "https://source.test/wp-json/wp/v2/search",
        "https://new.test/wp-json/wp/v2/search",
        "https://new.test:444/wp-json/wp/v2/delete",
    ] {
        assert!(sdk.authorize(id, target, "GET").is_err());
    }
    assert!(sdk.authorize(id, &target, "POST").is_err());
    assert_eq!(sdk.replay_options(id, &target).unwrap().0, json!({}));
    assert_eq!(
        rows(e, &json!([{"id":2,"title":"Fresh"}])).unwrap()[0]["title"],
        "Fresh"
    );
    let error = rows(e, &json!([{"id":"wrong"}])).unwrap_err();
    assert!(error.contains("disabled for this host"));
    assert!(
        std::fs::read_to_string(e["_disabled_file"].as_str().unwrap())
            .unwrap()
            .contains("schema mismatch")
    );
    assert!(sdk.authorize(id, &target, "GET").is_err());
    let reloaded = Sdk::load(root, b).unwrap().unwrap();
    assert!(!reloaded.endpoints.iter().any(|e| e["id"] == id));
    assert_eq!(std::fs::read_to_string(&shared_file).unwrap(), shared);
    // Another origin of the same hostname and another host are unaffected.
    for c in ["https://new.test:445", "https://third.test"] {
        let host = url::Url::parse(c).unwrap().host_str().unwrap().to_owned();
        compile_host(&[page(c, "WordPress")], &root.join(host))
            .await
            .unwrap();
        assert!(Sdk::load(root, c)
            .unwrap()
            .unwrap()
            .endpoints
            .iter()
            .any(|e| e["id"] == id));
    }
    // A local compilation takes precedence, including after the shared function failed.
    compile_host(
        &[
            page(b, "WordPress"),
            api(b, "/wp-json/wp/v2/search?search=x", json!([{"id":"local"}])),
        ],
        &root.join("new.test"),
    )
    .await
    .unwrap();
    let local = Sdk::load(root, b).unwrap().unwrap();
    let name = e["function"].as_str().unwrap();
    let winners: Vec<_> = local
        .endpoints
        .iter()
        .filter(|e| e["function"] == name)
        .collect();
    assert_eq!(winners.len(), 1);
    assert!(winners[0]["platform"].is_null());
}

#[tokio::test]
async fn incremental_platform_merge_and_foreign_requests_stay_local() {
    let tmp = Temp::new();
    for (host, path) in [
        ("one.test", "/wp-json/wp/v2/search"),
        ("two.test", "/wp-json/wp/v2/categories"),
    ] {
        let origin = format!("https://{host}");
        let mut foreign = api(&origin, "/wp-json/wp/v2/foreign", json!([{"id":1}]));
        foreign["request"]["url"] = json!("https://provider.test/wp-json/wp/v2/foreign");
        let rs = [
            page(&origin, "WordPress"),
            api(&origin, path, json!([{"id":1}])),
            foreign,
        ];
        compile_host(&rs, &tmp.0.join(host)).await.unwrap();
    }
    let shared = std::fs::read(tmp.0.join(".platforms/wordpress/endpoints.json")).unwrap();
    let es: Vec<Value> = serde_json::from_slice(&shared).unwrap();
    assert_eq!(es.len(), 2);
    assert!(!String::from_utf8(shared).unwrap().contains("foreign"));
    let sdk = Sdk::load(&tmp.0, "https://two.test").unwrap().unwrap();
    assert!(sdk
        .endpoints
        .iter()
        .any(|e| e["template"] == "/wp-json/wp/v2/search"));
    assert!(sdk
        .allowed_origins()
        .contains(&"https://provider.test".to_owned()));
}

#[tokio::test]
async fn platform_preserves_safety_and_incremental_identity() {
    let tmp = Temp::new();
    let origin = "https://safe.test";
    let dir = tmp.0.join("safe.test");
    let mut rs = vec![page(origin, "Discourse")];
    for route in [
        "/analytics",
        "/api/deleteItem",
        "/api?action=remove",
        "/api/cart",
    ] {
        rs.push(api(origin, route, json!({"items":[{"id":1}]})));
    }
    let mut write = api(origin, "/api/items", json!({"items":[{"id":1}]}));
    write["request"]["method"] = json!("POST");
    rs.push(write);
    compile_host(&rs, &dir).await.unwrap();
    let shared = tmp.0.join(".platforms/discourse/endpoints.json");
    assert_eq!(std::fs::read_to_string(&shared).unwrap(), "[]");
    // Generic reads do not erase a previously established platform identity.
    compile_host(&[api(origin, "/items", json!({"items":[{"id":1}]}))], &dir)
        .await
        .unwrap();
    assert_eq!(endpoints(&tmp.0.join(".platforms/discourse")).len(), 1);
    let before = std::fs::read(&shared).unwrap();
    compile_host(&[api(origin, "/items", json!({"items":[{"id":1}]}))], &dir)
        .await
        .unwrap();
    assert_eq!(
        std::fs::read_to_string(&shared).unwrap(),
        String::from_utf8(before).unwrap()
    );
    // Positive conflicting evidence revokes the identity; a bare hostname never grants it.
    compile_host(
        &[page(origin, "Discourse"), page(origin, "WordPress")],
        &dir,
    )
    .await
    .unwrap();
    let sdk = Sdk::load(&tmp.0, origin).unwrap().unwrap();
    assert!(sdk.endpoints.iter().all(|e| e["platform"].is_null()));
    assert!(Sdk::load(&tmp.0, "https://unseen.test").unwrap().is_none());
}

#[tokio::test]
async fn changed_platform_does_not_publish_historical_routes() {
    let tmp = Temp::new();
    let origin = "https://migrating.test";
    let dir = tmp.0.join("migrating.test");
    compile_host(
        &[
            page(origin, "WordPress"),
            api(origin, "/wp-json/wp/v2/search", json!([{"id":1}])),
        ],
        &dir,
    )
    .await
    .unwrap();
    compile_host(&[page(origin, "Discourse")], &dir)
        .await
        .unwrap();
    assert!(endpoints(&tmp.0.join(".platforms/discourse")).is_empty());
}

#[tokio::test]
async fn platform_caps_catalog_and_retires_obsolete_row_path_variants() {
    let tmp = Temp::new();
    let origin = "https://example.com";
    let dest = tmp.0.join("example.com");
    let source = vec![
        page(origin, "WordPress"),
        api(origin, "/api/items", json!({"results":[{"name":"first"}]})),
    ];
    compile_host(&source, &dest).await.unwrap();
    let dir = tmp.0.join(".platforms/wordpress");
    let path = dir.join("endpoints.json");
    let before = endpoints(&dir);
    assert_eq!(before.len(), 1);
    let mut many = before.clone();
    for i in 0..520 {
        let mut e = before[0].clone();
        e["id"] = json!(format!("p_old_{i}"));
        e["function"] = json!(format!("old_function_{i}"));
        e["signature"] = json!(format!("old_function_{i}() -> list[OldRow]"));
        e["template"] = json!(format!("/old/{i}"));
        many.push(e);
    }
    std::fs::write(&path, json!(many).to_string()).unwrap();
    compile_host(&source, &dest).await.unwrap();
    assert!(endpoints(&dir).len() <= 512);
    let sdk = Sdk::load(&tmp.0, origin).unwrap().unwrap();
    let e = sdk
        .endpoints
        .iter()
        .find(|e| e["template"] == "/api/items")
        .unwrap();
    rows(e, &json!({"entries":[{"name":"changed"}]})).unwrap_err();
    compile_host(
        &[api(
            origin,
            "/api/items",
            json!({"entries":[{"name":"changed"}]}),
        )],
        &dest,
    )
    .await
    .unwrap();
    let after = endpoints(&dir);
    let variants: Vec<_> = after
        .iter()
        .filter(|e| e["template"] == "/api/items")
        .collect();
    assert_eq!(variants.len(), 1);
    assert_eq!(variants[0]["row_path"], json!(["entries"]));
    assert_eq!(variants[0]["function"], before[0]["function"]);
}

#[tokio::test]
async fn platform_identity_observation_caps_origin_count_and_versions_the_map() {
    let tmp = Temp::new();
    for port in 8000..8023 {
        let origin = format!("https://example.com:{port}");
        webjit_jit::platform::observe_at(&tmp.0, &origin, &[page(&origin, "WordPress")])
            .await
            .unwrap();
    }
    let identities: Value =
        serde_json::from_slice(&std::fs::read(tmp.0.join("example.com/platform.json")).unwrap())
            .unwrap();
    assert_eq!(identities["format_version"], 1);
    assert_eq!(identities.as_object().unwrap().len(), 21);
    assert!(identities.get("https://example.com:8000").is_none());
    assert_eq!(identities["https://example.com:8022"]["id"], "wordpress");
}
