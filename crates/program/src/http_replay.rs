//! A deliberately small, fail-closed data dependency plan and HTTP-only surface.
//! Unsupported Python stays on the browser path. The ordinary VM and grounding run unchanged.
use crate::sdk_fetch::Session;
use ruff_python_ast::{
    self as ast,
    visitor::{walk_expr, Visitor},
};
use ruff_text_size::Ranged;
use serde_json::{json, Value};
use std::collections::HashMap;
use webjit_core::{Effect, Ref, Surface, SurfaceError, Tree};

#[derive(Debug)]
pub struct Plan {
    pub url: String,
    pub source: String,
}

/// Prove a straight-line program's answer depends on GET data and pure expressions.
/// Reject all DOM dependencies (even unused reads), aliases, dynamic calls and control flow.
pub fn plan(source: &str) -> Option<Plan> {
    let parsed = ruff_python_parser::parse_module(source).ok()?;
    let mut bindings = HashMap::new();
    let mut url = None;
    let mut ranges = vec![];
    let mut fetched = false;
    let mut done = false;
    for stmt in &parsed.syntax().body {
        if done {
            return None;
        }
        match stmt {
            ast::Stmt::Assign(a) => {
                let data = expression(&a.value, &bindings, url.as_deref())?;
                fetched |= data;
                for target in &a.targets {
                    let ast::Expr::Name(n) = target else {
                        return None;
                    };
                    if reserved(n.id.as_str()) || pure(n.id.as_str()) {
                        return None;
                    }
                    bindings.insert(n.id.to_string(), data);
                }
            }
            ast::Stmt::Expr(s) => {
                let ast::Expr::Call(c) = s.value.as_ref() else {
                    return None;
                };
                let ast::Expr::Name(n) = c.func.as_ref() else {
                    return None;
                };
                match n.id.as_str() {
                    "navigate" if url.is_none() && !fetched => {
                        if c.arguments.args.len() != 1 || !c.arguments.keywords.is_empty() {
                            return None;
                        }
                        let ast::Expr::StringLiteral(v) = &c.arguments.args[0] else {
                            return None;
                        };
                        let parsed = url::Url::parse(v.value.to_str()).ok()?;
                        if !matches!(parsed.scheme(), "http" | "https")
                            || !parsed.username().is_empty()
                            || parsed.password().is_some()
                        {
                            return None;
                        }
                        url = Some(parsed.to_string());
                        ranges.push(stmt.range());
                    }
                    "expect_url" if !fetched => {
                        if c.arguments.args.len() != 1 || !c.arguments.keywords.is_empty() {
                            return None;
                        }
                        let ast::Expr::StringLiteral(v) = &c.arguments.args[0] else {
                            return None;
                        };
                        if url::Url::parse(v.value.to_str()).ok()?.as_str() != url.as_deref()? {
                            return None;
                        }
                        ranges.push(stmt.range());
                    }
                    "done" => {
                        if c.arguments.args.len() != 1
                            || !c.arguments.keywords.is_empty()
                            || !expression(&c.arguments.args[0], &bindings, url.as_deref())?
                        {
                            return None;
                        }
                        done = true;
                    }
                    _ => return None,
                }
            }
            _ => return None,
        }
    }
    if !done {
        return None;
    }
    let mut source = source.to_owned();
    for range in ranges.into_iter().rev() {
        source.replace_range(range.start().to_usize()..range.end().to_usize(), "pass");
    }
    Some(Plan { url: url?, source })
}
fn reserved(name: &str) -> bool {
    matches!(name, "fetch" | "navigate" | "done" | "expect_url")
}
fn pure(name: &str) -> bool {
    matches!(
        name,
        "str"
            | "int"
            | "float"
            | "bool"
            | "len"
            | "list"
            | "dict"
            | "tuple"
            | "set"
            | "sorted"
            | "reversed"
            | "enumerate"
            | "zip"
            | "range"
            | "min"
            | "max"
            | "sum"
            | "abs"
            | "round"
            | "any"
            | "all"
    )
}
fn expression(
    expr: &ast::Expr,
    bindings: &HashMap<String, bool>,
    base: Option<&str>,
) -> Option<bool> {
    struct Dependencies<'b> {
        bindings: &'b HashMap<String, bool>,
        base: Option<&'b str>,
        data: bool,
        valid: bool,
    }
    impl<'a> Visitor<'a> for Dependencies<'_> {
        fn visit_expr(&mut self, e: &'a ast::Expr) {
            match e {
                ast::Expr::Name(n) => {
                    self.valid &= !matches!(
                        n.id.as_str(),
                        "read"
                            | "read_all"
                            | "read_lines"
                            | "table"
                            | "read_re"
                            | "click"
                            | "fill"
                            | "select"
                            | "press"
                            | "key"
                            | "js"
                            | "requests"
                            | "brief"
                            | "screenshot"
                            | "parallel_read"
                            | "find"
                            | "wait"
                            | "state"
                            | "exists"
                            | "reuse"
                            | "require"
                            | "expect"
                            | "expect_text"
                            | "_sdk_fetch"
                            | "_sdk_result"
                            | "_sdk_start"
                            | "lift_html"
                            | "navigate"
                    );
                    self.data |= self.bindings.get(n.id.as_str()).copied().unwrap_or(false)
                }
                ast::Expr::Call(c) => {
                    match c.func.as_ref() {
                        ast::Expr::Name(n) if n.id == "fetch" => {
                            let target = c.arguments.args.first().or_else(|| {
                                c.arguments
                                    .keywords
                                    .iter()
                                    .find(|k| k.arg.as_ref().is_some_and(|n| n == "url"))
                                    .map(|k| &k.value)
                            });
                            self.valid &= target.is_some_and(|e| {
                                let ast::Expr::StringLiteral(s) = e else {
                                    return false;
                                };
                                self.base.and_then(|b| url::Url::parse(b).ok()).is_some_and(
                                    |base| {
                                        base.join(s.value.to_str()).is_ok_and(|u| {
                                            u.origin() == base.origin()
                                                && u.username().is_empty()
                                                && u.password().is_none()
                                        })
                                    },
                                )
                            });
                            let method = c.arguments.args.get(1).or_else(|| {
                                c.arguments
                                    .keywords
                                    .iter()
                                    .find(|k| k.arg.as_ref().is_some_and(|n| n == "method"))
                                    .map(|k| &k.value)
                            });
                            self.valid &= method.is_none_or(|m| matches!(m, ast::Expr::StringLiteral(s) if s.value.to_str().eq_ignore_ascii_case("GET")));
                            // Body, custom credentials and write permissions are not proven here.
                            self.valid &= c.arguments.args.len() <= 2
                                && c.arguments.keywords.iter().all(|k| {
                                    k.arg
                                        .as_ref()
                                        .is_some_and(|n| matches!(n.as_str(), "url" | "method"))
                                });
                            self.data = true;
                        }
                        ast::Expr::Name(n) if pure(n.id.as_str()) => {}
                        ast::Expr::Attribute(a)
                            if matches!(
                                a.attr.as_str(),
                                "get"
                                    | "items"
                                    | "keys"
                                    | "values"
                                    | "join"
                                    | "split"
                                    | "strip"
                                    | "lower"
                                    | "upper"
                                    | "replace"
                                    | "startswith"
                                    | "endswith"
                            ) => {}
                        _ => self.valid = false,
                    }
                }
                ast::Expr::Lambda(_)
                | ast::Expr::Named(_)
                | ast::Expr::Await(_)
                | ast::Expr::Yield(_)
                | ast::Expr::YieldFrom(_) => self.valid = false,
                _ => {}
            }
            walk_expr(self, e);
        }
    }
    let mut deps = Dependencies {
        bindings,
        base,
        data: false,
        valid: true,
    };
    deps.visit_expr(expr);
    deps.valid.then_some(deps.data)
}

/// Supply a recorded navigation context without consulting or loading a document.
/// Cookie commands still go to the live Chrome profile, scoped to each target URL.
pub struct HttpSurface<S> {
    pub session: S,
    pub url: String,
}
impl<S: Session> Session for HttpSurface<S> {
    async fn command(&self, method: &str, params: Value) -> Result<Value, String> {
        if method == "Runtime.evaluate" {
            if params["expression"]
                == "({url:location.href,language:navigator.language,languages:navigator.languages})"
            {
                return Ok(
                    json!({"result":{"value":{"url":self.url,"language":"en-US","languages":["en-US"]}}}),
                );
            }
            return Err("HTTP replay cannot read page state; run the browser program again".into());
        }
        self.session.command(method, params).await
    }
    fn headers(&self, origin: &str, url: &str, method: &str) -> Value {
        self.session.headers(origin, url, method)
    }
}
fn unavailable() -> SurfaceError {
    SurfaceError::Action("HTTP replay cannot use the DOM; run the browser program again".into())
}
#[async_trait::async_trait]
impl<S: Session + Send> Surface for HttpSurface<S> {
    async fn url(&self) -> Result<String, SurfaceError> {
        Ok(self.url.clone())
    }
    async fn brief(&self, _: usize) -> Result<String, SurfaceError> {
        Ok(format!("url {}\nHTTP replay; no document loaded", self.url))
    }
    async fn tree(&self) -> Result<Tree, SurfaceError> {
        Err(unavailable())
    }
    async fn navigate(&self, _: &str) -> Result<(), SurfaceError> {
        Err(unavailable())
    }
    async fn click(&self, _: Ref) -> Result<Effect, SurfaceError> {
        Err(unavailable())
    }
    async fn fill(&self, _: Ref, _: &str, _: bool) -> Result<Effect, SurfaceError> {
        Err(unavailable())
    }
    async fn select(&self, _: Ref, _: &str) -> Result<Effect, SurfaceError> {
        Err(unavailable())
    }
    async fn key(&self, _: &str) -> Result<Effect, SurfaceError> {
        Err(unavailable())
    }
    async fn scroll(&self, _: i64) -> Result<(), SurfaceError> {
        Err(unavailable())
    }
    async fn settle(&self) -> Result<bool, SurfaceError> {
        Err(unavailable())
    }
    async fn fetch(
        &self,
        url: &str,
        method: &str,
        body: Value,
        headers: Value,
        allow_write: bool,
    ) -> Result<Value, SurfaceError> {
        if method != "GET" && !method.eq_ignore_ascii_case("get") || allow_write || !body.is_null()
        {
            return Err(unavailable());
        }
        crate::sdk_fetch::execute(self, url, method, body, headers, false, vec![], json!({}))
            .await
            .map_err(SurfaceError::Action)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn dependency_analysis_is_fail_closed() {
        let nav = "navigate('https://example.test/')\n";
        for body in ["data = fetch('/latest.json?order=created')\ndone([x['title'] for x in data['body']['topics'][:5]])", "data = fetch('/latest.json', method='GET')\nrows = data['body']\ndone(rows)"] {
            assert!(plan(&format!("{nav}{body}")).is_some());
        }
        for body in [
            "data = read('main')\ndone(data)",
            "data = fetch('/data', method='POST')\ndone(data)",
            "data = fetch('/data', 'HEAD')\ndone(data)",
            "data = fetch('/data')\nx = read('main')\ndone(data)",
            "data = fetch('/data')\ndone('invented')",
            "f = read\ndata = f('main')\ndone(data)",
            "data = fetch('/data')\nclick('button')\ndone(data)",
            "data = fetch('/data')\ndata = 'fake'\ndone(data)",
        ] {
            assert!(plan(&format!("{nav}{body}")).is_none(), "{body}");
        }
    }
}
