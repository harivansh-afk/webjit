//! Bounded verification of arithmetic and JSON projections over actual host returns.
//! Unsupported Python stays subject to lexical grounding; never infer provenance
//! merely because an answer happens to equal a possible sum of visible numbers.
//! A shadow run follows user-defined functions, lambdas, loops and string
//! composition under a step budget; every fallback names its cause.
use super::*;
use ruff_text_size::Ranged;
use serde_json::Value;
use std::{
    cell::RefCell,
    collections::{BTreeMap, BTreeSet},
};

const LIMIT: usize = 1024 * 1024;
// A fetch response carries body, its json alias, and text. Account for all three
// without discarding ordinary 60 KiB responses at the conservative heap estimate.
const RETAINED_LIMIT: usize = 4 * LIMIT;
/// Nested user-defined calls the shadow run follows before giving up.
const CALL_DEPTH: usize = 24;
/// Expression, block and call nesting across the whole run; bounds the Rust stack.
const NESTING: usize = 128;

type Binding = Option<(Value, bool)>;

#[derive(Clone, Copy)]
enum Callable<'a> {
    Def(&'a ast::StmtFunctionDef),
    Lambda(&'a ast::ExprLambda),
}

#[derive(Default)]
struct Frame<'a> {
    vars: HashMap<String, Binding>,
    /// Functions and lambdas with the frame they were defined in.
    funcs: HashMap<String, (Callable<'a>, usize)>,
    parent: Option<usize>,
}

enum Flow {
    Next,
    Break,
    Continue,
    Return(Value, bool),
    Answer(Value),
}

#[derive(Default)]
pub(super) struct Derivations {
    tables: BTreeMap<usize, Value>,
    bytes: usize,
    proven: RefCell<BTreeSet<String>>,
    reason: RefCell<Option<String>>,
}
impl Derivations {
    pub(super) fn table(&mut self, position: usize, value: Value) {
        self.bytes = self.bytes.saturating_add(budget::json_size(&value));
        if self.bytes <= RETAINED_LIMIT {
            self.tables.insert(position, value);
        } else {
            self.tables.clear();
        }
    }
    /// The fetch shape exposes the same payload as body/json/text. Retain only
    /// aliases the AST can select, avoiding three copies against the same cap.
    /// Whole-wrapper answers still require exact equality with the VM result.
    pub(super) fn fetch(&mut self, position: usize, mut value: Value, body: &[ast::Stmt]) {
        struct Keys(std::collections::BTreeSet<String>);
        impl<'a> Visitor<'a> for Keys {
            fn visit_expr(&mut self, expr: &'a ast::Expr) {
                if let ast::Expr::StringLiteral(s) = expr {
                    self.0.insert(s.value.to_str().into());
                }
                walk_expr(self, expr);
            }
        }
        let mut keys = Keys(Default::default());
        keys.visit_body(body);
        if ["body", "json", "text"]
            .iter()
            .any(|key| keys.0.contains(*key))
        {
            if let Some(object) = value.as_object_mut() {
                for key in ["body", "json", "text"] {
                    if !keys.0.contains(key) {
                        object.remove(key);
                    }
                }
            }
        }
        self.table(position, value);
    }
    pub(super) fn allocation_allowance(&self) -> usize {
        if self.tables.is_empty() || self.bytes > RETAINED_LIMIT {
            0
        } else {
            self.work_limit()
        }
    }
    // Projection/filter/sort revisit the same input several times. Bound work
    // separately from the retained 4 MiB heap estimate, charging the host before eval.
    fn work_limit(&self) -> usize {
        self.bytes.saturating_mul(48).clamp(64 * 1024, 32 * LIMIT)
    }
    /// Why the last `answer` fell back to lexical grounding, when a construct,
    /// the step budget or the call depth stopped the shadow run.
    pub(super) fn reason(&self) -> Option<String> {
        self.reason.borrow().clone()
    }
    pub(super) fn answer(
        &self,
        source: &str,
        body: &[ast::Stmt],
        position: usize,
    ) -> Option<(Value, Vec<Value>)> {
        self.proven.borrow_mut().clear();
        *self.reason.borrow_mut() = None;
        if self.tables.is_empty() || self.bytes > RETAINED_LIMIT {
            return None;
        }
        let mut run = Run {
            derivations: self,
            source,
            frames: vec![Frame::default()],
            current: 0,
            left: self.work_limit(),
            depth: 0,
            stack: Vec::new(),
            line: 1,
            done: position,
            reason: None,
        };
        let result = match run.block(body) {
            Some(Flow::Answer(value)) => {
                let mut evidence = Vec::new();
                leaves(&value, &mut |v| {
                    if self.proven.borrow().contains(&v.to_string()) {
                        evidence.push(v.clone());
                    }
                });
                (!evidence.is_empty()).then_some((value, evidence))
            }
            _ => None,
        };
        if result.is_none() {
            *self.reason.borrow_mut() = run.reason;
        }
        result
    }
}

/// One shadow execution of a program over the retained host returns.
struct Run<'a> {
    derivations: &'a Derivations,
    source: &'a str,
    frames: Vec<Frame<'a>>,
    current: usize,
    left: usize,
    depth: usize,
    /// Names of the user-defined calls in progress, innermost last.
    stack: Vec<&'a str>,
    line: usize,
    done: usize,
    reason: Option<String>,
}

impl<'a> Run<'a> {
    fn line_of(&self, offset: usize) -> usize {
        self.source
            .get(..offset)
            .map_or(1, |s| s.matches('\n').count() + 1)
    }
    fn within(&self) -> String {
        self.stack
            .last()
            .map(|name| format!(" in '{name}'"))
            .unwrap_or_default()
    }
    /// The first cause wins: later failures are consequences of it.
    fn give_up<T>(&mut self, reason: String) -> Option<T> {
        self.reason.get_or_insert(reason);
        None
    }
    fn unsupported<T>(&mut self, what: &str, at: impl Ranged) -> Option<T> {
        let line = self.line_of(at.range().start().to_usize());
        self.give_up(format!("unsupported construct '{what}' at line {line}"))
    }
    fn spend(&mut self, cost: usize) -> Option<()> {
        match self.left.checked_sub(cost) {
            Some(left) => {
                self.left = left;
                Some(())
            }
            None => {
                let reason = format!(
                    "step budget exceeded{} at line {}",
                    self.within(),
                    self.line
                );
                self.give_up(reason)
            }
        }
    }
    fn chain(&self) -> impl Iterator<Item = usize> + '_ {
        std::iter::successors(Some(self.current), move |&i| self.frames[i].parent)
    }
    fn lookup(&self, name: &str) -> Option<&Binding> {
        self.chain().find_map(|i| self.frames[i].vars.get(name))
    }
    fn lookup_func(&self, name: &str) -> Option<(Callable<'a>, usize)> {
        self.chain()
            .find_map(|i| self.frames[i].funcs.get(name).copied())
    }
    fn known(&self, name: &str) -> bool {
        self.lookup(name).is_some() || self.lookup_func(name).is_some()
    }
    fn var_mut(&mut self, name: &str) -> Option<&mut (Value, bool)> {
        let frame = self
            .chain()
            .find(|&i| self.frames[i].vars.contains_key(name))?;
        self.frames[frame].vars.get_mut(name)?.as_mut()
    }
    fn bind(&mut self, name: &str, value: Binding) {
        let frame = &mut self.frames[self.current];
        frame.funcs.remove(name);
        frame.vars.insert(name.to_owned(), value);
    }
    fn define(&mut self, name: &str, callable: Callable<'a>) {
        let current = self.current;
        let frame = &mut self.frames[current];
        frame.vars.remove(name);
        frame.funcs.insert(name.to_owned(), (callable, current));
    }
    fn remember(&mut self, value: &Value, derived: bool) -> Option<()> {
        if !derived {
            return Some(());
        }
        let mut bytes = 0usize;
        {
            let left = self.left;
            let mut proven = self.derivations.proven.borrow_mut();
            leaves(value, &mut |v| {
                let key = v.to_string();
                bytes = bytes.saturating_add(1);
                if !proven.contains(&key) {
                    bytes = bytes.saturating_add(key.len().saturating_add(64));
                    if bytes <= left {
                        proven.insert(key);
                    }
                }
            });
        }
        self.spend(bytes)
    }

    fn block(&mut self, body: &'a [ast::Stmt]) -> Option<Flow> {
        self.depth += 1;
        let flow = if self.depth > NESTING {
            let reason = format!("call depth exceeded{} at line {}", self.within(), self.line);
            self.give_up(reason)
        } else {
            self.statements(body)
        };
        self.depth -= 1;
        flow
    }
    fn statements(&mut self, body: &'a [ast::Stmt]) -> Option<Flow> {
        for stmt in body {
            self.line = self.line_of(stmt.range().start().to_usize());
            self.spend(1)?;
            match self.statement(stmt)? {
                Flow::Next => {}
                flow => return Some(flow),
            }
        }
        Some(Flow::Next)
    }
    fn statement(&mut self, stmt: &'a ast::Stmt) -> Option<Flow> {
        match stmt {
            ast::Stmt::Assign(a) => {
                if let ([ast::Expr::Name(name)], ast::Expr::Lambda(lambda)) =
                    (a.targets.as_slice(), a.value.as_ref())
                {
                    self.define(name.id.as_str(), Callable::Lambda(lambda));
                    return Some(Flow::Next);
                }
                let value = self.eval(&a.value);
                if value.is_none() {
                    // Only the top level tolerates an unsupported assignment: the
                    // value could have mutated anything, so every binding is dropped.
                    if !self.stack.is_empty() {
                        return None;
                    }
                    self.frames[0].vars.clear();
                }
                for target in &a.targets {
                    self.assign(target, value.clone())?;
                }
                Some(Flow::Next)
            }
            ast::Stmt::AugAssign(a) => {
                let current = self.eval(&a.target)?;
                let value = self.eval(&a.value)?;
                let value = self.binary(a.op, current, &a.target, value, &a.value, a)?;
                self.assign(&a.target, Some(value))?;
                Some(Flow::Next)
            }
            ast::Stmt::Expr(e) => self.expression_statement(e),
            ast::Stmt::If(s) => {
                if truth(&self.eval(&s.test)?.0) {
                    return self.block(&s.body);
                }
                for clause in &s.elif_else_clauses {
                    let active = match &clause.test {
                        Some(test) => truth(&self.eval(test)?.0),
                        None => true,
                    };
                    if active {
                        return self.block(&clause.body);
                    }
                }
                Some(Flow::Next)
            }
            ast::Stmt::For(s) => {
                if s.is_async {
                    return self.unsupported("async for", s);
                }
                if !s.orelse.is_empty() {
                    return self.unsupported("for-else", s);
                }
                let (rows, derived) = self.eval(&s.iter)?;
                let rows = self.items(rows, s.iter.as_ref())?;
                for row in rows {
                    self.spend(
                        budget::json_size(&row).saturating_add(s.body.len().saturating_mul(32)),
                    )?;
                    self.assign(&s.target, Some((row, derived)))?;
                    match self.block(&s.body)? {
                        Flow::Break => break,
                        Flow::Next | Flow::Continue => {}
                        flow => return Some(flow),
                    }
                }
                Some(Flow::Next)
            }
            ast::Stmt::FunctionDef(f) => {
                if f.is_async {
                    return self.unsupported("async def", f);
                }
                if !f.decorator_list.is_empty() {
                    return self.unsupported("decorator", f);
                }
                self.define(f.name.as_str(), Callable::Def(f));
                Some(Flow::Next)
            }
            ast::Stmt::Return(r) => {
                if self.stack.is_empty() {
                    return self.unsupported("return outside a function", r);
                }
                let (value, derived) = match &r.value {
                    Some(e) => self.eval(e)?,
                    None => (Value::Null, false),
                };
                Some(Flow::Return(value, derived))
            }
            ast::Stmt::Assert(a) => {
                // The VM raised unless the assertion held; a failing shadow
                // assertion means the shadow diverged, so stop without a cause.
                truth(&self.eval(&a.test)?.0).then_some(Flow::Next)
            }
            ast::Stmt::Pass(_) | ast::Stmt::Import(_) | ast::Stmt::ImportFrom(_) => {
                Some(Flow::Next)
            }
            ast::Stmt::Break(_) => Some(Flow::Break),
            ast::Stmt::Continue(_) => Some(Flow::Continue),
            other => self.unsupported(statement_name(other), other),
        }
    }
    fn expression_statement(&mut self, e: &'a ast::StmtExpr) -> Option<Flow> {
        let call = match e.value.as_ref() {
            ast::Expr::Call(call) => call,
            ast::Expr::StringLiteral(_) => return Some(Flow::Next),
            other => return self.unsupported(expression_name(other), other),
        };
        if call.range().start().to_usize() == self.done {
            let answer = call.arguments.args.first().or_else(|| {
                call.arguments
                    .keywords
                    .iter()
                    .find(|k| k.arg.as_ref().is_some_and(|a| a.as_str() == "answer"))
                    .map(|k| &k.value)
            })?;
            let (value, _) = self.eval(answer)?;
            return Some(Flow::Answer(value));
        }
        match call.func.as_ref() {
            ast::Expr::Attribute(method)
                if matches!(method.attr.as_str(), "append" | "extend" | "sort")
                    && matches!(method.value.as_ref(), ast::Expr::Name(_)) =>
            {
                let ast::Expr::Name(receiver) = method.value.as_ref() else {
                    unreachable!()
                };
                let name = receiver.id.as_str();
                if method.attr.as_str() == "sort" {
                    if !call.arguments.args.is_empty() {
                        return self.unsupported("sort with positional arguments", call);
                    }
                    let (rows, derived) = self.eval(&method.value)?;
                    let rows = rows.as_array()?.clone();
                    let (sorted, _) = self.sort(rows, derived, &call.arguments.keywords)?;
                    *self.var_mut(name)? = (sorted, derived);
                    return Some(Flow::Next);
                }
                if call.arguments.args.len() != 1 || !call.arguments.keywords.is_empty() {
                    return self.unsupported("method arguments", call);
                }
                let (value, derived) = self.eval(&call.arguments.args[0])?;
                let pushed = if method.attr.as_str() == "append" {
                    vec![value]
                } else {
                    self.items(value, &call.arguments.args[0])?
                };
                self.spend(pushed.len())?;
                let (rows, data) = self.var_mut(name)?;
                let rows = rows.as_array_mut()?;
                for value in pushed {
                    *data = if rows.is_empty() {
                        derived
                    } else {
                        *data && derived
                    };
                    rows.push(value);
                }
                Some(Flow::Next)
            }
            ast::Expr::Name(n)
                if !self.known(n.id.as_str())
                    && (FUNCTIONS.contains(&n.id.as_str()) || n.id.as_str() == "print") =>
            {
                // Host calls can precede completion; their results are tables
                // when the answer selects them, and print has no effect.
                Some(Flow::Next)
            }
            _ => {
                self.eval(&e.value)?;
                Some(Flow::Next)
            }
        }
    }
    fn assign(&mut self, target: &'a ast::Expr, value: Binding) -> Option<()> {
        match target {
            ast::Expr::Name(n) => {
                self.bind(n.id.as_str(), value);
                Some(())
            }
            ast::Expr::Tuple(ast::ExprTuple { elts, .. })
            | ast::Expr::List(ast::ExprList { elts, .. }) => {
                let Some((value, derived)) = value else {
                    for e in elts {
                        self.assign(e, None)?;
                    }
                    return Some(());
                };
                let items = value.as_array()?;
                if items.len() != elts.len() {
                    return None;
                }
                for (e, item) in elts.iter().zip(items) {
                    self.assign(e, Some((item.clone(), derived)))?;
                }
                Some(())
            }
            ast::Expr::Subscript(s) => {
                let ast::Expr::Name(name) = s.value.as_ref() else {
                    return self.unsupported("nested subscript assignment", s);
                };
                // The container was dropped with every other binding.
                let Some((value, derived)) = value else {
                    return Some(());
                };
                let (key, _) = self.eval(&s.slice)?;
                self.spend(budget::json_size(&value))?;
                let (container, data) = self.var_mut(name.id.as_str())?;
                match container {
                    Value::Object(o) => {
                        let empty = o.is_empty();
                        o.insert(python_string(&key)?, value);
                        *data = if empty { derived } else { *data && derived };
                    }
                    Value::Array(a) => {
                        let i = index(&key, a.len())?;
                        a[i] = value;
                        *data = *data && derived;
                    }
                    _ => return None,
                }
                Some(())
            }
            other => self.unsupported("assignment target", other),
        }
    }
    /// What a `for` or `extend` iterates: array items, object keys, string characters.
    fn items(&mut self, value: Value, at: impl Ranged) -> Option<Vec<Value>> {
        match value {
            Value::Array(a) => Some(a),
            Value::Object(o) => Some(o.keys().map(|k| Value::String(k.clone())).collect()),
            Value::String(s) => {
                self.spend(s.len().saturating_mul(40))?;
                Some(s.chars().map(|c| Value::String(c.to_string())).collect())
            }
            _ => self.unsupported("iteration over a scalar", at),
        }
    }

    fn eval(&mut self, expr: &'a ast::Expr) -> Option<(Value, bool)> {
        self.depth += 1;
        let result = if self.depth > NESTING {
            let reason = format!("call depth exceeded{} at line {}", self.within(), self.line);
            self.give_up(reason)
        } else {
            self.spend(1).and_then(|_| self.expression(expr))
        };
        self.depth -= 1;
        let mut result = result?;
        self.spend(budget::json_size(&result.0))?;
        self.remember(&result.0, result.1)?;
        if !result.0.is_array() && !result.0.is_object() {
            result.1 |= self
                .derivations
                .proven
                .borrow()
                .contains(&result.0.to_string());
        }
        Some(result)
    }
    fn expression(&mut self, expr: &'a ast::Expr) -> Option<(Value, bool)> {
        if let Some((root, chain)) = path(expr) {
            if let Some(result) = self.walk(root, &chain)? {
                return Some(result);
            }
        }
        Some(match expr {
            ast::Expr::BooleanLiteral(b) => (Value::Bool(b.value), false),
            ast::Expr::NoneLiteral(_) => (Value::Null, false),
            ast::Expr::StringLiteral(s) => (Value::String(s.value.to_str().to_owned()), false),
            ast::Expr::NumberLiteral(n) => (
                serde_json::from_str(
                    self.source
                        .get(n.range.start().to_usize()..n.range.end().to_usize())?,
                )
                .ok()?,
                false,
            ),
            ast::Expr::UnaryOp(u) if u.op == ast::UnaryOp::Not => {
                let (v, d) = self.eval(&u.operand)?;
                (Value::Bool(!truth(&v)), d)
            }
            ast::Expr::UnaryOp(u) if matches!(u.op, ast::UnaryOp::USub | ast::UnaryOp::UAdd) => {
                let (value, derived) = self.eval(&u.operand)?;
                let n = value.as_i64()?;
                (
                    Value::from(if u.op == ast::UnaryOp::USub {
                        n.checked_neg()?
                    } else {
                        n
                    }),
                    derived,
                )
            }
            ast::Expr::Compare(c) => {
                let (mut previous, mut derived) = self.eval(c.first_operand())?;
                let mut matches = true;
                for (op, right) in c.ops.iter().zip(c.comparators()) {
                    let (value, data) = self.eval(right)?;
                    matches &= match op {
                        ast::CmpOp::Eq | ast::CmpOp::Is => previous == value,
                        ast::CmpOp::NotEq | ast::CmpOp::IsNot => previous != value,
                        ast::CmpOp::Lt => compare(&previous, &value)?.is_lt(),
                        ast::CmpOp::LtE => !compare(&previous, &value)?.is_gt(),
                        ast::CmpOp::Gt => compare(&previous, &value)?.is_gt(),
                        ast::CmpOp::GtE => !compare(&previous, &value)?.is_lt(),
                        ast::CmpOp::In | ast::CmpOp::NotIn => {
                            let found = match &value {
                                Value::String(s) => s.contains(previous.as_str()?),
                                Value::Array(a) => a.contains(&previous),
                                Value::Object(o) => o.contains_key(&python_string(&previous)?),
                                _ => return None,
                            };
                            found == (*op == ast::CmpOp::In)
                        }
                    };
                    derived |= data;
                    previous = value;
                    if !matches {
                        break;
                    }
                }
                (Value::Bool(matches), derived)
            }
            ast::Expr::BoolOp(b) => {
                let mut value = (Value::Null, false);
                for e in &b.values {
                    value = self.eval(e)?;
                    if truth(&value.0) == (b.op == ast::BoolOp::Or) {
                        break;
                    }
                }
                value
            }
            ast::Expr::If(i) => {
                if truth(&self.eval(&i.test)?.0) {
                    self.eval(&i.body)?
                } else {
                    self.eval(&i.orelse)?
                }
            }
            ast::Expr::FString(f) => {
                let mut formatted = String::new();
                let mut grounded = true;
                let mut interpolated = false;
                for part in f.value.iter() {
                    match part {
                        ast::FStringPartRef::Literal(literal) => formatted.push_str(&literal.value),
                        ast::FStringPartRef::FString(part) => {
                            for element in &part.elements {
                                match element {
                                    ast::InterpolatedStringElement::Literal(literal) => {
                                        formatted.push_str(&literal.value)
                                    }
                                    ast::InterpolatedStringElement::Interpolation(e) => {
                                        if e.format_spec.is_some()
                                            || e.debug_text.is_some()
                                            || !matches!(
                                                e.conversion,
                                                ast::ConversionFlag::None
                                                    | ast::ConversionFlag::Str
                                            )
                                        {
                                            return self.unsupported("format spec", f);
                                        }
                                        let (value, derived) = self.eval(&e.expression)?;
                                        formatted.push_str(&python_string(&value)?);
                                        grounded &= derived;
                                        interpolated = true;
                                    }
                                }
                            }
                        }
                    }
                }
                (Value::String(formatted), grounded && interpolated)
            }
            ast::Expr::List(ast::ExprList { elts, .. })
            | ast::Expr::Tuple(ast::ExprTuple { elts, .. }) => {
                let mut values = vec![];
                let mut derived = !elts.is_empty();
                for e in elts {
                    let (value, data) = self.eval(e)?;
                    values.push(value);
                    derived &= data;
                }
                (Value::Array(values), derived)
            }
            ast::Expr::Dict(d) => {
                let mut values = serde_json::Map::new();
                let mut derived = !d.items.is_empty();
                for item in &d.items {
                    let Some(key) = item.key.as_ref() else {
                        return self.unsupported("dict unpacking", expr);
                    };
                    let key = self.eval(key)?.0;
                    let (v, d) = self.eval(&item.value)?;
                    values.insert(python_string(&key)?, v);
                    derived &= d;
                }
                (Value::Object(values), derived)
            }
            ast::Expr::ListComp(c) => self.comprehension(&c.generators, None, &c.elt, expr)?,
            ast::Expr::Generator(c) => self.comprehension(&c.generators, None, &c.elt, expr)?,
            ast::Expr::DictComp(c) => {
                let Some(key) = c.key.as_deref() else {
                    return self.unsupported("dict unpacking", expr);
                };
                self.comprehension(&c.generators, Some(key), &c.value, expr)?
            }
            ast::Expr::Name(n) => match self.lookup(n.id.as_str()) {
                Some(binding) => binding.clone()?,
                None if self.lookup_func(n.id.as_str()).is_some() => {
                    return self.unsupported("function value", expr)
                }
                None => return None,
            },
            ast::Expr::Subscript(s) => {
                let (value, derived) = self.eval(&s.value)?;
                if let ast::Expr::Slice(slice) = s.slice.as_ref() {
                    if slice.step.is_some() {
                        return self.unsupported("slice step", slice);
                    }
                    let rows: Vec<Value> = if let Some(text) = value.as_str() {
                        self.spend(text.len().saturating_mul(40))?;
                        text.chars().map(|c| Value::String(c.to_string())).collect()
                    } else {
                        value.as_array()?.clone()
                    };
                    let bound = |run: &mut Self,
                                 expr: &'a Option<Box<ast::Expr>>,
                                 default: usize|
                     -> Option<usize> {
                        match expr {
                            None => Some(default),
                            Some(e) => {
                                let i = run.eval(e)?.0.as_i64()?;
                                Some(if i < 0 {
                                    (rows.len() as i64 + i).max(0) as usize
                                } else {
                                    (i as usize).min(rows.len())
                                })
                            }
                        }
                    };
                    let start = bound(self, &slice.lower, 0)?;
                    let end = bound(self, &slice.upper, rows.len())?.max(start);
                    let result = if value.is_string() {
                        Value::String(rows[start..end].iter().filter_map(Value::as_str).collect())
                    } else {
                        Value::Array(rows[start..end].to_vec())
                    };
                    return Some((result, derived));
                }
                let (key, _) = self.eval(&s.slice)?;
                let selected = match &value {
                    Value::Object(o) => o.get(&python_string(&key)?)?,
                    Value::Array(a) => &a[index(&key, a.len())?],
                    Value::String(text) => {
                        self.spend(text.len())?;
                        let chars: Vec<char> = text.chars().collect();
                        let c = chars[index(&key, chars.len())?];
                        return Some((Value::String(c.to_string()), derived));
                    }
                    _ => return None,
                };
                (selected.clone(), derived)
            }
            ast::Expr::BinOp(b) => {
                let left = self.eval(&b.left)?;
                let right = self.eval(&b.right)?;
                self.binary(b.op, left, &b.left, right, &b.right, b)?
            }
            ast::Expr::Call(c) => self.call(c)?,
            other => return self.unsupported(expression_name(other), other),
        })
    }
    /// Walk an index chain by reference from a bound name or a retained table,
    /// cloning only the selected part. `Some(None)` leaves the root to `expression`.
    fn walk(
        &mut self,
        root: &'a ast::Expr,
        chain: &[&'a ast::Expr],
    ) -> Option<Option<(Value, bool)>> {
        let derived = match root {
            ast::Expr::Name(n) => match self.lookup(n.id.as_str()) {
                Some(Some((_, derived))) => *derived,
                _ => return Some(None),
            },
            ast::Expr::Call(c)
                if self
                    .derivations
                    .tables
                    .contains_key(&c.range().start().to_usize()) =>
            {
                true
            }
            _ => return Some(None),
        };
        let mut keys: Vec<(Value, Option<&'a ast::ExprCall>)> = Vec::with_capacity(chain.len());
        for node in chain {
            keys.push(match node {
                ast::Expr::Subscript(s) => (self.eval(&s.slice)?.0, None),
                ast::Expr::Call(c) => (self.eval(&c.arguments.args[0])?.0, Some(c)),
                _ => return None,
            });
        }
        self.spend(keys.len())?;
        let mut current = match root {
            ast::Expr::Name(n) => &self.lookup(n.id.as_str())?.as_ref()?.0,
            ast::Expr::Call(c) => self.derivations.tables.get(&c.range().start().to_usize())?,
            _ => return None,
        };
        for (i, (key, get)) in keys.iter().enumerate() {
            let next = match current {
                Value::Object(o) => o.get(&python_string(key)?),
                Value::Array(a) if get.is_none() => index(key, a.len()).map(|i| &a[i]),
                _ => {
                    let value = (current.clone(), derived);
                    return self.apply(value, &keys[i..]).map(Some);
                }
            };
            match next {
                Some(value) => current = value,
                None => {
                    let Some(c) = get else {
                        return None;
                    };
                    let default = match c.arguments.args.get(1) {
                        Some(e) => self.eval(e)?,
                        None => (Value::Null, derived),
                    };
                    return self.apply(default, &keys[i + 1..]).map(Some);
                }
            }
        }
        Some(Some((current.clone(), derived)))
    }
    /// The rest of an index chain applied to an owned value.
    fn apply(
        &mut self,
        (mut value, mut derived): (Value, bool),
        keys: &[(Value, Option<&'a ast::ExprCall>)],
    ) -> Option<(Value, bool)> {
        for (key, get) in keys {
            let next = match &value {
                Value::Object(o) => o.get(&python_string(key)?).cloned(),
                Value::Array(a) if get.is_none() => index(key, a.len()).map(|i| a[i].clone()),
                Value::String(text) if get.is_none() => {
                    self.spend(text.len())?;
                    let chars: Vec<char> = text.chars().collect();
                    Some(Value::String(chars[index(key, chars.len())?].to_string()))
                }
                _ => None,
            };
            value = match (next, get) {
                (Some(v), _) => v,
                (None, Some(c)) => {
                    let (v, d) = match c.arguments.args.get(1) {
                        Some(e) => self.eval(e)?,
                        None => (Value::Null, derived),
                    };
                    derived = d;
                    v
                }
                (None, None) => return None,
            };
        }
        Some((value, derived))
    }
    /// Every non-literal piece of a composed string must be grounded; program
    /// literals such as separators are allowed and add nothing.
    fn piece(expr: &ast::Expr, derived: bool) -> bool {
        derived || matches!(expr, ast::Expr::StringLiteral(_))
    }
    fn binary(
        &mut self,
        op: ast::Operator,
        (a, da): (Value, bool),
        left: &'a ast::Expr,
        (b, db): (Value, bool),
        right: &'a ast::Expr,
        at: impl Ranged,
    ) -> Option<(Value, bool)> {
        match (&a, &b) {
            (Value::String(x), Value::String(y)) if op == ast::Operator::Add => {
                let derived = Self::piece(left, da) && Self::piece(right, db) && (da || db);
                return Some((Value::String(format!("{x}{y}")), derived));
            }
            (Value::Array(x), Value::Array(y)) if op == ast::Operator::Add => {
                let derived = (da || x.is_empty()) && (db || y.is_empty()) && (da || db);
                return Some((Value::Array(x.iter().chain(y).cloned().collect()), derived));
            }
            (Value::String(template), _) if op == ast::Operator::Mod => {
                let args = b.as_array().cloned().unwrap_or_else(|| vec![b.clone()]);
                let mut args = args.iter();
                let mut formatted = String::new();
                let mut chars = template.chars();
                while let Some(c) = chars.next() {
                    if c != '%' {
                        formatted.push(c);
                        continue;
                    }
                    match chars.next()? {
                        '%' => formatted.push('%'),
                        's' => formatted.push_str(&python_string(args.next()?)?),
                        'd' => formatted.push_str(&args.next()?.as_i64()?.to_string()),
                        _ => return self.unsupported("format spec", at),
                    }
                }
                if args.next().is_some() {
                    return None;
                }
                return Some((
                    Value::String(formatted),
                    Self::piece(left, da) && Self::piece(right, db) && db,
                ));
            }
            _ => {}
        }
        let (Some(x), Some(y)) = (a.as_f64(), b.as_f64()) else {
            return self.unsupported(&format!("operator '{}' on these types", op.as_str()), at);
        };
        let number = match op {
            ast::Operator::Add => x + y,
            ast::Operator::Sub => x - y,
            ast::Operator::Mult => x * y,
            ast::Operator::Div if y != 0.0 => x / y,
            ast::Operator::FloorDiv if y != 0.0 => (x / y).floor(),
            ast::Operator::Mod if y != 0.0 => x - y * (x / y).floor(),
            ast::Operator::Div | ast::Operator::FloorDiv | ast::Operator::Mod => return None,
            other => {
                return self.unsupported(&format!("operator '{}'", other.as_str()), at);
            }
        };
        Some((
            if number.fract() == 0.0 && number.abs() <= 9_007_199_254_740_991.0 {
                Value::from(number as i64)
            } else {
                Value::Number(serde_json::Number::from_f64(number)?)
            },
            da || db,
        ))
    }
    fn comprehension(
        &mut self,
        generators: &'a [ast::Comprehension],
        key: Option<&'a ast::Expr>,
        elt: &'a ast::Expr,
        at: impl Ranged,
    ) -> Option<(Value, bool)> {
        let [generator] = generators else {
            return self.unsupported("nested comprehension", at);
        };
        if generator.is_async {
            return self.unsupported("async comprehension", at);
        }
        let (rows, data) = self.eval(&generator.iter)?;
        let rows = self.items(rows, &generator.iter)?;
        self.frames.push(Frame {
            parent: Some(self.current),
            ..Default::default()
        });
        let saved = self.current;
        self.current = self.frames.len() - 1;
        let result = self.comprehend(generator, rows, data, key, elt);
        self.frames.pop();
        self.current = saved;
        result
    }
    fn comprehend(
        &mut self,
        generator: &'a ast::Comprehension,
        rows: Vec<Value>,
        data: bool,
        key: Option<&'a ast::Expr>,
        elt: &'a ast::Expr,
    ) -> Option<(Value, bool)> {
        let mut values = vec![];
        let mut object = serde_json::Map::new();
        let mut derived = data;
        for row in rows {
            self.spend(budget::json_size(&row))?;
            self.assign(&generator.target, Some((row, data)))?;
            let mut include = true;
            for test in &generator.ifs {
                if !truth(&self.eval(test)?.0) {
                    include = false;
                    break;
                }
            }
            if !include {
                continue;
            }
            let (v, d) = self.eval(elt)?;
            derived &= d;
            match key {
                Some(key) => {
                    let (k, _) = self.eval(key)?;
                    object.insert(python_string(&k)?, v);
                }
                None => values.push(v),
            }
        }
        Some(if key.is_some() {
            (Value::Object(object), derived)
        } else {
            (Value::Array(values), derived)
        })
    }
    fn callable_of(&mut self, expr: &'a ast::Expr) -> Option<(&'a str, Callable<'a>, usize)> {
        match expr {
            ast::Expr::Lambda(lambda) => Some(("lambda", Callable::Lambda(lambda), self.current)),
            ast::Expr::Name(n) => {
                let (callable, defined) = self.lookup_func(n.id.as_str())?;
                Some((n.id.as_str(), callable, defined))
            }
            other => self.unsupported("callable argument", other),
        }
    }
    fn sort(
        &mut self,
        rows: Vec<Value>,
        derived: bool,
        keywords: &'a [ast::Keyword],
    ) -> Option<(Value, bool)> {
        let mut key = None;
        let mut reverse = false;
        for k in keywords {
            match k.arg.as_ref().map(|a| a.as_str()) {
                Some("key") => key = Some(self.callable_of(&k.value)?),
                Some("reverse") => reverse = truth(&self.eval(&k.value)?.0),
                _ => return self.unsupported("sort argument", k),
            }
        }
        let mut keyed = Vec::with_capacity(rows.len());
        for row in rows {
            let k = match key {
                Some((name, callable, defined)) => {
                    self.invoke(
                        name,
                        callable,
                        defined,
                        vec![(row.clone(), derived)],
                        vec![],
                    )?
                    .0
                }
                None => row.clone(),
            };
            // Reject mixed or unsupported keys before sorting.
            compare(&k, &k)?;
            if let Some((first, _)) = keyed.first() {
                compare(first, &k)?;
            }
            keyed.push((k, row));
        }
        keyed.sort_by(|a, b| {
            let order = compare(&a.0, &b.0).unwrap();
            if reverse {
                order.reverse()
            } else {
                order
            }
        });
        Some((
            Value::Array(keyed.into_iter().map(|(_, v)| v).collect()),
            derived,
        ))
    }
    fn call(&mut self, c: &'a ast::ExprCall) -> Option<(Value, bool)> {
        if let Some(table) = self.derivations.tables.get(&c.range().start().to_usize()) {
            return Some((table.clone(), true));
        }
        let name = match c.func.as_ref() {
            ast::Expr::Attribute(a) => return self.method(c, a),
            ast::Expr::Name(n) => n.id.as_str(),
            other => return self.unsupported("call target", other),
        };
        if let Some((callable, defined)) = self.lookup_func(name) {
            let mut positional = Vec::with_capacity(c.arguments.args.len());
            for arg in &c.arguments.args {
                if matches!(arg, ast::Expr::Starred(_)) {
                    return self.unsupported("starred argument", arg);
                }
                positional.push(self.eval(arg)?);
            }
            let mut keywords = Vec::with_capacity(c.arguments.keywords.len());
            for k in &c.arguments.keywords {
                let Some(key) = &k.arg else {
                    return self.unsupported("keyword unpacking", k);
                };
                keywords.push((key.as_str(), self.eval(&k.value)?));
            }
            return self.invoke(name, callable, defined, positional, keywords);
        }
        if self.known(name) {
            let line = self.line;
            return self.give_up(format!("unsupported call '{name}' at line {line}"));
        }
        self.builtin(name, c)
    }
    /// Call a user-defined function or lambda with evaluated arguments.
    fn invoke(
        &mut self,
        name: &'a str,
        callable: Callable<'a>,
        defined: usize,
        positional: Vec<(Value, bool)>,
        keywords: Vec<(&'a str, (Value, bool))>,
    ) -> Option<(Value, bool)> {
        if self.stack.len() >= CALL_DEPTH {
            let line = self.line;
            return self.give_up(format!("call depth exceeded in '{name}' at line {line}"));
        }
        let parameters = match callable {
            Callable::Def(f) => Some(f.parameters.as_ref()),
            Callable::Lambda(l) => l.parameters.as_deref(),
        };
        let mut params: Vec<&'a ast::ParameterWithDefault> = Vec::new();
        if let Some(p) = parameters {
            if p.vararg.is_some() || p.kwarg.is_some() || !p.kwonlyargs.is_empty() {
                let line = self.line;
                return self.give_up(format!(
                    "unsupported construct 'variadic parameters' in '{name}' at line {line}"
                ));
            }
            params.extend(p.posonlyargs.iter().chain(p.args.iter()));
        }
        if positional.len() > params.len()
            || keywords
                .iter()
                .any(|(k, _)| !params.iter().any(|p| p.parameter.name.as_str() == *k))
        {
            return None;
        }
        let mut frame = Frame {
            parent: Some(defined),
            ..Default::default()
        };
        for (i, p) in params.iter().enumerate() {
            let pname = p.parameter.name.as_str();
            let value = if let Some(value) = positional.get(i) {
                value.clone()
            } else if let Some((_, value)) = keywords.iter().find(|(k, _)| *k == pname) {
                value.clone()
            } else if let Some(default) = &p.default {
                let saved = self.current;
                self.current = defined;
                let value = self.eval(default);
                self.current = saved;
                value?
            } else {
                return None;
            };
            frame.vars.insert(pname.to_owned(), Some(value));
        }
        self.spend(16)?;
        self.frames.push(frame);
        let saved = self.current;
        self.current = self.frames.len() - 1;
        self.stack.push(name);
        let result = match callable {
            Callable::Def(f) => match self.block(&f.body) {
                Some(Flow::Return(value, derived)) => Some((value, derived)),
                Some(Flow::Next) => Some((Value::Null, false)),
                Some(Flow::Answer(_)) => self.unsupported("done inside a function", f),
                Some(Flow::Break | Flow::Continue) | None => None,
            },
            Callable::Lambda(l) => self.eval(&l.body),
        };
        self.stack.pop();
        self.frames.pop();
        self.current = saved;
        result
    }
    fn builtin(&mut self, name: &str, c: &'a ast::ExprCall) -> Option<(Value, bool)> {
        let args = &c.arguments.args;
        let keywords = &c.arguments.keywords;
        match name {
            "isinstance" if args.len() == 2 && keywords.is_empty() => {
                let (value, derived) = self.eval(&args[0])?;
                let ast::Expr::Name(typ) = &args[1] else {
                    return self.unsupported("isinstance type", c);
                };
                let matches = match typ.id.as_str() {
                    "str" => value.is_string(),
                    "dict" => value.is_object(),
                    "list" | "tuple" => value.is_array(),
                    "int" => value.as_i64().is_some(),
                    "float" => value.is_f64(),
                    "bool" => value.is_boolean(),
                    _ => return self.unsupported("isinstance type", c),
                };
                return Some((Value::Bool(matches), derived));
            }
            "sorted" if args.len() == 1 => {
                let (rows, derived) = self.eval(&args[0])?;
                let rows = self.items(rows, &args[0])?;
                return self.sort(rows, derived, keywords);
            }
            "filter" | "map" if args.len() == 2 && keywords.is_empty() => {
                let (fname, callable, defined) = self.callable_of(&args[0])?;
                let (rows, derived) = self.eval(&args[1])?;
                let rows = self.items(rows, &args[1])?;
                let mut out = Vec::with_capacity(rows.len());
                let mut data = derived;
                for row in rows {
                    let (v, d) = self.invoke(
                        fname,
                        callable,
                        defined,
                        vec![(row.clone(), derived)],
                        vec![],
                    )?;
                    if name == "filter" {
                        if truth(&v) {
                            out.push(row);
                        }
                    } else {
                        data &= d;
                        out.push(v);
                    }
                }
                return Some((Value::Array(out), data));
            }
            "range" if (1..=3).contains(&args.len()) && keywords.is_empty() => {
                let mut bounds = Vec::new();
                for arg in args {
                    bounds.push(self.eval(arg)?.0.as_i64()?);
                }
                let (start, stop, step) = match bounds[..] {
                    [stop] => (0, stop, 1),
                    [start, stop] => (start, stop, 1),
                    [start, stop, step] if step != 0 => (start, stop, step),
                    _ => return None,
                };
                let count = ((stop - start) as f64 / step as f64).ceil().max(0.0) as usize;
                self.spend(count)?;
                let values = (0..count)
                    .map(|i| Value::from(start + i as i64 * step))
                    .collect();
                return Some((Value::Array(values), false));
            }
            "min" | "max" if !args.is_empty() && keywords.is_empty() => {
                let mut values = Vec::new();
                let mut derived = true;
                for arg in args {
                    let (v, d) = self.eval(arg)?;
                    derived &= d;
                    values.push(v);
                }
                let values = if values.len() == 1 {
                    self.items(values.pop()?, &args[0])?
                } else {
                    values
                };
                let mut best: Option<Value> = None;
                for v in values {
                    best = Some(match best {
                        None => v,
                        Some(b) => {
                            let order = compare(&v, &b)?;
                            if (name == "min") == order.is_lt() && !order.is_eq() {
                                v
                            } else {
                                b
                            }
                        }
                    });
                }
                return Some((best?, derived));
            }
            _ => {}
        }
        if args.len() != 1 || !keywords.is_empty() {
            let line = self.line;
            return self.give_up(format!("unsupported call '{name}' at line {line}"));
        }
        let (value, derived) = self.eval(&args[0])?;
        let value = match name {
            "int" => {
                let n = match &value {
                    Value::String(s) => s.trim().parse::<f64>().ok()?,
                    Value::Bool(b) => *b as i64 as f64,
                    other => other.as_f64()?,
                };
                if n.abs() > 9_007_199_254_740_991.0 {
                    return None;
                }
                Value::from(n.trunc() as i64)
            }
            "float" => {
                let n = match &value {
                    Value::String(s) => s.trim().parse::<f64>().ok()?,
                    other => other.as_f64()?,
                };
                Value::Number(serde_json::Number::from_f64(n)?)
            }
            "str" => Value::String(python_string(&value)?),
            "bool" => Value::Bool(truth(&value)),
            "abs" => {
                let n = value.as_f64()?.abs();
                if n.fract() == 0.0 {
                    Value::from(n as i64)
                } else {
                    Value::Number(serde_json::Number::from_f64(n)?)
                }
            }
            "list" | "tuple" => Value::Array(self.items(value, &args[0])?),
            "reversed" => {
                let mut items = self.items(value, &args[0])?;
                items.reverse();
                Value::Array(items)
            }
            "dict" => Value::Object(value.as_object()?.clone()),
            "len" => Value::from(if let Some(text) = value.as_str() {
                text.chars().count()
            } else if let Some(a) = value.as_array() {
                a.len()
            } else {
                value.as_object()?.len()
            }),
            "sum" => Value::from(
                value
                    .as_array()?
                    .iter()
                    .try_fold(0i64, |sum, v| sum.checked_add(v.as_i64()?))?,
            ),
            "any" => Value::Bool(value.as_array()?.iter().any(truth)),
            "all" => Value::Bool(value.as_array()?.iter().all(truth)),
            _ => {
                let line = self.line;
                return self.give_up(format!("unsupported call '{name}' at line {line}"));
            }
        };
        Some((value, derived))
    }
    fn method(&mut self, c: &'a ast::ExprCall, a: &'a ast::ExprAttribute) -> Option<(Value, bool)> {
        let attr = a.attr.as_str();
        let args = &c.arguments.args;
        let (receiver, derived) = self.eval(&a.value)?;
        let unsupported = |run: &mut Self| -> Option<(Value, bool)> {
            let line = run.line;
            run.give_up(format!("unsupported method '{attr}' at line {line}"))
        };
        if attr != "format" && !c.arguments.keywords.is_empty() {
            return unsupported(self);
        }
        match (&receiver, attr, args.len()) {
            (Value::Object(o), "get", 1..=2) => {
                let key = self.eval(&args[0])?.0;
                let result = match o.get(&python_string(&key)?) {
                    Some(v) => (v.clone(), derived),
                    None => match args.get(1) {
                        Some(e) => self.eval(e)?,
                        None => (Value::Null, derived),
                    },
                };
                Some(result)
            }
            (Value::Object(o), "keys", 0) => Some((
                Value::Array(o.keys().map(|k| Value::String(k.clone())).collect()),
                derived,
            )),
            (Value::Object(o), "values", 0) => {
                Some((Value::Array(o.values().cloned().collect()), derived))
            }
            (Value::Object(o), "items", 0) => Some((
                Value::Array(
                    o.iter()
                        .map(|(k, v)| Value::Array(vec![Value::String(k.clone()), v.clone()]))
                        .collect(),
                ),
                derived,
            )),
            (Value::String(s), "strip" | "lstrip" | "rstrip", 0..=1) => {
                let chars: Option<Vec<char>> = match args.first() {
                    Some(e) => Some(self.eval(e)?.0.as_str()?.chars().collect()),
                    None => None,
                };
                let strip = |c: char| {
                    chars
                        .as_ref()
                        .map_or(c.is_whitespace(), |cs| cs.contains(&c))
                };
                let text = match attr {
                    "strip" => s.trim_matches(strip),
                    "lstrip" => s.trim_start_matches(strip),
                    _ => s.trim_end_matches(strip),
                };
                Some((Value::String(text.to_owned()), derived))
            }
            (Value::String(s), "lower", 0) => Some((Value::String(s.to_lowercase()), derived)),
            (Value::String(s), "upper", 0) => Some((Value::String(s.to_uppercase()), derived)),
            (Value::String(s), "replace", 2..=3) => {
                // Edited text is new text: it can only ground lexically.
                let old = self.eval(&args[0])?.0.as_str()?.to_owned();
                let new = self.eval(&args[1])?.0.as_str()?.to_owned();
                let count = match args.get(2) {
                    Some(e) => usize::try_from(self.eval(e)?.0.as_i64()?).ok()?,
                    None => usize::MAX,
                };
                self.spend(s.len())?;
                let text = if old.is_empty() {
                    s.clone()
                } else {
                    s.replacen(&old, &new, count)
                };
                Some((Value::String(text), false))
            }
            (Value::String(s), "split", 0..=2) => {
                let sep = match args.first() {
                    Some(e) => Some(self.eval(e)?.0.as_str()?.to_owned()),
                    None => None,
                };
                let max = match args.get(1) {
                    Some(e) => usize::try_from(self.eval(e)?.0.as_i64()?).ok()?,
                    None => usize::MAX,
                };
                self.spend(s.len())?;
                let parts: Vec<Value> = match sep.as_deref() {
                    Some("") => return None,
                    Some(sep) => s
                        .splitn(max.saturating_add(1), sep)
                        .map(|p| Value::String(p.to_owned()))
                        .collect(),
                    None => s
                        .split_whitespace()
                        .map(|p| Value::String(p.to_owned()))
                        .collect(),
                };
                Some((Value::Array(parts), derived))
            }
            (Value::String(sep), "join", 1) => {
                let (items, data) = self.eval(&args[0])?;
                let items = items.as_array()?;
                let mut parts = Vec::with_capacity(items.len());
                for item in items {
                    parts.push(item.as_str()?.to_owned());
                }
                self.spend(parts.iter().map(String::len).sum::<usize>())?;
                let grounded = Self::piece(&a.value, derived) && data && !items.is_empty();
                Some((Value::String(parts.join(sep)), grounded))
            }
            (Value::String(template), "format", _) => {
                let mut positional = Vec::new();
                let mut grounded = Self::piece(&a.value, derived);
                for arg in args {
                    let (v, d) = self.eval(arg)?;
                    grounded &= Self::piece(arg, d);
                    positional.push(python_string(&v)?);
                }
                let mut named = HashMap::new();
                for k in &c.arguments.keywords {
                    let Some(key) = &k.arg else {
                        return unsupported(self);
                    };
                    let (v, d) = self.eval(&k.value)?;
                    grounded &= Self::piece(&k.value, d);
                    named.insert(key.as_str(), python_string(&v)?);
                }
                self.spend(template.len())?;
                let mut formatted = String::new();
                let mut next = 0;
                let mut chars = template.chars().peekable();
                while let Some(ch) = chars.next() {
                    match ch {
                        '{' if chars.peek() == Some(&'{') => {
                            chars.next();
                            formatted.push('{');
                        }
                        '}' if chars.peek() == Some(&'}') => {
                            chars.next();
                            formatted.push('}');
                        }
                        '{' => {
                            let mut field = String::new();
                            loop {
                                match chars.next()? {
                                    '}' => break,
                                    ':' | '!' => return self.unsupported("format spec", c),
                                    ch => field.push(ch),
                                }
                            }
                            let value = if field.is_empty() {
                                next += 1;
                                positional.get(next - 1)?
                            } else if let Ok(i) = field.parse::<usize>() {
                                positional.get(i)?
                            } else {
                                named.get(field.as_str())?
                            };
                            formatted.push_str(value);
                        }
                        ch => formatted.push(ch),
                    }
                }
                let used = !positional.is_empty() || !named.is_empty();
                Some((Value::String(formatted), grounded && used))
            }
            (Value::String(s), "startswith" | "endswith", 1) => {
                let prefix = self.eval(&args[0])?.0.as_str()?.to_owned();
                let matches = if attr == "startswith" {
                    s.starts_with(&prefix)
                } else {
                    s.ends_with(&prefix)
                };
                Some((Value::Bool(matches), derived))
            }
            _ => unsupported(self),
        }
    }
}

/// An index chain (`x['a'][0].get('b')`) over a root name or call, outermost last.
fn path(expr: &ast::Expr) -> Option<(&ast::Expr, Vec<&ast::Expr>)> {
    let mut chain = Vec::new();
    let mut node = expr;
    loop {
        node = match node {
            ast::Expr::Subscript(s) if !matches!(s.slice.as_ref(), ast::Expr::Slice(_)) => {
                chain.push(node);
                &s.value
            }
            ast::Expr::Call(c) => match c.func.as_ref() {
                ast::Expr::Attribute(a)
                    if a.attr.as_str() == "get"
                        && (1..=2).contains(&c.arguments.args.len())
                        && c.arguments.keywords.is_empty() =>
                {
                    chain.push(node);
                    &a.value
                }
                _ => break,
            },
            _ => break,
        };
    }
    if chain.is_empty() {
        return None;
    }
    chain.reverse();
    Some((node, chain))
}
fn statement_name(stmt: &ast::Stmt) -> &'static str {
    match stmt {
        ast::Stmt::While(_) => "while",
        ast::Stmt::Try(_) => "try",
        ast::Stmt::With(_) => "with",
        ast::Stmt::ClassDef(_) => "class",
        ast::Stmt::Raise(_) => "raise",
        ast::Stmt::Delete(_) => "del",
        ast::Stmt::Global(_) => "global",
        ast::Stmt::Nonlocal(_) => "nonlocal",
        ast::Stmt::Match(_) => "match",
        ast::Stmt::AnnAssign(_) => "annotated assignment",
        ast::Stmt::TypeAlias(_) => "type alias",
        _ => "statement",
    }
}
fn expression_name(expr: &ast::Expr) -> &'static str {
    match expr {
        ast::Expr::Lambda(_) => "lambda value",
        ast::Expr::Attribute(_) => "attribute access",
        ast::Expr::Await(_) => "await",
        ast::Expr::Yield(_) | ast::Expr::YieldFrom(_) => "yield",
        ast::Expr::Set(_) => "set",
        ast::Expr::SetComp(_) => "set comprehension",
        ast::Expr::Starred(_) => "starred",
        ast::Expr::Named(_) => "walrus",
        ast::Expr::BytesLiteral(_) => "bytes",
        ast::Expr::EllipsisLiteral(_) => "ellipsis",
        ast::Expr::TString(_) => "t-string",
        ast::Expr::Slice(_) => "slice",
        ast::Expr::UnaryOp(_) => "unary operator",
        _ => "expression",
    }
}
/// A Python index into a sequence of `len` items, negative from the end.
fn index(key: &Value, len: usize) -> Option<usize> {
    let i = key.as_i64()?;
    let i = if i < 0 { len as i64 + i } else { i };
    (0 <= i && (i as usize) < len).then_some(i as usize)
}

fn leaves(value: &Value, visit: &mut impl FnMut(&Value)) {
    match value {
        Value::Array(a) => {
            for value in a {
                leaves(value, visit);
            }
        }
        Value::Object(o) => {
            for value in o.values() {
                leaves(value, visit);
            }
        }
        _ => visit(value),
    }
}
fn python_string(value: &Value) -> Option<String> {
    Some(match value {
        Value::String(s) => s.clone(),
        Value::Null => "None".into(),
        Value::Bool(true) => "True".into(),
        Value::Bool(false) => "False".into(),
        Value::Number(n) => n.to_string(),
        _ => return None,
    })
}

fn compare(a: &Value, b: &Value) -> Option<std::cmp::Ordering> {
    match (a, b) {
        (Value::String(a), Value::String(b)) => Some(a.cmp(b)),
        (Value::Array(a), Value::Array(b)) => {
            for (x, y) in a.iter().zip(b) {
                let order = compare(x, y)?;
                if !order.is_eq() {
                    return Some(order);
                }
            }
            Some(a.len().cmp(&b.len()))
        }
        (Value::Bool(a), Value::Bool(b)) => Some(a.cmp(b)),
        _ => a.as_f64()?.partial_cmp(&b.as_f64()?),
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
                ast::Expr::StringLiteral(s)
                    if matches!(s.value.to_str(), "body" | "json" | "text") =>
                {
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
                            && matches!(a.attr.as_str(), "dumps" | "loads")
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
            ast::Stmt::If(branch) => {
                let assignment_branch = |body: &[ast::Stmt]| -> Option<HashMap<String, Links>> {
                    let mut values = bindings.clone();
                    for stmt in body {
                        let ast::Stmt::Assign(a) = stmt else {
                            return None;
                        };
                        let links = deps(&a.value, &values, reads);
                        for target in &a.targets {
                            let ast::Expr::Name(n) = target else {
                                return None;
                            };
                            values.insert(n.id.to_string(), links.clone());
                        }
                    }
                    Some(values)
                };
                let mut branches = vec![assignment_branch(&branch.body)];
                for clause in &branch.elif_else_clauses {
                    branches.push(assignment_branch(&clause.body));
                }
                if !branch.elif_else_clauses.iter().any(|c| c.test.is_none()) {
                    branches.push(Some(bindings.clone()));
                }
                let Some(branches) = branches.into_iter().collect::<Option<Vec<_>>>() else {
                    bindings.clear();
                    continue;
                };
                bindings = branches[0]
                    .iter()
                    .filter_map(|(key, value)| {
                        let mut value = value.clone();
                        for branch in &branches[1..] {
                            let other = branch.get(key)?;
                            value.rows.retain(|url| other.rows.contains(url));
                            value.wrappers.retain(|url| other.wrappers.contains(url));
                        }
                        Some((key.clone(), value))
                    })
                    .collect();
            }
            ast::Stmt::Import(_) | ast::Stmt::ImportFrom(_) | ast::Stmt::Assert(_) => (),
            ast::Stmt::FunctionDef(f) => {
                bindings.remove(f.name.as_str());
            }
            _ => bindings.clear(),
        }
    }
    vec![]
}

fn truth(value: &Value) -> bool {
    match value {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().is_some_and(|n| n != 0.0),
        Value::String(s) => !s.is_empty(),
        Value::Array(a) => !a.is_empty(),
        Value::Object(o) => !o.is_empty(),
    }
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
            .map(|(v, _)| {
                v.as_str()
                    .map(str::to_owned)
                    .unwrap_or_else(|| v.to_string())
            })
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
            "rows[0]=99\ndone(str(rows[0]))",
            "while True:\n    a=100\n    break\ndone(str(int(a+b)))",
            "int=lambda x: 47\ndone(str(int(a+b)))",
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
    fn full_sized_json_projection_keeps_derived_urls_grounded() {
        let source = include_str!("../../tests/fixtures/fetch_topics.py");
        let topics: Vec<_> = (0..30).map(|id| {
            let mut row = serde_json::json!({"title":format!("Topic {id}"),"id":id,"slug":format!("topic-{id}"),"created_at":format!("2026-11-07T12:{id:02}:26.123Z"),"posts_count":1,"excerpt":"x".repeat(1800)});
            for field in 0..30 { row[format!("metadata_{field}")] = serde_json::json!("unused value"); }
            row
        }).collect();
        let source = source.replace("done(out)", "done(out,save='latest_topics')");
        let source = source.as_str();
        let parsed = parse_module(source).unwrap();
        let body = serde_json::json!({"topic_list":{"topics":topics}});
        let response = serde_json::json!({"body":body,"json":body,"text":body.to_string(),"status":200,"headers":{}});
        let mut d = Derivations::default();
        d.fetch(
            source.find("fetch(").unwrap(),
            response,
            &parsed.syntax().body,
        );
        let derived = d
            .answer(source, &parsed.syntax().body, source.find("done(").unwrap())
            .unwrap();
        let answer = derived.0;
        assert_eq!(answer[0]["id"], 29);
        assert_eq!(answer[0]["url"], "https://meta.discourse.org/t/topic-29/29");
        assert_eq!(answer.as_array().unwrap().len(), 5);
    }
    #[test]
    fn fstring_loop_provenance_keeps_fabricated_siblings_unverified() {
        let source = include_str!("../../tests/fixtures/fetch_topics_fstring.py");
        let row = serde_json::json!({"title":"Newest topic", "slug":"newest-topic", "id":416798,
            "created_at":"2026-11-07T07:26:19.866Z", "posts_count":7, "reply_count":0});
        for (source, expected) in [
            (source.to_string(), ""),
            (
                source.replace("t['title']", "'Newest subject'"),
                "Newest subject",
            ),
            (
                source.replace("t['posts_count']-1", "987654321"),
                "987654321",
            ),
            (
                source.replace(
                    "f\"https://meta.discourse.org/t/{t['slug']}/{t['id']}\"",
                    "'https://fabricated.invalid/never/999999'",
                ),
                "https://fabricated.invalid/never/999999",
            ),
        ] {
            let mut d = Derivations::default();
            d.table(
                source.find("fetch(").unwrap(),
                serde_json::json!({"json":{"topic_list":{"topics":[row.clone()]}}}),
            );
            let parsed = parse_module(&source).unwrap();
            let (value, evidence) = d
                .answer(
                    &source,
                    &parsed.syntax().body,
                    source.find("done(").unwrap(),
                )
                .unwrap();
            let missing = crate::grounding::unverified_value(&value, "", &[], &[], &evidence);
            if expected.is_empty() {
                assert!(missing.is_empty(), "{missing:?}");
                assert_eq!(value[0]["replies"], 6);
            } else {
                assert!(missing.iter().any(|m| m == expected), "{missing:?}");
                assert!(
                    !missing.iter().any(|m| m.contains("meta.discourse.org/t/")),
                    "{missing:?}"
                );
            }
        }
    }

    #[test]
    fn pure_sequences_strings_and_mixed_literals_keep_leaf_evidence() {
        for expression in [
            "data[0]['title'][:6] + '-' + str(data[0]['id']-1)",
            "f\"/t/{data[0]['slug']}/{data[0]['id']}\"",
            "[str(t['id']+2) for t in sorted(data, key=lambda t: t['id']) if t['id'] > 0]",
            "sum([t['id'] for t in filter(lambda t: t['id'] > 0, data)])",
            "{'actual': str(data[0]['id']*2), 'fabricated': 'not in evidence'}",
        ] {
            let source = format!("data=read_lines('main')\ndone({expression})");
            let mut d = Derivations::default();
            d.table(
                source.find("read_lines(").unwrap(),
                serde_json::json!([{"title":"Newest topic","slug":"newest-topic","id":17}]),
            );
            let parsed = parse_module(&source).unwrap();
            let (value, evidence) = d
                .answer(
                    &source,
                    &parsed.syntax().body,
                    source.find("done(").unwrap(),
                )
                .unwrap();
            // Object keys are output labels, not factual leaves.
            let value = if let Some(v) = value.get("actual") {
                v.clone()
            } else {
                value
            };
            assert!(
                crate::grounding::unverified_value(&value, "", &[], &[], &evidence).is_empty(),
                "{expression}: {value} {evidence:?}"
            );
            assert!(!evidence.iter().any(|v| v == "not in evidence"));
        }
    }
    #[test]
    fn fetch_response_aliases_do_not_discard_ordinary_topic_provenance() {
        let source = include_str!("../../tests/fixtures/fetch_topics_fstring.py");
        let topics: Vec<_> = (0..30).map(|id| {
            let mut row = serde_json::json!({"title":format!("Topic {id}"),"id":id,"slug":format!("topic-{id}"),"created_at":format!("2026-11-07T12:{id:02}:26.123Z"),"posts_count":7,"reply_count":2,"excerpt":"x".repeat(1800)});
            for field in 0..30 { row[format!("metadata_{field}")] = serde_json::json!("unused value"); }
            row
        }).collect();
        let body = serde_json::json!({"topic_list":{"topics":topics}});
        let mut d = Derivations::default();
        d.table(
            source.find("fetch(").unwrap(),
            serde_json::json!({"body":body,"json":body,"text":body.to_string()}),
        );
        assert!(
            d.bytes > LIMIT,
            "fixture must exercise the old retention limit"
        );
        let parsed = parse_module(source).unwrap();
        let (value, evidence) = d
            .answer(source, &parsed.syntax().body, source.find("done(").unwrap())
            .unwrap();
        assert_eq!(value[0]["replies"], 6);
        assert!(crate::grounding::unverified_value(&value, "", &[], &[], &evidence).is_empty());
    }

    fn shadow(source: &str, table: Value) -> (Option<(Value, Vec<Value>)>, Option<String>) {
        let mut d = Derivations::default();
        d.table(source.find("table(").unwrap(), table);
        let parsed = parse_module(source).unwrap();
        let answer = d.answer(source, &parsed.syntax().body, source.find("done(").unwrap());
        (answer, d.reason())
    }
    fn site() -> Value {
        serde_json::json!({"topics":[{"title":"Newest topic","id":17,"category_id":2},{"title":"Older topic","id":16,"category_id":1}],
            "categories":[{"id":1,"name":"Product"},{"id":2,"name":"Support","parent_category_id":1}]})
    }
    const CNAME: &str = "data=table('site')\ncats={c['id']: c for c in data['categories']}\ndef cname(cid):\n    c = cats.get(cid)\n    if not c: return 'unknown'\n    p = cats.get(c.get('parent_category_id'))\n    return f\"{p['name']} > {c['name']}\" if p else c['name']\n";

    #[test]
    fn user_functions_lambdas_loops_and_string_methods_compose_grounded_values() {
        for (suffix, expected) in [
            (
                "done([cname(t['category_id']) for t in data['topics']])",
                serde_json::json!(["Product > Support", "Product"]),
            ),
            (
                "f = lambda t: t['title'].upper()\nout = {}\nfor t in data['topics']:\n    if 'Newest' in t['title'] and 'zzz' not in t['title']:\n        out[t['title'].strip().lower()] = f(t)\n    else:\n        out['other'] = t['id']\ndone(out)",
                serde_json::json!({"newest topic":"NEWEST TOPIC","other":16}),
            ),
            (
                "t = data['topics'][0]\ndone(' > '.join(t['title'].split(' ')) + ' / ' + '{}-{}'.format(t['title'], t['id']))",
                serde_json::json!("Newest > topic / Newest topic-17"),
            ),
            (
                "def pick(rows, key='title'):\n    out = []\n    for r in rows:\n        if r['id'] < 17:\n            continue\n        out.append(r[key])\n    return out\ndone(pick(data['topics']))",
                serde_json::json!(["Newest topic"]),
            ),
            (
                "def total(rows):\n    n = 0\n    for r in rows:\n        n += r['id']\n    return n\ndone(str(total(data['topics'])))",
                serde_json::json!("33"),
            ),
            (
                "names = sorted(data['topics'], key=cname_key)\ndone([t['title'] for t in filter(lambda t: t['id'] in [16, 17], names)])",
                serde_json::json!(["Older topic", "Newest topic"]),
            ),
        ] {
            let source = format!("{CNAME}cname_key = lambda t: t['id']\n{suffix}");
            let (answer, reason) = shadow(&source, site());
            let (value, evidence) = answer.unwrap_or_else(|| panic!("{suffix}: {reason:?}"));
            assert_eq!(value, expected, "{suffix}");
            assert!(
                crate::grounding::unverified_value(&value, "", &[], &[], &evidence).is_empty(),
                "{suffix}: {evidence:?}"
            );
        }
    }
    #[test]
    fn fabricated_or_edited_function_results_stay_unverified() {
        let source = format!(
            "{CNAME}def secret(cid):\n    return 'Secret'\ndone([secret(t['category_id']) for t in data['topics']])"
        );
        assert_eq!(shadow(&source, site()), (None, None));
        let source = format!(
            "{CNAME}done([cname(t['category_id']).replace('Support', 'Supports') for t in data['topics']])"
        );
        let (answer, _) = shadow(&source, site());
        let (value, evidence) = answer.unwrap();
        let missing = crate::grounding::unverified_value(&value, "", &[], &[], &evidence);
        assert_eq!(missing, ["Product > Supports"]);
    }
    #[test]
    fn fallbacks_name_the_construct_budget_or_depth() {
        for (suffix, reason) in [
            (
                "i = 0\nwhile i < 1:\n    i += 1\ndone(data['topics'][0]['title'])",
                "unsupported construct 'while' at line 9",
            ),
            (
                "done(data['topics'][0]['title'].title())",
                "unsupported method 'title' at line 8",
            ),
            (
                "def fib(n):\n    return n if n < 2 else fib(n - 1) + fib(n - 2)\ndone(fib(20))",
                "step budget exceeded in 'fib' at line 9",
            ),
            (
                "def down(n):\n    return down(n - 1) if n else 0\ndone(down(500))",
                "call depth exceeded in 'down' at line 9",
            ),
        ] {
            let source = format!("{CNAME}{suffix}");
            let (answer, found) = shadow(&source, site());
            assert_eq!(answer, None, "{suffix}");
            assert_eq!(found.as_deref(), Some(reason), "{suffix}");
        }
    }

    #[test]
    fn provenance_is_bounded() {
        let mut d = Derivations::default();
        d.table(5, Value::String("x".repeat(LIMIT + 1)));
        assert!(d.tables.is_empty());
        assert_eq!(d.answer("rows=table('table')\ndone(rows)", &[], 20), None);
    }
}
