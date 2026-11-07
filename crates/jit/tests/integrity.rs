mod common;
use common::*;
use serde_json::{json, Value};
use webjit_jit::{generate, ingest, label};

#[tokio::test]
async fn malformed_catalogs_name_path_and_index_and_preserve_all_artifacts() {
    let tmp = Temp::new();
    let source = [record("/items?q=book", data())];
    ingest::compile_host(&source, &tmp.0).await.unwrap();
    let valid = endpoints(&tmp.0)[0].clone();
    let mut bad_params = valid.clone();
    bad_params["params"] = json!([42]);
    let mut bad_examples = valid.clone();
    bad_examples["examples"] = json!([42]);
    let mut bad_schema = valid.clone();
    bad_schema["response_schema"] = json!({"type":42});
    let mut huge = valid.clone();
    huge["template"] = json!("a".repeat(1_000_000));
    for value in [
        json!([42]),
        json!([bad_params]),
        json!([bad_examples]),
        json!([bad_schema]),
        json!([huge]),
    ] {
        let path = tmp.0.join("endpoints.json");
        std::fs::write(&path, value.to_string()).unwrap();
        let saved: Vec<_> = [
            "endpoints.json",
            "sdk.py",
            "sdk.monty.py",
            "sdk_brief.md",
            "format.json",
        ]
        .iter()
        .map(|name| (name, std::fs::read(tmp.0.join(name)).unwrap()))
        .collect();
        let error = format!(
            "{:#}",
            ingest::compile_host(&source, &tmp.0).await.unwrap_err()
        );
        assert!(
            error.contains(&path.display().to_string()) && error.contains("endpoint[0]"),
            "{error}"
        );
        for (name, bytes) in saved {
            assert_eq!(std::fs::read(tmp.0.join(name)).unwrap(), bytes, "{name}");
        }
    }
}

#[tokio::test]
async fn malformed_records_return_indexed_errors_without_mutation() {
    let tmp = Temp::new();
    let path = tmp.0.join("requests.jsonl");
    for invalid in [
        json!(42),
        json!({"request":42,"response":{}}),
        json!({"request":{},"response":42}),
    ] {
        let text = format!("{}\n\n{}\n", record("/items", data()), invalid);
        std::fs::write(&path, &text).unwrap();
        let error = format!("{:#}", ingest::records(&path).unwrap_err());
        assert!(
            error.contains(&path.display().to_string())
                && error.contains("record[2]")
                && error.contains("line 3"),
            "{error}"
        );
        assert!(ingest::ingest(&path, &tmp.0.join("atlas")).await.is_err());
        assert_eq!(std::fs::read_to_string(&path).unwrap(), text);
    }
    let error = format!(
        "{:#}",
        ingest::compile_host(&[json!(42)], &tmp.0)
            .await
            .unwrap_err()
    );
    assert!(error.contains("record[0]") && error.contains(&tmp.0.display().to_string()));
    let oversized = record(&format!("/{}", "x".repeat(1_000_000)), data());
    let error = format!(
        "{:#}",
        ingest::compile_host(&[oversized], &tmp.0)
            .await
            .unwrap_err()
    );
    assert!(error.contains("record[0]") && error.contains("route exceeds"));
}

#[test]
fn direct_label_and_generators_fail_before_mutating_malformed_endpoints() {
    for mut rows in [vec![json!(42)], vec![json!({"id":"e_1","params":[42]})]] {
        let saved = rows.clone();
        assert!(label::label(&mut rows).is_err());
        assert_eq!(rows, saved);
        assert!(generate::generate(&mut rows).is_err());
        assert_eq!(rows, saved);
        assert!(generate::generate_monty(&mut rows).is_err());
        assert_eq!(rows, saved);
    }
}

#[tokio::test]
async fn known_legacy_shapes_migrate_and_future_versions_preserve_originals() {
    let tmp = Temp::new();
    let source = [record("/items?q=book", data())];
    ingest::compile_host(&source, &tmp.0).await.unwrap();
    let initial = endpoints(&tmp.0);
    let path = tmp.0.join("endpoints.json");
    for value in [
        json!(initial),
        json!({"endpoints":initial,"origins":["https://extra.test"]}),
        json!({"format_version":1,"sdk_abi":1,"endpoints":initial}),
    ] {
        std::fs::write(&path, value.to_string()).unwrap();
        ingest::compile_host(&source, &tmp.0).await.unwrap();
        assert_eq!(endpoints(&tmp.0)[0]["function"], initial[0]["function"]);
        let descriptor: Value =
            serde_json::from_slice(&std::fs::read(tmp.0.join("format.json")).unwrap()).unwrap();
        assert_eq!(
            descriptor,
            json!({"format_version":1,"sdk_abi":1,"metadata":"endpoints.json"})
        );
    }
    for version in [json!(2), json!("1"), Value::Null] {
        let value = json!({"format_version":version,"sdk_abi":1,"endpoints":initial});
        std::fs::write(&path, value.to_string()).unwrap();
        assert!(ingest::compile_host(&source, &tmp.0).await.is_err());
        assert_eq!(std::fs::read_to_string(&path).unwrap(), value.to_string());
    }
    std::fs::write(&path, json!(initial).to_string()).unwrap();
    let descriptor = tmp.0.join("format.json");
    std::fs::write(
        &descriptor,
        r#"{"format_version":99,"sdk_abi":1,"metadata":"endpoints.json"}"#,
    )
    .unwrap();
    let error = format!(
        "{:#}",
        ingest::compile_host(&source, &tmp.0).await.unwrap_err()
    );
    assert!(error.contains("format.json") && error.contains("upgrade"));
}

#[tokio::test]
async fn published_examples_redact_credentials_and_shared_params_omit_user_examples() {
    let tmp = Temp::new();
    let mut r = record(
        "/items?q=private-search&api_key=query-credential",
        json!({"results":[{"name":"Book","access_token":"response-credential","nested":{"password":"password-credential"},"description":"text","default":1}]}),
    );
    r["request"]["post_data"] = json!(r#"{"password":"body-credential"}"#);
    r["response"]["headers"] = json!({"X-Powered-By":"WordPress"});
    r["action"] = json!({"kind":"js","target":"fetch('/login', {body: JSON.stringify({password:'action-js-credential'})})","password":"action-credential"});
    let original = r.clone();
    let dir = tmp.0.join("example.com");
    ingest::compile_host(&[r], &dir).await.unwrap();
    for file in ["endpoints.json", "sdk.py", "sdk.monty.py", "sdk_brief.md"] {
        let text = std::fs::read_to_string(dir.join(file)).unwrap();
        for secret in [
            "query-credential",
            "response-credential",
            "password-credential",
            "body-credential",
            "action-credential",
            "action-js-credential",
        ] {
            assert!(!text.contains(secret), "{file} contains {secret}");
        }
    }
    let shared: Value = serde_json::from_slice(
        &std::fs::read(tmp.0.join(".platforms/wordpress/endpoints.json")).unwrap(),
    )
    .unwrap();
    assert!(!shared.as_array().unwrap().is_empty());
    for e in shared.as_array().unwrap() {
        for p in e["params"].as_array().unwrap() {
            assert!(p.get("example").is_none());
        }
    }
    assert!(!shared.to_string().contains("private-search"));
    assert!(original.to_string().contains("body-credential"));
    // The inferred response ABI still validates an unredacted real response.
    let e = endpoints(&dir)[0].clone();
    let props = &e["response_schema"]["properties"]["results"]["items"]["properties"];
    assert_eq!(props["access_token"]["type"], "string");
    assert_eq!(props["description"]["type"], "string");
    assert_eq!(props["default"]["type"], "integer");
}

#[tokio::test]
async fn successful_manual_import_releases_private_retry_history() {
    let tmp = Temp::new();
    let input = tmp.0.join("input");
    std::fs::create_dir(&input).unwrap();
    let path = input.join("example.com.jsonl");
    let text = format!("{}\n", record("/items", data()));
    std::fs::write(&path, &text).unwrap();
    let atlas = tmp.0.join("atlas");
    ingest::compile_all(&input, &atlas, None, None)
        .await
        .unwrap();
    assert_eq!(
        std::fs::read_dir(atlas.join("example.com/recordings"))
            .unwrap()
            .count(),
        0
    );
    assert_eq!(std::fs::read_to_string(path).unwrap(), text);
}

#[tokio::test]
async fn concurrent_compilers_preserve_both_updates_and_leave_no_temp_files() {
    let tmp = Temp::new();
    let a = vec![record("/one/items", data())];
    let b = vec![record("/two/items", data())];
    async fn compile(rows: &[Value], dest: &std::path::Path) -> anyhow::Result<Value> {
        let _lock = ingest::lock(&dest.join(".compile.lock"), false)
            .await
            .unwrap();
        tokio::task::yield_now().await;
        ingest::compile_host(rows, dest).await
    }
    let (a, b) = tokio::join!(compile(&a, &tmp.0), compile(&b, &tmp.0));
    a.unwrap();
    b.unwrap();
    assert_eq!(endpoints(&tmp.0).len(), 2);
    assert!(std::fs::read_dir(&tmp.0).unwrap().all(|e| !e
        .unwrap()
        .file_name()
        .to_string_lossy()
        .ends_with(".tmp")));
}

#[test]
fn oversized_and_excessive_recordings_fail_with_a_repair_step() {
    let tmp = Temp::new();
    let path = tmp.0.join("requests.jsonl");
    std::fs::File::create(&path)
        .unwrap()
        .set_len(16 * 1024 * 1024 + 1)
        .unwrap();
    let error = format!("{:#}", ingest::records(&path).unwrap_err());
    assert!(error.contains("exceeds") && error.contains("smaller"));
    let line = format!("{}\n", record("/items", data()));
    std::fs::write(&path, line.repeat(4097)).unwrap();
    let error = format!("{:#}", ingest::records(&path).unwrap_err());
    assert!(error.contains("record[4096]") && error.contains("split"));
}

#[tokio::test]
async fn ingest_waits_for_the_active_run_lock_and_cancellation_releases_its_waiter() {
    use std::os::fd::AsRawFd;
    let tmp = Temp::new();
    let run = tmp.0.join("run");
    std::fs::create_dir(&run).unwrap();
    let path = run.join("requests.jsonl");
    std::fs::write(&path, format!("{}\n", record("/items", data()))).unwrap();
    let guard = std::fs::File::create(run.join(".active.lock")).unwrap();
    assert_eq!(
        unsafe { libc::flock(guard.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) },
        0
    );
    let atlas = tmp.0.join("atlas");
    assert!(tokio::time::timeout(
        std::time::Duration::from_millis(75),
        ingest::ingest(&path, &atlas)
    )
    .await
    .is_err());
    assert!(!atlas.exists());
    drop(guard);
    ingest::ingest(&path, &atlas).await.unwrap();
    assert_eq!(endpoints(&atlas.join("example.com")).len(), 1);
}

#[tokio::test]
async fn failed_manual_imports_apply_the_same_retry_count_cap() {
    let tmp = Temp::new();
    let input = tmp.0.join("input");
    std::fs::create_dir(&input).unwrap();
    let dest = tmp.0.join("atlas/example.com");
    std::fs::create_dir_all(&dest).unwrap();
    std::fs::write(dest.join("endpoints.json"), "[42]").unwrap();
    for i in 0..23 {
        std::fs::write(
            input.join("example.com.jsonl"),
            format!("{}\n", record(&format!("/items/{i}"), data())),
        )
        .unwrap();
        assert!(
            ingest::compile_all(&input, &tmp.0.join("atlas"), None, None)
                .await
                .is_err()
        );
    }
    assert_eq!(
        std::fs::read_dir(dest.join("recordings")).unwrap().count(),
        20
    );
    assert_eq!(
        std::fs::read_to_string(dest.join("endpoints.json")).unwrap(),
        "[42]"
    );
}
