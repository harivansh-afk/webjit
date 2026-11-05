mod common;
use common::*;
use serde_json::{json, Value};
use webjit_jit::{ingest::*, label, label_support, template};
#[tokio::test]
async fn initial_readiness_requires_complete_atlas() {
    let tmp = Temp::new();
    let rs = vec![record("/api/items/1", data())];
    cache_labels(&rs, &tmp.0);
    compile_host(&rs, &tmp.0).await.unwrap();
    for name in [
        "sdk.py",
        "sdk.monty.py",
        "labels.json",
        "sdk_brief.md",
        "endpoints.json",
    ] {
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
    cache_labels(&first, &tmp.0);
    compile_host(&first, &tmp.0).await.unwrap();
    let before = endpoints(&tmp.0);
    let next = vec![
        record("/api/items/2", data()),
        record("/other/items/3", data()),
    ];
    cache_labels(&next, &tmp.0);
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
    cache_labels(std::slice::from_ref(&a), &tmp.0);
    compile_host(std::slice::from_ref(&a), &tmp.0)
        .await
        .unwrap();
    let before = endpoints(&tmp.0);
    let mut html = a.clone();
    html["request"]["resource_type"] = json!("Document");
    html["response"]["mime"] = json!("text/html");
    html["response"]["body"] = json!("<main><h1>Article</h1></main>");
    cache_labels(std::slice::from_ref(&html), &tmp.0);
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
#[tokio::test]
async fn cached_labels_preserve_fresh_parameter_types() {
    let tmp = Temp::new();
    let rs = vec![record("/api/items?q=1", data())];
    cache_labels(&rs, &tmp.0);
    let mut es = template::templates(&rs);
    es[0]["params"][0]["type"] = json!("str");
    label::label_with_client(&mut es, &tmp.0.join("decisions"), None)
        .await
        .unwrap();
    assert_eq!(es[0]["params"][0]["type"], "str");
    assert_eq!(es[0]["data"], true);
}
#[tokio::test]
async fn label_cache_uses_evidence_hash() {
    let tmp = Temp::new();
    let rs = vec![record("/api", data())];
    cache_labels(&rs, &tmp.0);
    let mut es = template::templates(&rs);
    label::label_with_client(&mut es, &tmp.0.join("decisions"), None)
        .await
        .unwrap();
    assert_eq!(es[0]["data"], true);
    let mut changed = template::templates(&[record("/api", json!({"different":"new evidence"}))]);
    label::label_with_client(&mut changed, &tmp.0.join("decisions"), None)
        .await
        .unwrap();
    assert_eq!(changed[0]["data"], false);
}
#[test]
fn label_evidence_and_batches_are_bounded() {
    let schema = json!({"properties":(0..10000).map(|i|(i.to_string(),json!({"type":"string"}))).collect::<serde_json::Map<_,_>>()});
    let view = label_support::bounded_evidence(
        &json!({"schema":schema,"template":"/api","examples":[],"response_sample":"rows"}),
    );
    assert_eq!(view["schema"]["truncated"], true);
    assert!(view.to_string().len() < 30000);
    let mut evidence = json!({});
    let mut pending = vec![];
    for i in 0..20 {
        evidence[i.to_string()] = view.clone();
        for j in 0..100 {
            pending.push(json!({"endpoint":i.to_string(),"question":{"name":format!("{i}_{j}"),"instructions":"classify"},"target":{"kind":"field","key":j}}));
        }
    }
    let chunks = label_support::decision_chunks(&pending, &evidence);
    assert_eq!(chunks.concat(), pending);
    assert!(chunks.iter().all(|c| c.len() <= 400));
    for c in chunks {
        let mut ev = json!({});
        for item in &c {
            let id = item["endpoint"].as_str().unwrap();
            ev[id] = evidence[id].clone();
        }
        let payload =
            json!({"input":ev,"questions":c.iter().map(|i|&i["question"]).collect::<Vec<_>>()});
        assert!(webjit_jit::python_json(&payload).len() < 100100);
    }
}
#[tokio::test]
async fn existing_parameter_type_can_broaden_without_renaming() {
    let tmp = Temp::new();
    let rs = vec![record("/api/items?q=1", data())];
    cache_labels(&rs, &tmp.0);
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
#[test]
fn html_lift_is_a_live_candidate() {
    let mut r = record("/article", data());
    r["request"]["resource_type"] = json!("Document");
    r["response"]["mime"] = json!("text/html");
    r["response"]["body"] = json!("<main><h1>Example</h1><p>A readable article.</p></main>");
    let es = generated(&[r]);
    assert_eq!(
        webjit_jit::live::live_candidates(&es, &[], "Read the article", None, 8, &[])[0]
            ["function"],
        es[0]["function"]
    );
}
// Exercise the real shared transport against local HTTP, with no credential mutation.
async fn server(statuses: Vec<u16>) -> (webjit_verify::Client, tokio::task::JoinHandle<usize>) {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let endpoint = format!("http://{}/decisions", listener.local_addr().unwrap());
    let task = tokio::spawn(async move {
        let count = statuses.len();
        for status in statuses {
            let (mut sock, _) = listener.accept().await.unwrap();
            let mut buf = vec![];
            let body = loop {
                let mut b = [0; 4096];
                let n = sock.read(&mut b).await.unwrap();
                assert!(n > 0);
                buf.extend_from_slice(&b[..n]);
                if let Some(end) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
                    let headers = String::from_utf8_lossy(&buf[..end]);
                    let len = headers
                        .lines()
                        .find_map(|l| {
                            l.to_lowercase()
                                .strip_prefix("content-length: ")
                                .and_then(|s| s.parse::<usize>().ok())
                        })
                        .unwrap();
                    if buf.len() >= end + 4 + len {
                        break serde_json::from_slice::<Value>(&buf[end + 4..end + 4 + len])
                            .unwrap();
                    }
                }
            };
            let answers=body["questions"].as_array().unwrap().iter().map(|q|if q["type"]=="predicate"{json!({"name":q["name"],"type":"predicate","probability":0.99})}else{let value=q["choices"].as_array().unwrap().last().unwrap()["value"].clone();json!({"name":q["name"],"type":"choice","choice":value,"probabilities":[{"value":value,"probability":0.99}]})}).collect::<Vec<_>>();
            let payload = json!({"answers":answers,"usage":{}}).to_string();
            let response=format!("HTTP/1.1 {status} Test\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{payload}",payload.len());
            sock.write_all(response.as_bytes()).await.unwrap();
        }
        count
    });
    (
        webjit_verify::Client::with_endpoint(endpoint, "test-only".into()).unwrap(),
        task,
    )
}
#[tokio::test]
async fn label_batch_retries_transient_failure_and_retains_audits() {
    let tmp = Temp::new();
    let (client, task) = server(vec![503, 200]).await;
    let mut es = template::templates(&[record("/api", data())]);
    label::label_with_client(&mut es, &tmp.0, Some(&client))
        .await
        .unwrap();
    assert_eq!(task.await.unwrap(), 2);
    assert_eq!(es[0]["data"], true);
    let mut statuses = std::fs::read_dir(&tmp.0)
        .unwrap()
        .filter_map(|p| {
            let p = p.unwrap().path();
            p.file_name()
                .unwrap()
                .to_string_lossy()
                .starts_with("batch-")
                .then(|| {
                    serde_json::from_slice::<Value>(&std::fs::read(p).unwrap()).unwrap()["status"]
                        .as_u64()
                        .unwrap()
                })
        })
        .collect::<Vec<_>>();
    statuses.sort();
    assert_eq!(statuses, vec![200, 503]);
}
#[tokio::test]
async fn completed_endpoint_labels_survive_later_api_failure() {
    let tmp = Temp::new();
    let huge = json!((0..410)
        .map(|i| (format!("field_{i}"), json!("value")))
        .collect::<serde_json::Map<_, _>>());
    let mut es = template::templates(&[
        record("/first?q=one", data()),
        record("/second?q=two", huge),
    ]);
    es.sort_by_key(|e| e["template"].as_str().unwrap().to_owned());
    let first = es[0].clone();
    let (client, task) = server(vec![200, 400]).await;
    assert!(label::label_with_client(&mut es, &tmp.0, Some(&client))
        .await
        .is_err());
    assert_eq!(task.await.unwrap(), 2);
    let mut cached = vec![first];
    label::label_with_client(&mut cached, &tmp.0, None)
        .await
        .unwrap();
    assert_eq!(cached[0]["data"], true);
}
