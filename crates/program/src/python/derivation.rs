//! Bounded verification of straight-line arithmetic over actual table returns.
//! Unsupported Python stays subject to lexical grounding; never infer provenance
//! merely because an answer happens to equal a possible sum of visible numbers.
use super::*;
use ruff_text_size::Ranged;
use serde_json::Value;
use std::collections::BTreeMap;

const LIMIT: usize = 1024 * 1024;
#[derive(Default)]
pub(super) struct Derivations {
    tables: BTreeMap<usize, Value>,
    bytes: usize,
}
impl Derivations {
    pub(super) fn table(&mut self, position: usize, value: Value) {
        self.bytes = self.bytes.saturating_add(budget::json_size(&value));
        if self.bytes <= LIMIT {
            self.tables.insert(position, value);
        } else {
            self.tables.clear();
        }
    }
    pub(super) fn allocation_allowance(&self) -> usize {
        if self.tables.is_empty() || self.bytes > LIMIT {
            0
        } else {
            2 * LIMIT
        }
    }
    pub(super) fn answer(
        &self,
        source: &str,
        body: &[ast::Stmt],
        position: usize,
    ) -> Option<String> {
        if self.tables.is_empty() || self.bytes > LIMIT {
            return None;
        }
        let mut bindings = HashMap::new();
        let mut left = LIMIT;
        for stmt in body {
            match stmt {
                ast::Stmt::Assign(stmt) => {
                    let value = self.eval(&stmt.value, source, &bindings, &mut left, 0);
                    if value.is_none() {
                        bindings.clear();
                    }
                    for target in &stmt.targets {
                        let ast::Expr::Name(name) = target else {
                            return None;
                        };
                        left = left
                            .checked_sub(value.as_ref().map_or(1, |v| budget::json_size(&v.0)))?;
                        bindings.insert(name.id.to_string(), value.clone());
                    }
                }
                ast::Stmt::Expr(stmt) => {
                    let ast::Expr::Call(call) = stmt.value.as_ref() else {
                        return None;
                    };
                    if call.range().start().to_usize() == position {
                        let (value, derived) = self.eval(
                            call.arguments.args.first()?,
                            source,
                            &bindings,
                            &mut left,
                            0,
                        )?;
                        return derived.then(|| {
                            value
                                .as_str()
                                .map(str::to_owned)
                                .unwrap_or_else(|| value.to_string())
                        });
                    }
                    // Only actual host calls can precede completion without
                    // mutating a tracked Python object or rebinding a name.
                    let ast::Expr::Name(name) = call.func.as_ref() else {
                        return None;
                    };
                    if !FUNCTIONS.contains(&name.id.as_str())
                        || bindings.contains_key(name.id.as_str())
                    {
                        return None;
                    }
                }
                _ => return None,
            }
        }
        None
    }
    fn eval(
        &self,
        expr: &ast::Expr,
        source: &str,
        bindings: &HashMap<String, Option<(Value, bool)>>,
        left: &mut usize,
        depth: usize,
    ) -> Option<(Value, bool)> {
        if depth > 64 {
            return None;
        }
        *left = left.checked_sub(1)?;
        let result = match expr {
            ast::Expr::Name(n) => bindings.get(n.id.as_str())?.clone()?,
            ast::Expr::StringLiteral(s) => (Value::String(s.value.to_str().to_owned()), false),
            ast::Expr::NumberLiteral(n) => (
                serde_json::from_str(
                    source.get(n.range.start().to_usize()..n.range.end().to_usize())?,
                )
                .ok()?,
                false,
            ),
            ast::Expr::Subscript(s) => {
                let (value, derived) = self.eval(&s.value, source, bindings, left, depth + 1)?;
                let (key, _) = self.eval(&s.slice, source, bindings, left, depth + 1)?;
                let selected = if let Some(key) = key.as_str() {
                    value.get(key)?
                } else {
                    value.get(usize::try_from(key.as_u64()?).ok()?)?
                };
                (selected.clone(), derived)
            }
            ast::Expr::BinOp(b) => {
                let (a, da) = self.eval(&b.left, source, bindings, left, depth + 1)?;
                let (bval, db) = self.eval(&b.right, source, bindings, left, depth + 1)?;
                let (a, bval) = (a.as_f64()?, bval.as_f64()?);
                let number = match b.op {
                    ast::Operator::Add => a + bval,
                    ast::Operator::Sub => a - bval,
                    ast::Operator::Mult => a * bval,
                    ast::Operator::Div if bval != 0.0 => a / bval,
                    _ => return None,
                };
                (
                    Value::Number(serde_json::Number::from_f64(number)?),
                    da || db,
                )
            }
            ast::Expr::Call(c) => {
                if let Some(table) = self.tables.get(&c.range().start().to_usize()) {
                    (table.clone(), true)
                } else {
                    let ast::Expr::Name(name) = c.func.as_ref() else {
                        return None;
                    };
                    if bindings.contains_key(name.id.as_str())
                        || c.arguments.args.len() != 1
                        || !c.arguments.keywords.is_empty()
                    {
                        return None;
                    }
                    let (value, derived) =
                        self.eval(&c.arguments.args[0], source, bindings, left, depth + 1)?;
                    let value = match name.id.as_str() {
                        "int" => {
                            let n = value.as_f64()?;
                            if n.abs() > 9_007_199_254_740_991.0 {
                                return None;
                            }
                            Value::from(n.trunc() as i64)
                        }
                        "float" => Value::Number(serde_json::Number::from_f64(value.as_f64()?)?),
                        "str" => Value::String(
                            value
                                .as_str()
                                .map(str::to_owned)
                                .unwrap_or_else(|| value.to_string()),
                        ),
                        _ => return None,
                    };
                    (value, derived)
                }
            }
            _ => return None,
        };
        *left = left.checked_sub(budget::json_size(&result.0))?;
        Some(result)
    }
}

/// Conservative data lineage for publication: an executed data read must flow
/// through the done expression. Matching sample/answer text alone is insufficient.
pub(super) fn used_data(source: &str, reads: &[(usize, String, bool)], done: usize) -> Vec<String> {
    use std::collections::BTreeSet;
    #[derive(Clone, Default)]
    struct Links {
        rows: BTreeSet<String>,
        wrappers: BTreeSet<String>,
    }
    impl Links {
        fn extend(&mut self, other: Self) {
            self.rows.extend(other.rows);
            self.wrappers.extend(other.wrappers);
        }
        fn select(mut self, key: &ast::Expr) -> Self {
            match key {
                ast::Expr::StringLiteral(s) if s.value.to_str() == "body" => {
                    self.rows.append(&mut self.wrappers)
                }
                ast::Expr::NumberLiteral(_) => (), // requests()[index] still carries a response wrapper
                _ => self.wrappers.clear(),        // status/headers are not endpoint rows
            }
            self
        }
    }
    fn deps(
        expr: &ast::Expr,
        bindings: &HashMap<String, Links>,
        reads: &[(usize, String, bool)],
    ) -> Links {
        struct Dependencies<'a> {
            bindings: &'a HashMap<String, Links>,
            reads: &'a [(usize, String, bool)],
            found: Links,
        }
        impl<'a> Visitor<'a> for Dependencies<'_> {
            fn visit_expr(&mut self, expr: &'a ast::Expr) {
                self.found.extend(deps(expr, self.bindings, self.reads));
            }
        }
        match expr {
            ast::Expr::Name(n) => bindings.get(n.id.as_str()).cloned().unwrap_or_default(),
            ast::Expr::Subscript(s) => deps(&s.value, bindings, reads).select(&s.slice),
            ast::Expr::Call(c) => {
                let mut found = Links::default();
                for (_, url, wrapper) in reads
                    .iter()
                    .filter(|(pos, _, _)| *pos == c.range().start().to_usize())
                {
                    if *wrapper {
                        found.wrappers.insert(url.clone());
                    } else {
                        found.rows.insert(url.clone());
                    }
                }
                if !found.rows.is_empty() || !found.wrappers.is_empty() {
                    return found;
                }
                if let ast::Expr::Attribute(attr) = c.func.as_ref() {
                    if attr.attr.as_str() == "get" {
                        if let Some(key) = c.arguments.args.first() {
                            return deps(&attr.value, bindings, reads).select(key);
                        }
                    }
                }
                let pure = match c.func.as_ref() {
                    ast::Expr::Name(n) => {
                        [
                            "str", "int", "float", "len", "sorted", "list", "dict", "tuple", "sum",
                            "min", "max", "pick", "where", "latest", "earliest", "sort_by",
                        ]
                        .contains(&n.id.as_str())
                            && !bindings.contains_key(n.id.as_str())
                    }
                    ast::Expr::Attribute(a) => {
                        matches!(a.value.as_ref(), ast::Expr::Name(n) if n.id.as_str() == "json")
                            && a.attr.as_str() == "dumps"
                    }
                    _ => false,
                };
                if pure {
                    for arg in c
                        .arguments
                        .args
                        .iter()
                        .chain(c.arguments.keywords.iter().map(|k| &k.value))
                    {
                        found.extend(deps(arg, bindings, reads));
                    }
                }
                found
            }
            _ => {
                let mut visitor = Dependencies {
                    bindings,
                    reads,
                    found: Links::default(),
                };
                walk_expr(&mut visitor, expr);
                visitor.found
            }
        }
    }
    let Ok(module) = parse_module(source) else {
        return vec![];
    };
    let mut bindings = HashMap::new();
    for statement in &module.syntax().body {
        match statement {
            ast::Stmt::Assign(a) => {
                let value = deps(&a.value, &bindings, reads);
                for target in &a.targets {
                    if let ast::Expr::Name(n) = target {
                        bindings.insert(n.id.to_string(), value.clone());
                    } else {
                        return vec![];
                    }
                }
            }
            ast::Stmt::Expr(e) => {
                if let ast::Expr::Call(c) = e.value.as_ref() {
                    if c.range().start().to_usize() == done {
                        return c
                            .arguments
                            .args
                            .first()
                            .or_else(|| {
                                c.arguments
                                    .keywords
                                    .iter()
                                    .find(|k| {
                                        k.arg.as_ref().is_some_and(|a| a.as_str() == "answer")
                                    })
                                    .map(|k| &k.value)
                            })
                            .map(|e| {
                                let mut links = deps(e, &bindings, reads);
                                links.rows.append(&mut links.wrappers);
                                links.rows.into_iter().collect()
                            })
                            .unwrap_or_default();
                    }
                    if !matches!(c.func.as_ref(), ast::Expr::Name(n) if FUNCTIONS.contains(&n.id.as_str()))
                    {
                        bindings.clear();
                    }
                }
            }
            ast::Stmt::Import(_) | ast::Stmt::ImportFrom(_) | ast::Stmt::Assert(_) => (),
            _ => bindings.clear(),
        }
    }
    vec![]
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn publication_requires_answer_data_lineage_not_status_or_unused_traffic() {
        for (suffix, used) in [
            ("done(r['body'][0]['title'])", true),
            ("data=r['body']\ndone(data)", true),
            ("done(str(r))", true),
            ("done(r['status'])", false),
            ("done(r.get('status'))", false),
            ("done(read('main'))", false),
            ("r={}\ndone(r)", false),
            ("done(ignore(r))", false),
        ] {
            let source = format!("r=fetch('/api')\n{suffix}");
            let result = used_data(
                &source,
                &[(
                    source.find("fetch(").unwrap(),
                    "https://example.test/api".into(),
                    true,
                )],
                source.find("done(").unwrap(),
            );
            assert_eq!(!result.is_empty(), used, "{source}");
        }
    }
    fn derive(source: &str) -> Option<String> {
        let mut d = Derivations::default();
        d.table(
            source.find("table(").unwrap(),
            serde_json::json!([
                {"Price":{"typed":{"value":17}}}, {"Price":{"typed":{"value":29}}}
            ]),
        );
        let parsed = parse_module(source).unwrap();
        d.answer(source, &parsed.syntax().body, source.find("done(").unwrap())
    }
    #[test]
    fn arithmetic_requires_executed_table_provenance() {
        let prefix = "rows=table('table')\na=rows[0]['Price']['typed']['value']\nb=rows[1]['Price']['typed']['value']\n";
        for (expr, expected) in [
            ("str(int(a+b))", "46"),
            ("int(b-a)", "12"),
            ("int(a*2)", "34"),
        ] {
            assert_eq!(
                derive(&format!("{prefix}done({expr})")),
                Some(expected.into())
            );
        }
        for suffix in [
            "done('46')",
            "done(str(46))",
            "a=23\nb=23\ndone(str(a+b))",
            "rows[0]=99\ndone(str(int(a+b)))",
            "if True:\n    a=100\ndone(str(int(a+b)))",
            "int=lambda x: 46\ndone(str(int(a+b)))",
            "rows.clear()\ndone(str(int(a+b)))",
        ] {
            assert_eq!(derive(&format!("{prefix}{suffix}")), None, "{suffix}");
        }
        assert_eq!(
            Derivations::default().answer(
                &format!("{prefix}done(str(int(a+b)))"),
                &[],
                prefix.len()
            ),
            None
        );
    }
    #[test]
    fn provenance_is_bounded() {
        let mut d = Derivations::default();
        d.table(5, Value::String("x".repeat(LIMIT + 1)));
        assert!(d.tables.is_empty());
        assert_eq!(d.answer("rows=table('table')\ndone(rows)", &[], 20), None);
    }
}
