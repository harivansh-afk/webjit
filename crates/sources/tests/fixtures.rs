use serde_json::json;
use sources::*;

mod support;
use support::fixtures;
#[test]
fn extractor_fixtures_functions_rows_and_provenance() {
    for (name, fixture) in fixtures() {
        let source: Source = serde_json::from_value(fixture["source"].clone()).unwrap();
        let records = decode_snapshot(source, &fixture["snapshot"]).unwrap();
        let functions = compile(&records, webjit_jit::schema::build);
        let expected = fixture["expected"].as_object().unwrap();
        assert_eq!(functions.len(), expected.len(), "{name}: {functions:?}");
        for f in functions {
            assert_eq!(
                Some(f.rows.len() as u64),
                expected[&f.name].as_u64(),
                "{name}: {}",
                f.name
            );
            assert_eq!(f.call(None).unwrap().len(), f.rows.len());
            assert_eq!(
                webjit_program::sdk::rows(&f.ingest_metadata(), &json!(f.rows)).unwrap(),
                json!(f.call(None).unwrap())
            );
            assert!(f.signature.ends_with("Row]"));
            assert_eq!(f.provenance.host, "fixture.test");
            assert_eq!(f.provenance.source, source);
            assert!(!f.record_paths.is_empty());
            assert!(f.row_schema["properties"].is_object());
            assert!(f
                .row_fields
                .iter()
                .any(|field| matches!(field.name.as_str(), "name" | "headline" | "products")));
            assert_eq!(f.ingest_metadata()["generated"], false);
            if name == "apollo" || name == "relay" && f.name.ends_with("Product") {
                assert_eq!(f.rows[0]["id"], "p1");
                assert_eq!(f.rows[0]["name"], "Desk");
            }
            if name == "next" {
                assert_eq!(f.rows[0], json!({"id":"p1","name":"Desk","price":12}));
            }
        }
    }
}
#[test]
fn malformed_and_size_bounds_fail_closed() {
    assert!(decode_snapshot(
        Source::Hydration,
        &json!({"url":"file:///secret","items":[]})
    )
    .is_err());
    assert!(decode_snapshot(
        Source::Hydration,
        &json!({"url":"https://fixture.test","items":[],"incomplete":true})
    )
    .is_err());
    assert!(decode_snapshot(
        Source::JsonLd,
        &json!({"url":"https://fixture.test","items":[{"value":{"name":"x".repeat(MAX_BYTES)}}]})
    )
    .is_err());
    assert!(decode_snapshot(
        Source::Hydration,
        &json!({"url":"https://fixture.test","items":vec![json!({"value":{}});MAX_RECORDS+1]})
    )
    .is_err());
    assert!(Record::new(
        Source::Hydration,
        "https://u:p@fixture.test",
        "next",
        "root".into(),
        json!({})
    )
    .is_err());
}
#[test]
fn sitemap_index_templates_and_discovery_never_answer() {
    let index = parse_sitemap(include_str!("fixtures/sitemap-index.xml")).unwrap();
    assert!(index.urls.is_empty());
    assert_eq!(
        index.children,
        vec![
            "https://fixture.test/news.xml?a=1&b=2",
            "https://fixture.test/products.xml"
        ]
    );
    let map = parse_sitemap(include_str!("fixtures/sitemap.xml")).unwrap();
    assert_eq!(map.urls.len(), 3);
    assert_eq!(
        url_template(&map.urls[1]).unwrap(),
        "https://fixture.test/products/{id}/{slug}"
    );
    assert_eq!(
        robots_sitemaps(
            "User-agent: *\nSitemap: https://fixture.test/s.xml\nsItEmAp: file:///tmp/map\n"
        ),
        vec!["https://fixture.test/s.xml"]
    );
    for bad in [
        "<html><loc>https://fixture.test/a</loc></html>",
        "<urlset><url>",
        "<urlset><url></urlset>",
        "<!DOCTYPE x><urlset/>",
    ] {
        assert!(parse_sitemap(bad).is_err(), "{bad}");
    }
    let records = vec![Record::new(
        Source::Sitemap,
        "https://fixture.test/catalog",
        "sitemap",
        "https://fixture.test/sitemap.xml".into(),
        json!(map.urls),
    )
    .unwrap()];
    let f = compile(&records, webjit_jit::schema::build).remove(0);
    assert_eq!(f.name, "sitemap.urls");
    assert_eq!(f.signature, "sitemap.urls(pattern: str) -> list[str]");
    assert_eq!(f.answer_weight, 0.0);
    assert_eq!(f.url_templates.len(), 2);
    assert!(f.discovery_only);
    assert_eq!(
        f.call(Some("https://fixture.test/products/{id}/{slug}"))
            .unwrap()
            .len(),
        2
    );
    assert!(f.call(None).is_err());
}
#[test]
fn ranking_ingest_url_scope_and_brief_budget() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../.local/tmp")
        .join(format!("webjit-source-catalog-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let next = fixtures().remove(0).1;
    let mut records = decode_snapshot(Source::Hydration, &next["snapshot"]).unwrap();
    records.push(
        Record::new(
            Source::JsonLd,
            "https://fixture.test/catalog",
            "schema.org",
            "jsonld/0".into(),
            json!({"@type":"Product","name":"Desk"}),
        )
        .unwrap(),
    );
    ingest(
        &root,
        "https://fixture.test/catalog",
        &records,
        webjit_jit::schema::build,
    )
    .unwrap();
    let store = Weights::open(&root);
    let ranked = store.rank("https://fixture.test/catalog").unwrap();
    assert_eq!(ranked[0].0.name, "hydration.products");
    assert!(store.rank("https://fixture.test/other").unwrap().is_empty());
    for _ in 0..10 {
        store
            .credit(Source::Hydration, "fixture.test", "next", false)
            .unwrap();
    }
    let ranked = store.rank("https://fixture.test/catalog").unwrap();
    assert_eq!(ranked[0].0.name, "jsonld.Product");
    let section = brief_section(&ranked, 170);
    assert!(section.chars().count() <= 170);
    assert!(section.starts_with("[json_ld] jsonld.Product()"));
    assert_eq!(brief_section(&ranked, 1), "");
    ingest(
        &root,
        "https://fixture.test/catalog",
        &[],
        webjit_jit::schema::build,
    )
    .unwrap();
    assert!(store
        .rank("https://fixture.test/catalog")
        .unwrap()
        .is_empty());
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn partial_candidates_keep_valid_data_and_diagnostics() {
    assert!(decode_report(Source::JsonLd, &json!([])).is_err());
    let mut snapshot = support::fixtures().remove(0).1["snapshot"].clone();
    snapshot["incomplete"] = json!(true);
    assert!(decode_snapshot(Source::Hydration, &snapshot).is_err());
    let report = decode_report(Source::Hydration, &snapshot).unwrap();
    assert_eq!(report.records.len(), 1);
    assert_eq!(report.diagnostics.len(), 1);
    assert_eq!(
        compile(&report.records, webjit_jit::schema::build)[0].name,
        "hydration.products"
    );
}
