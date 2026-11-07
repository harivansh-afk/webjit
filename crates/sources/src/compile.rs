use crate::*;
use std::collections::BTreeSet;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct RowField {
    pub name: String,
    pub path: Vec<String>,
    pub schema: Value,
}
/// Page-local extracted snapshots. Names identify data; they are not runtime functions.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct FunctionBrief {
    pub name: String,
    pub signature: String,
    pub description: String,
    pub row_type: String,
    pub row_schema: Value,
    pub row_fields: Vec<RowField>,
    pub rows: Vec<Value>,
    pub provenance: Provenance,
    pub page_url: String,
    pub record_paths: Vec<String>,
    pub discovery_only: bool,
    #[serde(default)]
    pub url_templates: Vec<String>,
    pub answer_weight: f64,
}
fn ident(raw: &str) -> String {
    let mut out = String::new();
    for c in raw.chars().take(80) {
        if c.is_ascii_alphanumeric() || c == '_' {
            out.push(c);
        } else {
            out.push('_');
        }
    }
    if out.is_empty() {
        out.push_str("data");
    }
    if out.as_bytes()[0].is_ascii_digit() {
        out.insert(0, '_');
    }
    if matches!(
        out.as_str(),
        "class"
            | "def"
            | "return"
            | "from"
            | "import"
            | "None"
            | "True"
            | "False"
            | "pass"
            | "async"
            | "await"
            | "for"
            | "if"
            | "else"
            | "in"
            | "is"
            | "not"
            | "and"
            | "or"
            | "with"
            | "as"
            | "lambda"
            | "try"
            | "except"
            | "finally"
            | "raise"
            | "yield"
            | "global"
            | "nonlocal"
            | "del"
            | "assert"
            | "break"
            | "continue"
            | "while"
            | "elif"
    ) {
        out.push('_');
    }
    out
}
fn pointer_part(s: &str) -> String {
    s.replace('~', "~0").replace('/', "~1")
}
fn row_type(name: &str) -> String {
    let name = name.strip_suffix('s').unwrap_or(name);
    let mut chars = name.chars();
    format!(
        "{}{}Row",
        chars.next().unwrap_or('D').to_ascii_uppercase(),
        chars.as_str()
    )
}
fn add(
    out: &mut Vec<FunctionBrief>,
    record: &Record,
    name: String,
    path: String,
    rows: Vec<Value>,
    infer: SchemaInference,
) {
    if rows.is_empty() || out.len() >= MAX_FUNCTIONS {
        return;
    }
    let discovery = record.source == Source::Sitemap;
    // Merge same typed JSON-LD entities across scripts. Hydration paths stay distinct.
    if let Some(old) = out.iter_mut().find(|f| {
        f.name == name
            && f.page_url == record.page_url
            && (record.source != Source::Hydration
                || f.record_paths.contains(&path)
                || f.rows == rows)
    }) {
        for row in rows {
            if old.rows.len() < MAX_ROWS && !old.rows.contains(&row) {
                old.rows.push(row);
            }
        }
        if !old.record_paths.contains(&path) {
            old.record_paths.push(path);
        }
        refresh_schema(old, infer);
        return;
    }
    let mut unique = name.clone();
    let mut suffix = 2;
    while out
        .iter()
        .any(|f| f.name == unique && f.page_url == record.page_url)
    {
        unique = format!("{name}_{suffix}");
        suffix += 1;
    }
    let typ = if discovery {
        "str".into()
    } else {
        row_type(unique.rsplit('.').next().unwrap_or("Data"))
    };
    let mut f = FunctionBrief {
        name: unique.clone(),
        signature: format!(
            "{unique}({}) -> list[{typ}]",
            if discovery { "pattern: str" } else { "" }
        ),
        description: if discovery {
            "URL discovery only; not answer evidence".into()
        } else {
            "Page-local extracted data; confirm relevance before grounding".into()
        },
        row_type: typ,
        row_schema: Value::Null,
        row_fields: vec![],
        rows: rows.into_iter().take(MAX_ROWS).collect(),
        provenance: record.provenance.clone(),
        page_url: record.page_url.clone(),
        record_paths: vec![path],
        discovery_only: discovery,
        url_templates: vec![],
        answer_weight: record.source.answer_weight(),
    };
    if record.source == Source::JsonLd
        && matches!(
            name.as_str(),
            "jsonld.Organization" | "jsonld.WebSite" | "jsonld.BreadcrumbList"
        )
    {
        f.answer_weight *= 0.25;
    }
    refresh_schema(&mut f, infer);
    out.push(f);
}
fn refresh_schema(f: &mut FunctionBrief, infer: SchemaInference) {
    f.row_schema = infer(&f.rows);
    if f.discovery_only {
        f.url_templates = f
            .rows
            .iter()
            .filter_map(Value::as_str)
            .filter_map(url_template)
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect();
    }
    let mut names = BTreeSet::new();
    f.row_fields = f.row_schema["properties"]
        .as_object()
        .into_iter()
        .flatten()
        .map(|(key, schema)| {
            let base = ident(key);
            let mut name = base.clone();
            let mut suffix = 2;
            while !names.insert(name.clone()) {
                name = format!("{base}_{suffix}");
                suffix += 1;
            }
            RowField {
                name,
                path: vec![key.clone()],
                schema: schema.clone(),
            }
        })
        .collect();
}
fn hydration(
    record: &Record,
    value: &Value,
    path: String,
    label: &str,
    depth: usize,
    out: &mut Vec<FunctionBrief>,
    infer: SchemaInference,
) {
    if depth > 20 || out.len() >= MAX_FUNCTIONS {
        return;
    }
    match value {
        Value::Array(rows) if !rows.is_empty() && rows.iter().all(Value::is_object) => {
            add(
                out,
                record,
                format!("hydration.{}", ident(label)),
                path.clone(),
                rows.clone(),
                infer,
            );
            for (i, row) in rows.iter().take(MAX_ROWS).enumerate() {
                for (key, child) in row.as_object().unwrap() {
                    if child.is_array() || child.is_object() {
                        hydration(
                            record,
                            child,
                            format!("{path}/{i}/{}", pointer_part(key)),
                            key,
                            depth + 1,
                            out,
                            infer,
                        );
                    }
                }
            }
        }
        Value::Object(o) => {
            for (key, value) in o {
                hydration(
                    record,
                    value,
                    format!("{path}/{}", pointer_part(key)),
                    key,
                    depth + 1,
                    out,
                    infer,
                );
            }
            // A page entity need not be wrapped in a list. Configuration-only scalar
            // maps have no reliable identity and are deliberately not compiled.
            if o.contains_key("id")
                && (o.contains_key("name")
                    || o.contains_key("title")
                    || o.contains_key("__typename"))
            {
                add(
                    out,
                    record,
                    format!(
                        "hydration.{}",
                        ident(value["__typename"].as_str().unwrap_or(label))
                    ),
                    path,
                    vec![value.clone()],
                    infer,
                );
            }
        }
        _ => {}
    }
}
fn jsonld(
    record: &Record,
    value: &Value,
    path: String,
    depth: usize,
    out: &mut Vec<FunctionBrief>,
    infer: SchemaInference,
) {
    if depth > 20 || out.len() >= MAX_FUNCTIONS {
        return;
    }
    match value {
        Value::Array(items) => {
            for (i, item) in items.iter().take(MAX_ROWS).enumerate() {
                jsonld(record, item, format!("{path}/{i}"), depth + 1, out, infer);
            }
        }
        Value::Object(o) => {
            let types: Vec<_> = value["@type"]
                .as_str()
                .into_iter()
                .chain(
                    value["@type"]
                        .as_array()
                        .into_iter()
                        .flatten()
                        .filter_map(Value::as_str),
                )
                .collect();
            for typ in types {
                let typ = typ
                    .rsplit(['/', '#'])
                    .find(|s| !s.is_empty())
                    .unwrap_or(typ);
                add(
                    out,
                    record,
                    format!("jsonld.{}", ident(typ)),
                    path.clone(),
                    vec![value.clone()],
                    infer,
                );
            }
            for (key, child) in o {
                if key != "@context" {
                    jsonld(
                        record,
                        child,
                        format!("{path}/{}", pointer_part(key)),
                        depth + 1,
                        out,
                        infer,
                    );
                }
            }
        }
        _ => {}
    }
}
/// Compile only data, never bootstrap code or sitemap text. Schema inference is shared
/// with jit; the returned rows/row_fields retain sdk::rows' name/path projection shape.
pub fn compile(records: &[Record], infer: SchemaInference) -> Vec<FunctionBrief> {
    let mut out = vec![];
    for record in records.iter().take(MAX_RECORDS * 3) {
        if record.bytes > MAX_BYTES {
            continue;
        }
        match record.source {
            Source::Hydration => hydration(
                record,
                &record.value,
                record.path.clone(),
                "data",
                0,
                &mut out,
                infer,
            ),
            Source::JsonLd => jsonld(
                record,
                &record.value,
                record.path.clone(),
                0,
                &mut out,
                infer,
            ),
            Source::Sitemap => {
                if let Some(urls) = record.value.as_array() {
                    let urls = urls
                        .iter()
                        .filter(|v| v.as_str().is_some_and(|u| http_url(u).is_ok()))
                        .cloned()
                        .collect();
                    add(
                        &mut out,
                        record,
                        "sitemap.urls".into(),
                        record.path.clone(),
                        urls,
                        infer,
                    );
                }
            }
        }
    }
    out
}
fn read_recipe(function: &FunctionBrief) -> String {
    if function.discovery_only {
        return "URLs are discovery hints; navigate to inspect contents".into();
    }
    let path = function
        .record_paths
        .first()
        .map(String::as_str)
        .unwrap_or("");
    let parts: Vec<_> = path.split('/').collect();
    let index = parts
        .get(1)
        .and_then(|s| s.parse::<usize>().ok())
        .unwrap_or(0);
    let expression = match parts[0] {
        "jsonld" => format!("document.querySelectorAll('script[type=\"application/ld+json\"]')[{index}].textContent"),
        "microdata" => format!("document.querySelectorAll('[itemscope][itemtype]')[{index}].outerHTML"),
        "astro" => format!("document.querySelectorAll('astro-island[props]')[{index}].getAttribute('props')"),
        "script" => {
            if parts.get(1).is_some_and(|s| s.parse::<usize>().is_ok()) {
                format!("document.querySelectorAll('script[type=\"application/json\"]')[{index}].textContent")
            } else {
                format!("document.getElementById({}).textContent", serde_json::to_string(parts.get(1).unwrap_or(&"")).unwrap())
            }
        }
        global => format!("Object.getOwnPropertyDescriptor(window, {})?.value", serde_json::to_string(global).unwrap()),
    };
    format!("read: js({})", serde_json::to_string(&expression).unwrap())
}

/// Render ranked entries with source tags; counts Unicode characters, preserves complete
/// lines, and includes discovery labels. Does not render untrusted field values.
pub fn brief_section(ranked: &[(FunctionBrief, f64)], max_chars: usize) -> String {
    let mut out = String::new();
    let mut used = 0;
    for (function, weight) in ranked {
        let line = format!(
            "[{}{}] {}: {} snapshot rows (prior {:.3}); {}\n",
            function.provenance.source.name(),
            if function.discovery_only {
                ":discovery"
            } else {
                ""
            },
            function.name,
            function.rows.len(),
            weight,
            read_recipe(function)
        );
        let chars = line.chars().count();
        if used + chars > max_chars {
            continue;
        }
        out.push_str(&line);
        used += chars;
    }
    out
}

/// Persist snapshots for rank/brief consumers. Each page URL has a separate entry;
/// ingestion replaces that page's previous snapshot, including an empty result.
pub fn ingest(
    atlas: &std::path::Path,
    page_url: &str,
    records: &[Record],
    infer: SchemaInference,
) -> Result<Vec<FunctionBrief>> {
    let url = http_url(page_url)?;
    anyhow::ensure!(
        records.iter().all(|r| r.page_url == url.as_str()),
        "record page differs from ingest URL; ingest each page separately"
    );
    let functions = compile(records, infer);
    crate::store::ingest(atlas, url.as_str(), &functions)?;
    Ok(functions)
}
