//! Literal slots are rewritten as complete AST expressions, never code substitution.
use crate::*;
use anyhow::{Context, Result};
use ruff_python_ast::{
    self as ast,
    visitor::{walk_expr, Visitor},
};
use ruff_text_size::Ranged;
use serde_json::Value;
use std::collections::BTreeMap;

fn literals(source: &str) -> Result<Vec<(std::ops::Range<usize>, Value)>> {
    struct Literals<'s> {
        source: &'s str,
        values: Vec<(std::ops::Range<usize>, Value)>,
    }
    impl<'a> Visitor<'a> for Literals<'_> {
        fn visit_expr(&mut self, expr: &'a ast::Expr) {
            // Field names, indexes, selectors and guards are program structure,
            // never new task inputs. Slot values can still come from assignments.
            match expr {
                ast::Expr::Subscript(s) => {
                    self.visit_expr(&s.value);
                    return;
                }
                ast::Expr::Dict(d) => {
                    for item in &d.items {
                        self.visit_expr(&item.value);
                    }
                    return;
                }
                _ => (),
            }
            if let ast::Expr::Call(call) = expr {
                let name = match call.func.as_ref() {
                    ast::Expr::Name(n) => n.id.as_str(),
                    _ => "",
                };
                if matches!(
                    name,
                    "navigate"
                        | "expect_url"
                        | "expect_text"
                        | "expect"
                        | "read"
                        | "read_all"
                        | "read_lines"
                        | "read_re"
                        | "table"
                        | "state"
                        | "exists"
                ) {
                    return;
                }
                if let ast::Expr::Attribute(a) = call.func.as_ref() {
                    if a.attr.as_str() == "get" {
                        self.visit_expr(&a.value);
                        for arg in call.arguments.args.iter().skip(1) {
                            self.visit_expr(arg);
                        }
                        return;
                    }
                }
                // Saved dependency IDs, parameter names and the save name are
                // metadata, never task slots. Actual call values remain bindable.
                if matches!(name, "_function_bound_call" | "done") {
                    for arg in call
                        .arguments
                        .args
                        .iter()
                        .skip(if name == "_function_bound_call" { 2 } else { 0 })
                    {
                        self.visit_expr(arg);
                    }
                    for keyword in &call.arguments.keywords {
                        if name != "done"
                            || !keyword.arg.as_ref().is_some_and(|a| a.as_str() == "save")
                        {
                            self.visit_expr(&keyword.value);
                        }
                    }
                    return;
                }
            }
            let value = match expr {
                ast::Expr::StringLiteral(s) => Some(Value::String(s.value.to_str().into())),
                ast::Expr::NumberLiteral(n) => serde_json::from_str(&self.source[n.range()]).ok(),
                ast::Expr::BooleanLiteral(b) => Some(Value::Bool(b.value)),
                _ => None,
            };
            if let Some(value) = value {
                self.values.push((expr.range().into(), value));
            } else if !matches!(expr, ast::Expr::FString(_)) {
                walk_expr(self, expr);
            }
        }
    }
    let module = ruff_python_parser::parse_module(source)
        .context("invalid function Python; repair its body")?;
    let mut visitor = Literals {
        source,
        values: vec![],
    };
    visitor.visit_body(&module.syntax().body);
    Ok(visitor.values)
}
pub fn goal_slots(task: &str, source: &str) -> Result<Vec<Param>> {
    let mut slots = Vec::new();
    let goal = task.to_lowercase();
    for (_, value) in literals(source)? {
        // Whole literals only. Single-character constants and URLs are structural,
        // not useful task inputs. Navigation retains the actual recorded route.
        let text = value
            .as_str()
            .map(str::to_owned)
            .unwrap_or_else(|| value.to_string());
        if text.len() < 2
            || text.contains("://")
            || !goal.contains(&text.to_lowercase())
            || slots
                .iter()
                .any(|p: &Param| p.default.as_ref() == Some(&value))
        {
            continue;
        }
        slots.push(Param {
            name: format!("p{}", slots.len() + 1),
            r#type: match &value {
                Value::String(_) => Type::Str,
                Value::Bool(_) => Type::Bool,
                Value::Number(n) if n.is_i64() || n.is_u64() => Type::Int,
                _ => Type::Float,
            },
            default: Some(value.clone()),
            slot: Some(Slot { literal: value }),
        });
    }
    Ok(slots)
}
pub fn bind_program(f: &Function, args: &BTreeMap<String, Value>) -> Result<String> {
    let Origin::Program { source, .. } = &f.origin else {
        anyhow::bail!("not a program function; use endpoint dispatch")
    };
    let mut code = source.clone();
    let mut changes = literals(source)?;
    changes.sort_by_key(|(range, _)| range.start);
    for (range, value) in changes.into_iter().rev() {
        if let Some(param) = f
            .signature
            .params
            .iter()
            .find(|p| p.slot.as_ref().is_some_and(|s| s.literal == value))
        {
            let bound = args
                .get(&param.name)
                .context("missing bound slot; inspect the signature")?;
            if bound == &value {
                continue;
            }
            let literal = match bound {
                Value::Bool(true) => "True".into(),
                Value::Bool(false) => "False".into(),
                Value::Null => "None".into(),
                _ => bound.to_string(),
            };
            code.replace_range(range, &literal);
        }
    }
    Ok(code)
}
pub fn first_navigation_url(source: &str) -> Option<String> {
    struct Navigation(Option<String>);
    impl<'a> Visitor<'a> for Navigation {
        fn visit_expr(&mut self, expr: &'a ast::Expr) {
            if self.0.is_some() {
                return;
            }
            if let ast::Expr::Call(call) = expr {
                if matches!(call.func.as_ref(), ast::Expr::Name(n) if n.id.as_str() == "navigate") {
                    if let Some(ast::Expr::StringLiteral(s)) =
                        call.arguments.args.first().or_else(|| {
                            call.arguments
                                .keywords
                                .iter()
                                .find(|k| k.arg.as_ref().is_some_and(|a| a.as_str() == "url"))
                                .map(|k| &k.value)
                        })
                    {
                        self.0 = Some(s.value.to_str().into());
                    }
                }
            }
            walk_expr(self, expr);
        }
    }
    let parsed = ruff_python_parser::parse_module(source).ok()?;
    let mut nav = Navigation(None);
    nav.visit_body(&parsed.syntax().body);
    nav.0
}

impl Catalog {
    /// Capture executed site references by ID before a newly named program can
    /// change the namespace. Attribute ranges never overlap, including nested calls.
    pub fn bind_calls(
        &self,
        source: &str,
        called: &std::collections::BTreeSet<String>,
    ) -> Result<String> {
        struct References<'a> {
            catalog: &'a Catalog,
            called: &'a std::collections::BTreeSet<String>,
            edits: Vec<(std::ops::Range<usize>, String)>,
            shadowed: bool,
        }
        impl<'a> Visitor<'a> for References<'_> {
            fn visit_stmt(&mut self, stmt: &'a ast::Stmt) {
                let shadows =
                    |e: &ast::Expr| matches!(e,ast::Expr::Name(n) if n.id.as_str()=="site");
                self.shadowed |= match stmt {
                    ast::Stmt::Assign(a) => a.targets.iter().any(shadows),
                    ast::Stmt::AnnAssign(a) => shadows(&a.target),
                    ast::Stmt::AugAssign(a) => shadows(&a.target),
                    _ => false,
                };
                ruff_python_ast::visitor::walk_stmt(self, stmt);
            }
            fn visit_expr(&mut self, expr: &'a ast::Expr) {
                if let ast::Expr::Attribute(a) = expr {
                    if matches!(a.value.as_ref(),ast::Expr::Name(n) if n.id.as_str()=="site") {
                        if let Some(f) = self
                            .catalog
                            .resolve(a.attr.as_str())
                            .filter(|f| self.called.contains(&f.id))
                        {
                            let names = f
                                .signature
                                .params
                                .iter()
                                .map(|p| p.name.as_str())
                                .collect::<Vec<_>>();
                            self.edits.push((a.range().into(),format!("(lambda *args, **kwargs: _function_bound_call({}, {}, args, kwargs))",serde_json::json!(f.id),serde_json::json!(names))));
                        }
                    }
                }
                walk_expr(self, expr);
            }
        }
        let parsed = ruff_python_parser::parse_module(source)
            .context("invalid saved program; repair its Python")?;
        let mut references = References {
            catalog: self,
            called,
            edits: vec![],
            shadowed: false,
        };
        references.visit_body(&parsed.syntax().body);
        if references.shadowed {
            return Ok(source.into());
        }
        references.edits.sort_by_key(|(range, _)| range.start);
        let mut bound = source.to_owned();
        for (range, replacement) in references.edits.into_iter().rev() {
            bound.replace_range(range, &replacement);
        }
        Ok(bound)
    }
}
