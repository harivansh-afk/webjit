mod common;
use common::*;
use serde_json::json;
use webjit_jit::{ingest::*, label, template};
#[tokio::test]
async fn failed_process_tier_cannot_poison_the_browser_schema() {
    let tmp = Temp::new();
    let observed = record("/api/items", json!([{"title":"Book","price":42}]));
    compile_host(std::slice::from_ref(&observed), &tmp.0)
        .await
        .unwrap();
    let before = endpoints(&tmp.0);
    let mut failed = record("/api/items", json!({"drift":true}));
    failed["request"]["transport"] = json!("process");
    compile_host(&[observed, failed], &tmp.0).await.unwrap();
    let after = endpoints(&tmp.0);
    assert_eq!(after.len(), 1);
    assert_eq!(after[0]["id"], before[0]["id"]);
    assert_eq!(after[0]["response_schema"], before[0]["response_schema"]);
    assert_eq!(after[0]["generated"], true);
}
#[tokio::test]
async fn initial_readiness_requires_complete_atlas() {
    let tmp = Temp::new();
    let rs = vec![record("/api/items/1", data())];
    compile_host(&rs, &tmp.0).await.unwrap();
    for name in ["sdk.py", "sdk.monty.py", "sdk_brief.md", "endpoints.json"] {
        assert!(tmp.0.join(name).is_file());
    }
    let es = endpoints(&tmp.0);
    assert!(std::fs::read_to_string(tmp.0.join("sdk.py"))
        .unwrap()
        .contains(es[0]["function"].as_str().unwrap()));
}
#[tokio::test]
async fn incremental_names_and_labels() {
    let tmp = Temp::new();
    let first = vec![record("/api/items/1", data())];
    compile_host(&first, &tmp.0).await.unwrap();
    let before = endpoints(&tmp.0);
    let next = vec![
        record("/api/items/2", data()),
        record("/other/items/3", data()),
    ];
    compile_host(&next, &tmp.0).await.unwrap();
    let after = endpoints(&tmp.0);
    assert_eq!(after.len(), 2);
    let old = after.iter().find(|e| e["id"] == before[0]["id"]).unwrap();
    assert_eq!(old["function"], before[0]["function"]);
    assert_eq!(old["examples"].as_array().unwrap().len(), 2);
    assert_ne!(after[0]["function"], after[1]["function"]);
}
#[tokio::test]
async fn incremental_route_keeps_html_and_json_distinct() {
    let tmp = Temp::new();
    let a = record("/article", data());
    compile_host(std::slice::from_ref(&a), &tmp.0)
        .await
        .unwrap();
    let before = endpoints(&tmp.0);
    let mut html = a.clone();
    html["request"]["resource_type"] = json!("Document");
    html["response"]["mime"] = json!("text/html");
    html["response"]["body"] = json!("<main><h1>Article</h1></main>");
    compile_host(&[a, html], &tmp.0).await.unwrap();
    let es = endpoints(&tmp.0);
    assert_eq!(es.len(), 2);
    assert_ne!(es[0]["id"], es[1]["id"]);
    assert_ne!(es[0]["response_format"], es[1]["response_format"]);
    assert_eq!(
        es.iter().find(|e| e["id"] == before[0]["id"]).unwrap()["function"],
        before[0]["function"]
    );
}
#[tokio::test]
async fn hosts_and_failed_run_recordings() {
    let tmp = Temp::new();
    let run = tmp.0.join("run");
    std::fs::create_dir(&run).unwrap();
    let mut other = record("/api", data());
    other["origin"] = json!("https://second.example");
    let path = run.join("requests.jsonl");
    std::fs::write(&path, format!("{}\n{}\n", record("/api", data()), other)).unwrap();
    let atlas = tmp.0.join("atlas");
    let result = ingest(&path, &atlas).await.unwrap();
    assert_eq!(result.as_array().unwrap().len(), 2);
    for host in ["example.com", "second.example"] {
        assert_eq!(
            std::fs::read_dir(atlas.join(host).join("recordings"))
                .unwrap()
                .count(),
            0
        );
    }
}
#[tokio::test]
async fn failed_compile_retries_prior_recording() {
    let tmp = Temp::new();
    let atlas = tmp.0.join("atlas");
    let dest = atlas.join("example.com");
    std::fs::create_dir_all(&dest).unwrap();
    std::fs::write(dest.join("endpoints.json"), "invalid").unwrap();
    for (run, route) in [("run-1", "/api/items/1"), ("run-2", "/other/items/2")] {
        let dir = tmp.0.join(run);
        std::fs::create_dir(&dir).unwrap();
        let path = dir.join("requests.jsonl");
        std::fs::write(&path, format!("{}\n", record(route, data()))).unwrap();
        if run == "run-1" {
            assert!(ingest(&path, &atlas).await.is_err());
            assert!(path.exists());
            std::fs::remove_file(dest.join("endpoints.json")).unwrap();
        } else {
            ingest(&path, &atlas).await.unwrap();
        }
    }
    let es = endpoints(&dest);
    let urls = es
        .iter()
        .flat_map(|e| e["examples"].as_array().unwrap())
        .map(|q| q["url"].as_str().unwrap())
        .collect::<Vec<_>>();
    assert!(urls.contains(&"https://example.com/api/items/1"));
    assert!(urls.contains(&"https://example.com/other/items/2"));
}
#[test]
fn query_type_tracks_all_observations() {
    assert_eq!(
        template::templates(&[
            record("/api/items?q=1", data()),
            record("/api/items?q=common:489187:shein:us_en:ios", data())
        ])[0]["params"][0]["type"],
        "str"
    );
}
#[test]
fn mechanical_labels_preserve_parameter_types_and_recheck_evidence() {
    let mut es = template::templates(&[record("/api/items?q=1", data())]);
    es[0]["params"][0]["type"] = json!("str");
    label::label(&mut es).unwrap();
    assert_eq!(es[0]["params"][0]["type"], "str");
    assert_eq!(es[0]["data"], true);
    es[0]["response_schema"] = json!({"type":"string"});
    es[0]["response_samples"] = json!(["unstructured"]);
    label::label(&mut es).unwrap();
    assert_eq!(es[0]["data"], false);
}
#[tokio::test]
async fn existing_parameter_type_can_broaden_without_renaming() {
    let tmp = Temp::new();
    let rs = vec![record("/api/items?q=1", data())];
    compile_host(&rs, &tmp.0).await.unwrap();
    let before = endpoints(&tmp.0);
    compile_host(&[record("/api/items?q=text", data())], &tmp.0)
        .await
        .unwrap();
    let after = endpoints(&tmp.0);
    assert_eq!(before[0]["function"], after[0]["function"]);
    assert_eq!(
        before[0]["params"][0]["python_name"],
        after[0]["params"][0]["python_name"]
    );
    assert_eq!(after[0]["params"][0]["type"], "str");
}
#[tokio::test]
async fn manual_compile_merges_existing_atlas() {
    let tmp = Temp::new();
    let input = tmp.0.join("input");
    std::fs::create_dir(&input).unwrap();
    let atlas = tmp.0.join("atlas");
    let out = tmp.0.join("output");
    for route in ["/api/items/1", "/other/items/2"] {
        std::fs::write(
            input.join("example.com.jsonl"),
            format!("{}\n", record(route, data())),
        )
        .unwrap();
        compile_all(&input, &atlas, Some(&out), None).await.unwrap();
    }
    assert_eq!(endpoints(&atlas.join("example.com")).len(), 2);
    assert_eq!(
        std::fs::read(out.join("example.com/endpoints.json")).unwrap(),
        std::fs::read(atlas.join("example.com/endpoints.json")).unwrap()
    );
}
