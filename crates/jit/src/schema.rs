//! Small subset of JSON Schema inferred by Genson: objects, arrays and type unions.
use crate::array;
use serde_json::{json, Value};
use std::collections::BTreeSet;
pub fn infer(v: &Value) -> Value {
    match v {
        Value::Null => json!({"type":"null"}),
        Value::Bool(_) => json!({"type":"boolean"}),
        Value::String(_) => json!({"type":"string"}),
        Value::Number(n) => json!({"type":if n.is_i64()||n.is_u64(){"integer"}else{"number"}}),
        Value::Array(a) => {
            let mut s = json!({"type":"array"});
            if !a.is_empty() {
                s["items"] = a.iter().map(infer).fold(json!({}), |a, b| merge(&a, &b));
            }
            s
        }
        Value::Object(o) => {
            let mut s = json!({"type":"object"});
            if !o.is_empty() {
                s["properties"] =
                    Value::Object(o.iter().map(|(k, v)| (k.clone(), infer(v))).collect());
                let mut keys = o.keys().collect::<Vec<_>>();
                keys.sort();
                s["required"] = json!(keys);
            }
            s
        }
    }
}
fn alternatives(s: &Value) -> Vec<Value> {
    if let Some(a) = s["anyOf"].as_array() {
        return a.iter().flat_map(alternatives).collect();
    }
    if let Some(ts) = s["type"].as_array() {
        return ts.iter().map(|t| json!({"type":t})).collect();
    }
    if s.get("type").is_some() {
        vec![s.clone()]
    } else {
        vec![]
    }
}
pub fn merge(a: &Value, b: &Value) -> Value {
    let mut types: Vec<Value> = vec![];
    for s in alternatives(a).into_iter().chain(alternatives(b)) {
        let typ = s["type"].clone();
        if let Some(old) = types.iter_mut().find(|t| t["type"] == typ) {
            if typ == "object" {
                let oldprops = old["properties"].as_object().cloned().unwrap_or_default();
                let newprops = s["properties"].as_object().cloned().unwrap_or_default();
                let mut props = oldprops;
                for (k, v) in newprops {
                    let m = props.get(&k).map(|p| merge(p, &v)).unwrap_or(v);
                    props.insert(k, m);
                }
                let required: Vec<_> = array(&old["required"])
                    .iter()
                    .filter(|v| array(&s["required"]).contains(v))
                    .cloned()
                    .collect();
                *old = json!({"type":"object"});
                if !props.is_empty() {
                    old["properties"] = Value::Object(props);
                }
                if !required.is_empty() {
                    old["required"] = json!(required);
                }
            } else if typ == "array" {
                let items = merge(&old["items"], &s["items"]);
                if items != json!({}) {
                    old["items"] = items;
                }
            }
        } else {
            types.push(s);
        }
    }
    if types.iter().any(|s| s["type"] == "number") {
        types.retain(|s| s["type"] != "integer");
    }
    if types.len() == 1 {
        return types.remove(0);
    }
    let mut simple = BTreeSet::new();
    let mut complex = vec![];
    for s in types {
        if s.as_object().is_some_and(|o| o.len() == 1) {
            simple.insert(s["type"].as_str().unwrap().to_owned());
        } else {
            complex.push(s);
        }
    }
    if !simple.is_empty() {
        complex.insert(
            0,
            if simple.len() == 1 {
                json!({"type":simple.first().unwrap()})
            } else {
                json!({"type":simple})
            },
        );
    }
    match complex.len() {
        0 => json!({}),
        1 => complex.remove(0),
        _ => json!({"anyOf":complex}),
    }
}
pub fn build(samples: &[Value]) -> Value {
    let inferred = samples
        .iter()
        .map(infer)
        .fold(json!({}), |a, b| merge(&a, &b));
    let mut s = json!({"$schema":"http://json-schema.org/schema#"});
    s.as_object_mut()
        .unwrap()
        .extend(inferred.as_object().unwrap().clone());
    s
}
