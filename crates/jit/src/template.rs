use crate::{schema, sorted_json, ssr, string};
use regex::Regex;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use url::Url;

fn dynamic(s: &str) -> bool {
    static RE: std::sync::LazyLock<Regex> = std::sync::LazyLock::new(|| {
        crate::regex(
            r"^(?:\d+|[0-9a-fA-F]{8,}|[0-9a-fA-F]{8}(?:-[0-9a-fA-F]{4}){3}-[0-9a-fA-F]{12})$",
        )
        .unwrap()
    });
    RE.is_match(s)
}
pub fn value_type(v: &Value) -> &'static str {
    match v {
        Value::Null => "object",
        Value::Bool(_) => "bool",
        Value::Number(n) => {
            if n.is_i64() || n.is_u64() {
                "int"
            } else {
                "float"
            }
        }
        Value::Array(_) => "list",
        Value::Object(_) => "dict",
        Value::String(s) => {
            if crate::regex(r"^-?(?:0|[1-9]\d*)$").unwrap().is_match(s) {
                "int"
            } else if crate::regex(r"^-?\d+\.\d+$").unwrap().is_match(s) {
                "float"
            } else if matches!(s.as_str(), "true" | "false") {
                "bool"
            } else {
                "str"
            }
        }
    }
}
pub fn gql(request: &Value) -> Value {
    let graph = webjit_program::sdk_fetch::url_graphql(string(&request["url"]));
    if !graph.is_null() {
        return graph;
    }
    serde_json::from_str::<Value>(string(&request["post_data"]))
        .ok()
        .filter(|v| {
            v.is_object()
                && (v.get("query").is_some()
                    || v.get("operationName").is_some()
                    || v.get("extensions").is_some())
        })
        .unwrap_or(Value::Null)
}
pub fn gql_safe(body: &Value) -> bool {
    webjit_program::sdk_fetch::query_safe(body)
}
pub fn is_ssr(r: &Value) -> bool {
    matches!(
        string(&r["request"]["resource_type"]),
        "Document" | "XHR" | "Fetch"
    ) && string(&r["response"]["mime"]).contains("html")
}
pub fn response_value(r: &Value) -> Value {
    let resp = &r["response"];
    if resp["compiler_decoded_format"] == "webjit-response-v1" {
        return resp["compiler_decoded"].clone();
    }
    if is_ssr(r) && resp["body_lifted_format"] == "webjit-main-v1" {
        return resp["body_lifted"].clone();
    }
    if resp["body"].is_null() || resp["body_truncated"] == true {
        return Value::Null;
    }
    if is_ssr(r) {
        ssr::lift_html(string(&resp["body"]), string(&r["request"]["url"])).unwrap_or(Value::Null)
    } else {
        serde_json::from_str(string(&resp["body"])).unwrap_or(Value::Null)
    }
}
pub fn successful(r: &Value) -> bool {
    (200..300).contains(&r["response"]["status"].as_u64().unwrap_or(0))
        && !response_value(r).is_null()
}
pub fn query(u: &Url) -> BTreeMap<String, Vec<String>> {
    let mut q = BTreeMap::new();
    for (k, v) in u.query_pairs() {
        q.entry(k.into_owned())
            .or_insert_with(Vec::new)
            .push(v.into_owned());
    }
    q
}
fn url(r: &Value) -> Option<Url> {
    Url::parse(string(&r["request"]["url"]))
        .ok()
        .filter(|u| matches!(u.scheme(), "http" | "https"))
}
fn parts(r: &Value) -> Vec<String> {
    url(r)
        .unwrap()
        .path()
        .split('/')
        .map(str::to_owned)
        .collect()
}
pub fn templates(records: &[Value]) -> Vec<Value> {
    let decoded: Vec<_> = records
        .iter()
        .map(|record| {
            let mut record = record.clone();
            if record["response"].is_object()
                && record["response"]["compiler_decoded_format"] != "webjit-response-v1"
            {
                let value = response_value(&record);
                record["response"]["compiler_decoded"] = value;
                record["response"]["compiler_decoded_format"] = json!("webjit-response-v1");
            }
            record
        })
        .collect();
    let records = decoded.as_slice();
    let origins: BTreeSet<_> = records
        .iter()
        .filter_map(url)
        .map(|u| u.origin().ascii_serialization())
        .collect();
    let mut buckets: Vec<(Value, Vec<Value>)> = vec![];
    let mut bucket_index = std::collections::HashMap::new();
    for r in records {
        let Some(u) = url(r) else { continue };
        let g = gql(&r["request"]);
        let key = json!([
            u.scheme(),
            u.authority(),
            r["request"]["method"],
            parts(r).len(),
            query(&u).keys().collect::<Vec<_>>(),
            g["operationName"],
            !g.is_null(),
            is_ssr(r)
        ]);
        let slot = *bucket_index.entry(sorted_json(&key)).or_insert_with(|| {
            buckets.push((key, vec![]));
            buckets.len() - 1
        });
        buckets[slot].1.push(r.clone());
    }
    let mut groups = vec![];
    for (_, bucket) in buckets {
        let mut routes: Vec<(Vec<BTreeSet<String>>, Vec<Value>)> = vec![];
        for r in bucket {
            let shape: Vec<_> = parts(&r)
                .into_iter()
                .map(|s| if dynamic(&s) { "{}".into() } else { s })
                .collect();
            let mut matched = false;
            for (cols, rs) in &mut routes {
                let positions: Vec<BTreeSet<String>> = cols
                    .iter()
                    .zip(&shape)
                    .map(|(c, s)| c.iter().cloned().chain([s.clone()]).collect())
                    .collect();
                let varying = positions
                    .iter()
                    .filter(|c| c.iter().filter(|s| s.as_str() != "{}").count() > 1)
                    .count();
                let anchored = positions
                    .iter()
                    .any(|c| c.len() == 1 && !matches!(c.first().unwrap().as_str(), "" | "{}"));
                if varying <= 1 && (anchored || positions.iter().all(|c| c.len() == 1)) {
                    *cols = positions;
                    rs.push(r.clone());
                    matched = true;
                    break;
                }
            }
            if !matched {
                routes.push((
                    shape.into_iter().map(|s| BTreeSet::from([s])).collect(),
                    vec![r],
                ));
            }
        }
        groups.extend(routes.into_iter().map(|(_, r)| r));
    }
    let mut out = vec![];
    for mut bucket in groups {
        bucket.sort_by_key(|r| !successful(r));
        let first = &bucket[0];
        let req = &first["request"];
        let u = url(first).unwrap();
        let paths: Vec<_> = bucket.iter().map(parts).collect();
        let mut params = vec![];
        let mut segments = vec![];
        for (i, part) in paths[0].iter().enumerate() {
            let vals: BTreeSet<_> = paths.iter().map(|p| p[i].as_str()).collect();
            if !part.is_empty() && (dynamic(part) || vals.len() > 1) {
                let name = format!("path_{i}");
                segments.push(format!("{{{name}}}"));
                let kinds: BTreeSet<_> = vals.iter().map(|v| value_type(&json!(v))).collect();
                params.push(json!({"name":name,"location":"path","type":if kinds.len()==1{value_type(&json!(part))}else{"str"},"example":part,"required":true,"semantics":"other"}));
            } else {
                segments.push(part.clone());
            }
        }
        let q = query(&u);
        let graph = gql(req);
        for (k, vs) in &q {
            if !graph.is_null()
                && matches!(
                    k.as_str(),
                    "query" | "operationName" | "variables" | "extensions"
                )
            {
                continue;
            }
            let observations: Vec<_> = bucket
                .iter()
                .map(|r| query(&url(r).unwrap())[k].clone())
                .collect();
            let kinds: BTreeSet<_> = observations
                .iter()
                .flatten()
                .map(|v| value_type(&json!(v)))
                .collect();
            let typ = if observations.iter().any(|g| g.len() > 1) {
                "list"
            } else if kinds.len() == 1 {
                *kinds.first().unwrap()
            } else {
                "str"
            };
            params.push(json!({"name":k,"location":"query","type":typ,"example":if typ=="list"{json!(vs)}else{json!(vs[0])},"required":true,"semantics":"other"}));
        }
        if let Some(vars) = graph["variables"].as_object() {
            for (k, v) in vars {
                params.push(json!({"name":k,"location":"body","type":if v.is_string(){"str"}else{value_type(v)},"example":v,"required":true,"semantics":"other"}));
            }
        }
        let mut template = segments.join("/");
        if !q.is_empty() {
            template.push('?');
            template.push_str(
                &q.keys()
                    .map(|k| format!("{k}={{{k}}}"))
                    .collect::<Vec<_>>()
                    .join("&"),
            );
        }
        let origin = u.origin().ascii_serialization();
        let op = if graph.is_null() {
            ""
        } else {
            graph["operationName"].as_str().unwrap_or("None")
        };
        let identity = format!(
            "{} {origin}{template} {op}{}",
            string(&req["method"]),
            if is_ssr(first) { " html-lift" } else { "" }
        );
        let id = format!("e_{:x}", Sha256::digest(identity.as_bytes()))[..14].to_owned();
        let samples: Vec<_> = bucket
            .iter()
            .filter(|r| successful(r))
            .map(response_value)
            .collect();
        let mut actions = vec![];
        let mut seen_actions = BTreeSet::new();
        for r in &bucket {
            let a = sorted_json(&r["action"]);
            if seen_actions.insert(a.clone()) {
                actions.push(a);
            }
        }
        out.push(json!({"id":id,"origin":origin,"page_origin":first["origin"],"observed_origins":origins,"response_format":if is_ssr(first){"html-lift"}else{"json"},"template":template,"method":req["method"],"params":params,"response_schema":schema::build(&samples),"semantics":"other","data":false,"safe":false,"triggered_by":actions,"examples":bucket.iter().take(2).map(|r|r["request"].clone()).collect::<Vec<_>>(),"response_samples":samples.iter().take(2).collect::<Vec<_>>(),"graphql":graph,"body":req["post_data"],"observations":bucket.len(),"pagination_observations":bucket.iter().filter(|r|successful(r)).map(|r|json!({"request":r["request"],"response":response_value(r)})).collect::<Vec<_>>()}));
    }
    // Only program-issued samples carry task metadata; passive atlas output stays stable.
    for e in &mut out {
        if let Some(r) = records
            .iter()
            .rev()
            .find(|r| r["program_fetch"] == true && crate::ingest::matches(e, r))
        {
            e["task"] = r["task"].clone();
            e["program_fetch"] = json!(true);
        }
    }
    out.sort_by(|a, b| string(&a["id"]).cmp(string(&b["id"])));
    out
}
pub fn fields(s: &Value) -> Vec<(Vec<String>, Value)> {
    fn visit(s: &Value, p: Vec<String>, out: &mut Vec<(Vec<String>, Value)>) {
        if let Some(props) = s["properties"].as_object() {
            for (k, v) in props {
                let mut path = p.clone();
                path.push(k.clone());
                out.push((path.clone(), v.clone()));
                visit(v, path, out);
            }
        }
        if s.get("items").is_some() {
            let mut p = p;
            p.push("*".into());
            visit(&s["items"], p, out);
        }
    }
    let mut out = vec![];
    visit(s, vec![], &mut out);
    out
}
