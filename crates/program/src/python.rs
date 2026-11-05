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
    "find",
    "wait",
    "require",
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
    "scroll",
    "expect_url",
    "expect_text",
    "expect",
    "exists",
    "state",
    "read",
    "read_all",
    "read_lines",
    "read_re",
    "brief",
    "done",
];
const LIMIT: Duration = Duration::from_secs(60);
const MAX_SOURCE: usize = 1024 * 1024;

/// One-line lookahead keeps compound tails (`else`, `except`, etc.) attached.
/// Ruff decides lexical/syntactic completeness, including brackets, triple-quoted
/// strings, f-strings and explicit backslash continuations. Blank lines never end a suite.
#[derive(Default)]
pub struct StatementChunks {
    pending: String,
    start: usize,
    lines: usize,
}
impl StatementChunks {
    pub fn push(&mut self, line: &str) -> Option<(usize, String)> {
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
    pub fn finish(&mut self) -> Option<(usize, String)> {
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

fn node_dict(n: &bdu_core::Node) -> Obj {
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
    Obj::dict(fields)
}

impl Executor {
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
        let names: &[&str] = match name {
            "find" => &["query", "by"],
            "wait" => &["text", "url", "timeout"],
            "require" => &["label"],
            "_sdk_start" => &["id", "values"],
            "_sdk_fetch" => &["id", "url", "method", "body"],
            "_sdk_result" => &["id", "rows"],
            "lift_html" => &["html", "url"],
            "requests" => &["filter"],
            "fetch" => &["url", "method", "body", "headers", "allow_write"],
            "js" => &["expr"],
            "navigate" => &["url"],
            "click" | "read" | "read_all" | "read_lines" | "exists" | "state" => &["target"],
            "fill" => &["target", "text", "submit"],
            "select" => &["target", "value"],
            "key" => &["name"],
            "scroll" => &["dy"],
            "expect_url" => &["glob"],
            "expect_text" => &["s", "present"],
            "expect" => &["target", "present"],
            "read_re" => &["pattern"],
            "done" => &["answer", "proved"],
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
        if name == "find" {
            let query = s(0)?;
            let by = arg(args, 1, "by")
                .map(|_| s(1))
                .transpose()?
                .unwrap_or_else(|| "text".into());
            self.tree = None;
            self.observe().await?;
            let refs: Vec<u64> = match by.as_str() {
                "text" => {
                    if query.trim().is_empty() {
                        return Err("ValueError: find text cannot be empty".into());
                    }
                    self.tree
                        .as_ref()
                        .unwrap()
                        .root
                        .walk()
                        .filter(|n| n.r#ref > 0 && normalize(&n.name).contains(&normalize(&query)))
                        .take(100)
                        .map(|n| n.r#ref)
                        .collect()
                }
                "css" => self.env(self.surface.clone().find_css(&query)).await?,
                _ => return Err("ValueError: find by must be text or css".into()),
            };
            for node in self
                .tree
                .as_ref()
                .unwrap()
                .root
                .walk()
                .filter(|n| refs.contains(&n.r#ref))
            {
                self.brief_refs
                    .insert(node.r#ref, (node.role.clone(), node.name.clone()));
            }
            return Ok(json_object(&serde_json::json!(refs
                .iter()
                .map(|r| format!("e{r}"))
                .collect::<Vec<_>>())));
        }
        if name == "wait" {
            let text = arg(args, 0, "text").map(|_| s(0)).transpose()?;
            let url = arg(args, 1, "url").map(|_| s(1)).transpose()?;
            if text.is_some() == url.is_some() {
                return Err("TypeError: wait requires exactly one of text or url".into());
            }
            let timeout = arg(args, 2, "timeout")
                .map(|v| {
                    v.as_int()
                        .ok_or("TypeError: timeout must be integer seconds")
                })
                .transpose()?
                .unwrap_or(10);
            if !(0..=60).contains(&timeout) {
                return Err("ValueError: timeout must be 0..60 seconds".into());
            }
            let deadline = Instant::now() + Duration::from_secs(timeout as u64);
            loop {
                let surface = self.surface.clone();
                let value = if url.is_some() {
                    self.env(surface.url()).await?
                } else {
                    self.env(surface.tree()).await?.root.text()
                };
                let needle = url.as_ref().or(text.as_ref()).unwrap();
                if value.contains(needle) {
                    self.guards.push(format!(
                        "wait {} {:?}",
                        if url.is_some() { "url" } else { "text" },
                        needle
                    ));
                    self.tree = None;
                    return Ok(Obj::bool(true));
                }
                if Instant::now() >= deadline {
                    return Err(format!(
                        "TimeoutError: wait timeout: condition not met after {timeout}s"
                    ));
                }
                tokio::time::sleep(Duration::from_millis(100)).await;
            }
        }
        if name == "require" {
            let label = s(0)?;
            if !self.requirements.contains(&label) {
                self.requirements.push(label);
            }
            return Ok(Obj::string(format!(
                "r{}",
                self.requirements
                    .iter()
                    .position(|v| v == &s(0).unwrap())
                    .unwrap()
                    + 1
            )));
        }
        if name == "done" {
            let answer = s(0)?;
            if self.evidence_mode() {
                let proofs = arg(args, 1, "proved")
                    .map(|v| object_json(v, 0))
                    .transpose()?
                    .unwrap_or_default();
                let proofs = proofs
                    .as_object()
                    .ok_or("proved must be a dict of requirement IDs to readN/sdkN/gN IDs")?;
                let mut summary = std::collections::BTreeMap::new();
                for (i, label) in self.requirements.iter().enumerate() {
                    let id = format!("r{}", i + 1);
                    let citation = proofs.get(&id).and_then(|v| v.as_str()).unwrap_or("");
                    let read = self.evidence_reads.contains(citation)
                        && vars.get(citation).is_some_and(|v| {
                            !v.trim().is_empty() && v != "[]" && v != "null" && v != "{}"
                        });
                    let guard = citation
                        .strip_prefix('g')
                        .and_then(|n| n.parse::<usize>().ok())
                        .is_some_and(|n| n > 0 && n <= self.guards.len());
                    if !read && !guard {
                        return Err(format!("Unproven requirements: {id}: {label}; cite a non-empty readN, sdkN or passed gN guard from this run"));
                    }
                    summary.insert(label.clone(), if read { "read" } else { "guard" }.into());
                }
                if self.requirements.is_empty() {
                    return Err("No requirements declared. Start with require(label) for every goal constraint.".into());
                }
                if proofs.len() != self.requirements.len() {
                    return Err("proved cites an unknown requirement".into());
                }
                self.proof_summary = Some(summary);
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
                .any(|v| v == "__BDU_MISSING__")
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
            self.evidence_reads.insert(key.clone());
            vars.insert(key, value.to_string());
            let base = self.env(self.surface.clone().url()).await?;
            self.remember_json_urls(&value, &base);
            return Ok(json_object(&value));
        }
        if matches!(name, "requests" | "fetch" | "js") {
            let surface = self.surface.clone();
            let value = match name {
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
                    self.env(surface.js(&s(0)?)).await?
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
                    self.env(surface.fetch(
                        &s(0)?,
                        &method,
                        body,
                        headers,
                        boolean(args, 4, "allow_write", false)?,
                    ))
                    .await?
                }
            };
            let key = format!(
                "read{}",
                vars.keys().filter(|k| k.starts_with("read")).count() + 1
            );
            if name != "js" {
                self.evidence_reads.insert(key.clone());
            }
            vars.insert(key, value.to_string());
            return Ok(json_object(&value));
        }

        // Reads are snapshots of live state, including changes made by page scripts.
        if matches!(
            name,
            "exists" | "state" | "read" | "read_all" | "read_lines" | "read_re"
        ) {
            self.tree = None;
        }
        if matches!(name, "exists" | "state") {
            let t = target()?;
            self.observe().await?;
            let resolved = resolve(self.tree.as_ref().unwrap(), &t);
            return if name == "exists" {
                Ok(Obj::bool(resolved.is_ok()))
            } else {
                resolved.map(node_dict).map_err(surface_error)
            };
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
            "key" => Stmt::Key { keys: s(0)? },
            "scroll" => Stmt::Scroll {
                dy: arg(args, 0, "dy")
                    .and_then(|v| v.as_int())
                    .ok_or("TypeError: dy must be an integer")?,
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
            "read" | "read_all" | "read_lines" | "read_re" => {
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
        // Reuse DSL resolution, retries, dialog handling and ten-second guards.
        let p = Program {
            steps: vec![
                stmt.clone(),
                Stmt::Return {
                    answer: String::new(),
                },
            ],
        };
        let o = self.run_impl(&p, HashMap::new(), false).await;
        if o.status != Status::Done {
            return Err(o.reason);
        }
        if !read {
            return Ok(Obj::none());
        }
        let value = o.vars.get("value").cloned().unwrap_or_default();
        let key = format!(
            "read{}",
            vars.keys().filter(|k| k.starts_with("read")).count() + 1
        );
        self.evidence_reads.insert(key.clone());
        vars.insert(key, value.clone());
        if name == "read_all" {
            let t = target()?;
            let tree = self.tree.as_ref().unwrap();
            let mut values = Vec::new();
            for i in 0..500 {
                let t = Target {
                    index: i,
                    ..t.clone()
                };
                match resolve(tree, &t) {
                    Ok(n) => values.push(Obj::string(n.text())),
                    Err(_) => break,
                }
            }
            return Ok(Obj::list(values));
        }
        if name == "read_lines" {
            let t = target()?;
            let tree = self.tree.as_ref().unwrap();
            let node = resolve(tree, &t)
                .or_else(|e| {
                    if t.name.is_empty()
                        && t.r#ref.is_none()
                        && matches!(t.role.as_str(), "main" | "article" | "document")
                    {
                        Ok(&tree.root)
                    } else {
                        Err(e)
                    }
                })
                .map_err(surface_error)?;
            for n in node.walk() {
                if let Some(href) = &n.href {
                    self.remember_hrefs(&format!("link -> {href}"), &tree.url);
                }
            }
            return Ok(Obj::list(
                node.walk()
                    .filter(|n| {
                        !n.name.is_empty()
                            || n.value.is_some()
                            || n.href.is_some()
                            || n.is_control()
                            || !n.states.is_empty()
                    })
                    .map(node_dict),
            ));
        }
        Ok(Obj::string(value))
    }

    /// Python statements execute in one persistent session with a total wall deadline.
    pub async fn run_python_stream(
        &mut self,
        mut lines: tokio::sync::mpsc::Receiver<String>,
    ) -> Outcome {
        self.begin_evidence_run();
        self.sdk_responses.clear();
        let deadline = Instant::now() + LIMIT;
        let limits = ResourceLimits {
            max_memory: Some(64 * 1024 * 1024),
            max_feed_duration: Some(LIMIT),
            max_turn_duration: Some(LIMIT),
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
        let result: Result<String, String> = async {
            if !self.sdk_loaded {
                let url = self.env(self.surface.clone().url()).await?;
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
            }
            loop {
                let line = tokio::time::timeout_at(deadline.into(), lines.recv())
                    .await
                    .map_err(|_| "TimeoutError: program exceeded 60 s".to_string())?;
                let end = line.is_none();
                let chunk = if let Some(line) = line {
                    bytes += line.len() + 1;
                    if bytes > MAX_SOURCE {
                        return Err("MemoryError: program source exceeds 1 MiB".into());
                    }
                    chunks.push(&line)
                } else {
                    chunks.finish()
                };
                if let Some((start, source)) = chunk {
                    step = start;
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
                    let code = "\n".repeat(start - 1) + &source;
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
                                repl = Some(next);
                                break;
                            }
                            ReplProgress::FunctionCall(call) => {
                                step = 1 + code[..(call.position.start as usize).min(code.len())]
                                    .bytes()
                                    .filter(|b| *b == b'\n')
                                    .count();
                                let audit_started = std::time::Instant::now();
                                let settle_before = self.surface.settle_time_ms();
                                let result = tokio::time::timeout_at(
                                    deadline.into(),
                                    self.python_host(&call.function_name, &call.args, &mut vars),
                                )
                                .await
                                .map_err(|_| "TimeoutError: program exceeded 60 s".to_string())?;
                                self.audit_event(|| serde_json::json!({"kind":"host_call", "language":"py", "step":step,
                                    "action":call.function_name,
                                    "args":call.args.args().into_iter().map(|v| object_json(v,0).unwrap_or(serde_json::Value::Null)).collect::<Vec<_>>(),
                                    "kwargs":call.args.kwargs().into_iter().map(|(k,v)|(k.as_str().unwrap_or("").to_owned(),object_json(v,0).unwrap_or(serde_json::Value::Null))).collect::<std::collections::BTreeMap<_,_>>(),
                                    "status":if result.is_ok() {"ok"} else {"error"},
                                    "evidence_required":self.evidence_mode(),
                                    "evidence_contract_verdict":if call.function_name == "done" {Some(if result.is_ok() {"accepted"} else {"rejected"})} else {None},
                                    "statement":code.lines().nth(step.saturating_sub(1)),
                                    "settle_ms":self.surface.settle_time_ms().zip(settle_before).map(|(end,start)|end-start),
                                    "target":arg(&call.args, 0, "target").and_then(|v| object_json(v,0).ok()),
                                    "result":result.as_ref().ok().and_then(|v| object_json(v.as_ref(),0).ok()),
                                    "reads":vars, "deopt_reason":result.as_ref().err(),
                                    "elapsed_ms":audit_started.elapsed().as_secs_f64()*1000., "proofs":self.proof_summary()}));
                                if call.function_name == "done" {
                                    if let Ok(answer) = &result {
                                        return Ok(answer.as_ref().as_str().unwrap().to_string());
                                    }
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
        }
        .await;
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
        let (status, answer, reason, brief) = match result {
            Ok(answer) => (Status::Done, answer, String::new(), String::new()),
            Err(reason) => (Status::Deopt, String::new(), reason, self.brief().await),
        };
        Outcome {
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
    pub async fn run_python(&mut self, source: &str) -> Outcome {
        let (tx, rx) = tokio::sync::mpsc::channel(64);
        let send = async {
            for line in source.lines() {
                if tx.send(line.to_string()).await.is_err() {
                    break;
                }
            }
            drop(tx);
        };
        let (outcome, ()) = tokio::join!(self.run_python_stream(rx), send);
        outcome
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
