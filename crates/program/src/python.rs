//! Incremental Python frontend. Every chunk feeds the same Monty heap; host calls
//! suspend the VM while the asynchronous browser executor owns control.
use super::*;
use monty::{MontyRepl, ReplProgress};
use monty_types::{
    CallArgs, CompileOptions, ExcType, ExtFunctionResult, MontyException, MontyObject as Obj,
    NameLookupResult, PrintWriter, ResourceLimits, ResourceTracker,
};
use ruff_python_ast::{
    self as ast,
    visitor::{walk_expr, walk_stmt, Visitor},
};
use ruff_python_parser::parse_module;
use std::time::Duration;

const FUNCTIONS: &[&str] = &[
    "_write_guard",
    "reuse",
    "find",
    "wait",
    "_sdk_fetch",
    "_sdk_start",
    "_sdk_result",
    "lift_html",
    "requests",
    "fetch",
    "js",
    "screenshot",
    "navigate",
    "click",
    "fill",
    "select",
    "key",
    "press",
    "parallel_read",
    "scroll",
    "expect_url",
    "expect_text",
    "expect",
    "exists",
    "state",
    "read",
    "read_all",
    "read_lines",
    "table",
    "read_re",
    "brief",
    "done",
    "require",
];
const LIMIT: Duration = webjit_cdp::budget::PROGRAM;
const MAX_SOURCE: usize = 1024 * 1024;

/// One-line lookahead keeps compound tails (`else`, `except`, etc.) attached.
/// Ruff decides lexical/syntactic completeness, including brackets, triple-quoted
/// strings, f-strings and explicit backslash continuations. Blank lines never end a suite.
#[derive(Default)]
struct StatementChunks {
    pending: String,
    start: usize,
    lines: usize,
}
impl StatementChunks {
    fn push(&mut self, line: &str) -> Option<(usize, String)> {
        let trimmed = line.trim();
        let keyword = trimmed
            .split(|c: char| !c.is_ascii_alphanumeric() && c != '_')
            .next()
            .unwrap_or("");
        let tail = matches!(keyword, "else" | "elif" | "except" | "finally");
        let boundary = !line.starts_with(char::is_whitespace)
            && !trimmed.is_empty()
            && !trimmed.starts_with('#')
            && !tail
            && !self.pending.trim().is_empty()
            && parse_module(&self.pending).is_ok_and(|p| !p.syntax().body.is_empty());
        let ready = boundary.then(|| (self.start, std::mem::take(&mut self.pending)));
        if self.pending.is_empty() {
            self.start = self.lines + 1;
        }
        self.pending.push_str(line);
        self.pending.push('\n');
        self.lines += 1;
        ready
    }
    fn finish(&mut self) -> Option<(usize, String)> {
        (!self.pending.trim().is_empty()).then(|| (self.start, std::mem::take(&mut self.pending)))
    }
}

#[derive(Default)]
struct Imports {
    error: Option<String>,
}
impl Imports {
    fn check(&mut self, name: &str) {
        if !matches!(name, "re" | "json" | "math") {
            self.error = Some(format!(
                "ImportError: only re, json and math are allowed (got {name})"
            ));
        }
    }
}
impl<'a> Visitor<'a> for Imports {
    fn visit_stmt(&mut self, stmt: &'a ast::Stmt) {
        match stmt {
            ast::Stmt::Import(s) => {
                for alias in &s.names {
                    self.check(alias.name.as_str());
                }
            }
            ast::Stmt::ImportFrom(s) => {
                self.check(s.module.as_ref().map(|s| s.as_str()).unwrap_or(""));
                if s.level != 0 {
                    self.error = Some("ImportError: relative imports are disabled".into());
                }
            }
            _ => {}
        }
        walk_stmt(self, stmt);
    }
    fn visit_expr(&mut self, expr: &'a ast::Expr) {
        if let ast::Expr::Name(n) = expr {
            if matches!(n.id.as_str(), "eval" | "exec" | "__import__") {
                self.error = Some("RuntimeError: dynamic code is disabled".into());
            }
        }
        walk_expr(self, expr);
    }
}

fn arg<'a>(args: &'a CallArgs, index: usize, name: &str) -> Option<monty_types::ObjectRef<'a>> {
    args.arg(index).or_else(|| args.kwarg(name))
}
fn string(args: &CallArgs, index: usize, name: &str) -> Result<String, String> {
    arg(args, index, name)
        .and_then(|v| v.as_str().map(str::to_owned))
        .ok_or_else(|| format!("TypeError: {name} must be a string"))
}
fn boolean(args: &CallArgs, index: usize, name: &str, default: bool) -> Result<bool, String> {
    match arg(args, index, name) {
        None => Ok(default),
        Some(v) => v
            .as_bool()
            .ok_or_else(|| format!("TypeError: {name} must be a bool")),
    }
}
/// Only a literal document.querySelector(...).getAttribute(...) read can be softened.
/// Do not swallow exceptions from arbitrary JS: it may already have performed a write.
fn optional_attribute_read(expr: &str) -> Option<String> {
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

fn number(value: monty_types::ObjectRef<'_>) -> Result<f64, String> {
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

fn normalize_keys(keys: &str) -> String {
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

fn scroll_delta(value: Option<monty_types::ObjectRef<'_>>) -> Result<i64, String> {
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

fn exception(message: String) -> MontyException {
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

fn json_object(value: &serde_json::Value) -> Obj {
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
fn object_json(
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

fn node_dict(n: &webjit_core::Node, locale: &str) -> Obj {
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

impl Executor {
    async fn wait_host(&mut self, args: &CallArgs) -> Result<Obj, String> {
        // Positional strings can be text, accessibility targets or CSS selectors.
        // Keyword text/url retain their documented meanings.
        let text_arg = arg(args, 0, "text").filter(|v| v.type_name() != "NoneType");
        let url = arg(args, 1, "url")
            .filter(|v| v.type_name() != "NoneType")
            .map(|v| {
                v.as_str()
                    .map(str::to_owned)
                    .ok_or("TypeError: url must be a string")
            })
            .transpose()?;
        let numeric = text_arg
            .filter(|v| v.as_str().is_none())
            .map(number)
            .transpose()?;
        let text = text_arg.and_then(|v| v.as_str().map(str::to_owned));
        if text.is_some() && url.is_some() {
            return Err("TypeError: wait accepts one text, target or url condition".into());
        }
        let seconds = arg(args, 2, "timeout")
            .filter(|v| v.type_name() != "NoneType")
            .map(number)
            .transpose()?;
        let ms = args
            .kwarg("ms")
            .filter(|v| v.type_name() != "NoneType")
            .map(number)
            .transpose()?;
        if numeric.is_some() as u8 + seconds.is_some() as u8 + ms.is_some() as u8 > 1 {
            return Err("TypeError: specify one wait duration: seconds, timeout or ms".into());
        }
        let duration = numeric
            .or(seconds)
            .or(ms.map(|n| n / 1000.0))
            .unwrap_or(self.expect_wait.as_secs_f64())
            .min(self.expect_wait.as_secs_f64());
        let budget = webjit_cdp::budget::scaled(Duration::from_secs_f64(duration));
        let deadline = Instant::now() + budget;
        if text.is_none() && url.is_none() {
            // A bare wait is readiness, never evidence of text, absence or a count.
            if budget.is_zero() {
                return Ok(Obj::bool(true));
            }
            tokio::time::timeout_at(deadline.into(), self.ready("wait", "page"))
                .await
                .map_err(|_| "TimeoutError: wait exceeded the readiness budget".to_string())??;
            self.tree = None;
            return Ok(Obj::bool(true));
        }
        let target = if args.arg(0).is_some() {
            text.as_deref()
                .and_then(|t| crate::parse_target(t).ok())
                .filter(|t| {
                    t.r#ref.is_some()
                        || matches!(
                            t.role.as_str(),
                            "button"
                                | "link"
                                | "textbox"
                                | "heading"
                                | "combobox"
                                | "checkbox"
                                | "radio"
                                | "main"
                                | "form"
                                | "article"
                                | "dialog"
                                | "list"
                                | "listitem"
                                | "table"
                                | "row"
                                | "cell"
                                | "paragraph"
                                | "status"
                        )
                })
        } else {
            None
        };
        let css = args.arg(0).is_some()
            && target.is_none()
            && text.as_ref().is_some_and(|t| {
                t.starts_with(['#', '.', '['])
                    || t.contains('>')
                    || t.contains('[')
                    || matches!(
                        t.as_str(),
                        "input"
                            | "textarea"
                            | "select"
                            | "time"
                            | "body"
                            | "div"
                            | "span"
                            | "h1"
                            | "h2"
                            | "a"
                    )
            });
        loop {
            let surface = self.surface.clone();
            let needle = url.as_ref().or(text.as_ref()).unwrap();
            let check = async {
                if url.is_some() {
                    let value = self.env(surface.url()).await?;
                    Ok(if needle.contains('*') {
                        crate::glob::matches(needle, &value)
                    } else {
                        value.contains(needle)
                    })
                } else if css {
                    Ok(!self.env(surface.find_css(needle)).await?.is_empty())
                } else {
                    let tree = self.env(surface.tree()).await?;
                    Ok(if let Some(t) = &target {
                        self.resolve_action(&tree, t).is_ok()
                    } else {
                        tree.root.text().contains(needle)
                    })
                }
            };
            let met: Result<bool, String> = if budget.is_zero() {
                check.await
            } else {
                tokio::time::timeout_at(deadline.into(), check)
                    .await
                    .map_err(|_| "TimeoutError: wait exceeded the readiness budget".to_string())?
            };
            if met? {
                self.guards.push(format!(
                    "wait {} {needle:?}",
                    if url.is_some() { "url" } else { "text/target" }
                ));
                self.tree = None;
                return Ok(Obj::bool(true));
            }
            if Instant::now() >= deadline {
                return Err(format!(
                    "TimeoutError: wait timeout: condition not met after {duration}s"
                ));
            }
            self.env(
                self.surface
                    .clone()
                    .wait_for_change(deadline.saturating_duration_since(Instant::now())),
            )
            .await?;
        }
    }

    fn remember_json_urls(&self, value: &serde_json::Value, base: &str) {
        match value {
            serde_json::Value::String(s)
                if s.starts_with("http://") || s.starts_with("https://") || s.starts_with('/') =>
            {
                self.remember_hrefs(&format!("link -> {s}"), base)
            }
            serde_json::Value::Array(a) => {
                for v in a {
                    self.remember_json_urls(v, base);
                }
            }
            serde_json::Value::Object(o) => {
                for v in o.values() {
                    self.remember_json_urls(v, base);
                }
            }
            _ => (),
        }
    }

    async fn python_host(
        &mut self,
        name: &str,
        args: &CallArgs,
        vars: &mut HashMap<String, String>,
    ) -> Result<Obj, String> {
        if matches!(
            name,
            "navigate"
                | "click"
                | "fill"
                | "select"
                | "press"
                | "key"
                | "scroll"
                | "fetch"
                | "_sdk_fetch"
                | "js"
        ) {
            self.action_serial += 1;
        }
        let dom_write = matches!(name, "click" | "fill" | "select" | "key" | "press");
        let dom_contract = if dom_write {
            let tree = self.surface.tree().await.map_err(surface_error)?;
            let raw = arg(args, 0, "target")
                .and_then(|v| v.as_str().map(str::to_owned))
                .unwrap_or_default();
            let resolved = crate::parse_target(&raw)
                .ok()
                .and_then(|t| self.resolve_write(&tree, &t).ok().map(|(n, _)| n.r#ref));
            let resolved = if name == "fill" {
                match resolved {
                    Some(r) => Some(self.env(self.surface.clone().fill_control(r)).await?),
                    None => None,
                }
            } else {
                resolved
            };
            let target = resolved.and_then(|r| webjit_core::canonical(&tree, r));
            if target.is_none() && !matches!(name, "key" | "press") {
                if self.writes.expected.is_some() {
                    let reason = "write target cannot be resolved on the live page; inspect the brief and repair the program".to_owned();
                    self.writes.failed = Some(reason.clone());
                    return Err(reason);
                }
                None
            } else {
                let identity = serde_json::json!([
                    name,
                    tree.url,
                    write_contract::digest(&write_contract::node_value(&tree.root)),
                    target.as_ref().map(target_text).unwrap_or(raw),
                    args.args()
                        .skip(1)
                        .map(|v| object_json(v, 0).unwrap_or_default())
                        .collect::<Vec<_>>(),
                    args.kwargs()
                        .filter(|(k, _)| k.as_str() != Some("target"))
                        .map(|(k, v)| (k.to_string(), object_json(v, 0).unwrap_or_default()))
                        .collect::<std::collections::BTreeMap<_, _>>()
                ]);
                let before = target
                    .as_ref()
                    .and_then(|t| webjit_core::resolve(&tree, t).ok())
                    .map(write_contract::node_value);
                Some((
                    self.before_write(identity, false)?,
                    tree.url,
                    target,
                    before,
                    write_contract::node_value(&tree.root),
                ))
            }
        } else {
            None
        };
        let action_kind = if name == "press" { "key" } else { name };
        let action_count = self.action_outcomes.len();
        let observation_count = self.evidence_log.len();
        let value = match self.python_host_inner(name, args, vars).await {
            Ok(value) => {
                if matches!(
                    name,
                    "navigate" | "click" | "fill" | "select" | "key" | "press" | "scroll"
                ) {
                    self.pending_action_error = None;
                }
                value
            }
            Err(error)
                if matches!(
                    name,
                    "click" | "fill" | "select" | "key" | "press" | "scroll"
                ) && self.action_outcomes.len() > action_count
                    && self.action_outcomes.last().is_some_and(|o| {
                        o["kind"] == action_kind && o["outcome"] == "no_effect"
                    }) =>
            {
                self.pending_action_error = Some(error);
                json_object(self.action_outcomes.last().unwrap())
            }
            Err(error) => {
                if (error.contains("pending_render") || error.contains("reason=budget"))
                    && self.evidence_log.len() == observation_count
                {
                    let target = arg(args, 0, "target")
                        .and_then(|v| v.as_str())
                        .unwrap_or("document");
                    self.record_observation(
                        name,
                        target,
                        "",
                        Some(if error.contains("reason=budget") {
                            "budget"
                        } else {
                            "pending_render"
                        }),
                    );
                }
                if self.writes.expected.is_some()
                    && (name.starts_with("expect") || name == "require" || dom_write)
                {
                    self.writes.failed = Some(error.clone());
                }
                return Err(error);
            }
        };
        if dom_write && dom_contract.is_none() {
            // An off-tree target may be usable through CSS, but lacks a stable contract.
            self.writes.attempted = true;
            self.writes.reports.push(serde_json::json!({"effect":null}));
        }
        if let Some((key, url, target, before, document)) = dom_contract {
            let tree = self.surface.tree().await.map_err(surface_error)?;
            let after = target
                .as_ref()
                .and_then(|t| webjit_core::resolve(&tree, t).ok())
                .map(write_contract::node_value);
            if let Some(report) = self
                .action_outcomes
                .iter_mut()
                .skip(action_count)
                .find(|r| r["kind"] == action_kind)
            {
                report["control_changed"] = serde_json::json!(after != before);
            }
            let effect = if tree.url != url {
                serde_json::json!({"url":tree.url})
            } else if after != before {
                serde_json::json!({"target":target.map(|t| target_text(&t)),"value_hash":write_contract::digest(&serde_json::json!(after))})
            } else if write_contract::node_value(&tree.root) != document {
                serde_json::json!({"document_hash":write_contract::digest(&write_contract::node_value(&tree.root))})
            } else {
                serde_json::Value::Null
            };
            self.after_write(key, effect)?;
        }
        if matches!(
            name,
            "read"
                | "read_all"
                | "read_lines"
                | "table"
                | "read_re"
                | "exists"
                | "state"
                | "fetch"
                | "brief"
                | "parallel_read"
        ) {
            let json = object_json(value.as_ref(), 0)?;
            let target = arg(args, 0, if name == "fetch" { "url" } else { "target" })
                .and_then(|v| v.as_str().map(str::to_owned))
                .unwrap_or_else(|| "document".into());
            let text = if name == "exists" {
                self.tree
                    .as_ref()
                    .map(|t| t.root.prose())
                    .unwrap_or_default()
            } else {
                crate::grounding::text(&json)
            };
            let reason = if name == "fetch"
                && (json["truncated"] == true || json["encoding_errors"] == true)
            {
                Some("budget")
            } else if name == "brief" && text.contains("completeness=partial") {
                Some(if text.contains("reason=partial_tree") {
                    "partial_tree"
                } else if text.contains("reason=pending_render") {
                    "pending_render"
                } else {
                    "budget"
                })
            } else {
                None
            };
            self.record_observation(name, &target, &text, reason);
        }
        if matches!(
            name,
            "read"
                | "read_all"
                | "read_lines"
                | "table"
                | "read_re"
                | "parallel_read"
                | "state"
                | "exists"
                | "fetch"
                | "requests"
                | "js"
                | "brief"
                | "_sdk_result"
        ) {
            if let Ok(json) = object_json(value.as_ref(), 0) {
                self.evidence.push(crate::grounding::text(&json));
            }
        }
        Ok(value)
    }

    async fn python_host_inner(
        &mut self,
        name: &str,
        args: &CallArgs,
        vars: &mut HashMap<String, String>,
    ) -> Result<Obj, String> {
        if name == "_write_guard" {
            let passed = boolean(args, 0, "passed", false)?;
            if !passed {
                self.writes.failed = Some(
                    "a preceding live assertion failed; inspect the brief and repair the program"
                        .into(),
                );
            }
            return Ok(json_object(&serde_json::json!(passed)));
        }
        if name == "reuse" {
            return Box::pin(self.reuse_host(args)).await;
        }
        let names: &[&str] = match name {
            "find" => &["query", "by"],
            "wait" => &["text", "url", "timeout", "ms"],
            "_sdk_start" => &["id", "values"],
            "_sdk_fetch" => &["id", "url", "method", "body"],
            "_sdk_result" => &["id", "rows"],
            "lift_html" => &["html", "url"],
            "requests" => &["filter"],
            "fetch" => &["url", "method", "body", "headers", "allow_write", "again"],
            "js" => &["expr"],
            "navigate" => &["url"],
            "click" | "read" | "read_all" | "read_lines" | "table" | "exists" | "state" => {
                &["target"]
            }
            "fill" => &["target", "text", "submit"],
            "select" => &["target", "value"],
            "key" | "press" => &["name"],
            "parallel_read" => &["urls", "target"],
            "scroll" => &["dy"],
            "expect_url" => &["glob"],
            "expect_text" => &["s", "present"],
            "expect" => &["target", "present"],
            "read_re" => &["pattern"],
            "done" => &["answer", "proved"],
            "require" => &["requirement"],
            "brief" | "screenshot" => &[],
            _ => return Err(format!("NameError: unknown host function {name}")),
        };
        if args.args().len() > names.len() {
            return Err(format!("TypeError: too many arguments for {name}"));
        }
        for (key, _) in args.kwargs() {
            let key = key.as_str().unwrap_or("");
            if !names.contains(&key)
                || names
                    .iter()
                    .position(|n| *n == key)
                    .is_some_and(|i| args.arg(i).is_some())
            {
                return Err(format!("TypeError: unexpected or duplicate argument {key}"));
            }
        }
        let s = |i| string(args, i, names[i]);
        let target = || crate::parse_target(&s(0)?).map_err(|e| e.to_string());
        if matches!(
            name,
            "click"
                | "fill"
                | "select"
                | "read"
                | "read_all"
                | "read_lines"
                | "table"
                | "state"
                | "expect"
        ) {
            self.failure_target = target().ok().map(|target| {
                target
                    .r#ref
                    .and_then(|id| self.brief_refs.lock().unwrap().get(&id).cloned())
                    .map(|(role, name)| Target {
                        role: role.clone(),
                        name: name.clone(),
                        ..Default::default()
                    })
                    .unwrap_or(target)
            });
        } else if name == "read_re" {
            self.failure_target = Some(Target {
                name: s(0)?,
                ..Default::default()
            });
        }
        if name == "parallel_read" {
            let urls: Vec<String> = serde_json::from_value(object_json(
                arg(args, 0, "urls").ok_or("urls required")?,
                0,
            )?)
            .map_err(|_| "urls must be a list of strings")?;
            let target = crate::parse_target(&s(1)?).map_err(|e| e.to_string())?;
            let values = self.parallel_read(&urls, &target).await?;
            let key = format!(
                "read{}",
                vars.keys().filter(|k| k.starts_with("read")).count() + 1
            );
            vars.insert(key, serde_json::to_string(&values).unwrap());
            return Ok(Obj::list(values.into_iter().map(Obj::string)));
        }
        if name == "find" {
            let query = s(0)?;
            let by = arg(args, 1, "by")
                .map(|_| s(1))
                .transpose()?
                .unwrap_or_else(|| "text".into());
            let refs = self.find_refs(&query, &by).await?;
            return Ok(json_object(&serde_json::json!(refs
                .iter()
                .map(|r| format!("e{r}"))
                .collect::<Vec<_>>())));
        }
        if name == "wait" {
            return self.wait_host(args).await;
        }
        if name == "require" {
            // Legacy declarations are context, never proof of a fact.
            let _ = s(0)?;
            return Ok(Obj::none());
        }
        if name == "done" {
            let _profile = webjit_settle::profile::span("grounding");
            if let Some(error) = &self.pending_action_error {
                return Err(error.clone());
            }
            let value = arg(args, 0, "answer")
                .map(|v| object_json(v, 0))
                .transpose()?
                .unwrap_or_default();
            if value.is_null() {
                return Err(
                    "done requires a non-empty answer; provide the result from live reads".into(),
                );
            }
            let answer = value
                .as_str()
                .map(str::to_owned)
                .unwrap_or_else(|| value.to_string());
            if answer.trim().is_empty() {
                return Err(
                    "done requires a non-empty answer; provide the result from live reads".into(),
                );
            }
            self.count_evidence(&answer)?;
            self.unverified =
                crate::grounding::unverified(&answer, &self.task, &self.evidence, &self.guards);
            if self.unverified.is_empty() {
                self.proof_summary = Some(std::collections::BTreeMap::from([(
                    "automatic grounding".into(),
                    "read".into(),
                )]));
            }
            return Ok(Obj::string(answer));
        }
        if name == "_sdk_start" {
            let id = s(0)?;
            let endpoint = self.sdk.as_ref().ok_or("no SDK loaded")?.endpoint(&id)?;
            let values = arg(args, 1, "values")
                .map(|v| object_json(v, 0))
                .transpose()?
                .unwrap_or_default();
            self.sdk_events.push(serde_json::json!({"id":id,"function":endpoint["function"],"args":values,"success":false}));
            if values
                .as_array()
                .into_iter()
                .flatten()
                .any(|v| v == "__ARG_MISSING__")
            {
                return Err(format!(
                    "SDK missing arguments: {}",
                    crate::sdk::argument_help(endpoint)
                ));
            }
            return Ok(Obj::none());
        }
        if name == "_sdk_fetch" {
            let id = s(0)?;
            let url = s(1)?;
            let method = s(2)?;
            let sdk = self.sdk.as_ref().ok_or("no SDK loaded")?;
            sdk.authorize(&id, &url, &method).map_err(|e| {
                format!(
                    "{e}; allowed observed origins: {}",
                    sdk.allowed_origins().join(", ")
                )
            })?;
            let body = arg(args, 3, "body")
                .map(|v| object_json(v, 0))
                .transpose()?
                .unwrap_or_default();
            self.sdk.as_ref().unwrap().authorize_body(&id, &body)?;
            self.sdk_calls += 1;
            let surface = self.surface.clone();
            let (mut headers, options) = self.sdk.as_ref().unwrap().replay_options(&id, &url)?;
            if !body.is_null() && headers.get("content-type").is_none() {
                headers["content-type"] = serde_json::json!("application/json");
            }
            let response = self
                .env(surface.sdk_fetch(&url, &method, body, headers, options))
                .await?;
            crate::sdk::complete_response(&response)?;
            let status = response["status"].as_u64().unwrap_or(0);
            let response = if (200..300).contains(&status) {
                serde_json::json!({"_sdk_http":status,"value":response["body"]})
            } else {
                serde_json::json!({"_sdk_http":status,"error":format!("SDK HTTP {status}; body: {}", response["body"].to_string().chars().take(200).collect::<String>())})
            };
            let value = if let Some(status) = response.get("_sdk_http") {
                if let Some(event) = self.sdk_events.last_mut() {
                    event["http_status"] = status.clone();
                }
                if let Some(error) = response.get("error").and_then(|v| v.as_str()) {
                    return Err(format!(
                        "{error}; allowed observed origins: {}",
                        self.sdk.as_ref().unwrap().allowed_origins().join(", ")
                    ));
                }
                response["value"].clone()
            } else {
                response
            }; // Surface test doubles may supply the decoded response directly.
            self.sdk_responses.insert(id, (url, value.clone()));
            return Ok(json_object(&value));
        }
        if name == "lift_html" {
            let html = s(0)?;
            let url = s(1)?;
            let expr = format!(
                "({})({}, {})",
                include_str!("lift_html.js"),
                serde_json::json!(html),
                serde_json::json!(url)
            );
            let surface = self.surface.clone();
            let id = self
                .sdk_responses
                .iter()
                .find(|(_, (u, v))| u == &url && v.as_str() == Some(&html))
                .map(|(id, _)| id.clone())
                .ok_or("HTML lift must use the fetched SDK response")?;
            let value = self.env(surface.js(&expr)).await?;
            self.sdk_responses.insert(id, (url, value.clone()));
            return Ok(json_object(&value));
        }
        if name == "_sdk_result" {
            let id = s(0)?;
            let endpoint = self.sdk.as_ref().ok_or("no SDK loaded")?.endpoint(&id)?;
            let (_, response) = self
                .sdk_responses
                .remove(&id)
                .ok_or("SDK result requires a live fetch in this run")?;
            let mut value = crate::sdk::rows(endpoint, &response)?;
            let warning = crate::sdk::validate(&response, &endpoint["response_schema"], "$")
                .err()
                .or_else(|| {
                    (!endpoint["graphql"].is_null()
                        && response["errors"].as_array().is_some_and(|a| !a.is_empty()))
                    .then(|| "SDK GraphQL response contains errors".to_owned())
                });
            let claimed = arg(args, 1, "rows")
                .map(|v| object_json(v, 0))
                .transpose()?
                .ok_or("missing SDK rows")?;
            if !claimed.is_null() && value != claimed {
                return Err("SDK result differs from fetched response".into());
            }
            if let Some(warning) = &warning {
                self.sdk_warnings.push(format!(
                    "{}: {warning}",
                    endpoint["function"].as_str().unwrap_or(&id)
                ));
                if let Some(rows) = value.as_array_mut() {
                    for row in rows {
                        row["_schema_warning"] = serde_json::json!(warning);
                    }
                }
            }
            if let Some(event) = self.sdk_events.iter_mut().rev().find(|e| e["id"] == id) {
                event["success"] = serde_json::json!(true);
                event["rows"] = serde_json::json!(value.as_array().map_or(0, Vec::len));
                event["schema_warning"] = serde_json::json!(warning);
            }
            let key = format!(
                "sdk{}",
                vars.keys().filter(|k| k.starts_with("sdk")).count() + 1
            );
            vars.insert(key, value.to_string());
            let base = self.env(self.surface.clone().url()).await?;
            self.remember_json_urls(&value, &base);
            return Ok(json_object(&value));
        }
        if matches!(name, "requests" | "fetch" | "js") {
            let surface = self.surface.clone();
            let mut value = match name {
                "requests" => {
                    let filter = match arg(args, 0, "filter") {
                        None => None,
                        Some(v) if v.type_name() == "NoneType" => None,
                        Some(_) => Some(s(0)?),
                    };
                    self.env(surface.requests(filter.as_deref())).await?
                }
                "js" => {
                    self.tree = None;
                    let expr = s(0)?;
                    let safe_expr = optional_attribute_read(&expr).unwrap_or_else(|| expr.clone());
                    let value = self.env(surface.js(&safe_expr)).await?;
                    if value.is_null() {
                        self.sdk_warnings
                            .push("js read returned None (missing node or value)".into());
                    }
                    value
                }
                _ => {
                    let method = if arg(args, 1, "method").is_some() {
                        s(1)?
                    } else {
                        "GET".into()
                    };
                    let body = arg(args, 2, "body")
                        .map(|v| object_json(v, 0))
                        .transpose()?
                        .unwrap_or(serde_json::Value::Null);
                    let headers = arg(args, 3, "headers")
                        .map(|v| object_json(v, 0))
                        .transpose()?
                        .unwrap_or(serde_json::Value::Null);
                    if !headers.is_null()
                        && !headers
                            .as_object()
                            .is_some_and(|h| h.values().all(serde_json::Value::is_string))
                    {
                        return Err("TypeError: headers must be a dict of strings".into());
                    }
                    self.tree = None;
                    let fetch_url = self.env(surface.url()).await?;
                    let mut fetch_url = url::Url::parse(&fetch_url)
                        .and_then(|u| u.join(&s(0).unwrap_or_default()))
                        .map_err(|e| e.to_string())?;
                    fetch_url.set_fragment(None);
                    let mut canonical_body = body
                        .as_str()
                        .and_then(|s| serde_json::from_str::<serde_json::Value>(s).ok())
                        .unwrap_or_else(|| body.clone());
                    canonical_body.sort_all_objects();
                    let write = crate::sdk_fetch::is_write(fetch_url.as_str(), &method, &body);
                    let contract = if write {
                        Some(self.before_write(
                            serde_json::json!([
                                "fetch",
                                fetch_url.as_str(),
                                method.to_uppercase(),
                                canonical_body.clone()
                            ]),
                            boolean(args, 5, "again", false)?,
                        )?)
                    } else {
                        None
                    };
                    crate::sdk_fetch::guard_write(
                        vars,
                        fetch_url.as_str(),
                        &method,
                        &body,
                        boolean(args, 4, "allow_write", false)?,
                        boolean(args, 5, "again", false)?,
                    )?;
                    let response = self
                        .env(surface.fetch(
                            &s(0)?,
                            &method,
                            body,
                            headers,
                            boolean(args, 4, "allow_write", false)?,
                        ))
                        .await?;
                    if let Some(key) = contract {
                        self.after_write(key, if response["status"].as_u64().is_some() && response["truncated"] != true {
                            serde_json::json!({"status":response["status"],"shape":write_contract::shape(&response["body"])})
                        } else { serde_json::Value::Null })?;
                    }
                    let graph = if canonical_body.get("query").is_some() {
                        canonical_body
                    } else {
                        crate::sdk_fetch::url_graphql(fetch_url.as_str())
                    };
                    let query = graph["query"].as_str().unwrap_or("");
                    let mutation = graphql_parser::parse_query::<String>(query)
                        .ok()
                        .is_some_and(|doc| {
                            doc.definitions.iter().any(|d| {
                                matches!(
                                    d,
                                    graphql_parser::query::Definition::Operation(
                                        graphql_parser::query::OperationDefinition::Mutation(_)
                                    )
                                )
                            })
                        });
                    self.record_action(serde_json::json!({"kind":"fetch", "write":write,
                        "allow_write":boolean(args, 4, "allow_write", false)?, "mutation":mutation}));
                    response
                }
            };
            if name == "fetch" {
                let reason = (value["truncated"] == true || value["encoding_errors"] == true)
                    .then_some("budget");
                value["completeness"] = completeness(reason);
            }
            let key = format!(
                "read{}",
                vars.keys().filter(|k| k.starts_with("read")).count() + 1
            );
            vars.insert(key, value.to_string());
            return Ok(json_object(&value));
        }

        // Reads are snapshots of live state, including changes made by page scripts.
        if matches!(
            name,
            "exists" | "state" | "read" | "read_all" | "read_lines" | "table" | "read_re"
        ) {
            self.tree = None;
        }
        if matches!(name, "exists" | "state") {
            let t = target()?;
            self.ready(name, &s(0)?).await?;
            self.observe().await?;
            self.rendered_tree(name, &s(0)?)?;
            if let Some(id) = t.r#ref {
                if let Some(canonical) = webjit_core::canonical(self.tree.as_ref().unwrap(), id) {
                    self.canon.insert(id, canonical);
                }
            }
            if name == "exists"
                && self
                    .resolve_action(self.tree.as_ref().unwrap(), &t)
                    .is_err()
            {
                self.incomplete_tree(name, &s(0)?)?;
                self.count_evidence("No matches")?;
            }
            let locale = self.env(self.surface.clone().locale()).await?;
            let resolved = self.resolve_action(self.tree.as_ref().unwrap(), &t);
            return if name == "exists" {
                Ok(Obj::bool(resolved.is_ok()))
            } else {
                resolved
                    .map(|n| node_dict(n, &locale))
                    .map_err(surface_error)
            };
        }
        if matches!(
            name,
            "read" | "read_all" | "read_lines" | "table" | "read_re"
        ) {
            if let Some(read_tree) = self.read_tree.clone() {
                let selected = if matches!(name, "read" | "read_lines" | "table")
                    || (name == "read_all" && target()?.r#ref.is_some())
                {
                    let mut t = target()?;
                    if t.r#ref
                        .is_some_and(|r| self.brief_refs.lock().unwrap().contains_key(&r))
                    {
                        let tree = self.env(self.surface.clone().tree()).await?;
                        let node = self.resolve_action(&tree, &t).map_err(surface_error)?;
                        t.r#ref = Some(node.r#ref);
                    }
                    Some(t)
                } else {
                    None
                };
                // A custom surface may report a transient generation change. Await
                // activity before retrying it; exhausted browser budgets are terminal.
                let deadline = Instant::now() + webjit_cdp::budget::scaled(self.expect_wait);
                let mut snapshot = self.env(read_tree(selected.clone())).await;
                while snapshot
                    .as_ref()
                    .err()
                    .is_some_and(|e| e.contains("pending_render") && !e.contains("budget"))
                    && Instant::now() < deadline
                {
                    let surface = self.surface.clone();
                    let retry =
                        async {
                            self.env(surface.wait_for_change(
                                deadline.saturating_duration_since(Instant::now()),
                            ))
                            .await?;
                            self.env(read_tree(selected.clone())).await
                        };
                    snapshot = match tokio::time::timeout_at(deadline.into(), retry).await {
                        Ok(result) => result,
                        Err(_) => Err("incomplete pending_render: read exhausted the readiness budget; retry after content renders".into()),
                    };
                }
                match snapshot {
                    Ok(tree) => self.tree = Some(tree),
                    Err(error) => {
                        let reason = if error.contains("pending_render") {
                            "pending_render"
                        } else {
                            "partial_tree"
                        };
                        self.record_observation(name, &s(0)?, "", Some(reason));
                        return Err(error);
                    }
                }
            } else {
                self.ready(name, &s(0)?).await?;
                self.observe().await?;
                // find(css) expands a complete physical subtree even when the
                // surrounding overview remains partial. Certify that scope only.
                if matches!(name, "read" | "read_lines" | "table")
                    && self
                        .tree
                        .as_ref()
                        .unwrap()
                        .root
                        .states
                        .iter()
                        .any(|s| s == "partial")
                {
                    let target = target()?;
                    if let Ok(node) = resolve_read(self.tree.as_ref().unwrap(), &target) {
                        if self.queried_css.contains_key(&node.r#ref)
                            && !node.walk().any(|n| n.states.iter().any(|s| s == "partial"))
                        {
                            let node = node.clone();
                            self.tree.as_mut().unwrap().root = node;
                        }
                    }
                }
                self.incomplete_tree(name, &s(0)?)?;
            }
            let tree = self.tree.as_ref().unwrap();
            let page = regex::Regex::new(r"(?i)page\s+(\d+)\s+of\s+\d+").unwrap();
            if let Some(c) = page.captures(&tree.root.prose()) {
                self.collection_pages.insert(format!(
                    "{}#{}",
                    tree.url.split('?').next().unwrap_or(&tree.url),
                    &c[1]
                ));
            }
        }
        let mut read = false;
        let stmt = match name {
            "screenshot" => Stmt::Screenshot,
            "navigate" => Stmt::Navigate { url: s(0)? },
            "click" => Stmt::Click { target: target()? },
            "fill" => Stmt::Fill {
                target: target()?,
                text: s(1)?,
                submit: boolean(args, 2, "submit", false)?,
            },
            "select" => Stmt::Select {
                target: target()?,
                value: s(1)?,
            },
            "key" | "press" => Stmt::Key {
                keys: normalize_keys(&s(0)?),
            },
            "scroll" => Stmt::Scroll {
                dy: scroll_delta(arg(args, 0, "dy"))?,
            },
            "expect_url" | "expect_text" | "expect" => Stmt::Expect {
                url: if name == "expect_url" {
                    Some(s(0)?)
                } else {
                    None
                },
                text: if name == "expect_text" {
                    Some(s(0)?)
                } else {
                    None
                },
                target: if name == "expect" {
                    Some(target()?)
                } else {
                    None
                },
                absent: !boolean(args, 1, "present", true)?,
            },
            "read" | "read_all" | "read_lines" | "table" | "read_re" => {
                read = true;
                Stmt::Read {
                    var: "value".into(),
                    target: if name != "read_re" {
                        Some(target()?)
                    } else {
                        None
                    },
                    pattern: if name == "read_re" { Some(s(0)?) } else { None },
                    all: name == "read_all",
                    lines: false,
                }
            }
            "brief" => return Ok(Obj::string(self.brief().await)),
            "done" => return Ok(Obj::string(s(0)?)),
            _ => unreachable!(),
        };
        if name == "read_re" {
            let pattern = s(0)?;
            let re = regex::RegexBuilder::new(&pattern)
                .case_insensitive(true)
                .dot_matches_new_line(true)
                .build()
                .map_err(|e| format!("RegexError: {e}"))?;
            let prose = self.tree.as_ref().unwrap().root.prose();
            if re
                .captures(&prose)
                .and_then(|m| m.get(if re.captures_len() > 1 { 1 } else { 0 }))
                .is_none()
            {
                self.record_observation(name, &pattern, "", None);
                self.sdk_warnings
                    .push(format!("read_re {pattern:?}: no match; returned None"));
                return Ok(Obj::none());
            }
        }
        let value = self.primitive(&stmt).await?.unwrap_or_default();
        if matches!(name, "read" | "read_all" | "read_lines" | "table") {
            let t = target()?;
            let tree = self.tree.as_ref().unwrap();
            let node = self.resolve_read_target(tree, &t).map_err(surface_error)?;
            if t.r#ref.is_some_and(|r| r != node.r#ref) {
                let id = node.r#ref;
                if let Some(c) = webjit_core::canonical(tree, id) {
                    self.repaired_targets.insert(self.call_position, c);
                }
                self.action_outcomes
                    .push(serde_json::json!({"kind":name,"target":target_text(&t),
                    "outcome":"observed","repaired":format!("{} -> e{id}", target_text(&t))}));
            }
        }
        if read {
            if let Stmt::Read {
                target: Some(t), ..
            } = &stmt
            {
                if let Some(id) = t.r#ref {
                    if let Some(canonical) = webjit_core::canonical(self.tree.as_ref().unwrap(), id)
                    {
                        self.canon.insert(id, canonical);
                    }
                }
            }
        }
        if !read {
            if stmt.is_action() || matches!(stmt, Stmt::Navigate { .. }) {
                return Ok(self
                    .action_outcomes
                    .last()
                    .map(json_object)
                    .unwrap_or_else(Obj::none));
            }
            return Ok(Obj::none());
        }
        let key = format!(
            "read{}",
            vars.keys().filter(|k| k.starts_with("read")).count() + 1
        );
        vars.insert(key.clone(), value.clone());
        if name == "read_all" {
            let t = target()?;
            let tree = self.tree.as_ref().unwrap();
            let mut values = Vec::new();
            for i in 0..tree.root.walk().count() {
                if i > 0 && t.r#ref.is_some() {
                    break;
                }
                let t = Target {
                    index: i,
                    ..t.clone()
                };
                match self.resolve_read_target(tree, &t) {
                    Ok(n) => values.push(Obj::string(n.text())),
                    Err(_) => break,
                }
            }
            return Ok(Obj::list(values));
        }
        if name == "table" {
            let t = target()?;
            let tree = self.tree.as_ref().unwrap();
            let node = self.resolve_read_target(tree, &t).map_err(surface_error)?;
            let rows = self.env(self.surface.clone().table(node.r#ref)).await?;
            vars.insert(key, rows.to_string());
            return Ok(json_object(&rows));
        }
        if name == "read_lines" {
            let locale = self.env(self.surface.clone().locale()).await?;
            let t = target()?;
            let tree = self.tree.as_ref().unwrap();
            let node = self.resolve_read_target(tree, &t).map_err(surface_error)?;
            for n in node.walk() {
                if let Some(href) = &n.href {
                    self.remember_hrefs(&format!("link -> {href}"), &tree.url);
                }
            }
            let rows = Obj::list(
                node.walk()
                    .filter(|n| {
                        !n.name.is_empty()
                            || n.value.is_some()
                            || n.href.is_some()
                            || n.is_control()
                            || !n.states.is_empty()
                    })
                    .map(|n| node_dict(n, &locale)),
            );
            vars.insert(key, object_json(rows.as_ref(), 0)?.to_string());
            return Ok(rows);
        }
        Ok(Obj::string(value))
    }

    /// Python statements execute in one persistent session with a total wall deadline.
    pub async fn run_python(&mut self, source: &str) -> Outcome {
        if self.reuse.depth == 0 {
            self.writes.reports.clear();
            self.writes.seen.clear();
            self.writes.failed = None;
            self.writes.attempted = false;
        }
        let mut lines = source.lines();
        self.begin_evidence_run();
        self.sdk_responses.clear();
        let limit = LIMIT;
        let deadline = Instant::now() + limit;
        let limits = ResourceLimits {
            max_memory: Some(64 * 1024 * 1024),
            max_feed_duration: Some(limit),
            max_turn_duration: Some(limit),
            ..ResourceLimits::default()
        };
        let mut repl = Some(MontyRepl::new(
            "program.py",
            ResourceTracker::new(limits),
            CompileOptions::default(),
        ));
        let mut chunks = StatementChunks::default();
        let mut vars = HashMap::new();
        let mut step = 1;
        let mut bytes = 0;
        let mut completed_lines = 0;
        let mut chunk_actions = self.action_serial;
        let line_offsets: Vec<_> = std::iter::once(0)
            .chain(source.match_indices('\n').map(|(i, _)| i + 1))
            .collect();
        let mut feeds = HashMap::new();
        let mut feed_index = 0;
        let result: Result<String, String> = tokio::time::timeout_at(deadline.into(), async {
            if source.len() > MAX_SOURCE {
                return Err("MemoryError: program source exceeds 1 MiB".into());
            }
            // Parse the complete module before even its first navigation/write.
            let parsed = parse_module(source).map_err(|e| format!("SyntaxError: {e}"))?;
            let mut imports = Imports::default();
            imports.visit_body(&parsed.syntax().body);
            if let Some(error) = imports.error {
                return Err(error);
            }
            let plan = super::validation::ValidationPlan::collect(&parsed.syntax().body, source);
            match repl
                .take()
                .unwrap()
                .feed_start(include_str!("prelude.py"), vec![], PrintWriter::Disabled)
                .map_err(|e| format!("Python prelude: {}", e.error))?
            {
                ReplProgress::Complete { repl: next, .. } => repl = Some(next),
                _ => return Err("Python prelude did not complete".into()),
            }
            feed_index += 1;
            if !self.sdk_loaded {
                let url = match self.sdk_url.clone() {
                    Some(url) => url,
                    None => self.env(self.surface.clone().url()).await?,
                };
                self.sdk = crate::sdk::Sdk::from_user_dir(&url)?;
                self.sdk_loaded = true;
            }
            if let Some(sdk) = &self.sdk {
                let inputs: Vec<(String, Obj)> = FUNCTIONS
                    .iter()
                    .map(|n| (n.to_string(), Obj::function(n.to_string(), None)))
                    .collect();
                let state = repl
                    .take()
                    .unwrap()
                    .feed_start(&sdk.source, inputs, PrintWriter::Disabled)
                    .map_err(|e| format!("SDK prelude: {}", e.error))?;
                match state {
                    ReplProgress::Complete { repl: next, .. } => repl = Some(next),
                    _ => return Err("SDK prelude must only define functions".into()),
                }
                feed_index += 1;
            }
            loop {
                if Instant::now() >= deadline {
                    return Err("TimeoutError: program exceeded 60 s".into());
                }
                let line = lines.next();
                let end = line.is_none();
                let chunk = if let Some(line) = line {
                    bytes += line.len() + 1;
                    if bytes > MAX_SOURCE {
                        return Err("MemoryError: program source exceeds 1 MiB".into());
                    }
                    chunks.push(line)
                } else {
                    chunks.finish()
                };
                if let Some((start, source)) = chunk {
                    step = start;
                    chunk_actions = self.action_serial;
                    let parsed = parse_module(&source)
                        .map_err(|e| format!("line {start}: {e}\n{source}"))?;
                    let mut imports = Imports::default();
                    imports.visit_body(&parsed.syntax().body);
                    if let Some(e) = imports.error {
                        return Err(format!("line {start}: {e}\n{source}"));
                    }
                    let remaining = deadline.saturating_duration_since(Instant::now());
                    if remaining.is_zero() {
                        return Err("TimeoutError: program exceeded 60 s".into());
                    }
                    let mut session = repl.take().unwrap();
                    session.tracker_mut().set_max_feed_duration(remaining);
                    session.tracker_mut().set_max_turn_duration(remaining);
                    let inputs: Vec<(String, Obj)> = FUNCTIONS
                        .iter()
                        .map(|n| (n.to_string(), Obj::function(n.to_string(), None)))
                        .collect();
                    // Preserve original line numbers even in functions defined by an earlier feed.
                    let guarded = if self.writes.expected.is_some() {
                        write_contract::instrument_assertions(&source, parsed.syntax())
                    } else {
                        source.clone()
                    };
                    let code = "
"
                    .repeat(start - 1)
                        + &guarded;
                    feeds.insert(
                        format!("<python-input-{feed_index}>"),
                        (start - 1, line_offsets[start - 1]),
                    );
                    feed_index += 1;
                    let mut progress = session.feed_start(&code, inputs, PrintWriter::Disabled);
                    loop {
                        let state = progress.map_err(|e| {
                            if let Some(frame) = e.error.traceback().last() {
                                step = frame.start.line as usize;
                            }
                            format!("line {step}: {}\nstatement:\n{source}", e.error)
                        })?;
                        let remaining = deadline.saturating_duration_since(Instant::now());
                        if remaining.is_zero() {
                            return Err("TimeoutError: program exceeded 60 s".into());
                        }
                        let mut state = state;
                        state.tracker_mut().set_max_turn_duration(remaining);
                        match state {
                            ReplProgress::Complete { repl: next, .. } => {
                                completed_lines = start - 1 + source.lines().count();
                                chunk_actions = self.action_serial;
                                repl = Some(next);
                                break;
                            }
                            ReplProgress::FunctionCall(call) => {
                                self.call_position = feeds
                                    .get(&call.position.filename)
                                    .map(|(padding, offset)| {
                                        offset
                                            + (call.position.start as usize)
                                                .saturating_sub(*padding)
                                    })
                                    .unwrap_or(usize::MAX);
                                if self.call_position != usize::MAX {
                                    step = line_offsets
                                        .partition_point(|offset| *offset <= self.call_position);
                                }
                                let checks = plan.segment(self.call_position, &call.function_name);
                                let host_deadline = (Instant::now() + webjit_cdp::budget::HOST_CALL).min(deadline);
                                let validation = tokio::time::timeout_at(host_deadline.into(), self.validate_literals(checks)).await;
                                let validation = match validation {
                                    Ok(result) => result?,
                                    Err(_) => {
                                        self.record_observation(&call.function_name, "document", "", Some("budget"));
                                        return Err("incomplete completeness=incomplete reason=budget: validation exceeded the host call deadline; inspect the page and retry".into());
                                    }
                                };
                                if let Some(failure) = validation {
                                    step = failure.line;
                                    if checks.first().is_some_and(|c| c.scope == 0) {
                                        return Err(failure.reason);
                                    }
                                    progress = call.resume(
                                        ExtFunctionResult::Error(exception(failure.reason)),
                                        PrintWriter::Disabled,
                                    );
                                    continue;
                                }
                                let result = tokio::time::timeout_at(
                                    host_deadline.into(),
                                    self.python_host(&call.function_name, &call.args, &mut vars),
                                )
                                .await
                                .unwrap_or_else(|_| {
                                    self.record_observation(&call.function_name, "document", "", Some("budget"));
                                    Err("incomplete completeness=incomplete reason=budget: host call exceeded its deadline; inspect the page before retrying an action".into())
                                });
                                if call.function_name == "done" {
                                    return result.map(|answer| {
                                        answer.as_ref().as_str().unwrap().to_string()
                                    });
                                }
                                let result = match result {
                                    Ok(v) => ExtFunctionResult::Return(v),
                                    Err(e) => {
                                        if call.function_name.starts_with("_sdk_")
                                            || call.function_name == "lift_html"
                                        {
                                            if let Some(event) = self.sdk_events.last_mut() {
                                                event["error"] = serde_json::json!(e);
                                                event["failure_class"] = serde_json::json!(
                                                    crate::sdk::failure_class(&e)
                                                );
                                            }
                                        }
                                        ExtFunctionResult::Error(exception(e))
                                    }
                                };
                                progress = call.resume(result, PrintWriter::Disabled);
                            }
                            ReplProgress::NameLookup(call) => {
                                progress =
                                    call.resume(NameLookupResult::Undefined, PrintWriter::Disabled)
                            }
                            ReplProgress::OsCall(call) => {
                                progress = call.resume(
                                    MontyException::runtime_error("OS access is disabled"),
                                    PrintWriter::Disabled,
                                )
                            }
                            ReplProgress::ResolveFutures(_) => {
                                return Err("RuntimeError: async programs are disabled".into())
                            }
                        }
                    }
                }
                if end {
                    return Err("program ended without return".into());
                }
            }
        }).await.unwrap_or_else(|_| {
            self.record_observation("program", "document", "", Some("budget"));
            Err("incomplete completeness=incomplete reason=budget: program exceeded 60 s; inspect the page before retrying an action".into())
        });
        if let Err(reason) = &result {
            if let Some(event) = self
                .sdk_events
                .last_mut()
                .filter(|e| e["success"] == false && e["error"].is_null())
            {
                event["error"] = serde_json::json!(reason);
                event["failure_class"] = serde_json::json!(crate::sdk::failure_class(reason));
            }
        }
        let result = result.and_then(|answer| {
            self.finish_writes()?;
            Ok(answer)
        });
        let (status, answer, reason, brief) = match result {
            Ok(answer) => (Status::Done, answer, String::new(), String::new()),
            Err(reason) => (
                Status::Deopt,
                String::new(),
                reason.chars().take(2400).collect(),
                tokio::time::timeout(
                    deadline
                        .saturating_duration_since(Instant::now())
                        .min(Duration::from_secs(2)),
                    self.deopt_brief(),
                )
                .await
                .unwrap_or_else(|_| {
                    "completeness=incomplete reason=budget; inspect the page for fresh context"
                        .into()
                }),
            ),
        };
        let non_replayable = self.writes.attempted;
        let replay_prefix =
            (!non_replayable && status == Status::Deopt && self.action_serial == chunk_actions)
                .then(|| {
                    source
                        .lines()
                        .take(completed_lines)
                        .collect::<Vec<_>>()
                        .join("\n")
                });
        Outcome {
            replay_prefix,
            status,
            answer,
            reason,
            brief,
            step,
            vars,
            env_ms: self.env_ms,
            observations: self.observations,
            parallel_segments: self.parallel_segments,
            effects: std::mem::take(&mut self.effects),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn chunks(src: &str) -> Vec<(usize, String)> {
        let mut c = StatementChunks::default();
        let mut out: Vec<_> = src.lines().filter_map(|s| c.push(s)).collect();
        out.extend(c.finish());
        out
    }
    #[test]
    fn optional_attribute_reads_are_literal_and_read_only() {
        assert_eq!(
            optional_attribute_read(
                "document.querySelector('.date time').getAttribute('datetime')"
            ),
            Some("document.querySelector('.date time')?.getAttribute('datetime') ?? null".into())
        );
        for source in [
            "document.querySelector(selector).getAttribute('date')",
            "document.querySelector('a').getAttribute(write())",
            "(write(), document.querySelector('a').getAttribute('b'))",
            "document.querySelector('a').getAttribute('b'); write()",
            "document.querySelector('a').click()",
        ] {
            assert_eq!(optional_attribute_read(source), None, "{source}");
        }
    }

    #[test]
    fn chunks_blocks_and_tails() {
        let src = "x = []\nfor i in range(3):\n    if i:\n        x.append(i)\n    else:\n        pass\nelse:\n    x.append(4)\ndone(str(x))";
        let c = chunks(src);
        assert_eq!(c.iter().map(|(n, _)| *n).collect::<Vec<_>>(), [1, 2, 9]);
        assert!(c[1].1.contains("else:\n    x.append(4)"));
        let c =
            chunks("try:\n    fail()\nexcept Exception:\n    pass\nfinally:\n    pass\ndone('ok')");
        assert_eq!(c.len(), 2);
    }
    #[test]
    fn chunks_strings_brackets_comments_and_continuations() {
        for src in [
            "x = [\n1,\n2]\ndone(str(x))",
            "x = '''a\nb\nc'''\ndone(x)",
            "x = 1 + \\\n2\ndone(str(x))",
            "# header\nx = (\n  f'{1 + 2}'\n)\n# comment\ndone(x)",
        ] {
            let c = chunks(src);
            assert_eq!(c.len(), 2, "{src}: {c:?}");
        }
    }
    #[test]
    fn incomplete_suite_stays_buffered() {
        let mut c = StatementChunks::default();
        assert!(c.push("if True:").is_none());
        assert!(c.push("    navigate('https://example.com')").is_none());
        assert!(c.push("").is_none());
        assert!(c.push("else:").is_none());
        assert!(c.push("    pass").is_none());
        assert!(c.push("done('ok')").is_some());
    }
}
