use crate::{array, string, template};
use serde_json::{json, Value};
use url::Url;
pub fn at<'a>(mut v: &'a Value, path: &[String]) -> &'a Value {
    for k in path {
        v = &v[k];
    }
    v
}
pub fn leaves(v: &Value) -> Vec<(Vec<String>, Value)> {
    fn walk(v: &Value, p: Vec<String>, out: &mut Vec<(Vec<String>, Value)>) {
        if let Some(o) = v.as_object() {
            for (k, v) in o {
                let mut p = p.clone();
                p.push(k.clone());
                walk(v, p, out);
            }
        } else if !v.is_array() {
            out.push((p, v.clone()));
        }
    }
    let mut out = vec![];
    walk(v, vec![], &mut out);
    out
}
pub fn cast(v: &Value, typ: &str) -> Option<Value> {
    let s = v
        .as_str()
        .map(str::to_owned)
        .unwrap_or_else(|| v.to_string());
    match typ {
        "int" => s.parse::<i64>().ok().map(|n| json!(n)),
        "float" => s.parse::<f64>().ok().map(|n| json!(n)),
        "bool" => Some(json!(if v.is_string() {
            s == "true"
        } else {
            v == true
        })),
        _ => Some(v.clone()),
    }
}
pub fn request_values(e: &Value, request: &Value) -> Vec<Value> {
    let q = Url::parse(string(&request["url"]))
        .ok()
        .map(|u| template::query(&u))
        .unwrap_or_default();
    let body: Value = serde_json::from_str(string(&request["post_data"])).unwrap_or(Value::Null);
    array(&e["params"])
        .iter()
        .map(|p| {
            let v = match string(&p["location"]) {
                "body" => body["variables"][string(&p["name"])].clone(),
                "query" => q
                    .get(string(&p["name"]))
                    .and_then(|vs| vs.first())
                    .map(|s| json!(s))
                    .unwrap_or_else(|| p["example"].clone()),
                _ => p["example"].clone(),
            };
            cast(&v, string(&p["type"])).unwrap_or(v)
        })
        .collect()
}
pub fn infer(e: &Value, row_path: &[String]) -> Value {
    if e.get("pagination_observations").is_none() && e["pagination"]["observed"] == true {
        return e["pagination"].clone();
    }
    let pairs: Vec<_> = array(&e["pagination_observations"])
        .iter()
        .map(|o| (request_values(e, &o["request"]), &o["response"]))
        .collect();
    let params = array(&e["params"]);
    let mut candidates = vec![];
    for (i, p) in params.iter().enumerate() {
        candidates.push((i, vec![], string(&p["name"]).to_owned()));
        if p["type"] == "dict" {
            for (path, _) in leaves(&p["example"]) {
                if let Some(name) = path.last() {
                    candidates.push((i, path.clone(), name.clone()));
                }
            }
        }
    }
    for (i, path, name) in candidates {
        let name = name.to_lowercase().replace('_', "");
        if !["cursor", "after", "pagetoken", "continuation", "startkey"]
            .iter()
            .any(|s| name.contains(s))
        {
            continue;
        }
        for pair in pairs.windows(2) {
            let ((av, ar), (bv, _)) = (&pair[0], &pair[1]);
            let new = at(&bv[i], &path);
            if new.is_null() || new == at(&av[i], &path) {
                continue;
            }
            let mask = |vals: &Vec<Value>| {
                let mut vals = vals.clone();
                let mut v = &mut vals[i];
                for k in &path {
                    let child = v.get_mut(k)?;
                    v = child;
                }
                *v = Value::Null;
                Some(vals)
            };
            if mask(av).is_none() || mask(av) != mask(bv) {
                continue;
            }
            if let Some((p, _)) = leaves(ar).into_iter().find(|(p, v)| {
                v == new
                    && p.last().is_some_and(|k| {
                        ["cursor", "token", "next", "key"]
                            .iter()
                            .any(|s| k.to_lowercase().contains(s))
                    })
            }) {
                return json!({"mode":"cursor","param_index":i,"param_path":path,"response_path":p,"observed":true});
            }
        }
    }
    let sizes: Vec<_> = params
        .iter()
        .enumerate()
        .filter(|(_, p)| {
            p["type"] == "int"
                && (p["semantics"] == "size"
                    || ["size", "limit"]
                        .iter()
                        .any(|s| string(&p["name"]).to_lowercase().contains(s)))
        })
        .collect();
    if let Some((i, p)) = params.iter().enumerate().find(|(_, p)| {
        p["type"] == "int"
            && p["semantics"] == "page"
            && !["size", "limit"]
                .iter()
                .any(|s| string(&p["name"]).to_lowercase().contains(s))
    }) {
        return json!({"mode":if matches!(string(&p["name"]).to_lowercase().as_str(),"offset"|"start"|"from"){"offset"}else{"page"},"param_index":i,"size_index":sizes.first().map(|(i,_)|i),"observed":pairs.iter().map(|(v,_)|v[i].to_string()).collect::<std::collections::BTreeSet<_>>().len()>1});
    }
    for (i, _) in sizes {
        for pair in pairs.windows(2) {
            let ((av, ar), (bv, br)) = (&pair[0], &pair[1]);
            if bv[i].as_i64() <= av[i].as_i64()
                || av
                    .iter()
                    .zip(bv)
                    .enumerate()
                    .any(|(j, (a, b))| j != i && a != b)
            {
                continue;
            }
            let a = at(ar, row_path);
            let b = at(br, row_path);
            if let (Some(a), Some(b)) = (a.as_array(), b.as_array()) {
                if !a.is_empty() && b.len() > a.len() && b.starts_with(a) {
                    return json!({"mode":"growing_size","param_index":i,"increment":bv[i].as_i64().unwrap()-av[i].as_i64().unwrap(),"observed":true});
                }
            }
        }
    }
    Value::Null
}
