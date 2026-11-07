//! Python values.
use super::*;
impl Executor {
    pub(super) fn charge_object(&self, value: monty_types::ObjectRef<'_>) -> Result<(), String> {
        fn size(value: monty_types::ObjectRef<'_>, depth: usize) -> usize {
            if depth > 64 {
                return usize::MAX;
            }
            if let Some(text) = value.as_str() {
                return text.len().saturating_mul(8).saturating_add(64);
            }
            if let Some(items) = value.items() {
                return items
                    .into_iter()
                    .fold(64usize, |n, v| n.saturating_add(size(v, depth + 1)));
            }
            if let Some(pairs) = value.pairs() {
                return pairs.into_iter().fold(64usize, |n, (k, v)| {
                    n.saturating_add(size(k, depth + 1))
                        .saturating_add(size(v, depth + 1))
                });
            }
            64
        }
        self.host_budget.charge(size(value, 0))
    }
    pub(crate) fn host_json(&self, value: &serde_json::Value) -> Result<Obj, String> {
        self.host_budget.json(value)?;
        Ok(json_object(value))
    }
}

pub(super) fn arg<'a>(
    args: &'a CallArgs,
    index: usize,
    name: &str,
) -> Option<monty_types::ObjectRef<'a>> {
    args.arg(index).or_else(|| args.kwarg(name))
}
pub(super) fn string(args: &CallArgs, index: usize, name: &str) -> Result<String, String> {
    arg(args, index, name)
        .and_then(|v| v.as_str().map(str::to_owned))
        .ok_or_else(|| format!("TypeError: {name} must be a string"))
}
pub(super) fn boolean(
    args: &CallArgs,
    index: usize,
    name: &str,
    default: bool,
) -> Result<bool, String> {
    match arg(args, index, name) {
        None => Ok(default),
        Some(v) => v
            .as_bool()
            .ok_or_else(|| format!("TypeError: {name} must be a bool")),
    }
}
/// Only a literal document.querySelector(...).getAttribute(...) read can be softened.
/// Do not swallow exceptions from arbitrary JS: it may already have performed a write.
pub(super) fn optional_attribute_read(expr: &str) -> Option<String> {
    fn literal(input: &str) -> Option<(&str, &str)> {
        let input = input.trim_start();
        let quote = input.chars().next()?;
        if !matches!(quote, '\'' | '"') {
            return None;
        }
        let mut escaped = false;
        for (i, ch) in input.char_indices().skip(1) {
            if escaped {
                escaped = false;
            } else if ch == '\\' {
                escaped = true;
            } else if ch == quote {
                return Some((&input[..=i], &input[i + 1..]));
            }
        }
        None
    }
    let tail = expr.trim().strip_prefix("document.querySelector(")?;
    let (selector, tail) = literal(tail)?;
    let tail = tail.trim_start().strip_prefix(").getAttribute(")?;
    let (attribute, tail) = literal(tail)?;
    if tail.trim() != ")" {
        return None;
    }
    Some(format!(
        "document.querySelector({selector})?.getAttribute({attribute}) ?? null"
    ))
}

pub(super) fn number(value: monty_types::ObjectRef<'_>) -> Result<f64, String> {
    let n = value
        .as_int()
        .map(|v| v as f64)
        .or_else(|| value.as_float())
        .ok_or("TypeError: wait duration must be numeric")?;
    if !n.is_finite() || n < 0.0 {
        return Err("ValueError: wait duration must be finite and non-negative".into());
    }
    Ok(n)
}

pub(super) fn normalize_keys(keys: &str) -> String {
    keys.split('+')
        .map(|part| match part.trim().to_ascii_lowercase().as_str() {
            "enter" | "return" => "Enter".into(),
            "ctrl" | "control" => "Control".into(),
            "cmd" | "command" | "meta" => "Meta".into(),
            "alt" | "option" => "Alt".into(),
            "shift" => "Shift".into(),
            "esc" | "escape" => "Escape".into(),
            "tab" => "Tab".into(),
            "backspace" => "Backspace".into(),
            "delete" | "del" => "Delete".into(),
            "up" | "arrowup" => "ArrowUp".into(),
            "down" | "arrowdown" => "ArrowDown".into(),
            "left" | "arrowleft" => "ArrowLeft".into(),
            "right" | "arrowright" => "ArrowRight".into(),
            "space" | "spacebar" => " ".into(),
            "home" => "Home".into(),
            "end" => "End".into(),
            "pageup" => "PageUp".into(),
            "pagedown" => "PageDown".into(),
            _ => part.trim().to_owned(),
        })
        .collect::<Vec<_>>()
        .join("+")
}

pub(super) fn scroll_delta(value: Option<monty_types::ObjectRef<'_>>) -> Result<i64, String> {
    let value = value.ok_or("TypeError: scroll requires pixels or up/down")?;
    if let Some(n) = value.as_int() {
        return Ok(n);
    }
    match value
        .as_str()
        .map(|s| s.trim().to_ascii_lowercase())
        .as_deref()
    {
        Some("down") => Ok(600),
        Some("up") => Ok(-600),
        _ => Err("TypeError: scroll requires integer pixels or up/down".into()),
    }
}

pub(super) fn exception(message: String) -> MontyException {
    let (kind, text) = message
        .split_once(": ")
        .unwrap_or(("RuntimeError", &message));
    let ty = match kind {
        "TypeError" => ExcType::TypeError,
        "LookupError" => ExcType::LookupError,
        "AssertionError" => ExcType::AssertionError,
        "RuntimeError" | "NameError" | "ValueError" | "ImportError" | "TimeoutError"
        | "MemoryError" => ExcType::RuntimeError,
        _ => return MontyException::new(ExcType::RuntimeError, Some(message)),
    };
    MontyException::new(ty, Some(text.into()))
}

pub(super) fn json_object(value: &serde_json::Value) -> Obj {
    use serde_json::Value;
    match value {
        Value::Null => Obj::none(),
        Value::Bool(v) => Obj::bool(*v),
        Value::Number(v) => v
            .as_i64()
            .map(Obj::int)
            .unwrap_or_else(|| Obj::float(v.as_f64().unwrap_or_default())),
        Value::String(v) => Obj::string(v),
        Value::Array(v) => Obj::list(v.iter().map(json_object)),
        Value::Object(v) => Obj::dict(v.iter().map(|(k, v)| (Obj::string(k), json_object(v)))),
    }
}
pub(crate) fn object_json(
    value: monty_types::ObjectRef<'_>,
    depth: usize,
) -> Result<serde_json::Value, String> {
    use serde_json::{json, Value};
    if depth > 64 {
        return Err("TypeError: JSON value too deeply nested or cyclic".into());
    }
    Ok(match value.type_name() {
        "NoneType" => Value::Null,
        "str" => json!(value.as_str().unwrap()),
        "bool" => json!(value.as_bool().unwrap()),
        "int" => json!(value.as_int().ok_or("TypeError: integer out of range")?),
        "float" => json!(value.as_float().unwrap()),
        "list" | "tuple" => Value::Array(
            value
                .items()
                .unwrap()
                .into_iter()
                .map(|v| object_json(v, depth + 1))
                .collect::<Result<_, _>>()?,
        ),
        "dict" => Value::Object(
            value
                .pairs()
                .unwrap()
                .into_iter()
                .map(|(k, v)| {
                    Ok((
                        k.as_str()
                            .ok_or("TypeError: JSON keys must be strings")?
                            .to_string(),
                        object_json(v, depth + 1)?,
                    ))
                })
                .collect::<Result<_, String>>()?,
        ),
        _ => return Err("TypeError: expected JSON-serialisable argument".into()),
    })
}

pub(super) fn node_dict(n: &webjit_core::Node, locale: &str) -> Obj {
    let mut fields: Vec<_> = [
        ("role", Some(n.role.as_str())),
        ("name", Some(n.name.as_str())),
        ("value", n.value.as_deref()),
        ("href", n.href.as_deref()),
    ]
    .into_iter()
    .map(|(k, v)| (Obj::string(k), v.map(Obj::string).unwrap_or_else(Obj::none)))
    .collect();
    fields.push((
        Obj::string("states"),
        Obj::list(n.states.iter().map(|s| Obj::string(s.as_str()))),
    ));
    let text;
    let raw = if let Some(value) = n.value.as_deref() {
        value
    } else if n.name.is_empty()
        && matches!(
            n.role.as_str(),
            "cell" | "gridcell" | "rowheader" | "columnheader"
        )
    {
        text = n.text();
        &text
    } else {
        &n.name
    };
    fields.push((Obj::string("raw"), Obj::string(raw)));
    fields.push((
        Obj::string("typed"),
        json_object(&webjit_core::typed::parse(raw, locale)),
    ));
    Obj::dict(fields)
}
