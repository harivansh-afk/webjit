//! Bounded verification of arithmetic and JSON projections over actual host returns.
//! Unsupported Python stays subject to lexical grounding; never infer provenance
//! merely because an answer happens to equal a possible sum of visible numbers.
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
#[derive(Default)]
pub(super) struct Derivations {
    tables: BTreeMap<usize, Value>,
    bytes: usize,
    proven: RefCell<BTreeSet<String>>,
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
    pub(super) fn answer(
        &self,
        source: &str,
        body: &[ast::Stmt],
        position: usize,
    ) -> Option<(Value, Vec<Value>)> {
        self.proven.borrow_mut().clear();
        if self.tables.is_empty() || self.bytes > RETAINED_LIMIT {
            return None;
        }
        let mut bindings = HashMap::new();
        let mut left = self.work_limit();
        enum Work<'a> {
            Statement(&'a ast::Stmt),
            Bind(String, Value, bool),
        }
        let mut pending: std::collections::VecDeque<_> = body.iter().map(Work::Statement).collect();
        while let Some(work) = pending.pop_front() {
            left = left.checked_sub(1)?;
            let stmt = match work {
                Work::Statement(stmt) => stmt,
                Work::Bind(name, value, derived) => {
                    bindings.insert(name, Some((value, derived)));
                    continue;
                }
            };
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
                        let (value, _) = self.eval(
                            call.arguments.args.first()?,
                            source,
                            &bindings,
                            &mut left,
                            0,
                        )?;
                        let mut evidence = Vec::new();
                        leaves(&value, &mut |v| {
                            if self.proven.borrow().contains(&v.to_string()) {
                                evidence.push(v.clone());
                            }
                        });
                        return (!evidence.is_empty()).then_some((value, evidence));
                    }
                    if let ast::Expr::Attribute(method) = call.func.as_ref() {
                        let ast::Expr::Name(receiver) = method.value.as_ref() else {
                            return None;
                        };
                        match method.attr.as_str() {
                            "append"
                                if call.arguments.args.len() == 1
                                    && call.arguments.keywords.is_empty() =>
                            {
                                let (value, derived) = self.eval(
                                    &call.arguments.args[0],
                                    source,
                                    &bindings,
                                    &mut left,
                                    0,
                                )?;
                                let (rows, data) =
                                    bindings.get_mut(receiver.id.as_str())?.as_mut()?;
                                let rows = rows.as_array_mut()?;
                                *data = if rows.is_empty() {
                                    derived
                                } else {
                                    *data && derived
                                };
                                rows.push(value);
                            }
                            "sort" if call.arguments.args.is_empty() => {
                                // Reuse the same pure sorting evaluator without changing the VM program.
                                let mut sorted = call.clone();
                                let mut name = receiver.clone();
                                name.id = "sorted".into();
                                sorted.func = Box::new(ast::Expr::Name(name));
                                sorted.arguments.args.push(*method.value.clone());
                                let value = self.eval(
                                    &ast::Expr::Call(sorted),
                                    source,
                                    &bindings,
                                    &mut left,
                                    0,
                                )?;
                                bindings.insert(receiver.id.to_string(), Some(value));
                            }
                            _ => return None,
                        }
                        continue;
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
                ast::Stmt::If(stmt) => {
                    if !matches!(&*stmt.test, ast::Expr::Call(c) if matches!(&*c.func, ast::Expr::Name(n) if n.id == "isinstance"))
                    {
                        return None;
                    }
                    let (condition, _) = self.eval(&stmt.test, source, &bindings, &mut left, 0)?;
                    let mut selected = if truth(&condition) {
                        Some(stmt.body.as_slice())
                    } else {
                        None
                    };
                    if selected.is_none() {
                        for clause in &stmt.elif_else_clauses {
                            let active = match &clause.test {
                                Some(test) => {
                                    truth(&self.eval(test, source, &bindings, &mut left, 0)?.0)
                                }
                                None => true,
                            };
                            if active {
                                selected = Some(&clause.body);
                                break;
                            }
                        }
                    }
                    if let Some(body) = selected {
                        for stmt in body.iter().rev() {
                            pending.push_front(Work::Statement(stmt));
                        }
                    }
                }
                ast::Stmt::For(stmt) => {
                    if stmt.is_async || !stmt.orelse.is_empty() {
                        return None;
                    }
                    let ast::Expr::Name(name) = stmt.target.as_ref() else {
                        return None;
                    };
                    let (rows, derived) = self.eval(&stmt.iter, source, &bindings, &mut left, 0)?;
                    for row in rows.as_array()?.iter().rev() {
                        left = left.checked_sub(
                            budget::json_size(row)
                                .saturating_add(stmt.body.len().saturating_mul(32)),
                        )?;
                        for stmt in stmt.body.iter().rev() {
                            pending.push_front(Work::Statement(stmt));
                        }
                        pending.push_front(Work::Bind(name.id.to_string(), row.clone(), derived));
                    }
                }
                ast::Stmt::Pass(_) => {}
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
        let mut result = match expr {
            ast::Expr::BooleanLiteral(b) => (Value::Bool(b.value), false),
            ast::Expr::NoneLiteral(_) => (Value::Null, false),
            ast::Expr::UnaryOp(u) if u.op == ast::UnaryOp::Not => {
                let (v, d) = self.eval(&u.operand, source, bindings, left, depth + 1)?;
                (Value::Bool(!truth(&v)), d)
            }
            ast::Expr::UnaryOp(u) if matches!(u.op, ast::UnaryOp::USub | ast::UnaryOp::UAdd) => {
                let (value, derived) = self.eval(&u.operand, source, bindings, left, depth + 1)?;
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
                let (mut previous, mut derived) =
                    self.eval(c.first_operand(), source, bindings, left, depth + 1)?;
                let mut matches = true;
                for (op, right) in c.ops.iter().zip(c.comparators()) {
                    let (value, data) = self.eval(right, source, bindings, left, depth + 1)?;
                    matches &= match op {
                        ast::CmpOp::Eq => previous == value,
                        ast::CmpOp::NotEq => previous != value,
                        ast::CmpOp::Lt => compare(&previous, &value)?.is_lt(),
                        ast::CmpOp::LtE => !compare(&previous, &value)?.is_gt(),
                        ast::CmpOp::Gt => compare(&previous, &value)?.is_gt(),
                        ast::CmpOp::GtE => !compare(&previous, &value)?.is_lt(),
                        _ => return None,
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
                    value = self.eval(e, source, bindings, left, depth + 1)?;
                    if truth(&value.0) == (b.op == ast::BoolOp::Or) {
                        break;
                    }
                }
                value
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
                                            return None;
                                        }
                                        let (value, derived) = self.eval(
                                            &e.expression,
                                            source,
                                            bindings,
                                            left,
                                            depth + 1,
                                        )?;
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
            ast::Expr::List(list) => {
                let mut values = vec![];
                let mut derived = !list.elts.is_empty();
                for e in &list.elts {
                    let (value, data) = self.eval(e, source, bindings, left, depth + 1)?;
                    values.push(value);
                    derived &= data;
                }
                (Value::Array(values), derived)
            }
            ast::Expr::Tuple(t) => {
                let mut values = vec![];
                let mut derived = !t.elts.is_empty();
                for e in &t.elts {
                    let (v, d) = self.eval(e, source, bindings, left, depth + 1)?;
                    values.push(v);
                    derived &= d;
                }
                (Value::Array(values), derived)
            }
            ast::Expr::Dict(d) => {
                let mut values = serde_json::Map::new();
                let mut derived = !d.items.is_empty();
                for item in &d.items {
                    let key = self
                        .eval(item.key.as_ref()?, source, bindings, left, depth + 1)?
                        .0;
                    let (v, d) = self.eval(&item.value, source, bindings, left, depth + 1)?;
                    values.insert(key.as_str()?.into(), v);
                    derived &= d;
                }
                (Value::Object(values), derived)
            }
            ast::Expr::ListComp(c) if c.generators.len() == 1 => {
                let generator = &c.generators[0];
                if generator.is_async {
                    return None;
                }
                let ast::Expr::Name(name) = &generator.target else {
                    return None;
                };
                let (rows, data) = self.eval(&generator.iter, source, bindings, left, depth + 1)?;
                *left = left.checked_sub(
                    bindings
                        .values()
                        .flatten()
                        .map(|(v, _)| budget::json_size(v))
                        .sum(),
                )?;
                let mut scope = bindings.clone();
                let mut values = vec![];
                let mut derived = data;
                for row in rows.as_array()? {
                    scope.insert(name.id.to_string(), Some((row.clone(), data)));
                    let mut include = true;
                    for test in &generator.ifs {
                        if !truth(&self.eval(test, source, &scope, left, depth + 1)?.0) {
                            include = false;
                            break;
                        }
                    }
                    if include {
                        let (v, d) = self.eval(&c.elt, source, &scope, left, depth + 1)?;
                        values.push(v);
                        derived &= d;
                    }
                }
                (Value::Array(values), derived)
            }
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
                if let ast::Expr::Slice(slice) = s.slice.as_ref() {
                    if slice.step.is_some() {
                        return None;
                    }
                    let rows: Vec<Value> = if let Some(text) = value.as_str() {
                        *left = left.checked_sub(text.len().saturating_mul(40))?;
                        text.chars().map(|c| Value::String(c.to_string())).collect()
                    } else {
                        value.as_array()?.clone()
                    };
                    let mut index =
                        |expr: &Option<Box<ast::Expr>>, default: usize| -> Option<usize> {
                            match expr {
                                None => Some(default),
                                Some(e) => {
                                    let i = self
                                        .eval(e, source, bindings, left, depth + 1)?
                                        .0
                                        .as_i64()?;
                                    Some(if i < 0 {
                                        (rows.len() as i64 + i).max(0) as usize
                                    } else {
                                        (i as usize).min(rows.len())
                                    })
                                }
                            }
                        };
                    let start = index(&slice.lower, 0)?;
                    let end = index(&slice.upper, rows.len())?.max(start);
                    let result = if value.is_string() {
                        Value::String(rows[start..end].iter().filter_map(Value::as_str).collect())
                    } else {
                        Value::Array(rows[start..end].to_vec())
                    };
                    *left = left.checked_sub(budget::json_size(&result))?;
                    self.remember(&result, derived, left)?;
                    return Some((result, derived));
                }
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
                if b.op == ast::Operator::Add && a.is_string() && bval.is_string() {
                    let value = Value::String(format!("{}{}", a.as_str()?, bval.as_str()?));
                    *left = left.checked_sub(budget::json_size(&value))?;
                    self.remember(&value, da || db, left)?;
                    return Some((value, da || db));
                }
                if b.op == ast::Operator::Mod && a.is_string() {
                    // Only formatting with data-derived arguments can add evidence.
                    // Literal URLs alone never gain provenance.
                    if !db {
                        return None;
                    }
                    let args = bval.as_array().cloned().unwrap_or_else(|| vec![bval]);
                    let mut args = args.iter();
                    let mut formatted = String::new();
                    let mut chars = a.as_str()?.chars();
                    while let Some(c) = chars.next() {
                        if c != '%' {
                            formatted.push(c);
                            continue;
                        }
                        match chars.next()? {
                            '%' => formatted.push('%'),
                            's' => {
                                let v = args.next()?;
                                formatted.push_str(
                                    &v.as_str()
                                        .map(str::to_owned)
                                        .unwrap_or_else(|| v.to_string()),
                                );
                            }
                            'd' => formatted.push_str(&args.next()?.as_i64()?.to_string()),
                            _ => return None,
                        }
                    }
                    if args.next().is_some() {
                        return None;
                    }
                    *left = left.checked_sub(formatted.len())?;
                    let value = Value::String(formatted);
                    self.remember(&value, true, left)?;
                    return Some((value, true));
                }
                let (a, bval) = (a.as_f64()?, bval.as_f64()?);
                let number = match b.op {
                    ast::Operator::Add => a + bval,
                    ast::Operator::Sub => a - bval,
                    ast::Operator::Mult => a * bval,
                    ast::Operator::Div if bval != 0.0 => a / bval,
                    _ => return None,
                };
                (
                    if number.fract() == 0.0 && number.abs() <= 9_007_199_254_740_991.0 {
                        Value::from(number as i64)
                    } else {
                        Value::Number(serde_json::Number::from_f64(number)?)
                    },
                    da || db,
                )
            }
            ast::Expr::Call(c) => {
                if let ast::Expr::Attribute(a) = c.func.as_ref() {
                    if a.attr.as_str() != "get"
                        || !c.arguments.keywords.is_empty()
                        || !(1..=2).contains(&c.arguments.args.len())
                    {
                        return None;
                    }
                    let (value, derived) =
                        self.eval(&a.value, source, bindings, left, depth + 1)?;
                    let key = self
                        .eval(&c.arguments.args[0], source, bindings, left, depth + 1)?
                        .0;
                    let result = match value.as_object()?.get(key.as_str()?) {
                        Some(v) => (v.clone(), derived),
                        None => match c.arguments.args.get(1) {
                            Some(e) => self.eval(e, source, bindings, left, depth + 1)?,
                            None => (Value::Null, derived),
                        },
                    };
                    *left = left.checked_sub(budget::json_size(&result.0))?;
                    return Some(result);
                }
                if let Some(table) = self.tables.get(&c.range().start().to_usize()) {
                    (table.clone(), true)
                } else {
                    let ast::Expr::Name(name) = c.func.as_ref() else {
                        return None;
                    };
                    if name.id == "isinstance"
                        && c.arguments.args.len() == 2
                        && c.arguments.keywords.is_empty()
                    {
                        let (value, derived) =
                            self.eval(&c.arguments.args[0], source, bindings, left, depth + 1)?;
                        let ast::Expr::Name(typ) = &c.arguments.args[1] else {
                            return None;
                        };
                        let matches = match typ.id.as_str() {
                            "str" => value.is_string(),
                            "dict" => value.is_object(),
                            "list" => value.is_array(),
                            _ => return None,
                        };
                        return Some((Value::Bool(matches), derived));
                    }
                    if name.id == "sorted" && c.arguments.args.len() == 1 {
                        let (rows, derived) =
                            self.eval(&c.arguments.args[0], source, bindings, left, depth + 1)?;
                        let mut key = None;
                        let mut reverse = false;
                        for k in &c.arguments.keywords {
                            match k.arg.as_ref()?.as_str() {
                                "key" => key = Some(&k.value),
                                "reverse" => {
                                    reverse = truth(
                                        &self.eval(&k.value, source, bindings, left, depth + 1)?.0,
                                    )
                                }
                                _ => return None,
                            }
                        }
                        let lambda = match key {
                            Some(ast::Expr::Lambda(lambda)) => Some(lambda),
                            None => None,
                            _ => return None,
                        };
                        let parameter = match lambda {
                            Some(l) => Some(lambda_parameter(l)?),
                            None => None,
                        };
                        *left = left.checked_sub(
                            bindings
                                .values()
                                .flatten()
                                .map(|(v, _)| budget::json_size(v))
                                .sum(),
                        )?;
                        let mut scope = bindings.clone();
                        let mut keyed = vec![];
                        for row in rows.as_array()? {
                            let key = if let (Some(lambda), Some(parameter)) = (lambda, parameter) {
                                scope.insert(parameter.to_string(), Some((row.clone(), derived)));
                                self.eval(&lambda.body, source, &scope, left, depth + 1)?.0
                            } else {
                                row.clone()
                            };
                            // Reject mixed or unsupported keys before sorting.
                            compare(&key, &key)?;
                            if let Some((first, _)) = keyed.first() {
                                compare(first, &key)?;
                            }
                            keyed.push((key, row.clone()));
                        }
                        keyed.sort_by(|a, b| {
                            let order = compare(&a.0, &b.0).unwrap();
                            if reverse {
                                order.reverse()
                            } else {
                                order
                            }
                        });
                        let value = Value::Array(keyed.into_iter().map(|(_, v)| v).collect());
                        *left = left.checked_sub(budget::json_size(&value))?;
                        return Some((value, derived));
                    }
                    if name.id == "filter"
                        && c.arguments.args.len() == 2
                        && c.arguments.keywords.is_empty()
                    {
                        let ast::Expr::Lambda(lambda) = &c.arguments.args[0] else {
                            return None;
                        };
                        let parameter = lambda_parameter(lambda)?;
                        let (rows, derived) =
                            self.eval(&c.arguments.args[1], source, bindings, left, depth + 1)?;
                        *left = left.checked_sub(
                            bindings
                                .values()
                                .flatten()
                                .map(|(v, _)| budget::json_size(v))
                                .sum(),
                        )?;
                        let mut scope = bindings.clone();
                        let mut selected = Vec::new();
                        for row in rows.as_array()? {
                            scope.insert(parameter.to_owned(), Some((row.clone(), derived)));
                            if truth(&self.eval(&lambda.body, source, &scope, left, depth + 1)?.0) {
                                selected.push(row.clone());
                            }
                        }
                        let value = Value::Array(selected);
                        *left = left.checked_sub(budget::json_size(&value))?;
                        return Some((value, derived));
                    }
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
                        "str" => Value::String(python_string(&value)?),
                        "list" | "tuple" => {
                            if let Some(text) = value.as_str() {
                                Value::Array(
                                    text.chars().map(|c| Value::String(c.to_string())).collect(),
                                )
                            } else {
                                Value::Array(value.as_array()?.clone())
                            }
                        }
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

                        _ => return None,
                    };
                    (value, derived)
                }
            }
            _ => return None,
        };
        *left = left.checked_sub(budget::json_size(&result.0))?;
        self.remember(&result.0, result.1, left)?;
        if !result.0.is_array() && !result.0.is_object() {
            result.1 |= self.proven.borrow().contains(&result.0.to_string());
        }
        Some(result)
    }
    fn remember(&self, value: &Value, derived: bool, left: &mut usize) -> Option<()> {
        if derived {
            let mut bytes = 0usize;
            let mut proven = self.proven.borrow_mut();
            leaves(value, &mut |v| {
                let key = v.to_string();
                bytes = bytes.saturating_add(1);
                if !proven.contains(&key) {
                    bytes = bytes.saturating_add(key.len().saturating_add(64));
                    if bytes <= *left {
                        proven.insert(key);
                    }
                }
            });
            *left = left.checked_sub(bytes)?;
        }
        Some(())
    }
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

fn lambda_parameter(lambda: &ast::ExprLambda) -> Option<&str> {
    let params = lambda.parameters.as_ref()?;
    (params.args.len() == 1
        && params.posonlyargs.is_empty()
        && params.kwonlyargs.is_empty()
        && params.vararg.is_none()
        && params.kwarg.is_none()
        && params.args[0].default.is_none())
    .then(|| params.args[0].parameter.name.as_str())
}
fn compare(a: &Value, b: &Value) -> Option<std::cmp::Ordering> {
    if let (Some(a), Some(b)) = (a.as_str(), b.as_str()) {
        Some(a.cmp(b))
    } else {
        a.as_f64()?.partial_cmp(&b.as_f64()?)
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

    #[test]
    fn provenance_is_bounded() {
        let mut d = Derivations::default();
        d.table(5, Value::String("x".repeat(LIMIT + 1)));
        assert!(d.tables.is_empty());
        assert_eq!(d.answer("rows=table('table')\ndone(rows)", &[], 20), None);
    }
}
