use regex::Regex;
use std::sync::LazyLock;
use webjit_core::Target;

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
/// A target on its own: `role "name" @index`, `role`, `"name"`, or `eNN`.
pub fn parse_target(text: &str) -> Result<Target, ParseError> {
    let mut quote = None;
    let mut escaped = false;
    let mut boundary = true;
    for ch in text.chars() {
        if escaped {
            escaped = false;
            continue;
        }
        if let Some(delimiter) = quote {
            if ch == '\\' {
                escaped = true;
            } else if ch == delimiter {
                quote = None;
            }
        } else if boundary && matches!(ch, '\'' | '"') {
            quote = Some(ch);
        }
        boundary = ch.is_whitespace();
    }
    if quote.is_some() {
        return Err(ParseError("unclosed target name; close the quote".into()));
    }
    target(text.trim(), text.trim())
}

/// `role:nth-of-type(n)`: one structural step below an anchor.
fn step(token: &str) -> Option<(String, usize)> {
    let (role, rest) = token.split_once(":nth-of-type(")?;
    let nth: usize = rest.strip_suffix(')')?.parse().ok()?;
    (!role.is_empty() && nth > 0 && role.chars().all(|c| c.is_alphanumeric() || c == '_'))
        .then(|| (role.to_owned(), nth))
}

fn target(s: &str, line: &str) -> Result<Target, ParseError> {
    let all = tokens(s);
    let mut segments: Vec<Vec<(String, bool)>> = vec![Vec::new()];
    for (i, (tok, quoted)) in all.iter().enumerate() {
        let separator = !quoted
            && tok == ">"
            && all
                .get(i + 1)
                .is_some_and(|(next, quoted)| !quoted && step(next).is_some());
        if separator {
            segments.push(Vec::new());
        } else {
            segments.last_mut().unwrap().push((tok.clone(), *quoted));
        }
    }
    let mut steps = Vec::new();
    for segment in segments.iter().skip(1) {
        match segment.as_slice() {
            [(tok, false)] if step(tok).is_some() => steps.push(step(tok).unwrap()),
            _ => {
                return Err(ParseError(format!(
                    "structural step must be role:nth-of-type(n) in {line:?}"
                )))
            }
        }
    }
    let mut t = Target::default();
    for (tok, quoted) in segments.swap_remove(0) {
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
            if !t.name.is_empty() {
                t.name.push(' ');
            }
            t.name.push_str(&tok);
        }
    }
    if t.role.is_empty() && t.name.is_empty() && t.r#ref.is_none() {
        return Err(ParseError(format!("missing target in {line:?}")));
    }
    if t.r#ref.is_some() && !steps.is_empty() {
        return Err(ParseError(format!(
            "a structural path needs a role anchor, not a ref, in {line:?}"
        )));
    }
    t.path = steps;
    Ok(t)
}

/// Distinguish an explicitly selected first match from an unindexed locator.
pub(crate) fn has_index(text: &str) -> bool {
    tokens(text).iter().any(|(token, quoted)| {
        !quoted
            && token
                .strip_prefix('@')
                .is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
    })
}
