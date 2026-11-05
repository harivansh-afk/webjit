use crate::{array, naming, pagination, string, template, truth};
use serde_json::{json, Value};
use std::collections::HashSet;
pub fn identifier(raw: &str) -> String {
    let mut n: String = raw
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '_' {
                c
            } else {
                '_'
            }
        })
        .collect();
    if n.is_empty()||n.starts_with(|c:char|c.is_ascii_digit())||"False None True and as assert async await break class continue def del elif else except finally for from global if import in is lambda nonlocal not or pass raise return try while with yield".split_whitespace().any(|w|w==n){n=format!("p_{n}")}
    if n.starts_with("__") {
        n = format!("field{n}")
    }
    n
}
pub fn replay_reason(e: &Value) -> Option<&'static str> {
    let origins = e
        .get("observed_origins")
        .cloned()
        .unwrap_or_else(|| json!([e["page_origin"]]));
    if !array(&origins).contains(&e["origin"]) {
        return Some("unobserved origin");
    }
    if !truth(&e["data"]) {
        return Some("not labelled page content");
    }
    if matches!(
        string(&e["semantics"]),
        "telemetry" | "auth" | "config" | "write"
    ) {
        return Some("non-data or write semantics");
    }
    if !truth(&e["response_samples"]) {
        return Some("no successful complete response sample");
    }
    if truth(&e["graphql"]) {
        if array(&e["response_samples"])
            .iter()
            .all(|s| s.is_object() && truth(&s["errors"]))
        {
            return Some("no error-free GraphQL response sample");
        }
        if !template::gql_safe(&e["graphql"]) {
            return Some("GraphQL is not a proven query");
        }
    } else if !matches!(string(&e["method"]), "GET" | "HEAD")
        && (e["method"] != "POST"
            || !truth(&e["safe"])
            || e["safe_probability"].as_f64().unwrap_or(0.) <= 0.9)
    {
        return Some("unsafe method or insufficient safe probability");
    }
    None
}
pub fn row_shape(s: &Value) -> (Vec<String>, Value) {
    if let Some(p) = s["properties"]["data"]["properties"].as_object() {
        if p.len() == 1 {
            let (k, v) = p.iter().next().unwrap();
            if v["type"] == "object" {
                return (vec!["data".into(), k.clone()], v.clone());
            }
        }
    }
    fn visit(s: &Value, p: Vec<String>, best: &mut Option<(i64, Vec<String>, Value)>) {
        if s["type"] == "array" {
            let score = if s["items"]["type"] == "object" {
                100
            } else {
                0
            } + if p.last().is_some_and(|k| {
                matches!(
                    k.to_lowercase().as_str(),
                    "results" | "items" | "products" | "recipes" | "records" | "data" | "hits"
                )
            }) {
                50
            } else {
                0
            } - p.len() as i64;
            if best.as_ref().is_none_or(|(b, _, _)| score > *b) {
                *best = Some((
                    score,
                    p.clone(),
                    s.get("items").cloned().unwrap_or(json!({})),
                ));
            }
        }
        if let Some(props) = s["properties"].as_object() {
            for (k, v) in props {
                if k != "errors" {
                    let mut p = p.clone();
                    p.push(k.clone());
                    visit(v, p, best);
                }
            }
        }
    }
    let mut best = None;
    visit(s, vec![], &mut best);
    best.map(|(_, p, s)| (p, s))
        .unwrap_or_else(|| (vec![], s.clone()))
}
pub fn py_type(s: &Value) -> String {
    if let Some(ts) = s["type"].as_array() {
        return ts
            .iter()
            .map(|t| py_type(&json!({"type":t})))
            .collect::<Vec<_>>()
            .join(" | ");
    }
    match string(&s["type"]) {
        "object" => "dict",
        "array" => "list",
        "string" => "str",
        "integer" => "int",
        "number" => "float",
        "boolean" => "bool",
        "null" => "None",
        _ => "object",
    }
    .into()
}
pub fn row_fields(s: &Value, labels: &[Value], prefix: &[String]) -> Vec<Value> {
    if s["type"] != "object" {
        return vec![json!({"name":"value","path":[],"type":py_type(s)})];
    }
    fn walk(
        s: &Value,
        p: Vec<String>,
        prefix: &[String],
        labels: &[Value],
        out: &mut Vec<Value>,
        used: &mut HashSet<String>,
    ) {
        if let Some(props) = s["properties"].as_object() {
            for (k, v) in props {
                let mut path = p.clone();
                path.push(k.clone());
                if v["type"] == "object" {
                    walk(v, path, prefix, labels, out, used);
                    continue;
                }
                let full: Vec<_> = prefix.iter().chain(&path).cloned().collect();
                let sem = labels
                    .iter()
                    .find(|l| l["path"] == json!(full))
                    .map(|l| string(&l["semantics"]))
                    .unwrap_or("other");
                let base = identifier(&if sem != "other" && !sem.is_empty() {
                    sem.into()
                } else {
                    path.join("_")
                });
                let mut name = base.clone();
                let mut n = 2;
                while used.contains(&name) {
                    name = format!("{base}_{n}");
                    n += 1;
                }
                used.insert(name.clone());
                let mut typ = py_type(v);
                if !typ.contains("None") {
                    typ.push_str(" | None")
                }
                out.push(json!({"name":name,"path":path,"type":typ}));
            }
        }
    }
    let mut out = vec![];
    walk(s, vec![], prefix, labels, &mut out, &mut HashSet::new());
    if out.is_empty() {
        out.push(json!({"name":"value","path":[],"type":"object"}));
    }
    out
}
const SUPPORT: &str = include_str!("sdk_support.py");
pub fn generate(endpoints: &mut [Value]) -> String {
    let mut names: HashSet<String> = endpoints
        .iter()
        .filter_map(|e| e["function"].as_str().map(str::to_owned))
        .collect();
    let resources: Vec<_> = endpoints
        .iter()
        .filter(|e| {
            e["semantics"] == "detail"
                && replay_reason(e).is_none()
                && string(&e["template"])
                    .split('?')
                    .next()
                    .unwrap_or("")
                    .contains('{')
        })
        .map(naming::noun)
        .filter(|n| n != "content")
        .collect();
    let mut source=format!("# Generated by webjit-jit. Host provides fetch(url, method, body) and dataclass.\n{SUPPORT}\n");
    for e in endpoints {
        let reason = replay_reason(e);
        e["generated"] = json!(reason.is_none());
        e["not_generated_reason"] = json!(reason);
        if let Some(reason) = reason {
            source.push_str(&format!(
                "# {}: not generated: {reason}\n",
                string(&e["id"])
            ));
            continue;
        }
        let mut noun = naming::noun(e);
        let has_title = array(&e["field_labels"])
            .iter()
            .any(|f| f["semantics"] == "title");
        if matches!(string(&e["semantics"]), "search" | "suggest")
            && (noun == "content"
                || matches!(
                    string(&e["template"])
                        .split('?')
                        .next()
                        .unwrap_or("")
                        .trim_matches('/'),
                    "search" | "find"
                ))
        {
            if let Some(r) = resources.first() {
                noun = format!("{}s", r.strip_suffix('s').unwrap_or(r));
            } else if has_title {
                noun = "titles".into();
            }
        }
        if e["semantics"] == "suggest" && noun == "content" {
            noun = if has_title { "titles" } else { "suggestions" }.into()
        }
        e["noun"] = json!(noun);
        let sem = if e["semantics"] == "suggest" {
            "search"
        } else if truth(&e["semantics"]) {
            string(&e["semantics"])
        } else {
            "data"
        };
        let base = identifier(&format!("{sem}_{noun}"));
        let mut name = e["function"].as_str().unwrap_or(&base).to_owned();
        if !truth(&e["function"]) {
            let mut n = 2;
            while names.contains(&name) {
                name = format!("{base}_{n}");
                n += 1;
            }
        }
        names.insert(name.clone());
        let cls = format!(
            "{}Row",
            name.split('_')
                .map(|s| s
                    .chars()
                    .next()
                    .map(|c| c.to_uppercase().to_string() + &s[c.len_utf8()..].to_lowercase())
                    .unwrap_or_default())
                .collect::<String>()
        );
        let (path, schema) = if e["response_format"] == "html-lift" {
            (vec![], e["response_schema"].clone())
        } else {
            row_shape(&e["response_schema"])
        };
        let mut container = &e["response_schema"];
        for p in &path {
            container = &container["properties"][p];
        }
        let mut prefix = path.clone();
        if container["type"] == "array" {
            prefix.push("*".into());
        }
        let labels = if e["response_format"] == "html-lift" {
            vec![]
        } else {
            array(&e["field_labels"]).to_vec()
        };
        e["row_path"] = json!(path);
        e["row_fields"] = json!(row_fields(&schema, &labels, &prefix));
        e["function"] = json!(name);
        let suggest = e["semantics"] == "suggest";
        let mut used = HashSet::new();
        for p in e["params"].as_array_mut().unwrap() {
            let mut pname = p["python_name"]
                .as_str()
                .filter(|s| !s.is_empty())
                .map(str::to_owned)
                .unwrap_or_else(|| {
                    identifier(&if suggest
                        && p["location"] == "path"
                        && matches!(string(&p["semantics"]), "other" | "query")
                    {
                        "q".into()
                    } else {
                        naming::parameter(p, &noun)
                    })
                });
            while used.contains(&pname) {
                pname.push('_')
            }
            used.insert(pname.clone());
            p["python_name"] = json!(pname);
        }
        let args = array(&e["params"])
            .iter()
            .map(|p| format!("{}: {}", string(&p["python_name"]), string(&p["type"])))
            .collect::<Vec<_>>()
            .join(", ");
        let values = array(&e["params"])
            .iter()
            .map(|p| string(&p["python_name"]))
            .collect::<Vec<_>>()
            .join(", ");
        e["signature"] = json!(format!("{name}({args}) -> list[{cls}]"));
        source.push_str(&format!("\n@dataclass\nclass {cls}:\n"));
        for f in array(&e["row_fields"]) {
            source.push_str(&format!(
                "    {}: {} = None\n",
                string(&f["name"]),
                naming::repr(&f["type"])
            ));
        }
        e["pagination"] = pagination::infer(e, &path);
        let keys = [
            "origin",
            "template",
            "method",
            "params",
            "response_schema",
            "row_path",
            "row_fields",
            "body",
            "graphql",
            "pagination",
            "response_format",
            "observed_origins",
        ];
        let mut compact =
            Value::Object(keys.into_iter().map(|k| (k.into(), e[k].clone())).collect());
        if compact["observed_origins"].is_null() {
            compact["observed_origins"] = json!([e["page_origin"]]);
        }
        let id = string(&e["id"]).to_owned();
        source.push_str(&format!("\n_{id} = {}\n", naming::repr(&compact)));
        let doc = naming::documentation(e, &cls, pagination::at(&e["response_samples"][0], &path));
        e["docstring"] = json!(doc);
        source.push_str(&format!(
            "\ndef {}:\n    {}\n    return _invoke(_{id}, [{values}], {cls})\n",
            string(&e["signature"]),
            naming::repr(&e["docstring"])
        ));
        if truth(&e["pagination"]) {
            let mut control = "max_pages".to_owned();
            while used.contains(&control) {
                control.push('_');
            }
            let prefix = if args.is_empty() {
                "* , ".into()
            } else {
                format!("{args}, *, ")
            };
            source.push_str(&format!("\ndef {name}_pages({prefix}{control}: int = 10):\n    \"\"\"Yield bounded pages using the observed/labelled continuation contract.\"\"\"\n    yield from _paginate(_{id}, [{values}], {cls}, {control})\n"));
        }
    }
    source
}
pub fn generate_monty(endpoints: &mut [Value]) -> String {
    generate(endpoints);
    let support =
        &SUPPORT[SUPPORT.find("def _validate").unwrap()..SUPPORT.find("def _copy").unwrap()];
    let support = support
        .replace("Deopt", "ValueError")
        .replace("path + ':", "'SDK schema mismatch at ' + path + ':")
        .replace(
            "response = fetch(url, endpoint['method'], body)",
            "response = _sdk_fetch(endpoint['id'], url, endpoint['method'], body)",
        )
        .replace("result.append(row_type(**values))", "result.append(values)")
        .replace(
            "return (result,response) if with_response else result",
            "return _sdk_result(endpoint['id'], result)",
        );
    let mut source = format!(
        "# Generated by webjit-jit --target monty. Returns lists of dicts.\nimport json\n{support}"
    );
    let mut methods = String::new();
    for e in endpoints.iter().filter(|e| e["generated"] == true) {
        let keys = [
            "id",
            "origin",
            "template",
            "method",
            "params",
            "response_schema",
            "row_path",
            "row_fields",
            "body",
            "graphql",
            "response_format",
            "observed_origins",
        ];
        let compact = Value::Object(keys.into_iter().map(|k| (k.into(), e[k].clone())).collect());
        let id = string(&e["id"]);
        source.push_str(&format!(
            "\n_{id} = json.loads({})\n",
            naming::repr(&json!(crate::python_json(&compact)))
        ));
        let args = array(&e["params"])
            .iter()
            .map(|p| string(&p["python_name"]))
            .collect::<Vec<_>>()
            .join(", ");
        methods.push_str(&format!(
            "    def {}(self{}):\n        {}\n        return _invoke(_{id}, [{args}], None)\n",
            string(&e["function"]),
            if args.is_empty() {
                String::new()
            } else {
                format!(", {args}")
            },
            naming::repr(&e["docstring"])
        ));
    }
    source.push_str(&format!(
        "\nclass Site:\n{}\nsite = Site()\n",
        if methods.is_empty() {
            "    pass\n"
        } else {
            &methods
        }
    ));
    source
}
