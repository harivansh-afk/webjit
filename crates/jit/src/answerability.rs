use crate::{array, ingest, pagination, string};
use serde_json::{json, Value};
use std::collections::HashSet;
use url::Url;
pub fn noun_choices(goal: &str) -> Vec<String> {
    let text = crate::regex(r"https?://\S+").unwrap().replace_all(goal, "");
    let stop="go to and the a an of from for report find current on its in with what is are please search first".split_whitespace().collect::<HashSet<_>>();
    let tokens = crate::regex(r"[A-Za-z0-9][A-Za-z0-9'-]*")
        .unwrap()
        .find_iter(&text)
        .map(|m| m.as_str())
        .collect::<Vec<_>>();
    let mut out = vec![];
    for n in 1..=3 {
        for part in tokens.windows(n) {
            if part
                .iter()
                .all(|s| !stop.contains(s.to_lowercase().as_str()))
            {
                let s = part.join(" ");
                if !out.contains(&s) {
                    out.push(s)
                }
            }
        }
    }
    out.truncate(100);
    if out.is_empty() {
        out.push("content".into())
    }
    out
}
pub fn example_args(e: &Value) -> Option<Vec<Value>> {
    array(&e["params"])
        .iter()
        .map(|p| pagination::cast(&p["example"], string(&p["type"])))
        .collect()
}
pub fn recorded_args(e: &Value, records: &[Value]) -> Option<Vec<Value>> {
    let pattern = ingest::route_pattern(string(&e["template"]));
    let mut matches = vec![];
    for r in records {
        let q = &r["request"];
        let Ok(u) = Url::parse(string(&q["url"])) else {
            continue;
        };
        if e["origin"] != u.origin().ascii_serialization()
            || q["method"] != e["method"]
            || !(200..300).contains(&r["response"]["status"].as_u64().unwrap_or(0))
            || (r["response"]["body_truncated"] == true && r["response"]["body_lifted"].is_null())
        {
            continue;
        }
        let Some(caps) = pattern.captures(u.path()) else {
            continue;
        };
        let query = crate::template::query(&u);
        if query.keys().map(String::as_str).collect::<HashSet<_>>()
            != array(&e["params"])
                .iter()
                .filter(|p| p["location"] == "query")
                .map(|p| string(&p["name"]))
                .collect()
        {
            continue;
        }
        let body = crate::template::gql(q);
        if !e["graphql"].is_null() {
            let mut a = body.clone();
            let mut b = e["graphql"].clone();
            for v in [&mut a, &mut b] {
                if let Some(o) = v.as_object_mut() {
                    o.shift_remove("variables");
                }
            }
            if a != b {
                continue;
            }
        } else if q["post_data"] != e["body"] {
            continue;
        }
        let mut i = 1;
        let args: Option<Vec<_>> = array(&e["params"])
            .iter()
            .map(|p| {
                let v = match string(&p["location"]) {
                    "path" => {
                        let s = caps.get(i)?.as_str();
                        i += 1;
                        json!(percent_encoding::percent_decode_str(s).decode_utf8_lossy())
                    }
                    "query" => {
                        let vs = query.get(string(&p["name"]))?;
                        if p["type"] == "list" {
                            json!(vs)
                        } else {
                            json!(vs.first()?)
                        }
                    }
                    _ => body["variables"][string(&p["name"])].clone(),
                };
                pagination::cast(&v, string(&p["type"]))
            })
            .collect();
        if let Some(args) = args {
            matches.push((
                match string(&r["action"]["kind"]) {
                    "search" => 0,
                    "click" => 1,
                    "navigate" => 2,
                    _ => 3,
                },
                args,
            ));
        }
    }
    matches.sort_by_key(|(rank, _)| *rank);
    matches
        .into_iter()
        .next()
        .map(|(_, a)| a)
        .or_else(|| example_args(e))
}
pub fn candidates(endpoints: &[Value], records: &[Value], term: Option<&str>) -> Vec<Value> {
    let mut out = vec![];
    let mut seen = HashSet::new();
    for e in endpoints.iter().filter(|e| e["generated"] == true) {
        let Some(args) = recorded_args(e, records) else {
            continue;
        };
        let mut variants = vec![(args.clone(), "observed")];
        for r in records {
            if let Some(a) = recorded_args(e, std::slice::from_ref(r)) {
                variants.push((a, "observed"));
            }
        }
        if let Some(term) = term.filter(|_| matches!(string(&e["semantics"]), "search" | "suggest"))
        {
            let mut a = args;
            for (i, p) in array(&e["params"]).iter().enumerate() {
                if (p["semantics"] == "query"
                    || matches!(
                        string(&p["name"]),
                        "q" | "query" | "searchTerm" | "searchQuery"
                    ))
                    && p["python_name"] == "q"
                    && p["type"] == "str"
                {
                    a[i] = json!(term)
                }
            }
            variants.push((a, "goal term"));
        }
        for (a, source) in variants {
            if seen.insert(crate::sorted_json(&json!([e["function"], a]))) {
                out.push(
                    json!({"endpoint":e["id"],"function":e["function"],"args":a,"source":source}),
                );
            }
        }
    }
    out
}
pub fn linked_sequences(results: &[Value], endpoints: &[Value]) -> Vec<Value> {
    fn links(v: &Value, out: &mut HashSet<String>) {
        if let Some(o) = v.as_object() {
            for (k, v) in o {
                if matches!(k.as_str(), "href" | "url") && v.is_string() {
                    out.insert(string(v).into());
                } else {
                    links(v, out)
                }
            }
        } else {
            for v in array(v) {
                links(v, out)
            }
        }
    }
    let mut out = vec![];
    for l in results {
        let Some(le) = endpoints.iter().find(|e| e["id"] == l["endpoint"]) else {
            continue;
        };
        if l["replayed"] != true || !matches!(string(&le["semantics"]), "search" | "list" | "other")
        {
            continue;
        }
        let mut urls = HashSet::new();
        links(&l["rows"], &mut urls);
        for d in results {
            let Some(de) = endpoints.iter().find(|e| e["id"] == d["endpoint"]) else {
                continue;
            };
            if d["replayed"] != true || de["semantics"] != "detail" {
                continue;
            }
            let mut path = string(&de["template"])
                .split('?')
                .next()
                .unwrap_or("")
                .to_owned();
            for (p, v) in array(&de["params"]).iter().zip(array(&d["args"])) {
                if p["location"] == "path" {
                    path = path.replace(
                        &format!("{{{}}}", string(&p["name"])),
                        &crate::links::quote(v),
                    );
                }
            }
            if !urls.contains(&format!("{}{path}", string(&de["origin"]))) {
                continue;
            }
            out.push(json!({"endpoint":l["endpoint"],"function":format!("{} -> {}",string(&l["function"]),string(&d["function"])),"args":[l["args"],d["args"]],"calls":[{"function":l["function"],"args":l["args"]},{"function":d["function"],"args":d["args"]}],"source":"linked listing/detail","rows":[l["rows"],d["rows"]],"replayed":true}));
        }
    }
    out
}
