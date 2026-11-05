use crate::{answerability, array, label, string, template};
use serde_json::{json, Value};
use std::collections::HashSet;
use url::Url;
pub fn goal_values(goal: &str) -> Vec<String> {
    let text = crate::regex(r"https?://\S+").unwrap().replace_all(goal, "");
    let mut out = vec![];
    let mut add = |v: String| {
        if !out.contains(&v) {
            out.push(v)
        }
    };
    for cap in crate::regex(r#"["“]([^"”]+)["”]|\b(\d{4}-\d{2}-\d{2})\b|\b(\d+(?:\.\d+)?)\b"#)
        .unwrap()
        .captures_iter(&text)
    {
        add(cap.iter().skip(1).flatten().next().unwrap().as_str().into());
    }
    for m in crate::regex(r"-?\d[\d,]*(?:\.\d+)?")
        .unwrap()
        .find_iter(&text)
    {
        if m.start() == 0
            || !text[..m.start()]
                .chars()
                .last()
                .is_some_and(|c| c.is_alphanumeric() || c == '_')
        {
            add(m.as_str().replace(',', ""));
        }
    }
    for c in crate::regex(r"'([^'\n]+)'").unwrap().captures_iter(&text) {
        add(c[1].into());
    }
    for pattern in [
        r"(?i)\b(?:January|February|March|April|May|June|July|August|September|October|November|December)\s+\d{1,2}(?:,?\s+\d{4})?\b",
        r"\b[A-Z][\w-]*(?:\s+[A-Z][\w-]*)*",
    ] {
        for m in crate::regex(pattern).unwrap().find_iter(&text) {
            add(m.as_str().into());
        }
    }
    for v in answerability::noun_choices(&text) {
        add(v)
    }
    out.truncate(100);
    out
}
pub fn encoded_dates(goal: &str, p: &Value) -> Vec<String> {
    if !crate::regex("(?i)date|time|since|until|start|end|from|to")
        .unwrap()
        .is_match(string(&p["name"]))
    {
        return vec![];
    }
    let example = p["example"]
        .as_str()
        .map(str::to_owned)
        .unwrap_or_else(|| p["example"].to_string());
    let mut out = vec![];
    for v in goal_values(goal) {
        for fmt in ["%Y-%m-%d", "%B %d, %Y", "%B %d %Y"] {
            if let Ok(date) = chrono::NaiveDate::parse_from_str(&v, fmt) {
                let value = if crate::regex(r"^\d{4}-\d{2}-\d{2}$")
                    .unwrap()
                    .is_match(&example)
                {
                    Some(date.format("%Y-%m-%d").to_string())
                } else if example.len() == 8
                    && (example.starts_with("19") || example.starts_with("20"))
                    && example.chars().all(|c| c.is_ascii_digit())
                {
                    Some(date.format("%Y%m%d").to_string())
                } else if [10, 13].contains(&example.len())
                    && example.chars().all(|c| c.is_ascii_digit())
                {
                    Some(
                        (date.and_hms_opt(0, 0, 0).unwrap().and_utc().timestamp()
                            * if example.len() == 13 { 1000 } else { 1 })
                        .to_string(),
                    )
                } else {
                    None
                };
                if let Some(v) = value {
                    if !out.contains(&v) {
                        out.push(v)
                    }
                }
                break;
            }
        }
    }
    out
}
pub fn coerce(v: &Value, typ: &str) -> Option<Value> {
    match typ {
        "str" => Some(json!(v
            .as_str()
            .map(str::to_owned)
            .unwrap_or_else(|| crate::naming::repr(v)))),
        "int" | "float" => crate::pagination::cast(v, typ),
        "bool" => {
            let s = v
                .as_str()
                .map(str::to_lowercase)
                .unwrap_or_else(|| v.to_string());
            match s.as_str() {
                "true" => Some(json!(true)),
                "false" => Some(json!(false)),
                _ => None,
            }
        }
        _ => None,
    }
}
pub fn argument_questions(endpoints: &[Value], goal: &str) -> (Vec<Value>, Value) {
    let values = goal_values(goal);
    let mut qs = vec![];
    let mut bindings = json!({});
    for e in endpoints.iter().filter(|e| e["generated"] == true) {
        for (i, p) in array(&e["params"]).iter().enumerate() {
            if matches!(string(&p["semantics"]), "token" | "page" | "size") {
                continue;
            }
            let mut observed = vec![p["example"].clone()];
            for req in array(&e["examples"]) {
                if let Ok(u) = Url::parse(string(&req["url"])) {
                    observed.extend(
                        template::query(&u)
                            .get(string(&p["name"]))
                            .into_iter()
                            .flatten()
                            .filter(|s| !s.is_empty())
                            .map(|s| json!(s)),
                    );
                }
            }
            let mut pv = encoded_dates(goal, p);
            pv.extend(values.clone());
            if p["semantics"] == "sort" {
                pv=crate::regex(r"(?i)\b(?:most helpful|most recent|lowest price|highest price|highest rated|best selling|newest|oldest|latest|relevance|popular)\b").unwrap().find_iter(goal).map(|m|m.as_str().to_owned()).collect();
            }
            let example = string(&p["example"]);
            if matches!(string(&p["semantics"]), "sort" | "filter") && p["type"] == "str" {
                for (pat, sep, upper) in [
                    (r"^[A-Z]+(?:_[A-Z]+)*$", "_", true),
                    (r"^[a-z]+(?:-[a-z]+)+$", "-", false),
                    (r"^[a-z]+(?:_[a-z]+)+$", "_", false),
                ] {
                    if crate::regex(pat).unwrap().is_match(example) {
                        pv = pv
                            .into_iter()
                            .map(|v| {
                                let v = crate::regex(r"[^A-Za-z0-9]+")
                                    .unwrap()
                                    .replace_all(&v, sep)
                                    .trim_matches(sep.chars().next().unwrap())
                                    .to_owned();
                                if upper {
                                    v.to_uppercase()
                                } else {
                                    v.to_lowercase()
                                }
                            })
                            .collect();
                        break;
                    }
                }
            }
            observed.extend(pv.into_iter().map(|v| json!(v)));
            let mut options = json!({});
            for v in observed {
                if let Some(typed) = coerce(&v, string(&p["type"])) {
                    let key = crate::python_json(&typed);
                    options[key] = typed;
                }
            }
            if options.as_object().unwrap().is_empty() {
                continue;
            }
            let name = format!("{}_arg_{i}", string(&e["id"]));
            let choices = std::iter::once("KEEP".into())
                .chain(options.as_object().unwrap().keys().cloned())
                .collect::<Vec<_>>();
            qs.push(label::question(&name,&format!("Choose the exact goal value for this parameter, or KEEP when the goal does not specify it. Use observed wire codes when they mean the requested filter/sort (e.g. cat=apa means apartments). Do not replace opaque category IDs or enums with English phrases. Map every goal constraint to its labelled filter: price under X is an upper bound, between X and Y uses both bounds, condition must use its observed code, location must match the named place, and dates must preserve the observed encoding. Set sort separately from rating or condition.  Never use a different entity, place, number or date. Function: {}; parameter: {}; observed actions: {}",string(&e["function"]),crate::python_json(p),crate::python_json(&e["triggered_by"]).chars().take(1600).collect::<String>()),&choices));
            bindings[&name] = json!([e["id"], i, options]);
            if qs.len() == 400 {
                return (qs, bindings);
            }
        }
    }
    (qs, bindings)
}
pub fn argument_candidates(endpoints: &[Value], bindings: &Value, answers: &Value) -> Vec<Value> {
    let mut variants = serde_json::Map::new();
    if let Some(bs) = bindings.as_object() {
        for (name, b) in bs {
            let choice = string(&answers[name]["choice"]);
            let Some(v) = b[2].get(choice) else { continue };
            let id = string(&b[0]);
            let Some(e) = endpoints.iter().find(|e| e["id"] == id) else {
                continue;
            };
            if !variants.contains_key(id) {
                let Some(args) = answerability::example_args(e) else {
                    continue;
                };
                variants.insert(id.into(), json!(args));
            }
            variants[id][b[1].as_u64().unwrap() as usize] = v.clone();
        }
    }
    variants.into_iter().map(|(id,args)|json!({"endpoint":id,"function":endpoints.iter().find(|e|e["id"]==id).unwrap()["function"],"args":args,"source":"goal arguments"})).collect()
}
pub fn detail_candidates(
    listing: &Value,
    endpoints: &[Value],
    limit: usize,
    goal: &str,
) -> Vec<Value> {
    let words = |s: &str| {
        crate::regex(r"[a-z0-9]+")
            .unwrap()
            .find_iter(&s.to_lowercase())
            .map(|m| m.as_str().to_owned())
            .collect::<HashSet<_>>()
    };
    let clean = crate::regex(r"https?://\S+").unwrap().replace_all(goal, "");
    let mut terms = words(&clean);
    for s in "go to and the find show browse what is are of for with price rating hours rules cancellation detail".split_whitespace(){terms.remove(s);}
    fn walk(
        v: &Value,
        score: usize,
        terms: &HashSet<String>,
        out: &mut Vec<(usize, String, Value)>,
    ) {
        if let Some(o) = v.as_object() {
            let identity = o
                .iter()
                .filter(|(k, v)| {
                    (v.is_string() || v.is_i64())
                        && crate::regex("(?i)name|title|label|text|url|href")
                            .unwrap()
                            .is_match(k)
                })
                .map(|(_, v)| string(v))
                .collect::<Vec<_>>()
                .join(" ")
                .to_lowercase();
            let words = crate::regex(r"[a-z0-9]+")
                .unwrap()
                .find_iter(&identity)
                .map(|m| m.as_str())
                .collect::<HashSet<_>>();
            let score = score.max(terms.iter().filter(|s| words.contains(s.as_str())).count());
            for (k, v) in o {
                if (v.is_string() || v.is_i64())
                    && (matches!(k.as_str(), "href" | "url" | "id")
                        || k.ends_with("_id")
                        || k.ends_with("Id"))
                {
                    out.push((
                        score + usize::from(matches!(k.as_str(), "href" | "url")),
                        k.clone(),
                        v.clone(),
                    ));
                } else {
                    walk(v, score, terms, out)
                }
            }
        } else {
            for v in array(v) {
                walk(v, score, terms, out)
            }
        }
    }
    let mut values = vec![];
    walk(&listing["rows"], 0, &terms, &mut values);
    values.sort_by_key(|(score, _, _)| std::cmp::Reverse(*score));
    let mut out = vec![];
    let mut seen = HashSet::new();
    for (_, key, value) in values {
        for e in endpoints
            .iter()
            .filter(|e| e["generated"] == true && e["semantics"] == "detail")
        {
            let Some(mut args) = answerability::example_args(e) else {
                continue;
            };
            let mut matched = false;
            if matches!(key.as_str(), "href" | "url") {
                let Ok(base) = Url::parse(string(&e["origin"])) else {
                    continue;
                };
                let Ok(u) = base.join(string(&value)) else {
                    continue;
                };
                if !matches!(u.scheme(), "http" | "https") || u.authority() != base.authority() {
                    continue;
                }
                let pattern = crate::ingest::route_pattern(string(&e["template"]));
                let Some(caps) = pattern.captures(u.path()) else {
                    continue;
                };
                let path = string(&e["template"]).split('?').next().unwrap_or("");
                let names = crate::regex(r"\{([^}]+)\}")
                    .unwrap()
                    .captures_iter(path)
                    .map(|c| c[1].to_owned())
                    .collect::<Vec<_>>();
                let q = template::query(&u);
                let mut valid = true;
                for (i, p) in array(&e["params"]).iter().enumerate() {
                    let v = if p["location"] == "path" {
                        names
                            .iter()
                            .position(|n| p["name"] == *n)
                            .and_then(|j| caps.get(j + 1))
                            .map(|m| {
                                percent_encoding::percent_decode_str(m.as_str())
                                    .decode_utf8_lossy()
                                    .into_owned()
                            })
                    } else if p["location"] == "query" {
                        q.get(string(&p["name"]))
                            .filter(|vs| vs.len() == 1)
                            .map(|vs| vs[0].clone())
                    } else {
                        None
                    };
                    if let Some(v) = v {
                        if let Some(v) = coerce(&json!(v), string(&p["type"])) {
                            args[i] = v;
                            matched = true;
                        } else {
                            valid = false;
                            break;
                        }
                    }
                }
                matched = (matched || names.is_empty()) && valid;
            } else {
                let slots = array(&e["params"])
                    .iter()
                    .enumerate()
                    .filter(|(_, p)| {
                        p["semantics"] == "id"
                            && (key == "id" || p["name"] == key || p["python_name"] == key)
                    })
                    .collect::<Vec<_>>();
                if slots.len() == 1 {
                    let (i, p) = slots[0];
                    if let Some(v) = coerce(&value, string(&p["type"])) {
                        args[i] = v;
                        matched = true;
                    }
                }
            }
            if matched && seen.insert(crate::sorted_json(&json!([e["id"], args]))) {
                out.push(json!({"endpoint":e["id"],"function":e["function"],"args":args,"source":"live listing/detail"}));
                if out.len() >= limit {
                    return out;
                }
            }
        }
    }
    out
}
