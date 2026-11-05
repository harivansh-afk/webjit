use crate::{
    array, generate, label_support, pagination, python_json, sorted_json, string, template,
};
use anyhow::{bail, ensure, Result};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{collections::HashMap, path::Path, time::Instant};
pub fn question(name: &str, instructions: &str, choices: &[String]) -> Value {
    let mut q = json!({"name":name,"type":if choices.is_empty(){"predicate"}else{"choice"},"instructions":instructions});
    if !choices.is_empty() {
        q["choices"] = json!(choices
            .iter()
            .map(|v| json!({"value":v}))
            .collect::<Vec<_>>());
    }
    q
}
fn choices(s: &str) -> Vec<String> {
    s.split_whitespace().map(str::to_owned).collect()
}
pub fn sample(v: &Value) -> Value {
    match v {
        Value::Array(a) => json!(a.iter().take(5).map(sample).collect::<Vec<_>>()),
        Value::String(s) => json!(s.chars().take(1200).collect::<String>()),
        Value::Object(o) => {
            let mut keys = o.keys().collect::<Vec<_>>();
            keys.sort_by_key(|k| {
                let k = k.to_lowercase();
                if [
                    "tracking",
                    "filter",
                    "flag",
                    "config",
                    "session",
                    "logger",
                    "omniture",
                    "adtarget",
                    "definition",
                ]
                .iter()
                .any(|s| k.contains(s))
                {
                    2
                } else if [
                    "result",
                    "provider",
                    "product",
                    "rating",
                    "content",
                    "title",
                    "name",
                    "heading",
                    "table",
                    "text_block",
                    "description",
                    "search",
                    "data",
                ]
                .iter()
                .any(|s| k.contains(s))
                {
                    0
                } else {
                    1
                }
            });
            Value::Object(
                keys.into_iter()
                    .map(|k| (k.clone(), sample(&o[k])))
                    .collect(),
            )
        }
        _ => v.clone(),
    }
}
pub fn plan(e: &Value) -> (Vec<Value>, Vec<Value>, Value) {
    let id = string(&e["id"]);
    let mut qs=vec![question(&format!("{id}_kind"),&format!("Classify endpoint {id} by its actual purpose."),&choices("search detail list suggest config telemetry auth other")),question(&format!("{id}_data"),&format!("Does endpoint {id} carry ANY page content a user would read, such as provider/product/search rows, article text, reviews, or weather values? Answer true even when the response ALSO contains filters, configuration, tracking or other metadata. Answer false only when readable page content is absent (for example telemetry-only, config-only, errors or bot challenges)."),&[]),question(&format!("{id}_safe"),&format!("Endpoint {id} is safe to replay with no side effects. Reject authentication, writes, purchases, telemetry, and ambiguous operations."),&[])];
    let mut mapping = vec![
        json!({"kind":"semantics","key":null}),
        json!({"kind":"data","key":null}),
        json!({"kind":"safe","key":null}),
    ];
    for (i, (path, _)) in template::fields(&e["response_schema"]).iter().enumerate() {
        qs.push(question(
            &format!("{id}_f{i}"),
            &format!(
                "Classify response field path {} in endpoint {id}.",
                python_json(&json!(path))
            ),
            &choices("title price rating date url id description count other"),
        ));
        mapping.push(json!({"kind":"field","key":path}));
    }
    for (i, p) in array(&e["params"]).iter().enumerate() {
        qs.push(question(
            &format!("{id}_p{i}"),
            &format!(
                "Classify {} parameter {} in endpoint {id}.",
                string(&p["location"]),
                crate::naming::repr(&p["name"])
            ),
            &choices("query filter sort page size id token other"),
        ));
        mapping.push(json!({"kind":"param","key":i}));
    }
    let path = if e["response_format"] == "html-lift" {
        vec![]
    } else {
        generate::row_shape(&e["response_schema"]).0
    };
    let content = pagination::at(&e["response_samples"][0], &path);
    let ev = json!({"id":id,"template":e["template"],"method":e["method"],"origin":e["origin"],"examples":array(&e["examples"]).iter().map(|r|json!({"url":r["url"],"method":r["method"],"post_data":string(&r["post_data"]).chars().take(6000).collect::<String>()})).collect::<Vec<_>>(),"schema":e["response_schema"],"response_sample":crate::json_text(&json!({"row_path":path,"rows":sample(content)}),false).chars().take(6000).collect::<String>()});
    (qs, mapping, ev)
}
pub fn digest(v: &Value) -> String {
    format!("{:x}", Sha256::digest(sorted_json(v).as_bytes()))
}
pub fn validate_answers(request: &Value, response: &Value) -> Result<()> {
    let qs = array(&request["questions"]);
    let answers = array(&response["answers"]);
    ensure!(
        qs.len() == answers.len(),
        "Decisions returned missing or unexpected answer names"
    );
    for q in qs {
        let matches: Vec<_> = answers.iter().filter(|a| a["name"] == q["name"]).collect();
        ensure!(matches.len() == 1, "missing or duplicate decision answer");
        let a = matches[0];
        ensure!(a["type"] == q["type"], "decision answer type mismatch");
        let p = if a["type"] == "predicate" {
            a["probability"].as_f64()
        } else {
            ensure!(
                array(&q["choices"])
                    .iter()
                    .any(|c| c["value"] == a["choice"]),
                "unknown decision choice"
            );
            array(&a["probabilities"])
                .iter()
                .find(|p| p["value"] == a["choice"])
                .and_then(|p| p["probability"].as_f64())
        };
        ensure!(
            p.is_some_and(|p| p.is_finite() && (0.0..=1.0).contains(&p)),
            "invalid decision probability"
        );
    }
    Ok(())
}
pub async fn label(endpoints: &mut [Value], dir: &Path) -> Result<Value> {
    let client = if std::env::var("OPENAI_API_KEY")
        .unwrap_or_default()
        .is_empty()
    {
        None
    } else {
        Some(webjit_verify::Client::from_env()?)
    };
    label_with_client(endpoints, dir, client.as_ref()).await
}
pub async fn label_with_client(
    endpoints: &mut [Value],
    dir: &Path,
    client: Option<&webjit_verify::Client>,
) -> Result<Value> {
    std::fs::create_dir_all(dir)?;
    let mut labels = vec![];
    let mut batches = vec![];
    let mut pending = vec![];
    let mut evidence = json!({});
    let mut caches = HashMap::new();
    let mut counts = HashMap::new();
    let mut hashes = HashMap::new();
    let mut by_endpoint: HashMap<String, Vec<Value>> = HashMap::new();
    for e in endpoints.iter_mut() {
        let (qs, mapping, ev) = plan(e);
        let id = string(&e["id"]).to_owned();
        ensure!(!counts.contains_key(&id), "Duplicate template IDs");
        counts.insert(id.clone(), qs.len());
        let cache = dir.join(format!("labels-{}.json", digest(&json!([qs, ev]))));
        if cache.exists() {
            let stored: Value = serde_json::from_slice(&std::fs::read(cache)?)?;
            label_support::apply_labels(e, array(&stored["answers"]));
            labels.extend_from_slice(array(&stored["answers"]));
            continue;
        }
        hashes.insert(id.clone(), digest(&ev));
        caches.insert(id.clone(), cache);
        evidence[&id] = label_support::bounded_evidence(&ev);
        for (q, m) in qs.into_iter().zip(mapping) {
            pending.push(json!({"endpoint":id,"question":q,"target":m}));
        }
    }
    // Missing credentials must still allow deterministic unlabelled compilation.
    if pending.is_empty() || client.is_none() {
        return Ok(json!({"answers":labels,"batches":batches}));
    }
    let client = client.unwrap();
    for (batch, chunk) in label_support::decision_chunks(&pending, &evidence)
        .into_iter()
        .enumerate()
    {
        let mut ev = json!({});
        for item in &chunk {
            let id = string(&item["endpoint"]);
            ev[id] = evidence[id].clone();
        }
        let request = json!({"model":"gpt-6-luna","input":python_json(&ev),"questions":chunk.iter().map(|i|&i["question"]).collect::<Vec<_>>()});
        let begin = Instant::now();
        let mut payload = Value::Null;
        for attempt in 0..3 {
            let (status, response) = client.decisions(&request).await?;
            let audit = json!({"request":request,"response":response,"status":status,"latency_s":begin.elapsed().as_secs_f64(),"attempt":attempt});
            crate::ingest::atomic(
                &dir.join(format!(
                    "batch-{batch:04}-{}-{}.json",
                    crate::ingest::stamp(),
                    &digest(&request)[..16]
                )),
                &serde_json::to_string_pretty(&audit)?,
            )?;
            if matches!(status, 429 | 502 | 503 | 504) && attempt < 2 {
                tokio::time::sleep(std::time::Duration::from_millis(250 * (attempt + 1))).await;
                continue;
            }
            if !(200..300).contains(&status) {
                bail!("Decisions HTTP {status}")
            }
            validate_answers(&request, &response)?;
            payload = response;
            break;
        }
        for item in &chunk {
            let id = string(&item["endpoint"]);
            let a = array(&payload["answers"])
                .iter()
                .find(|a| a["name"] == item["question"]["name"])
                .unwrap();
            let (prob, value) = if a["type"] == "predicate" {
                let p = a["probability"].as_f64().unwrap();
                (p, json!(p > 0.5))
            } else {
                (
                    array(&a["probabilities"])
                        .iter()
                        .find(|p| p["value"] == a["choice"])
                        .unwrap()["probability"]
                        .as_f64()
                        .unwrap(),
                    a["choice"].clone(),
                )
            };
            let label = json!({"question":item["question"],"endpoint":id,"target":item["target"],"evidence_hash":hashes[id],"answer":value,"probability":prob,"raw_answer":a});
            labels.push(label.clone());
            by_endpoint.entry(id.into()).or_default().push(label);
        }
        for (id, answers) in &by_endpoint {
            if answers.len() == counts[id] {
                let e = endpoints.iter_mut().find(|e| e["id"] == *id).unwrap();
                label_support::apply_labels(e, answers);
                crate::ingest::atomic(&caches[id], &json!({"answers":answers}).to_string())?;
            }
        }
        let usage = &payload["usage"];
        let n = |v: &Value| v.as_f64().unwrap_or(0.);
        let cached = n(&usage["input_tokens_details"]["cached_tokens"]);
        let written = n(&usage["input_tokens_details"]["cache_write_tokens"]);
        let cost = ((n(&usage["input_tokens"]) - cached - written) * 0.1
            + cached * 0.01
            + written * 0.125)
            / 1e6;
        batches.push(json!({"batch":batch,"latency_s":begin.elapsed().as_secs_f64(),"questions":chunk.len(),"usage":usage,"estimated_usd":cost}));
    }
    Ok(json!({"answers":labels,"batches":batches}))
}
