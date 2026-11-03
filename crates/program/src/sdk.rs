//! Local per-host SDK metadata. Loading never executes CPython or contacts a model.
use serde_json::Value;
use std::path::Path;

#[derive(Clone, Debug)]
pub struct Sdk {
    pub source: String,
    pub endpoints: Vec<Value>,
}
impl Sdk {
    pub fn load(root: &Path, url: &str) -> Result<Option<Self>, String> {
        let url = url::Url::parse(url).map_err(|e| e.to_string())?;
        let host = url.host_str().ok_or("SDK URL has no host")?;
        let dir = root.join(host);
        if !dir.join("sdk.py").is_file() {
            return Ok(None);
        }
        let source = std::fs::read_to_string(dir.join("sdk.monty.py"))
            .map_err(|e| format!("SDK {host}: regenerate with --target monty: {e}"))?;
        let endpoints = serde_json::from_str(
            &std::fs::read_to_string(dir.join("endpoints.json")).map_err(|e| e.to_string())?,
        )
        .map_err(|e| e.to_string())?;
        Ok(Some(Self { source, endpoints }))
    }
    pub fn from_user_dir(url: &str) -> Result<Option<Self>, String> {
        if std::env::var("BDU_SDK").as_deref() == Ok("0") {
            return Ok(None);
        }
        let home = std::env::var("HOME").map_err(|e| e.to_string())?;
        Self::load(&Path::new(&home).join(".local/share/bdu/atlas"), url)
    }
    pub fn functions(&self) -> Vec<(String, String)> {
        self.endpoints
            .iter()
            .filter(|e| e["generated"] == true)
            .filter_map(|e| {
                Some((
                    e["function"].as_str()?.into(),
                    format!("{}; {}", e["signature"].as_str()?, e["template"].as_str()?),
                ))
            })
            .collect()
    }
    pub fn endpoint(&self, id: &str) -> Result<&Value, String> {
        self.endpoints
            .iter()
            .find(|e| e["id"] == id && e["generated"] == true)
            .ok_or_else(|| "unknown SDK endpoint".into())
    }
    pub fn authorize(&self, id: &str, raw: &str, method: &str) -> Result<(), String> {
        let e = self.endpoint(id)?;
        let u = url::Url::parse(raw).map_err(|e| e.to_string())?;
        let origin = u.origin().ascii_serialization();
        if !matches!(u.scheme(), "https" | "http")
            || !u.username().is_empty()
            || u.password().is_some()
            || e["origin"] != origin
            || e["method"] != method
            || !e["observed_origins"]
                .as_array()
                .is_some_and(|a| a.iter().any(|v| v == &origin))
        {
            return Err("SDK replay rejected: unobserved origin or method".into());
        }
        if !matches!(method, "GET" | "HEAD")
            && !(e["safe"] == true && e["safe_probability"].as_f64().unwrap_or(0.0) > 0.9)
        {
            return Err("SDK replay rejected: unsafe method".into());
        }
        let template = e["template"]
            .as_str()
            .ok_or("missing SDK template")?
            .split('?')
            .next()
            .unwrap();
        let pattern = template
            .split('/')
            .map(|p| {
                if p.starts_with('{') && p.ends_with('}') {
                    "[^/]+".into()
                } else {
                    regex::escape(p)
                }
            })
            .collect::<Vec<_>>()
            .join("/");
        if !regex::Regex::new(&format!("^{pattern}$"))
            .map_err(|e| e.to_string())?
            .is_match(u.path())
        {
            return Err("SDK replay rejected: URL does not match endpoint".into());
        }
        Ok(())
    }
}

/// Recheck in the host as well as the prelude: planner code cannot forge SDK evidence.
pub fn validate(value: &Value, schema: &Value, path: &str) -> Result<(), String> {
    if let Some(options) = schema["anyOf"].as_array() {
        if options.iter().any(|s| validate(value, s, path).is_ok()) {
            return Ok(());
        }
        return Err(format!(
            "SDK schema mismatch at {path}: no matching alternative"
        ));
    }
    let actual = match value {
        Value::Null => "null",
        Value::Bool(_) => "boolean",
        Value::String(_) => "string",
        Value::Array(_) => "array",
        Value::Object(_) => "object",
        Value::Number(n) if n.is_i64() || n.is_u64() => "integer",
        Value::Number(_) => "number",
    };
    let matches = |v: &Value| v == actual || (actual == "integer" && v == "number");
    if !schema["type"].is_null()
        && !matches(&schema["type"])
        && !schema["type"]
            .as_array()
            .is_some_and(|a| a.iter().any(matches))
    {
        return Err(format!(
            "SDK schema mismatch at {path}: expected {}, got {actual}",
            schema["type"]
        ));
    }
    if let Some(obj) = value.as_object() {
        if let Some(required) = schema["required"].as_array() {
            for key in required {
                if let Some(key) = key.as_str() {
                    if !obj.contains_key(key) {
                        return Err(format!("SDK schema mismatch at {path}: missing {key}"));
                    }
                }
            }
        }
        if let Some(props) = schema["properties"].as_object() {
            for (key, s) in props {
                if let Some(v) = obj.get(key) {
                    validate(v, s, &format!("{path}.{key}"))?;
                }
            }
        }
    }
    if let Some(a) = value.as_array() {
        for (i, v) in a.iter().enumerate() {
            validate(v, &schema["items"], &format!("{path}[{i}]"))?;
        }
    }
    Ok(())
}
fn at(value: &Value, path: &Value) -> Value {
    let mut v = value;
    if let Some(parts) = path.as_array() {
        for part in parts {
            v = &v[part.as_str().unwrap_or("")];
        }
    }
    v.clone()
}
pub fn rows(endpoint: &Value, response: &Value) -> Result<Value, String> {
    validate(response, &endpoint["response_schema"], "$")?;
    if !endpoint["graphql"].is_null()
        && response
            .get("errors")
            .is_some_and(|v| v.as_array().is_some_and(|a| !a.is_empty()))
    {
        return Err("SDK GraphQL response contains errors".into());
    }
    let value = at(response, &endpoint["row_path"]);
    let items = value.as_array().cloned().unwrap_or_else(|| vec![value]);
    Ok(Value::Array(
        items
            .iter()
            .map(|row| {
                let fields = endpoint["row_fields"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(|f| Some((f["name"].as_str()?.to_string(), at(row, &f["path"]))))
                    .collect();
                Value::Object(fields)
            })
            .collect(),
    ))
}
