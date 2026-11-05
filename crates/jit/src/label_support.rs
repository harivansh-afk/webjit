use crate::{array, python_json, string};
use serde_json::{json, Value};
pub fn apply_labels(e: &mut Value, answers: &[Value]) {
    if answers.iter().any(|a| a["target"]["kind"] == "field") {
        e["field_labels"] = json!([]);
    }
    for a in answers {
        let kind = string(&a["target"]["kind"]);
        let key = &a["target"]["key"];
        match kind {
            "field" => {
                if !e["field_labels"].is_array() {
                    e["field_labels"] = json!([])
                }
                e["field_labels"].as_array_mut().unwrap().push(
                    json!({"path":key,"semantics":a["answer"],"probability":a["probability"]}),
                );
            }
            "param" => {
                if let Some(p) = e["params"]
                    .as_array_mut()
                    .and_then(|ps| ps.get_mut(key.as_u64().unwrap_or(u64::MAX) as usize))
                {
                    p["semantics"] = a["answer"].clone();
                    p["probability"] = a["probability"].clone();
                }
            }
            _ => {
                e[kind] = a["answer"].clone();
                e[format!("{kind}_probability")] = a["probability"].clone();
            }
        }
    }
}
pub fn bounded_evidence(e: &Value) -> Value {
    let mut v = e.clone();
    let schema = python_json(&v["schema"]);
    if schema.chars().count() > 24000 {
        v["schema"] = json!({"json_prefix":schema.chars().take(24000).collect::<String>(),"truncated":true,"total_characters":schema.chars().count()});
    }
    for k in ["template", "response_sample"] {
        let s = string(&v[k]);
        if s.chars().count() > 6000 {
            v[k] = json!(s.chars().take(6000).collect::<String>());
            v[format!("{k}_truncated")] = json!(true);
        }
    }
    v["examples"] = json!(array(&v["examples"])
        .iter()
        .take(2)
        .map(|q| {
            let mut q = q.clone();
            let s = string(&q["url"]).to_owned();
            q["url"] = json!(s.chars().take(6000).collect::<String>());
            q["url_truncated"] = json!(s.chars().count() > 6000);
            q
        })
        .collect::<Vec<_>>());
    v
}
pub fn decision_chunks(pending: &[Value], evidence: &Value) -> Vec<Vec<Value>> {
    let mut chunks = vec![];
    let mut chunk = vec![];
    let mut used = std::collections::HashSet::new();
    let mut size = 2;
    let lengths = evidence
        .as_object()
        .unwrap()
        .iter()
        .map(|(id, ev)| (id.clone(), python_json(ev).chars().count() + id.len() + 6))
        .collect::<std::collections::HashMap<_, _>>();
    for item in pending {
        let eid = string(&item["endpoint"]);
        let evsize = lengths[eid];
        let qsize = python_json(&item["question"]).chars().count() + 2;
        let mut added = qsize + if used.contains(eid) { 0 } else { evsize };
        if !chunk.is_empty() && (chunk.len() == 400 || size + added > 100000) {
            chunks.push(std::mem::take(&mut chunk));
            used.clear();
            size = 2;
            added = qsize + evsize;
        }
        chunk.push(item.clone());
        used.insert(eid.to_owned());
        size += added;
    }
    if !chunk.is_empty() {
        chunks.push(chunk)
    }
    chunks
}
