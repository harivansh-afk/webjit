use crate::*;
use serde_json::json;
use std::collections::BTreeMap;

pub struct Hydration;
pub struct JsonLd;

#[async_trait]
impl Provider for Hydration {
    fn name(&self) -> Source {
        Source::Hydration
    }
    async fn extract(&self, page: &Page) -> Result<Vec<Record>> {
        decode_snapshot(self.name(), &snapshot(page, self.name()).await?)
    }
    async fn extract_report(&self, page: &Page) -> Result<Collection> {
        decode_report(self.name(), &snapshot(page, self.name()).await?)
    }
}
#[async_trait]
impl Provider for JsonLd {
    fn name(&self) -> Source {
        Source::JsonLd
    }
    async fn extract(&self, page: &Page) -> Result<Vec<Record>> {
        decode_snapshot(self.name(), &snapshot(page, self.name()).await?)
    }
    async fn extract_report(&self, page: &Page) -> Result<Collection> {
        decode_report(self.name(), &snapshot(page, self.name()).await?)
    }
}
async fn snapshot(page: &Page, source: Source) -> Result<Value> {
    let expression = live_expression(source, None);
    let result = tokio::time::timeout(
        Duration::from_secs(3),
        page.cmd(
            "Runtime.evaluate",
            json!({"expression":expression,"returnByValue":true,"timeout":2000}),
        ),
    )
    .await
    .context("page extraction timed out; retry after loading")??;
    anyhow::ensure!(
        result.get("exceptionDetails").is_none(),
        "page extraction failed; reload the page and retry"
    );
    Ok(result["result"]["value"].clone())
}

/// Preserve valid candidates while reporting discarded malformed/oversized candidates.
/// The strict decoder still rejects an incomplete provider snapshot.
pub fn decode_report(source: Source, snapshot: &Value) -> Result<Collection> {
    anyhow::ensure!(
        snapshot.is_object(),
        "page extraction reply is not an object; reload and retry"
    );
    let mut snapshot = snapshot.clone();
    let incomplete = snapshot["incomplete"] == true;
    snapshot["incomplete"] = Value::Bool(false);
    let records = decode_snapshot(source, &snapshot)?;
    let diagnostics = if incomplete {
        vec![format!("{}: malformed, cyclic or oversized candidates were discarded; use the page for complete evidence",source.name())]
    } else {
        vec![]
    };
    Ok(Collection {
        records,
        diagnostics,
        ..Collection::default()
    })
}

/// The same bounded, getter-free extractor serves discovery and live function calls.
pub fn live_expression(source: Source, path: Option<&str>) -> String {
    let extract = format!("({})({})", include_str!("extract.js"), json!(source.name()));
    let Some(path) = path else {
        return extract;
    };
    let parts = path.split('/').collect::<Vec<_>>();
    let root_len = if matches!(
        parts.first(),
        Some(&"script" | &"jsonld" | &"microdata" | &"astro")
    ) {
        2
    } else {
        1
    };
    let root = parts
        .iter()
        .take(root_len)
        .copied()
        .collect::<Vec<_>>()
        .join("/");
    let pointer = parts
        .iter()
        .skip(root_len)
        .map(|part| part.replace("~1", "/").replace("~0", "~"))
        .collect::<Vec<_>>();
    format!("(()=>{{const data={extract};if(data.incomplete)throw Error('published source extraction incomplete; read a smaller DOM target');const item=data.items.find(x=>x.path==={});if(!item)throw Error('published source missing; inspect the page');let value=item.value;for(const key of {}){{if(value===null||value===undefined||!(key in Object(value)))throw Error('published source path changed; inspect the page');value=value[key]}}return value}})()",json!(root),json!(pointer))
}

/// Decode the bounded wire shape returned by extract.js. Also accepts saved fixtures.
/// Invalid JSON/oversized/cyclic values fail closed instead of becoming answer text.
pub fn decode_snapshot(source: Source, snapshot: &Value) -> Result<Vec<Record>> {
    let page_url = snapshot["url"]
        .as_str()
        .context("page extraction has no URL; reload and retry")?;
    http_url(page_url)?;
    anyhow::ensure!(snapshot["incomplete"] != true, "page payload was malformed or exceeded extraction bounds; use the page or a smaller payload");
    let items = snapshot["items"]
        .as_array()
        .context("page extraction has no items; reload and retry")?;
    anyhow::ensure!(
        items.len() <= MAX_RECORDS,
        "too many source records; narrow the page"
    );
    let mut records = Vec::new();
    let mut bytes = 0;
    for (i, item) in items.iter().enumerate() {
        let path = item["path"]
            .as_str()
            .map(str::to_owned)
            .unwrap_or_else(|| format!("script/{i}"));
        let platform = item["platform"]
            .as_str()
            .or_else(|| snapshot["platform"].as_str())
            .unwrap_or("unknown");
        let value = item["value"].clone();
        let value = if source == Source::Hydration {
            normalize(&value, platform)
        } else {
            value
        };
        let record = Record::new(source, page_url, platform, path, value)?;
        bytes += record.bytes;
        anyhow::ensure!(
            bytes <= MAX_BYTES,
            "source payload exceeds 1 MiB; use the page or a smaller payload"
        );
        records.push(record);
    }
    Ok(records)
}

// Turn Apollo/Relay maps into stable entity tables. Preserve references rather than
// recursively dereferencing cycles or inventing joins. Missing entity IDs use cache keys.
fn normalize(value: &Value, platform: &str) -> Value {
    if platform == "sveltekit" {
        if let Some(body) = value["body"].as_str() {
            if let Ok(parsed) = serde_json::from_str::<Value>(body) {
                return parsed;
            }
        }
    }
    if !matches!(platform, "apollo" | "relay") {
        return value.clone();
    }
    fn entities(v: &Value, depth: usize, tables: &mut BTreeMap<String, BTreeMap<String, Value>>) {
        if depth > 20 {
            return;
        }
        match v {
            Value::Object(o) => {
                for (key, child) in o {
                    if let Some(typ) = child["__typename"].as_str() {
                        let mut entity = child.clone();
                        if let Some(row) = entity.as_object_mut() {
                            let id = row
                                .get("id")
                                .filter(|id| !id.is_null())
                                .or_else(|| row.get("__id").filter(|id| !id.is_null()))
                                .cloned()
                                .unwrap_or_else(|| json!(key));
                            row.insert("id".into(), id.clone());
                            tables
                                .entry(typ.into())
                                .or_default()
                                .insert(id.to_string(), entity);
                        }
                    }
                    entities(child, depth + 1, tables);
                }
            }
            Value::Array(a) => {
                for v in a.iter().take(MAX_ROWS) {
                    entities(v, depth + 1, tables);
                }
            }
            _ => {}
        }
    }
    let mut tables = BTreeMap::new();
    entities(value, 0, &mut tables);
    let mut out = value.clone();
    if !tables.is_empty() {
        let entities: serde_json::Map<String, Value> = tables
            .into_iter()
            .map(|(typ, rows)| (typ, json!(rows.into_values().collect::<Vec<_>>())))
            .collect();
        out = json!({"entities":entities});
    }
    out
}
