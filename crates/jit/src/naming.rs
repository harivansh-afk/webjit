use crate::{array, string, truth};
use serde_json::Value;
pub fn words(text: &str) -> Vec<String> {
    let s = crate::regex(r"([a-z0-9])([A-Z])")
        .unwrap()
        .replace_all(text, "$1 $2");
    crate::regex(r"[A-Za-z0-9]+")
        .unwrap()
        .find_iter(&s)
        .map(|m| m.as_str().to_lowercase())
        .collect()
}
pub fn noun(e: &Value) -> String {
    let skip="api apis v1 v2 v3 v4 www com org get query search find suggestion suggest detail list json html en us x".split_whitespace().collect::<Vec<_>>();
    let op = e["graphql"]["operationName"].as_str().or_else(|| {
        array(&e["params"])
            .iter()
            .find(|p| p["name"] == "operationName")
            .and_then(|p| p["example"].as_str())
    });
    let segments = string(&e["template"])
        .split('?')
        .next()
        .unwrap_or("")
        .split('/')
        .collect::<Vec<_>>();
    let mut tokens = op.map(words).unwrap_or_default();
    if tokens.is_empty() {
        let resource = segments
            .windows(2)
            .rev()
            .find(|s| {
                s[1].contains('{')
                    && !s[0].is_empty()
                    && words(s[0]).iter().any(|w| !skip.contains(&w.as_str()))
            })
            .map(|s| s[0]);
        let usable = segments
            .iter()
            .rfind(|s| {
                !s.is_empty()
                    && !s.contains('{')
                    && !s.chars().any(|c| c.is_ascii_digit())
                    && !(s.chars().any(|c| c.is_ascii_lowercase())
                        && s.chars().any(|c| c.is_ascii_uppercase())
                        && s.len() < 12)
            })
            .copied();
        tokens = resource.or(usable).map(words).unwrap_or_default();
    }
    tokens.retain(|t| {
        !skip.contains(&t.as_str()) && !(t.len() >= 8 && t.chars().all(|c| c.is_ascii_hexdigit()))
    });
    if tokens.is_empty() {
        tokens = array(&e["field_labels"])
            .iter()
            .filter(|f| matches!(string(&f["semantics"]), "title" | "id"))
            .find_map(|f| {
                let p = array(&f["path"]);
                (p.len() > 1 && p[p.len() - 2] != "*").then(|| {
                    words(string(&p[p.len() - 2]))
                        .into_iter()
                        .filter(|w| !skip.contains(&w.as_str()))
                        .collect()
                })
            })
            .unwrap_or_default();
    }
    if tokens.is_empty()
        || matches!(tokens.as_slice(),[s] if matches!(s.as_str(),"collection"|"d"|"v"))
    {
        for f in array(&e["field_labels"]) {
            if matches!(string(&f["semantics"]), "title" | "id") {
                let path = array(&f["path"]);
                if let Some(i) = path.iter().position(|p| p == "*") {
                    if i > 0 && string(&path[i - 1]).len() > 2 {
                        tokens = words(string(&path[i - 1]));
                        break;
                    }
                }
            }
        }
    }
    tokens.retain(|t| t.len() > 1 && !t.chars().any(|c| c.is_ascii_digit()));
    let result = tokens.into_iter().take(5).collect::<Vec<_>>().join("_");
    if result.is_empty() {
        "content".into()
    } else {
        result
    }
}
pub fn parameter(p: &Value, resource: &str) -> String {
    let name = string(&p["name"]);
    let sem = string(&p["semantics"]);
    if matches!(name, "q" | "query" | "searchTerm" | "searchQuery") {
        return "q".into();
    }
    if sem == "query" {
        return if name.starts_with("path_") { "q" } else { name }.into();
    }
    if matches!(sem, "page" | "size" | "sort" | "filter" | "token") {
        return sem.into();
    }
    if sem == "id" {
        return format!("{}_id", resource.strip_suffix('s').unwrap_or(resource));
    }
    if name.starts_with("path_") && resource != "content" {
        let singular = resource
            .strip_suffix("ies")
            .map(|s| format!("{s}y"))
            .unwrap_or_else(|| resource.strip_suffix('s').unwrap_or(resource).into());
        return format!(
            "{singular}{}",
            if matches!(string(&p["type"]), "int" | "float") {
                "_id"
            } else {
                ""
            }
        );
    }
    name.into()
}
pub fn repr(v: &Value) -> String {
    match v {
        Value::Null => "None".into(),
        Value::Bool(b) => if *b { "True" } else { "False" }.into(),
        Value::Array(a) => format!("[{}]", a.iter().map(repr).collect::<Vec<_>>().join(", ")),
        Value::Object(o) => format!(
            "{{{}}}",
            o.iter()
                .map(|(k, v)| format!("{}: {}", repr(&Value::String(k.clone())), repr(v)))
                .collect::<Vec<_>>()
                .join(", ")
        ),
        Value::String(s) => {
            let quote = if s.contains('\'') && !s.contains('"') {
                '"'
            } else {
                '\''
            };
            let mut out = quote.to_string();
            for c in s.chars() {
                match c {
                    '\\' => out.push_str("\\\\"),
                    '\n' => out.push_str("\\n"),
                    '\r' => out.push_str("\\r"),
                    '\t' => out.push_str("\\t"),
                    _ if c == quote => {
                        out.push('\\');
                        out.push(c)
                    }
                    _ if c.is_control() => out.push_str(&format!("\\x{:02x}", c as u32)),
                    _ => out.push(c),
                }
            }
            out.push(quote);
            out
        }
        _ => v.to_string(),
    }
}
fn clipped(s: String, n: usize) -> String {
    s.chars().take(n).collect()
}
pub fn documentation(e: &Value, cls: &str, rows: &Value) -> String {
    let sem = string(&e["semantics"]);
    let cap = sem
        .chars()
        .next()
        .map(|c| c.to_uppercase().to_string() + &sem[c.len_utf8()..].to_lowercase())
        .unwrap_or("Read".into());
    let mut lines = vec![format!(
        "{cap} {} from {} {}.",
        string(&e["noun"]).replace('_', " "),
        string(&e["method"]),
        string(&e["template"])
    )];
    for p in array(&e["params"]) {
        lines.push(format!(
            "{}: {} ({} {}); example {}",
            string(&p["python_name"]),
            string(&p["semantics"]),
            string(&p["location"]),
            string(&p["name"]),
            clipped(repr(&p["example"]), 300)
        ));
    }
    lines.push(format!("Returns {cls} rows:"));
    let row = rows.as_array().and_then(|a| a.first()).unwrap_or(rows);
    for f in array(&e["row_fields"]) {
        let path: Vec<_> = array(&f["path"])
            .iter()
            .map(|p| string(p).to_owned())
            .collect();
        let raw = if path.is_empty() {
            "$".into()
        } else {
            path.join(".")
        };
        lines.push(format!(
            "  {} ({}; raw {raw}): {}",
            string(&f["name"]),
            string(&f["type"]),
            clipped(repr(crate::pagination::at(row, &path)), 300)
        ));
    }
    let actions = if truth(&e["actions"]) {
        array(&e["actions"]).to_vec()
    } else {
        array(&e["triggered_by"])
            .iter()
            .filter(|a| *a != "null")
            .cloned()
            .collect()
    };
    lines.push(if actions.is_empty() {
        "Observed UI action: unavailable (page traffic).".into()
    } else {
        format!(
            "Observed UI action: {}",
            clipped(
                repr(&Value::Array(actions.into_iter().take(3).collect())),
                600
            )
        )
    });
    lines.join("\n")
}
