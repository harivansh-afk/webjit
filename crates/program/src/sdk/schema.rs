use super::catalog::disable_platform;
use super::*;
/// Recheck in the host as well as the prelude: planner code cannot forge SDK evidence.
pub fn validate(value: &Value, schema: &Value, path: &str) -> Result<(), String> {
    validate_at(value, schema, path, 0)
}
fn validate_at(value: &Value, schema: &Value, path: &str, depth: usize) -> Result<(), String> {
    if depth > 64 {
        return Err(format!("SDK schema mismatch at {path}: nesting exceeds 64 levels; use a smaller response or recompile the host"));
    }
    if let Some(options) = schema["anyOf"].as_array() {
        if options
            .iter()
            .any(|s| validate_at(value, s, path, depth + 1).is_ok())
        {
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
                    validate_at(v, s, &format!("{path}.{key}"), depth + 1)?;
                }
            }
        }
    }
    if let Some(a) = value.as_array() {
        for (i, v) in a.iter().enumerate() {
            validate_at(v, &schema["items"], &format!("{path}[{i}]"), depth + 1)?;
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
    if let Some(file) = endpoint["_disabled_file"].as_str() {
        if let Err(reason) = validate(response, &endpoint["response_schema"], "$") {
            disable_platform(
                Path::new(file),
                endpoint["origin"].as_str().unwrap_or(""),
                &reason,
            )?;
            return Err(serde_json::json!({"error":"schema_drift","function":endpoint["function"],"reason":reason,"disabled_for_host":endpoint["origin"],"next_step":"function disabled for this host; use the page normally to record a fresh schema"}).to_string());
        }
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
