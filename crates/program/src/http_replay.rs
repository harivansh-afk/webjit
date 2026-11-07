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

/// Prove the answer depends on GET data and pure expressions.
/// Reject DOM dependencies (even unused reads), aliases and unproven control flow.
pub fn plan(source: &str) -> Option<Plan> {
    let parsed = ruff_python_parser::parse_module(source).ok()?;
    let mut bindings = HashMap::new();
    let mut url = first_fetch_url(source);
    let mut navigated = false;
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
                if matches!(c.func.as_ref(), ast::Expr::Attribute(_)) {
                    collection_statement(stmt, &mut bindings, url.as_deref())?;
                    continue;
                }
                let ast::Expr::Name(n) = c.func.as_ref() else {
                    return None;
                };
                match n.id.as_str() {
                    "navigate" if !navigated && !fetched => {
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
                        navigated = true;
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
                            || c.arguments.keywords.iter().any(|k| {
                                !k.arg.as_ref().is_some_and(|n| n == "save")
                                    || !matches!(k.value, ast::Expr::StringLiteral(_))
                            })
                            || !expression(&c.arguments.args[0], &bindings, url.as_deref())?
                        {
                            return None;
                        }
                        done = true;
                    }
                    _ => return None,
                }
            }
            ast::Stmt::For(_) => collection_statement(stmt, &mut bindings, url.as_deref())?,
            ast::Stmt::FunctionDef(f) => {
                function(f, &bindings, url.as_deref())?;
                bindings.insert(f.name.to_string(), true);
            }
            ast::Stmt::If(s) => {
                expression(&s.test, &bindings, url.as_deref())?;
                let original = bindings.clone();
                let mut branches = vec![];
                let mut branch = original.clone();
                assignments(&s.body, &mut branch, url.as_deref())?;
                branches.push(branch);
                let mut has_else = false;
                for clause in &s.elif_else_clauses {
                    if let Some(test) = &clause.test {
                        expression(test, &original, url.as_deref())?;
                    } else {
                        has_else = true;
                    }
                    let mut branch = original.clone();
                    assignments(&clause.body, &mut branch, url.as_deref())?;
                    branches.push(branch);
                }
                if !has_else {
                    branches.push(original);
                }
                bindings = branches[0]
                    .iter()
                    .filter(|(name, _)| branches.iter().all(|b| b.contains_key(*name)))
                    .map(|(name, data)| (name.clone(), *data && branches.iter().all(|b| b[name])))
                    .collect();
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
/// An absolute literal fetch supplies the origin when no document is involved.
pub fn first_fetch_url(source: &str) -> Option<String> {
    struct First(Option<String>);
    impl<'a> Visitor<'a> for First {
        fn visit_expr(&mut self, expr: &'a ast::Expr) {
            if let ast::Expr::Call(c) = expr {
                if matches!(c.func.as_ref(), ast::Expr::Name(n) if n.id == "fetch")
                    && self.0.is_none()
                {
                    let target = c.arguments.args.first().or_else(|| {
                        c.arguments
                            .keywords
                            .iter()
                            .find(|k| k.arg.as_ref().is_some_and(|n| n == "url"))
                            .map(|k| &k.value)
                    });
                    if let Some(ast::Expr::StringLiteral(s)) = target {
                        self.0 = url::Url::parse(s.value.to_str())
                            .ok()
                            .filter(|u| {
                                matches!(u.scheme(), "http" | "https")
                                    && u.username().is_empty()
                                    && u.password().is_none()
                            })
                            .map(|u| u.to_string());
                    }
                }
            }
            walk_expr(self, expr);
        }
    }
    let parsed = ruff_python_parser::parse_module(source).ok()?;
    let mut first = First(None);
    first.visit_body(&parsed.syntax().body);
    first.0
}
// Local list mutations are pure, but their arguments and loop bodies still
// undergo the same GET-only/DOM-free analysis as ordinary expressions.
fn collection_statement(
    stmt: &ast::Stmt,
    bindings: &mut HashMap<String, bool>,
    base: Option<&str>,
) -> Option<()> {
    match stmt {
        ast::Stmt::Expr(s) => {
            let ast::Expr::Call(c) = s.value.as_ref() else {
                return None;
            };
            let ast::Expr::Attribute(a) = c.func.as_ref() else {
                return None;
            };
            let ast::Expr::Name(n) = a.value.as_ref() else {
                return None;
            };
            let mut data = *bindings.get(n.id.as_str())?;
            match a.attr.as_str() {
                "append" if c.arguments.args.len() == 1 && c.arguments.keywords.is_empty() => {
                    data |= expression(&c.arguments.args[0], bindings, base)?;
                }
                "sort" if c.arguments.args.is_empty() => {
                    for kw in &c.arguments.keywords {
                        if !matches!(kw.arg.as_ref()?.as_str(), "key" | "reverse") {
                            return None;
                        }
                        expression(&kw.value, bindings, base)?;
                    }
                }
                _ => return None,
            }
            bindings.insert(n.id.to_string(), data);
        }
        ast::Stmt::For(s) => {
            if s.is_async || !s.orelse.is_empty() {
                return None;
            }
            let ast::Expr::Name(n) = s.target.as_ref() else {
                return None;
            };
            if reserved(n.id.as_str()) || pure(n.id.as_str()) {
                return None;
            }
            let data = expression(&s.iter, bindings, base)?;
            bindings.insert(n.id.to_string(), data);
            for stmt in &s.body {
                if matches!(stmt, ast::Stmt::Assign(_)) {
                    assignments(std::slice::from_ref(stmt), bindings, base)?;
                } else {
                    collection_statement(stmt, bindings, base)?;
                }
            }
        }
        _ => return None,
    }
    Some(())
}
/// A user-defined function is pure when every statement of its body passes the
/// same GET-only, DOM-free analysis. Parameters are opaque data.
fn function(
    f: &ast::StmtFunctionDef,
    bindings: &HashMap<String, bool>,
    base: Option<&str>,
) -> Option<()> {
    if f.is_async || !f.decorator_list.is_empty() {
        return None;
    }
    let mut scope = bindings.clone();
    scope.insert(f.name.to_string(), true);
    for p in f.parameters.iter() {
        let name = p.name().as_str();
        if reserved(name) || pure(name) {
            return None;
        }
        if let Some(default) = p.default() {
            expression(default, &scope, base)?;
        }
        scope.insert(name.to_owned(), true);
    }
    block(&f.body, &mut scope, base)
}
fn block(body: &[ast::Stmt], scope: &mut HashMap<String, bool>, base: Option<&str>) -> Option<()> {
    for stmt in body {
        match stmt {
            ast::Stmt::Assign(_) => assignments(std::slice::from_ref(stmt), scope, base)?,
            ast::Stmt::AugAssign(a) => {
                let ast::Expr::Name(n) = a.target.as_ref() else {
                    return None;
                };
                if reserved(n.id.as_str()) || pure(n.id.as_str()) {
                    return None;
                }
                let data = expression(&a.value, scope, base)?
                    | scope.get(n.id.as_str()).copied().unwrap_or(false);
                scope.insert(n.id.to_string(), data);
            }
            ast::Stmt::Expr(_) => collection_statement(stmt, scope, base)?,
            ast::Stmt::For(s) => {
                if s.is_async || !s.orelse.is_empty() {
                    return None;
                }
                let ast::Expr::Name(n) = s.target.as_ref() else {
                    return None;
                };
                if reserved(n.id.as_str()) || pure(n.id.as_str()) {
                    return None;
                }
                let data = expression(&s.iter, scope, base)?;
                scope.insert(n.id.to_string(), data);
                block(&s.body, scope, base)?;
            }
            ast::Stmt::If(s) => {
                expression(&s.test, scope, base)?;
                block(&s.body, scope, base)?;
                for clause in &s.elif_else_clauses {
                    if let Some(test) = &clause.test {
                        expression(test, scope, base)?;
                    }
                    block(&clause.body, scope, base)?;
                }
            }
            ast::Stmt::Return(r) => {
                if let Some(value) = &r.value {
                    expression(value, scope, base)?;
                }
            }
            ast::Stmt::FunctionDef(f) => {
                function(f, scope, base)?;
                scope.insert(f.name.to_string(), true);
            }
            ast::Stmt::Pass(_) | ast::Stmt::Break(_) | ast::Stmt::Continue(_) => {}
            _ => return None,
        }
    }
    Some(())
}
fn assignments(
    body: &[ast::Stmt],
    bindings: &mut HashMap<String, bool>,
    base: Option<&str>,
) -> Option<()> {
    for stmt in body {
        let ast::Stmt::Assign(a) = stmt else {
            return None;
        };
        let data = expression(&a.value, bindings, base)?;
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
    Some(())
}
fn reserved(name: &str) -> bool {
    matches!(name, "fetch" | "navigate" | "done" | "expect_url" | "json")
}
fn pure(name: &str) -> bool {
    matches!(
        name,
        "isinstance"
            | "str"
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
                    if n.ctx == ast::ExprContext::Store
                        && (reserved(n.id.as_str()) || pure(n.id.as_str()))
                    {
                        self.valid = false;
                    }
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
                        // A program-defined function or lambda, already analysed.
                        ast::Expr::Name(n) if self.bindings.contains_key(n.id.as_str()) => {}
                        ast::Expr::Attribute(a)
                            if a.attr.as_str() == "loads"
                                && matches!(a.value.as_ref(), ast::Expr::Name(n) if n.id == "json") =>
                            {}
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
                ast::Expr::Lambda(l) => {
                    if let Some(params) = &l.parameters {
                        self.valid &= params
                            .iter()
                            .all(|p| !reserved(p.name().as_str()) && !pure(p.name().as_str()));
                    }
                }
                ast::Expr::Named(_)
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
    /// Cold requests have no visited document; never borrow profile credentials.
    pub anonymous: bool,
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
        crate::sdk_fetch::execute(
            self,
            url,
            method,
            body,
            headers,
            false,
            vec![],
            json!({"cookies":if self.anonymous {"none"} else {"profile"}}),
        )
        .await
        .map_err(SurfaceError::Action)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn imperative_projection_is_http_only_but_loop_effects_are_rejected() {
        let source = include_str!("../tests/fixtures/fetch_topics_fstring.py");
        let compiled = plan(source).unwrap();
        assert!(compiled.source.starts_with("pass"));
        for bad in [
            source.replace("out.append(", "read("),
            source.replace("for t in", "for fetch in"),
            source.replace("t['created_at'], reverse", "js('document.title'), reverse"),
            source.replace(
                "t['title']",
                "fetch('https://meta.discourse.org/save', method='POST')",
            ),
        ] {
            assert!(plan(&bad).is_none(), "{bad}");
        }
    }
    #[test]
    fn user_defined_functions_replay_over_http_when_their_bodies_are_pure() {
        let source = include_str!("../tests/fixtures/fetch_topics_defs.py");
        let planned = plan(source).unwrap();
        assert_eq!(
            planned.url,
            "https://meta.discourse.org/latest.json?order=created&ascending=false"
        );
        assert!(planned.source.contains("def cname"));
        let prefixed = format!(
            "navigate('https://meta.discourse.org/latest?order=created')\nexpect_url('https://meta.discourse.org/latest?order=created')\n{source}"
        );
        let planned = plan(&prefixed).unwrap();
        assert_eq!(
            planned.url,
            "https://meta.discourse.org/latest?order=created"
        );
        assert!(planned.source.starts_with("pass\npass\n"));
        for (from, to) in [
            (
                "if not c: return 'unknown'",
                "if not c: return read('main')",
            ),
            ("if not c: return 'unknown'", "if not c: return js('1')"),
            ("if not c: return 'unknown'", "if not c: click('e1')"),
        ] {
            assert!(plan(&source.replace(from, to)).is_none(), "{to}");
        }
    }
    #[test]
    fn fetch_only_transcript_needs_no_navigation_and_rejects_dom_or_writes() {
        let source = include_str!("../tests/fixtures/fetch_topics.py");
        let plan = plan(source).unwrap();
        assert_eq!(plan.source, source);
        assert_eq!(
            plan.url,
            "https://meta.discourse.org/latest.json?order=created&ascending=false"
        );
        assert!(super::plan(&source.replace("data = r['body']", "data = read('main')")).is_none());
        assert!(super::plan(
            &source.replace("ascending=false')", "ascending=false', method='POST')")
        )
        .is_none());
        assert!(super::plan(&source.replace("lambda t:", "lambda fetch:")).is_none());
        assert!(
            super::plan(&source.replace("data = json.loads(data)", "data = read('main')"))
                .is_none()
        );
    }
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
