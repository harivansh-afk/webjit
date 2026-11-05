use regex::Regex;
use std::sync::LazyLock;
use webjit_core::{Program, Stmt, Target};

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{0}")]
pub struct ParseError(pub String);

// Keep the prototype's permissive tokenization, including unquoted values and
// backslash escapes that quote any following character (not JSON escapes).
fn tokens(s: &str) -> Vec<(String, bool)> {
    static TOKEN: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r#""((?:[^"\\]|\\.)*)"|'((?:[^'\\]|\\.)*)'|(\S+)"#).unwrap());
    TOKEN
        .captures_iter(s)
        .map(|c| {
            if let Some(raw) = c.get(3) {
                return (raw.as_str().into(), false);
            }
            let mut chars = c.get(1).or_else(|| c.get(2)).unwrap().as_str().chars();
            let mut out = String::new();
            while let Some(ch) = chars.next() {
                out.push(if ch == '\\' {
                    chars.next().unwrap_or(ch)
                } else {
                    ch
                });
            }
            (out, true)
        })
        .collect()
}
fn split(s: &str) -> String {
    tokens(s)
        .into_iter()
        .map(|(s, _)| s)
        .collect::<Vec<_>>()
        .join(" ")
}
/// A target on its own: `role "name" @index`, `role`, `"name"`, or `eNN`.
pub fn parse_target(text: &str) -> Result<Target, ParseError> {
    target(text.trim(), text.trim())
}

fn target(s: &str, line: &str) -> Result<Target, ParseError> {
    let mut t = Target::default();
    if let Some(var) = s.strip_prefix('{').and_then(|s| s.strip_suffix('}')) {
        if !var.is_empty() && var.chars().all(|c| c.is_alphanumeric() || c == '_') {
            t.variable = Some(var.into());
            return Ok(t);
        }
    }
    for (tok, quoted) in tokens(s) {
        let index = tok
            .strip_prefix('@')
            .filter(|s| !s.is_empty() && s.bytes().all(|c| c.is_ascii_digit()));
        let r = tok
            .strip_prefix('e')
            .filter(|s| !s.is_empty() && s.bytes().all(|c| c.is_ascii_digit()));
        if quoted {
            t.name = tok;
        } else if let Some(index) = index {
            // `@n` is one-based for the model: `@1` (or none) is the first match.
            let n: usize = index
                .parse()
                .map_err(|_| ParseError("target index out of range".into()))?;
            t.index = n.saturating_sub(1);
        } else if let Some(r) = r.filter(|_| t.role.is_empty() && t.name.is_empty()) {
            t.r#ref = Some(
                r.parse()
                    .map_err(|_| ParseError("ref out of range".into()))?,
            );
        } else if t.role.is_empty() {
            t.role = tok;
        } else {
            t.name = tok;
        }
    }
    if t.role.is_empty() && t.name.is_empty() && t.r#ref.is_none() {
        return Err(ParseError(format!("missing target in {line:?}")));
    }
    Ok(t)
}
pub(crate) fn unquote(s: &str) -> String {
    s.trim_matches(['\'', '"']).into()
}

/// Parse the prototype's one-statement-per-line grammar. A return consumes all
/// remaining lines verbatim; only whole-line comments before return are ignored.
pub fn parse(text: &str) -> Result<Program, ParseError> {
    let lines: Vec<_> = text.lines().collect();
    let mut steps = Vec::new();
    for (i, raw) in lines.iter().enumerate() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let (op, rest) = line.split_once(' ').unwrap_or((line, ""));
        let rest = rest.trim();
        let stmt = match op.to_lowercase().as_str() {
            "require" => {
                if rest.is_empty() {
                    return Err(ParseError("require needs a label".into()));
                }
                Stmt::Require { label: rest.into() }
            }
            "screenshot" if rest.is_empty() => Stmt::Screenshot,
            "navigate" => Stmt::Navigate { url: unquote(rest) },
            "click" => Stmt::Click {
                target: target(rest, line)?,
            },
            "fill" | "select" => {
                let (lhs, rhs) = rest.split_once('=').ok_or_else(|| {
                    ParseError(format!(
                        "{} needs `target = \"text\"` in {line:?}",
                        op.to_lowercase()
                    ))
                })?;
                let rhs = rhs.trim();
                let submit = op.eq_ignore_ascii_case("fill") && rhs.ends_with(" submit");
                let value = split(if submit {
                    rhs.strip_suffix(" submit").unwrap().trim_end()
                } else {
                    rhs
                });
                let target = target(lhs.trim(), line)?;
                if op.eq_ignore_ascii_case("fill") {
                    Stmt::Fill {
                        target,
                        text: value,
                        submit,
                    }
                } else {
                    Stmt::Select { target, value }
                }
            }
            "key" => Stmt::Key { keys: rest.into() },
            "scroll" => Stmt::Scroll {
                dy: if rest.is_empty() {
                    800
                } else {
                    rest.parse()
                        .map_err(|_| ParseError(format!("invalid scroll amount {rest:?}")))?
                },
            },
            "expect" | "wait" => {
                let absent = rest.starts_with('!');
                let body = if absent { rest[1..].trim() } else { rest };
                let (kind, arg) = body.split_once(' ').unwrap_or((body, ""));
                let (url, text, target) = match kind {
                    "url" => (Some(unquote(arg.trim())), None, None),
                    "text" => (None, Some(split(arg)), None),
                    _ => (None, None, Some(target(body, line)?)),
                };
                Stmt::Expect {
                    url,
                    text,
                    target,
                    absent,
                }
            }
            "find" | "fetch" | "js" => {
                let (var, expr) = rest.split_once('=').unwrap_or((rest, ""));
                if var.trim().is_empty() {
                    return Err(ParseError("data call needs a variable".into()));
                }
                Stmt::Data {
                    operation: op.to_ascii_lowercase(),
                    var: var.trim().into(),
                    expr: unquote(expr.trim()),
                }
            }
            "read" => {
                let (all, rest) = rest
                    .strip_prefix("all ")
                    .map(|s| (true, s.trim()))
                    .unwrap_or((false, rest));
                let (lines, rest) = rest
                    .strip_prefix("lines ")
                    .map(|s| (true, s.trim()))
                    .unwrap_or((false, rest));
                let (var, src) = rest.split_once('=').ok_or_else(|| {
                    ParseError(format!("read needs `var = target|/regex/` in {line:?}"))
                })?;
                let src = src.trim();
                if src.starts_with('/') && src.ends_with('/') && src.len() > 1 {
                    Stmt::Read {
                        var: var.trim().into(),
                        target: None,
                        pattern: Some(src[1..src.len() - 1].into()),
                        all: false,
                        lines: false,
                    }
                } else {
                    Stmt::Read {
                        var: var.trim().into(),
                        target: Some(target(src, line)?),
                        pattern: None,
                        all,
                        lines,
                    }
                }
            }
            "return" => {
                let answer = std::iter::once(rest)
                    .chain(lines[i + 1..].iter().copied())
                    .collect::<Vec<_>>()
                    .join("\n")
                    .trim()
                    .into();
                steps.push(Stmt::Return { answer });
                break;
            }
            _ => {
                return Err(ParseError(format!(
                    "unknown statement '{}' in {line:?}",
                    op.to_lowercase()
                )))
            }
        };
        steps.push(stmt);
    }
    if steps.is_empty() {
        return Err(ParseError("empty program".into()));
    }
    if steps.len() > 60 {
        return Err(ParseError("program exceeds 60 statements".into()));
    }
    Ok(Program { steps })
}

fn fmt_target(t: &Target) -> String {
    if let Some(var) = &t.variable {
        return format!("{{{var}}}");
    }
    if let Some(r) = t.r#ref {
        return format!("e{r}");
    }
    let mut s = if t.role.is_empty() {
        String::new()
    } else {
        t.role.clone()
    };
    if !t.name.is_empty() || t.role.is_empty() {
        if !s.is_empty() {
            s.push(' ');
        }
        s.push_str(&webjit_core::quote(&t.name));
    }
    if t.index > 0 {
        s.push_str(&format!(" @{}", t.index + 1));
    }
    s
}

/// Inverse of [`parse`]: the terse text of a program.
pub fn unparse(p: &Program) -> String {
    let mut out = Vec::new();
    for s in &p.steps {
        out.push(match s {
            Stmt::Require { label } => format!("require {label}"),
            Stmt::Screenshot => "screenshot".into(),
            Stmt::Navigate { url } => format!("navigate {url}"),
            Stmt::Click { target } => format!("click {}", fmt_target(target)),
            Stmt::Fill {
                target,
                text,
                submit,
            } => format!(
                "fill {} = {}{}",
                fmt_target(target),
                webjit_core::quote(text),
                if *submit { " submit" } else { "" }
            ),
            Stmt::Select { target, value } => {
                format!(
                    "select {} = {}",
                    fmt_target(target),
                    webjit_core::quote(value)
                )
            }
            Stmt::Key { keys } => format!("key {keys}"),
            Stmt::Scroll { dy } => format!("scroll {dy}"),
            Stmt::Expect {
                url,
                text,
                target,
                absent,
            } => {
                let bang = if *absent { "!" } else { "" };
                if let Some(u) = url {
                    format!("expect {bang}url {u}")
                } else if let Some(t) = text {
                    format!("expect {bang}text {}", webjit_core::quote(t))
                } else if let Some(t) = target {
                    format!("expect {bang}{}", fmt_target(t))
                } else {
                    "expect text \"\"".to_string()
                }
            }
            Stmt::Data {
                operation,
                var,
                expr,
            } => format!("{operation} {var} = {}", webjit_core::quote(expr)),
            Stmt::Read {
                var,
                target,
                pattern,
                all,
                lines,
            } => {
                let mode = if *all {
                    "all "
                } else if *lines {
                    "lines "
                } else {
                    ""
                };
                if let Some(p) = pattern {
                    format!("read {var} = /{p}/")
                } else {
                    format!(
                        "read {mode}{var} = {}",
                        fmt_target(target.as_ref().unwrap_or(&Target::default()))
                    )
                }
            }
            Stmt::Return { answer } => format!("return {answer}"),
        });
    }
    out.join("\n")
}

#[cfg(test)]
mod unparse_tests {
    use super::*;
    #[test]
    fn roundtrip() {
        let src = "navigate https://x/\nfill textbox \"User name\" = \"tom \\\"q\\\"\" submit\nclick link \"Logout\" @1\nexpect url **/secure*\nexpect !text \"Error\"\nread lines a = main\nread b = /Total: (\\d+)/\nread all c = link \"issue\"\nreturn {a} {b}\n{c}";
        let p = parse(src).unwrap();
        let again = parse(&unparse(&p)).unwrap();
        assert_eq!(p, again);
    }
}
