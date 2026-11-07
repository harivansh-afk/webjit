mod common;
use common::*;
use serde_json::{json, Value};
use webjit_jit::{brief_section_at, inline_functions_at};

#[test]
fn first_visit_publishes_callable_sdk_and_compact_brief() {
    let tmp = Temp::new();
    let rows = [record("/api/items?q=book", data())];
    let brief = brief_section_at(&tmp.0, "https://example.com", &rows, 1200);
    assert!(brief.starts_with("sdk:"));
    assert!(brief.contains("site.search_items(q: str)"));
    assert!(brief.contains("name:str"));
    assert!(brief.contains("e.g. site.search_items(q='book')"));
    let sdk = webjit_program::sdk::Sdk::load(&tmp.0, "https://example.com")
        .unwrap()
        .unwrap();
    assert!(sdk.source.contains("def search_items("));
    let before = std::fs::read(tmp.0.join("example.com/endpoints.json")).unwrap();
    inline_functions_at(&tmp.0, &rows, "https://example.com");
    assert_eq!(
        before,
        std::fs::read(tmp.0.join("example.com/endpoints.json")).unwrap()
    );
    assert!(brief_section_at(&tmp.0, "https://example.com", &[], 3).is_empty());
}
#[test]
fn inline_caps_records_body_bytes_and_current_origin() {
    let tmp = Temp::new();
    let mut large = record("/large", data());
    large["response"]["body"] = json!("x".repeat(400 * 1024));
    let mut foreign = record("/foreign", data());
    foreign["origin"] = json!("https://foreign.test");
    let rows = vec![large, foreign, record("/items", data())];
    let functions = inline_functions_at(&tmp.0, &rows, "https://example.com");
    assert_eq!(functions.len(), 1);
    let mut many = vec![record("/old", data())];
    many.extend((0..256).map(|_| record("/new", data())));
    let functions = inline_functions_at(&Temp::new().0, &many, "https://example.com");
    assert_eq!(functions.len(), 1);
    assert!(functions[0].name.contains("new"));
}
#[tokio::test]
async fn inline_merges_passively_bound_platform_functions() {
    let tmp = Temp::new();
    let source = record("/api/items", data());
    let mut source = source;
    source["response"]["headers"] = json!({"X-Powered-By":"WordPress"});
    webjit_jit::ingest::compile_host(&[source], &tmp.0.join("example.com"))
        .await
        .unwrap();
    let mut doc = record("/", Value::Null);
    doc["origin"] = json!("https://new.test");
    doc["request"]["url"] = json!("https://new.test/");
    doc["request"]["resource_type"] = json!("Document");
    doc["response"]["mime"] = json!("text/html");
    doc["response"]["body"] =
        json!("<meta name='generator' content='WordPress 6.0'><main>New host</main>");
    let functions = inline_functions_at(&tmp.0, &[doc], "https://new.test");
    assert!(functions.iter().any(|f| f.name == "list_items"));
}
#[test]
fn inline_auth_headers_are_hashed_and_never_persisted() {
    let tmp = Temp::new();
    let mut r = record("/items", data());
    r["request"]["headers"] = json!({"Authorization":"Bearer private-value","X-CSRF-Token":"private-csrf","X-Custom-Key":"private-key"});
    inline_functions_at(&tmp.0, &[r], "https://example.com");
    let text = std::fs::read_to_string(tmp.0.join("example.com/endpoints.json")).unwrap();
    assert!(text.contains("sha256:"));
    for v in ["private-value", "private-csrf", "private-key"] {
        assert!(!text.contains(v));
    }
}
#[test]
fn stored_schema_drift_disables_host_and_normal_recording_repairs() {
    let tmp = Temp::new();
    let r = record("/items", data());
    inline_functions_at(&tmp.0, std::slice::from_ref(&r), "https://example.com");
    let sdk = webjit_program::sdk::Sdk::load(&tmp.0, "https://example.com")
        .unwrap()
        .unwrap();
    let e = &sdk.endpoints[0];
    let err = webjit_program::sdk::rows(e, &json!({"wrong":true})).unwrap_err();
    let err: Value = serde_json::from_str(&err).unwrap();
    assert_eq!(err["error"], "schema_drift");
    assert!(sdk
        .authorize(
            e["id"].as_str().unwrap(),
            "https://example.com/items",
            "GET"
        )
        .is_err());
    assert!(inline_functions_at(&tmp.0, &[], "https://example.com").is_empty());
    let mut process = r.clone();
    process["request"]["transport"] = json!("process");
    assert!(inline_functions_at(&tmp.0, &[process], "https://example.com").is_empty());
    assert_eq!(
        inline_functions_at(&tmp.0, &[r], "https://example.com").len(),
        1
    );
}
#[test]
fn inline_never_generates_writes_or_unproven_persisted_graphql() {
    let tmp = Temp::new();
    let mut write = record("/items", data());
    write["request"]["method"] = json!("POST");
    let mut graph = record(
        "/graphql?extensions=%7B%22persistedQuery%22%3A%7B%22sha256Hash%22%3A%22abc%22%7D%7D",
        data(),
    );
    graph["request"]["post_data"] = Value::Null;
    assert!(inline_functions_at(&tmp.0, &[write, graph], "https://example.com").is_empty());
}
#[tokio::test]
async fn disabled_local_function_cannot_reappear_through_platform_fallback() {
    let tmp = Temp::new();
    let mut r = record("/items", data());
    r["response"]["headers"] = json!({"X-Powered-By":"WordPress"});
    webjit_jit::ingest::compile_host(std::slice::from_ref(&r), &tmp.0.join("example.com"))
        .await
        .unwrap();
    let sdk = webjit_program::sdk::Sdk::load(&tmp.0, "https://example.com")
        .unwrap()
        .unwrap();
    let e = &sdk.endpoints[0];
    webjit_program::sdk::rows(e, &json!({"wrong":true})).unwrap_err();
    assert!(inline_functions_at(&tmp.0, &[], "https://example.com").is_empty());
}
#[test]
fn normal_visit_relearns_row_path_after_schema_drift() {
    let tmp = Temp::new();
    let original = record("/items", data());
    inline_functions_at(&tmp.0, &[original], "https://example.com");
    let sdk = webjit_program::sdk::Sdk::load(&tmp.0, "https://example.com")
        .unwrap()
        .unwrap();
    let changed = json!({"entries":[{"label":"Changed"}]});
    webjit_program::sdk::rows(&sdk.endpoints[0], &changed).unwrap_err();
    inline_functions_at(
        &tmp.0,
        &[record("/items", changed.clone())],
        "https://example.com",
    );
    let sdk = webjit_program::sdk::Sdk::load(&tmp.0, "https://example.com")
        .unwrap()
        .unwrap();
    assert_eq!(sdk.endpoints[0]["row_path"], json!(["entries"]));
    assert_eq!(
        webjit_program::sdk::rows(&sdk.endpoints[0], &changed).unwrap()[0]["label"],
        "Changed"
    );
}
#[test]
fn inline_bounds_existing_atlas_reads() {
    let tmp = Temp::new();
    let dir = tmp.0.join("example.com");
    std::fs::create_dir(&dir).unwrap();
    std::fs::write(dir.join("sdk.py"), "ready").unwrap();
    std::fs::write(dir.join("sdk.monty.py"), "ready").unwrap();
    std::fs::File::create(dir.join("endpoints.json"))
        .unwrap()
        .set_len(8 * 1024 * 1024 + 1)
        .unwrap();
    assert!(inline_functions_at(&tmp.0, &[], "https://example.com").is_empty());
    assert!(
        webjit_program::sdk::Sdk::load(&tmp.0, "https://example.com")
            .unwrap()
            .is_none()
    );
}

#[test]
fn first_visit_accepts_a_large_complete_document_within_total_budget() {
    let tmp = Temp::new();
    let mut doc = record("/wiki/Main_Page", Value::Null);
    doc["request"]["resource_type"] = json!("Document");
    doc["response"]["mime"] = json!("text/html");
    doc["response"]["body"] = json!(format!(
        "<title>Wiki</title><!--{}--><main><h1>Welcome</h1><p>Current article</p></main>",
        "x".repeat(265_000)
    ));
    let brief = brief_section_at(&tmp.0, "https://example.com/wiki/Main_Page", &[doc], 500);
    assert!(brief.starts_with("sdk:"), "{brief}");
    assert!(brief.chars().count() <= 500);
}

#[tokio::test]
async fn document_platform_binding_precedes_ingestion_even_without_a_body() {
    let tmp = Temp::new();
    let mut source = record("/api/items", data());
    source["response"]["headers"] = json!({"X-Powered-By":"WordPress"});
    webjit_jit::ingest::compile_host(&[source], &tmp.0.join("example.com"))
        .await
        .unwrap();
    let shared = std::fs::read(tmp.0.join(".platforms/wordpress/endpoints.json")).unwrap();
    let mut doc = record("/", Value::Null);
    doc["origin"] = json!("https://never.test");
    doc["request"]["url"] = json!("https://never.test/");
    doc["response"]["headers"] = json!({"X-Generator":"WordPress 6.0"});
    doc["response"]["body"] = Value::Null;
    assert!(!tmp.0.join("never.test").exists());
    let identity = webjit_jit::platform::observe_at(&tmp.0, "https://never.test/", &[doc])
        .await
        .unwrap();
    assert_eq!(identity["id"], "wordpress");
    let brief = brief_section_at(&tmp.0, "https://never.test/", &[], 500);
    assert!(brief.contains("site.list_items"), "{brief}");
    assert!(brief.chars().count() <= 500);
    assert!(!tmp.0.join("never.test/sdk.py").exists());
    assert_eq!(
        std::fs::read(tmp.0.join(".platforms/wordpress/endpoints.json")).unwrap(),
        shared
    );
}

#[tokio::test]
async fn oversized_legacy_atlas_is_preserved_with_a_repair_error() {
    let tmp = Temp::new();
    let dest = tmp.0.join("example.com");
    std::fs::create_dir_all(&dest).unwrap();
    for name in ["sdk.py", "sdk.monty.py"] {
        std::fs::write(dest.join(name), "# legacy SDK").unwrap();
    }
    std::fs::File::create(dest.join("endpoints.json"))
        .unwrap()
        .set_len((webjit_program::sdk::ATLAS_BYTES + 1) as u64)
        .unwrap();
    assert!(
        webjit_program::sdk::Sdk::load(&tmp.0, "https://example.com")
            .unwrap()
            .is_none()
    );
    assert!(inline_functions_at(&tmp.0, &[], "https://example.com").is_empty());
    let original = std::fs::read(dest.join("endpoints.json")).unwrap();
    let error = webjit_jit::ingest::compile_host(&[record("/api/items", data())], &dest)
        .await
        .unwrap_err();
    assert!(error.to_string().contains("exceeds"));
    assert_eq!(
        std::fs::read(dest.join("endpoints.json")).unwrap(),
        original
    );
    std::fs::remove_file(dest.join("endpoints.json")).unwrap();
    webjit_jit::ingest::compile_host(&[record("/api/items", data())], &dest)
        .await
        .unwrap();
    assert!(
        std::fs::metadata(dest.join("endpoints.json"))
            .unwrap()
            .len()
            <= webjit_program::sdk::ATLAS_BYTES as u64
    );
    assert!(
        webjit_program::sdk::Sdk::load(&tmp.0, "https://example.com")
            .unwrap()
            .is_some()
    );
}

#[test]
fn inline_compiler_caps_the_written_atlas_in_bytes() {
    let tmp = Temp::new();
    inline_functions_at(
        &tmp.0,
        &[record("/api/items", data())],
        "https://example.com",
    );
    let file = tmp.0.join("example.com/endpoints.json");
    let seed: Value = serde_json::from_slice(&std::fs::read(&file).unwrap()).unwrap();
    let mut history = vec![];
    for i in 0..20 {
        let mut endpoint = seed[0].clone();
        endpoint["id"] = json!(format!("old_{i}"));
        endpoint["template"] = json!(format!("/api/history/{i}"));
        endpoint["legacy_sample"] = json!("x".repeat(400 * 1024));
        history.push(endpoint);
    }
    let bytes = serde_json::to_vec(&history).unwrap();
    assert!(bytes.len() < webjit_program::sdk::ATLAS_BYTES);
    std::fs::write(&file, bytes).unwrap();
    // A fresh inferred schema/sample takes the host over the cap unless the
    // compiler evicts history before publishing it.
    let large = json!([{"id":99,"name":"new", "description":"y".repeat(300 * 1024)}]);
    inline_functions_at(&tmp.0, &[record("/api/new", large)], "https://example.com");
    let bytes = std::fs::read(&file).unwrap();
    assert!(bytes.len() <= webjit_program::sdk::ATLAS_BYTES);
    let endpoints: Value = serde_json::from_slice(&bytes).unwrap();
    assert!(
        endpoints.as_array().unwrap().len() < 21,
        "history was not pruned"
    );
    assert!(
        webjit_program::sdk::Sdk::load(&tmp.0, "https://example.com")
            .unwrap()
            .is_some()
    );
}

#[test]
fn program_fetch_selects_task_rows_lifts_query_and_leads_next_brief() {
    let tmp = Temp::new();
    let passive = record("/hot.json", json!({"users":[{"username":"alice"}]}));
    inline_functions_at(&tmp.0, &[passive], "https://example.com");
    let mut r = record(
        "/latest.json?order=created&ascending=false",
        json!({
            "users":[{"username":"alice"}],
            "topic_list":{"topics":[{"id":7,"title":"New topic","created_at":"2026-11-07","category_id":5}]}
        }),
    );
    // A failed first attempt may already have compiled this endpoint passively.
    inline_functions_at(&tmp.0, std::slice::from_ref(&r), "https://example.com");
    r["request"]["transport"] = json!("process");
    r["action"]["kind"] = json!("fetch");
    r["program_fetch"] = json!(true);
    r["task"] = json!("titles of the five newest topics");
    inline_functions_at(&tmp.0, &[r], "https://example.com");
    let brief = brief_section_at(&tmp.0, "https://example.com", &[], 500);
    assert!(
        brief
            .lines()
            .nth(1)
            .unwrap()
            .contains("site.latest_topics(ascending: bool, order: str)"),
        "{brief}"
    );
    assert!(brief.contains("title:str"), "{brief}");
    assert!(brief.contains("order='created'"), "{brief}");
    let es = endpoints(&tmp.0.join("example.com"));
    let e = es
        .iter()
        .find(|e| e["function"] == "latest_topics")
        .unwrap();
    assert_eq!(e["row_path"], json!(["topic_list", "topics"]));
    assert!(e["params"]
        .as_array()
        .unwrap()
        .iter()
        .any(|p| p["name"] == "order"));
    assert!(e["params"]
        .as_array()
        .unwrap()
        .iter()
        .any(|p| p["name"] == "ascending"));
    let sdk = webjit_program::sdk::Sdk::load(&tmp.0, "https://example.com")
        .unwrap()
        .unwrap();
    assert!(sdk.source.contains("def latest_topics("));
    let id = e["id"].as_str().unwrap();
    assert!(sdk
        .authorize(
            id,
            "https://example.com/latest.json?order=created&ascending=false",
            "GET"
        )
        .is_ok());
    assert!(sdk
        .authorize(id, "https://example.com/latest.json?order=delete", "GET")
        .is_err());
}

#[tokio::test]
async fn ingest_skips_non_http_subresources_and_compiles_the_following_task_fetch() {
    let tmp = Temp::new();
    let run = tmp.0.join("run");
    std::fs::create_dir_all(&run).unwrap();
    let mut rows = vec![record("/hot.json", json!({"users":[{"username":"alice"}]}))];
    for url in [
        "data:image/svg+xml,<svg/>",
        "blob:https://example.com/id",
        "about:blank",
        "chrome-extension://abc/icon.svg",
    ] {
        let mut r = record("/ignored", Value::Null);
        r["request"]["url"] = json!(url);
        rows.push(r);
    }
    let mut task = record(
        "/latest.json?order=created&ascending=false",
        json!({"topic_list":{"topics":[{"title":"Newest topic","id":9,"created_at":"2026-11-07"}]}}),
    );
    task["program_fetch"] = json!(true);
    task["task"] = json!("what are the 5 newest topics and which have zero replies");
    rows.push(task);
    let recording = run.join("requests.jsonl");
    std::fs::write(
        &recording,
        rows.iter().map(|r| format!("{r}\n")).collect::<String>(),
    )
    .unwrap();
    let records = webjit_jit::ingest::records(&recording).unwrap();
    assert_eq!(records.len(), 2);
    let atlas = tmp.0.join("atlas");
    let result = webjit_jit::ingest::ingest(&recording, &atlas)
        .await
        .unwrap();
    assert_eq!(result[0]["status"], "ok");
    let stored_brief = std::fs::read_to_string(atlas.join("example.com/sdk_brief.md")).unwrap();
    assert!(
        stored_brief
            .lines()
            .next()
            .unwrap()
            .contains("latest_topics("),
        "{stored_brief}"
    );
    let brief = brief_section_at(
        &atlas,
        "https://example.com/latest?order=created",
        &[],
        1200,
    );
    assert!(
        brief
            .lines()
            .nth(1)
            .unwrap()
            .contains("site.latest_topics("),
        "{brief}"
    );
    assert!(brief.contains("order: str"), "{brief}");
    assert!(brief.contains("ascending: bool"), "{brief}");
    // Direct compilation has the same filtering boundary as file ingestion.
    webjit_jit::ingest::compile_host(&rows, &tmp.0.join("direct"))
        .await
        .unwrap();
}
