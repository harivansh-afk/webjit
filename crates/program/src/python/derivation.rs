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

#[cfg(test)]
mod tests {
    use super::*;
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
