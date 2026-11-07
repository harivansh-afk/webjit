use super::*;
pub(super) fn python_literal(value: &Value) -> String {
    match value {
        Value::Null => "None".into(),
        Value::Bool(true) => "True".into(),
        Value::Bool(false) => "False".into(),
        Value::Array(a) => format!(
            "[{}]",
            a.iter().map(python_literal).collect::<Vec<_>>().join(", ")
        ),
        Value::Object(o) => format!(
            "{{{}}}",
            o.iter()
                .map(|(k, v)| format!(
                    "{}: {}",
                    serde_json::to_string(k).unwrap(),
                    python_literal(v)
                ))
                .collect::<Vec<_>>()
                .join(", ")
        ),
        _ => value.to_string(),
    }
}
pub fn argument_help(e: &Value) -> String {
    format!(
        "site.{} takes {}; example: site.{}({})",
        e["function"].as_str().unwrap_or(""),
        e["signature"].as_str().unwrap_or(""),
        e["function"].as_str().unwrap_or(""),
        e["params"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|p| format!(
                "{}={}",
                p["python_name"].as_str().unwrap_or(""),
                python_literal(&p["example"])
            ))
            .collect::<Vec<_>>()
            .join(", ")
    )
}
pub fn prelude(endpoints: &[Value]) -> Result<String, String> {
    catalog::validate_endpoints(endpoints, Path::new("<SDK prelude>"))?;
    let mut source = include_str!("../sdk_prelude.py").to_owned();
    source.push_str("\nclass Site:\n");
    let mut count = 0;
    for e in endpoints.iter().filter(|e| e["generated"] == true) {
        let name = e["function"].as_str().ok_or("missing SDK function")?;
        let params = e["params"].as_array().ok_or("missing SDK parameters")?;
        let names: Vec<_> = params
            .iter()
            .map(|p| p["python_name"].as_str().unwrap_or(""))
            .collect();
        if std::iter::once(name)
            .chain(names.iter().copied())
            .any(|n| !identifier(n))
        {
            return Err("invalid SDK identifier".into());
        }
        let mut unique = std::collections::HashSet::new();
        if names.iter().any(|n| !unique.insert(*n)) {
            return Err(
                "duplicate SDK parameter; recompile this host from fresh recordings".into(),
            );
        }
        let defaults = names
            .iter()
            .map(|n| format!(r#", {n}="__ARG_MISSING__""#))
            .collect::<String>();
        let id = e["id"].to_string();
        source.push_str(&format!("    def {name}(self{defaults}):\n        {}\n        values = [{}]\n        _sdk_start({id}, values)\n        return _invoke(json.loads({}), values, None)\n", serde_json::to_string(e["docstring"].as_str().unwrap_or("")).unwrap(), names.join(", "), serde_json::to_string(&Value::Object(e.as_object().ok_or("SDK endpoint must be an object; recompile this host")?.iter().filter(|(k,_)| ["id","origin","template","method","params","body","graphql","response_format","observed_origins"].contains(&k.as_str())).map(|(k,v)| (k.clone(),v.clone())).collect()).to_string()).unwrap()));
        if source.len() > ATLAS_BYTES {
            return Err(
                "SDK prelude exceeds 8 MiB; recompile this host with fewer endpoints".into(),
            );
        }
        count += 1;
    }
    if count == 0 {
        source.push_str("    pass\n");
    }
    source.push_str("\nsite = Site()\n");
    Ok(source)
}

pub(super) fn identifier(name: &str) -> bool {
    name.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_')
        && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
        && ![
            "False", "None", "True", "and", "as", "assert", "async", "await", "break", "class",
            "continue", "def", "del", "elif", "else", "except", "finally", "for", "from", "global",
            "if", "import", "in", "is", "lambda", "nonlocal", "not", "or", "pass", "raise",
            "return", "try", "while", "with", "yield", "self",
        ]
        .contains(&name)
}
