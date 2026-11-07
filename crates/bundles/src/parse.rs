use crate::{slots, Candidate, Location};
use anyhow::{ensure, Result};
use oxc_allocator::Allocator;
use oxc_ast::ast::*;
use oxc_ast_visit::{walk, Visit};
use oxc_parser::Parser;
use oxc_semantic::{Scoping, SemanticBuilder, SymbolId};
use oxc_span::{GetSpan, SourceType, Span};
use serde_json::{json, Value};
use std::collections::{BTreeMap, HashMap};

const MAX_SOURCE: usize = 8 * 1024 * 1024;
const MAX_CANDIDATES: usize = 4096;
const MAX_TEXT: usize = 32 * 1024;

/// Parse and inspect source only: never executes JavaScript or issues requests.
pub fn analyse(script: &str, source: &str) -> Result<Vec<Candidate>> {
    ensure!(
        source.len() <= MAX_SOURCE,
        "bundle exceeds 8 MiB; reduce the bundle limit"
    );
    let allocator = Allocator::default();
    let parsed = Parser::new(&allocator, source, SourceType::unambiguous()).parse();
    ensure!(
        parsed.diagnostics.is_empty(),
        "invalid JavaScript in {script}; retain as an unparsed bundle"
    );
    let semantic = SemanticBuilder::new_compiler().build(&parsed.program);
    ensure!(
        semantic.diagnostics.is_empty(),
        "invalid JavaScript scopes in {script}; retain as an unparsed bundle"
    );
    let scoping = semantic.semantic.scoping();
    let mut bindings = Bindings::default();
    bindings.visit_program(&parsed.program);
    // A reassigned binding is unknown, even when a plausible initializer exists.
    bindings
        .values
        .retain(|id, _| !scoping.get_resolved_references(*id).any(|r| r.is_write()));
    let mut walker = Scan {
        script,
        scoping,
        bindings: bindings.values,
        candidates: vec![],
        seen: HashMap::new(),
    };
    walker.visit_program(&parsed.program);
    walker.candidates.sort_by(|a, b| {
        (
            &a.url_template,
            &a.method,
            a.graphql.to_string(),
            a.source.start,
        )
            .cmp(&(
                &b.url_template,
                &b.method,
                b.graphql.to_string(),
                b.source.start,
            ))
    });
    walker.candidates.dedup_by(|a, b| {
        a.url_template == b.url_template && a.method == b.method && a.graphql == b.graphql
    });
    Ok(walker.candidates)
}

#[derive(Default)]
struct Bindings<'a> {
    values: HashMap<SymbolId, &'a Expression<'a>>,
}
impl<'a> Visit<'a> for Bindings<'a> {
    fn visit_variable_declarator(&mut self, it: &VariableDeclarator<'a>) {
        if let (BindingPattern::BindingIdentifier(id), Some(init)) = (&it.id, &it.init) {
            if let Some(symbol) = id.symbol_id.get() {
                self.values.insert(symbol, self.alloc(init));
            }
        }
        walk::walk_variable_declarator(self, it);
    }
}

#[derive(Clone, Debug)]
enum Static {
    Text(String),
    Scalar(Value),
    Object(BTreeMap<String, Static>),
    Client(String, bool),
    Xhr,
}
impl Static {
    fn text(&self) -> Option<&str> {
        if let Self::Text(s) = self {
            Some(s)
        } else {
            None
        }
    }
    fn get(&self, key: &str) -> Option<&Self> {
        if let Self::Object(m) = self {
            m.get(key)
        } else {
            None
        }
    }
    fn json(&self) -> Value {
        match self {
            Self::Text(s) => json!(s),
            Self::Scalar(v) => v.clone(),
            Self::Object(m) => m.iter().map(|(k, v)| (k.clone(), v.json())).collect(),
            _ => Value::Null,
        }
    }
    fn string(&self) -> Option<String> {
        match self {
            Self::Text(s) => Some(s.clone()),
            Self::Scalar(Value::Number(n)) if n.as_f64().is_some_and(|v| v.fract() == 0.0) => {
                Some(format!("{:.0}", n.as_f64()?))
            }
            Self::Scalar(v) => Some(v.to_string()),
            _ => None,
        }
    }
}

struct Scan<'s, 'a> {
    script: &'s str,
    scoping: &'s Scoping,
    bindings: HashMap<SymbolId, &'a Expression<'a>>,
    candidates: Vec<Candidate>,
    seen: HashMap<(String, String, String), usize>,
}

fn leaf(e: &Expression<'_>) -> String {
    match e {
        Expression::Identifier(i) => i.name.to_string(),
        Expression::StaticMemberExpression(m) => m.property.name.to_string(),
        Expression::ComputedMemberExpression(m) => match &m.expression {
            Expression::StringLiteral(s) => {
                s.value.as_str().unwrap_or("{invalid_unicode}").to_owned()
            }
            _ => String::new(),
        },
        Expression::ParenthesizedExpression(p) => leaf(&p.expression),
        Expression::SequenceExpression(s) => s.expressions.last().map(leaf).unwrap_or_default(),
        _ => String::new(),
    }
}
fn member<'b, 'a>(e: &'b Expression<'a>) -> Option<&'b Expression<'a>> {
    match e {
        Expression::StaticMemberExpression(m) => Some(&m.object),
        Expression::ComputedMemberExpression(m) => Some(&m.object),
        _ => None,
    }
}
fn slot(name: &str) -> Static {
    let name: String = name
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '_' {
                c
            } else {
                '_'
            }
        })
        .take(64)
        .collect();
    let name = if name.is_empty() || name.starts_with(|c: char| c.is_ascii_digit()) {
        format!("slot_{name}")
    } else {
        name
    };
    Static::Text(format!("{{{name}}}"))
}

impl<'a> Scan<'_, 'a> {
    fn eval(&self, e: &Expression<'a>, depth: usize) -> Option<Static> {
        if depth > 24 {
            return Some(slot("unresolved"));
        }
        let next = |e| self.eval(e, depth + 1);
        let result = match e {
            Expression::StringLiteral(s) => {
                Static::Text(s.value.as_str().unwrap_or("{invalid_unicode}").to_owned())
            }
            Expression::NumericLiteral(n) => Static::Scalar(
                if n.value.fract() == 0.0 && n.value.abs() < i64::MAX as f64 {
                    json!(n.value as i64)
                } else {
                    json!(n.value)
                },
            ),
            Expression::BooleanLiteral(b) => Static::Scalar(json!(b.value)),
            Expression::NullLiteral(_) => Static::Scalar(Value::Null),
            Expression::Identifier(i) => {
                let value = i
                    .reference_id
                    .get()
                    .and_then(|r| self.scoping.get_reference(r).symbol_id())
                    .and_then(|id| self.bindings.get(&id));
                return value
                    .and_then(|v| next(v))
                    .or_else(|| Some(slot(i.name.as_str())));
            }
            Expression::ParenthesizedExpression(p) => return next(&p.expression),
            Expression::SequenceExpression(s) => return s.expressions.last().and_then(next),
            Expression::TemplateLiteral(t) => {
                let mut out = String::new();
                for (i, q) in t.quasis.iter().enumerate() {
                    out.push_str(
                        q.value
                            .cooked
                            .and_then(|v| v.as_str())
                            .unwrap_or(q.value.raw.as_str()),
                    );
                    if let Some(e) = t.expressions.get(i) {
                        out.push_str(
                            next(e)
                                .as_ref()
                                .and_then(Static::string)
                                .as_deref()
                                .unwrap_or("{unresolved}"),
                        );
                    }
                    if out.len() > MAX_TEXT {
                        return None;
                    }
                }
                Static::Text(out)
            }
            Expression::BinaryExpression(b) if b.operator.as_str() == "+" => {
                let l = next(&b.left)?;
                let r = next(&b.right)?;
                if let (Static::Scalar(a), Static::Scalar(b)) = (&l, &r) {
                    if let (Some(a), Some(b)) = (a.as_f64(), b.as_f64()) {
                        return Some(Static::Scalar(json!(a + b)));
                    }
                }
                Static::Text(format!("{}{}", l.string()?, r.string()?))
            }
            Expression::ObjectExpression(o) => {
                let mut out = BTreeMap::new();
                for p in &o.properties {
                    if let ObjectPropertyKind::ObjectProperty(p) = p {
                        if let Some(key) = p.key.static_name() {
                            if let Some(v) = next(&p.value) {
                                out.insert(key.as_str().unwrap_or("unresolved").to_owned(), v);
                            }
                        }
                    }
                }
                Static::Object(out)
            }
            Expression::StaticMemberExpression(m) => {
                return next(&m.object)
                    .and_then(|v| v.get(m.property.name.as_str()).cloned())
                    .or_else(|| Some(slot(m.property.name.as_str())))
            }
            Expression::ComputedMemberExpression(m) => {
                let key = next(&m.expression)?;
                return next(&m.object)
                    .and_then(|v| v.get(key.text()?).cloned())
                    .or_else(|| Some(slot(key.text().unwrap_or("unresolved"))));
            }
            Expression::TaggedTemplateExpression(t)
                if matches!(leaf(&t.tag).as_str(), "gql" | "graphql") =>
            {
                let mut text = String::new();
                for (i, q) in t.quasi.quasis.iter().enumerate() {
                    text.push_str(
                        q.value
                            .cooked
                            .and_then(|v| v.as_str())
                            .unwrap_or(q.value.raw.as_str()),
                    );
                    if let Some(e) = t.quasi.expressions.get(i) {
                        text.push_str(
                            next(e)
                                .as_ref()
                                .and_then(Static::text)
                                .unwrap_or("{unresolved}"),
                        );
                    }
                }
                Static::Text(text)
            }
            Expression::NewExpression(n) if leaf(&n.callee) == "XMLHttpRequest" => Static::Xhr,
            Expression::CallExpression(c) => {
                let name = leaf(&c.callee);
                let arg = c
                    .arguments
                    .first()
                    .and_then(Argument::as_expression)
                    .and_then(next);
                if matches!(name.as_str(), "create" | "extend") {
                    let opts = arg?;
                    let prefix = opts.get("prefixUrl").and_then(Static::text);
                    let base = opts.get("baseURL").and_then(Static::text).or(prefix)?;
                    Static::Client(base.to_owned(), prefix.is_some())
                } else if matches!(
                    name.as_str(),
                    "stringify" | "encodeURIComponent" | "encodeURI"
                ) {
                    return arg;
                } else {
                    return Some(slot(&name));
                }
            }
            _ => slot(&leaf(e)),
        };
        if result.text().is_some_and(|s| s.len() > MAX_TEXT) {
            None
        } else {
            Some(result)
        }
    }
    fn emit(
        &mut self,
        method: &str,
        url: &str,
        span: Span,
        kind: &str,
        confidence: f32,
        graph: Value,
    ) {
        if self.candidates.len() >= MAX_CANDIDATES || url.len() > MAX_TEXT {
            return;
        }
        let mut url = url.to_owned();
        // Express/router-style path parameters become ordinary named slots.
        static ROUTE: std::sync::LazyLock<regex::Regex> =
            std::sync::LazyLock::new(|| regex::Regex::new(r":([A-Za-z_][A-Za-z0-9_]*)").unwrap());
        if kind == "route" {
            url = ROUTE.replace_all(&url, "{$1}").into_owned();
        }
        if !(url.starts_with('/')
            || url.starts_with("https://")
            || url.starts_with("http://")
            || url.starts_with('{'))
        {
            return;
        }
        if url == "/" || url.contains(['\n', '\r', '\0']) {
            return;
        }
        let method = method.to_ascii_uppercase();
        let key = (method.clone(), url.clone(), graph.to_string());
        if let Some(&index) = self.seen.get(&key) {
            let previous = &mut self.candidates[index];
            if confidence > previous.confidence {
                previous.confidence = confidence;
                previous.source.start = span.start;
                previous.source.end = span.end;
                previous.kind = kind.into();
            }
            return;
        }
        self.seen.insert(key, self.candidates.len());
        let mut params = slots(&url);
        if let Some(q) = graph["query"].as_str() {
            static VAR: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| {
                regex::Regex::new(r"\$([A-Za-z_][A-Za-z0-9_]*)").unwrap()
            });
            params.extend(VAR.captures_iter(q).map(|c| c[1].to_owned()));
        }
        params.sort();
        params.dedup();
        self.candidates.push(Candidate {
            method,
            url_template: url,
            params,
            source: Location {
                script: self.script.into(),
                start: span.start,
                end: span.end,
            },
            confidence,
            kind: kind.into(),
            graphql: graph,
            status: "candidate".into(),
            reason: "not verified".into(),
        });
    }
    fn routes(&mut self, e: &Expression<'a>, depth: usize) {
        if depth > 8 {
            return;
        }
        match e {
            Expression::ObjectExpression(o) => {
                for p in &o.properties {
                    if let ObjectPropertyKind::ObjectProperty(p) = p {
                        if let Some(s) = self.eval(&p.value, 0).as_ref().and_then(Static::text) {
                            if s.starts_with('/') && !s.starts_with("//") {
                                self.emit("GET", s, p.span, "route", 0.4, Value::Null);
                            }
                        }
                        self.routes(&p.value, depth + 1);
                    }
                }
            }
            Expression::ArrayExpression(a) => {
                for e in &a.elements {
                    if let Some(e) = e.as_expression() {
                        if let Some(s) = self.eval(e, 0).as_ref().and_then(Static::text) {
                            self.emit("GET", s, e.span(), "route", 0.35, Value::Null);
                        }
                        self.routes(e, depth + 1);
                    }
                }
            }
            _ => {}
        }
    }
}

impl<'a> Visit<'a> for Scan<'_, 'a> {
    fn visit_variable_declarator(&mut self, it: &VariableDeclarator<'a>) {
        if let Some(init) = &it.init {
            self.routes(init, 0);
            if let BindingPattern::BindingIdentifier(id) = &it.id {
                let name = if id.name.len() >= 8 {
                    id.name.to_ascii_lowercase()
                } else {
                    String::new()
                };
                if name.contains("persisted")
                    || name.contains("queryids")
                    || name.contains("documentids")
                {
                    if let Some(Static::Object(map)) = self.eval(init, 0) {
                        for (operation, value) in map {
                            self.emit(
                                "POST",
                                "{graphql_endpoint}",
                                it.span,
                                "persisted_query",
                                0.3,
                                json!({"operationName":operation,"documentId":value.json()}),
                            );
                        }
                    }
                }
            }
        }
        walk::walk_variable_declarator(self, it);
    }
    fn visit_call_expression(&mut self, c: &CallExpression<'a>) {
        let name = leaf(&c.callee);
        let receiver = member(&c.callee);
        let verb = matches!(
            name.as_str(),
            "get" | "post" | "put" | "patch" | "delete" | "head" | "request" | "$get" | "$post"
        );
        let client = if verb || name == "open" {
            receiver.and_then(|r| self.eval(r, 0))
        } else {
            None
        };
        let known = verb
            && receiver
                .is_some_and(|r| matches!(leaf(r).as_str(), "axios" | "ky" | "$http" | "http"));
        let xhr = name == "open" && matches!(client, Some(Static::Xhr));
        let direct = matches!(name.as_str(), "fetch" | "axios" | "ky" | "$http");
        if direct
            || xhr
            || verb && (known || matches!(client, Some(Static::Client(..))))
            || matches!(&c.callee, Expression::Identifier(_))
                && matches!(self.eval(&c.callee, 0), Some(Static::Client(..)))
        {
            let args: Vec<_> = c
                .arguments
                .iter()
                .map(|a| a.as_expression().and_then(|e| self.eval(e, 0)))
                .collect();
            let arg = |i| args.get(i).and_then(Option::as_ref);
            let config = arg(if xhr { 2 } else { 1 });
            let mut method = if xhr {
                arg(0)
                    .and_then(Static::text)
                    .unwrap_or("{method}")
                    .to_owned()
            } else if verb && name != "request" {
                name.trim_start_matches('$').to_ascii_uppercase()
            } else {
                "GET".into()
            };
            let first = arg(if xhr { 1 } else { 0 });
            let opts = first.filter(|v| matches!(v, Static::Object(_))).or(config);
            if let Some(m) = opts.and_then(|v| v.get("method")).and_then(Static::text) {
                method = m.into();
            }
            let raw = first
                .and_then(Static::text)
                .or_else(|| opts.and_then(|v| v.get("url")).and_then(Static::text));
            if let Some(raw) = raw {
                let owned = self.eval(&c.callee, 0);
                let base = match client.as_ref().or(owned.as_ref()) {
                    Some(Static::Client(s, p)) => Some((s.as_str(), *p)),
                    _ => opts
                        .and_then(|v| v.get("baseURL"))
                        .and_then(Static::text)
                        .map(|s| (s, false)),
                };
                let mut url = raw.to_owned();
                if let Some((base, _)) = base {
                    if !raw.starts_with("http") && !raw.starts_with("//") {
                        url = format!(
                            "{}/{}",
                            base.trim_end_matches('/'),
                            raw.trim_start_matches('/')
                        );
                    }
                }
                if let Some(Static::Object(params)) =
                    opts.and_then(|o| o.get("params").or_else(|| o.get("searchParams")))
                {
                    for (key, value) in params {
                        if let Some(value) = value.string() {
                            url.push(if url.contains('?') { '&' } else { '?' });
                            let key: String =
                                url::form_urlencoded::byte_serialize(key.as_bytes()).collect();
                            let value = if slots(&value).is_empty() {
                                url::form_urlencoded::byte_serialize(value.as_bytes()).collect()
                            } else {
                                value
                            };
                            url.push_str(&format!("{key}={value}"));
                        }
                    }
                }
                let mut graph = opts
                    .and_then(|v| {
                        v.get("body")
                            .or_else(|| v.get("json"))
                            .or_else(|| v.get("data"))
                    })
                    .map(Static::json)
                    .unwrap_or(Value::Null);
                if graph.is_null() && name == "post" {
                    graph = arg(1).map(Static::json).unwrap_or(Value::Null);
                }
                if graph.get("query").is_none()
                    && graph.get("extensions").is_none()
                    && graph.get("operationName").is_none()
                {
                    graph = Value::Null;
                }
                if let Some(q) = graph["query"].as_str() {
                    if graph["operationName"].is_null() {
                        if let Some(op) = operation(q) {
                            graph["operationName"] = json!(op);
                        }
                    }
                }
                self.emit(
                    &method,
                    &url,
                    c.span,
                    if graph.is_null() { "call" } else { "graphql" },
                    0.9,
                    graph,
                );
            }
        }
        walk::walk_call_expression(self, c);
    }
    fn visit_tagged_template_expression(&mut self, t: &TaggedTemplateExpression<'a>) {
        if matches!(leaf(&t.tag).as_str(), "gql" | "graphql") {
            let q = t
                .quasi
                .quasis
                .iter()
                .map(|q| q.value.raw.as_str())
                .collect::<Vec<_>>()
                .join("{unresolved}");
            self.emit(
                "POST",
                "{graphql_endpoint}",
                t.span,
                "graphql_document",
                0.5,
                json!({"query":q,"operationName":operation(&q)}),
            );
        }
        walk::walk_tagged_template_expression(self, t);
    }
    fn visit_object_property(&mut self, p: &ObjectProperty<'a>) {
        // Persisted operation registries are useful evidence, but hashes alone never prove reads.
        if let Some(key) = p.key.static_name() {
            if let Some(s) = self.eval(&p.value, 0).as_ref().and_then(Static::text) {
                let k = key.as_str().unwrap_or("unresolved").to_owned();
                if s.len() == 64 && s.bytes().all(|b| b.is_ascii_hexdigit()) {
                    self.emit("POST","{graphql_endpoint}",p.span,"persisted_query",0.3,json!({"operationName":k,"extensions":{"persistedQuery":{"version":1,"sha256Hash":s}}}));
                } else if k.len() == 64 && k.bytes().all(|b| b.is_ascii_hexdigit()) {
                    self.emit("POST","{graphql_endpoint}",p.span,"persisted_query",0.3,json!({"operationName":s,"extensions":{"persistedQuery":{"version":1,"sha256Hash":k}}}));
                }
            }
        }
        walk::walk_object_property(self, p);
    }
}

fn operation(query: &str) -> Option<String> {
    static RE: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| {
        regex::Regex::new(r"\b(?:query|mutation|subscription)\s+([A-Za-z_][A-Za-z0-9_]*)").unwrap()
    });
    RE.captures(query).map(|c| c[1].to_owned())
}
