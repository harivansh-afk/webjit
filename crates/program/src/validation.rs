//! Literal checks are pure tree/policy lookups. Control-flow paths are checked
//! when entered; navigation and tree-changing actions start a fresh segment.
use super::*;
use ruff_python_ast::{
    self as ast,
    visitor::{walk_expr, Visitor},
};
use ruff_text_size::Ranged;

pub(super) struct LiteralCheck {
    pub position: usize,
    pub line: usize,
    pub function: String,
    pub value: Option<String>,
    pub boundary: bool,
    pub conditional: bool,
    pub scope: usize,
}

#[derive(Default)]
pub(super) struct ValidationPlan {
    pub checks: Vec<LiteralCheck>,
}

impl ValidationPlan {
    pub fn collect(body: &[ast::Stmt], source: &str) -> Self {
        struct Calls {
            newlines: Vec<usize>,
            plan: ValidationPlan,
            conditional: usize,
            scope: usize,
            next_scope: usize,
        }
        impl<'a> Visitor<'a> for Calls {
            fn visit_body(&mut self, body: &'a [ast::Stmt]) {
                let saved = self.scope;
                self.scope = self.next_scope;
                self.next_scope += 1;
                for stmt in body {
                    self.visit_stmt(stmt);
                }
                self.scope = saved;
            }
            fn visit_expr(&mut self, expr: &'a ast::Expr) {
                // Arguments execute before the enclosing call (done(read(...))).
                let conditional = matches!(
                    expr,
                    ast::Expr::If(_)
                        | ast::Expr::BoolOp(_)
                        | ast::Expr::ListComp(_)
                        | ast::Expr::SetComp(_)
                        | ast::Expr::DictComp(_)
                        | ast::Expr::Generator(_)
                        | ast::Expr::Lambda(_)
                );
                self.conditional += usize::from(conditional);
                walk_expr(self, expr);
                self.conditional -= usize::from(conditional);
                let ast::Expr::Call(call) = expr else {
                    return;
                };
                let ast::Expr::Name(name) = call.func.as_ref() else {
                    return;
                };
                let function = name.id.as_str();
                let target = matches!(
                    function,
                    "click"
                        | "fill"
                        | "select"
                        | "read"
                        | "read_lines"
                        | "state"
                        | "read_all"
                        | "exists"
                        | "expect"
                );
                let boundary = matches!(
                    function,
                    "navigate"
                        | "click"
                        | "select"
                        | "press"
                        | "key"
                        | "scroll"
                        | "wait"
                        | "expect"
                        | "expect_text"
                        | "expect_url"
                        | "js"
                        | "fetch"
                        | "reuse"
                        | "read"
                        | "read_lines"
                        | "read_all"
                        | "read_re"
                        | "brief"
                        | "requests"
                ) || (function == "fill"
                    && call
                        .arguments
                        .args
                        .get(2)
                        .is_some_and(|v| matches!(v, ast::Expr::BooleanLiteral(v) if v.value)))
                    || (function == "fill"
                        && call.arguments.keywords.iter().any(|k| {
                            k.arg.as_ref().is_some_and(|a| a.as_str() == "submit")
                                && !matches!(&k.value, ast::Expr::BooleanLiteral(v) if !v.value)
                        }));
                if !target && !boundary {
                    return;
                }
                let argument = call.arguments.args.first().or_else(|| {
                    call.arguments
                        .keywords
                        .iter()
                        .find(|k| {
                            k.arg.as_ref().is_some_and(|a| {
                                a.as_str()
                                    == if function == "navigate" {
                                        "url"
                                    } else {
                                        "target"
                                    }
                            })
                        })
                        .map(|k| &k.value)
                });
                let value = argument.and_then(|v| {
                    if let ast::Expr::StringLiteral(v) = v {
                        Some(v.value.to_str().to_owned())
                    } else {
                        None
                    }
                });
                let position = call.range().start().to_usize();
                self.plan.checks.push(LiteralCheck {
                    position,
                    line: self.newlines.partition_point(|p| *p < position) + 1,
                    function: function.into(),
                    value,
                    boundary,
                    conditional: self.conditional > 0,
                    scope: self.scope,
                });
            }
        }
        let mut calls = Calls {
            newlines: source
                .bytes()
                .enumerate()
                .filter_map(|(i, c)| (c == b'\n').then_some(i))
                .collect(),
            plan: Self::default(),
            conditional: 0,
            scope: 0,
            next_scope: 0,
        };
        calls.visit_body(body);
        calls.plan
    }

    pub fn segment(&self, position: usize, function: &str) -> &[LiteralCheck] {
        let Some(start) = self
            .checks
            .iter()
            .position(|c| c.position == position && c.function == function)
        else {
            return &[];
        };
        if self.checks[start].conditional {
            return &[];
        }
        let mut end = start;
        while let Some(check) = self.checks.get(end) {
            if check.scope != self.checks[start].scope || check.conditional {
                break;
            }
            end += 1;
            if check.boundary {
                break;
            }
        }
        &self.checks[start..end]
    }
}

pub(super) struct ValidationFailure {
    pub line: usize,
    pub reason: String,
}

impl Executor {
    pub(super) async fn validate_literals(
        &mut self,
        checks: &[LiteralCheck],
    ) -> Result<Option<ValidationFailure>, String> {
        if !checks.iter().any(|c| c.value.is_some() && !c.conditional) {
            return Ok(None);
        }
        let needs_tree = checks.iter().any(|c| {
            !c.conditional
                && c.value.is_some()
                && matches!(c.function.as_str(), "click" | "fill" | "select")
        });
        if needs_tree {
            self.observe().await?;
        }
        let base = if let Some(tree) = &self.tree {
            tree.url.clone()
        } else if checks.iter().any(|c| c.function == "navigate") {
            self.env(self.surface.clone().url()).await?
        } else {
            String::new()
        };
        let mut problems = Vec::new();
        let mut first_line = 0;
        for check in checks.iter().filter(|c| !c.conditional) {
            let Some(value) = &check.value else {
                continue;
            };
            let error = if check.function == "navigate" {
                self.allow_navigation(value, &base).err()
            } else if matches!(
                check.function.as_str(),
                "click"
                    | "fill"
                    | "select"
                    | "read"
                    | "read_lines"
                    | "state"
                    | "read_all"
                    | "exists"
                    | "expect"
            ) {
                match crate::parse_target(value) {
                    Err(error) => Some(error.to_string()),
                    Ok(_) if !needs_tree => None,
                    // These queries deliberately allow absence; guards own their wait budget.
                    Ok(_)
                        if matches!(check.function.as_str(), "exists" | "read_all" | "expect") =>
                    {
                        None
                    }
                    Ok(target) => {
                        let tree = self.tree.as_ref().unwrap();
                        let resolved =
                            if matches!(check.function.as_str(), "click" | "fill" | "select") {
                                self.resolve_write(tree, &target).map(|(n, _)| n)
                            } else {
                                resolve_read(tree, &target).or_else(|error| {
                                    webjit_core::resolve_write(tree, &target)
                                        .map(|(n, _)| n)
                                        .map_err(|_| error)
                                })
                            };
                        if let Err(error) = resolved {
                            // Pending/partial overviews cannot establish a miss. The
                            // executor waits or materializes the target before use.
                            if tree.root.states.iter().any(|s| {
                                matches!(s.as_str(), "pending_render" | "busy" | "partial")
                            }) || (!matches!(
                                check.function.as_str(),
                                "click" | "fill" | "select"
                            ) && tree
                                .root
                                .walk()
                                .any(|n| matches!(n.role.as_str(), "dialog" | "alertdialog")))
                            {
                                None
                            } else {
                                let closest = webjit_core::target_suggestions(tree, &target, 3)
                                    .iter()
                                    .map(|n| {
                                        format!(
                                            "{} {} (e{})",
                                            n.role,
                                            webjit_core::quote(
                                                &n.name.chars().take(90).collect::<String>()
                                            ),
                                            n.r#ref
                                        )
                                    })
                                    .collect::<Vec<_>>()
                                    .join(", ");
                                if problems.is_empty() {
                                    self.failure_target = Some(target);
                                }
                                let cause = if error.to_string().contains("ambiguous") {
                                    " (ambiguous; use an exact name or @index)"
                                } else if error.to_string().contains("index") {
                                    " (index out of range)"
                                } else {
                                    ""
                                };
                                Some(format!(
                                    "no {}{cause}; closest: {}",
                                    repr(value),
                                    if closest.is_empty() {
                                        "(none)"
                                    } else {
                                        &closest
                                    }
                                ))
                            }
                        } else {
                            None
                        }
                    }
                }
            } else {
                None
            };
            if let Some(error) = error {
                if first_line == 0 {
                    first_line = check.line;
                }
                problems.push(format!("line {} {}: {error}", check.line, check.function));
            }
        }
        Ok((!problems.is_empty()).then(|| ValidationFailure {
            line: first_line,
            reason: format!(
                "LookupError: validation before actions ({} problems):\n{}",
                problems.len(),
                problems.join("\n")
            ),
        }))
    }
}
