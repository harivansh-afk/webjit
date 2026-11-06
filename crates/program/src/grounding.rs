//! Conservative lexical grounding of answers in live reads and task facts.
use regex::Regex;
use serde_json::Value;
use std::sync::LazyLock;

pub(crate) fn text(value: &Value) -> String {
    match value {
        Value::String(s) => s.clone(),
        Value::Array(a) => a.iter().map(text).collect::<Vec<_>>().join("\n"),
        Value::Object(o) => o
            .iter()
            .map(|(k, v)| format!("{k}: {}", text(v)))
            .collect::<Vec<_>>()
            .join("\n"),
        _ => value.to_string(),
    }
}
fn dates(s: &str) -> String {
    static MDY: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?i)\b(jan(?:uary)?|feb(?:ruary)?|mar(?:ch)?|apr(?:il)?|may|jun(?:e)?|jul(?:y)?|aug(?:ust)?|sep(?:tember)?|sept|oct(?:ober)?|nov(?:ember)?|dec(?:ember)?)\.?\s+(\d{1,2})(?:st|nd|rd|th)?[,]?\s+(\d{4})\b").unwrap()
    });
    static DMY: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?i)\b(\d{1,2})(?:st|nd|rd|th)?\s+(jan(?:uary)?|feb(?:ruary)?|mar(?:ch)?|apr(?:il)?|may|jun(?:e)?|jul(?:y)?|aug(?:ust)?|sep(?:tember)?|sept|oct(?:ober)?|nov(?:ember)?|dec(?:ember)?)\.?[,]?\s+(\d{4})\b").unwrap()
    });
    let convert = |c: &regex::Captures<'_>, month: usize, day: usize| {
        let name = c[month].to_ascii_lowercase();
        let month = [
            "jan", "feb", "mar", "apr", "may", "jun", "jul", "aug", "sep", "oct", "nov", "dec",
        ]
        .iter()
        .position(|m| name.starts_with(m))
        .unwrap()
            + 1;
        format!(
            "{}-{month:02}-{:02}",
            &c[3],
            c[day].parse::<u8>().unwrap_or(0)
        )
    };
    let first = MDY.replace_all(s, |c: &regex::Captures<'_>| convert(c, 1, 2));
    DMY.replace_all(&first, |c: &regex::Captures<'_>| convert(c, 2, 1))
        .into_owned()
}

fn normalize(s: &str) -> String {
    dates(s)
        .replace('−', "-")
        .to_lowercase()
        .chars()
        .filter(|c| *c != ',')
        .map(|c| {
            if c.is_alphanumeric()
                || matches!(c, '.' | '/' | ':' | '-' | '_' | '@' | '?' | '=' | '&' | '%')
            {
                c
            } else {
                ' '
            }
        })
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

/// Consume each quote pair once, including empty strings and escaped delimiters.
/// Regex alternation can otherwise mistake the space between adjacent JSON strings for a fact.
fn quoted(s: &str) -> Vec<String> {
    let mut values = Vec::new();
    let mut chars = s.char_indices().peekable();
    while let Some((i, open)) = chars.next() {
        if !matches!(open, '"' | '\'' | '“' | '‘') {
            continue;
        }
        if matches!(open, '\'' | '‘')
            && s[..i]
                .chars()
                .next_back()
                .is_some_and(char::is_alphanumeric)
        {
            continue;
        }
        let close = match open {
            '“' => '”',
            '‘' => '’',
            c => c,
        };
        let mut value = String::new();
        let mut closed = false;
        let mut end = i;
        while let Some((j, c)) = chars.next() {
            if c == '\\' {
                if let Some((_, next)) = chars.next() {
                    value.push(match next {
                        'n' => '\n',
                        'r' => '\r',
                        't' => '\t',
                        c => c,
                    });
                }
            } else if c == close {
                closed = true;
                end = j + c.len_utf8();
                break;
            } else {
                value.push(c);
            }
        }
        if closed && !value.trim().is_empty() {
            let value = if open == '"' {
                serde_json::from_str::<String>(&s[i..end]).unwrap_or(value)
            } else {
                value
            };
            values.push(value);
        }
    }
    values
}

pub(crate) fn unverified(
    answer: &str,
    task: &str,
    evidence: &[String],
    guards: &[String],
) -> Vec<String> {
    static SALIENT: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r#"\b[A-Z][A-Z0-9]*(?:-[A-Z0-9]+)+\b|\b[A-Z]{2,}[A-Z0-9_]*\b|https?://[^\s<>"“”]+|[-−+]?\b\d[\d,.]*(?:[-/:]\d+)*\b|\b[A-Z][\p{L}]+(?:\s+(?:(?:of|in|the|and|for|to|a)\s+)*[A-Z][\p{L}]+)+\b"#).unwrap()
    });
    let corpus = std::iter::once(task.to_owned())
        .chain(evidence.iter().cloned())
        .chain(guards.iter().cloned())
        .map(|s| normalize(&s))
        .collect::<Vec<_>>();
    let mut missing = Vec::new();
    let answer = dates(answer);
    let tokens = SALIENT
        .find_iter(&answer)
        .map(|m| m.as_str().to_owned())
        .chain(quoted(&answer));
    for token in tokens {
        let token = token.trim_end_matches(['.', ',', ';', ')']);
        let normalized = normalize(token);
        if normalized.is_empty() {
            continue;
        }
        let found = corpus.iter().any(|s| {
            s.match_indices(&normalized).any(|(i, _)| {
                let before = s[..i].chars().next_back();
                let after = s[i + normalized.len()..].chars().next();
                before.is_none_or(|c| !c.is_alphanumeric())
                    && after.is_none_or(|c| !c.is_alphanumeric())
                    && !(normalized
                        .chars()
                        .next()
                        .is_some_and(|c| c.is_ascii_digit())
                        && ((before == Some('.')
                            && s[..i]
                                .chars()
                                .rev()
                                .nth(1)
                                .is_some_and(|c| c.is_ascii_digit()))
                            || (after == Some('.')
                                && s[i + normalized.len()..]
                                    .chars()
                                    .nth(1)
                                    .is_some_and(|c| c.is_ascii_digit()))))
            })
        });
        if !found && !missing.iter().any(|s: &String| normalize(s) == normalized) {
            missing.push(token.to_owned());
        }
    }
    missing
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn adjacent_empty_json_strings_are_not_syntax_evidence() {
        let value = serde_json::json!({"role":"combobox", "name":"", "value":"Option 2", "href":null, "states":["hasPopup=menu"]});
        assert!(unverified(&value.to_string(), "select Option 2", &[text(&value)], &[]).is_empty());
        assert_eq!(
            quoted(r#"{"name":"","href":null,"value":"He said \"hello\""}"#),
            ["name", "href", "value", "He said \"hello\""]
        );
        let multiline = serde_json::json!({"text":"Hello\nWorld\nHe said \"yes\""});
        assert!(unverified(&multiline.to_string(), "", &[text(&multiline)], &[]).is_empty());
        assert_eq!(
            unverified("‘fabricated value’", "", &[], &[]),
            ["fabricated value"]
        );
    }
    #[test]
    fn checks_facts_with_boundaries_and_light_normalization() {
        let evidence = vec!["A Light in the Attic costs £51.77. Albert Einstein. Total: 1,234. https://example.com/a".into()];
        assert!(unverified(
            "A Light in the Attic: £51.77; Albert Einstein; 1234; https://example.com/a",
            "",
            &evidence,
            &[]
        )
        .is_empty());
        assert_eq!(
            unverified(
                "£51.78 and 234 and Marie Curie and “made up”",
                "",
                &evidence,
                &[]
            ),
            ["51.78", "234", "Marie Curie", "made up"]
        );
        assert!(unverified("Option 2", "select Option 2", &[], &[]).is_empty());
        assert_eq!(unverified("42", "", &[], &[]), ["42"]);
        assert_eq!(unverified("-42", "42", &[], &[]), ["-42"]);
        assert!(unverified("2024-12-06", "", &["Dec 6, 2024".into()], &[]).is_empty());
        assert!(unverified("December 6, 2024", "", &["6 December 2024".into()], &[]).is_empty());
        assert_eq!(
            unverified("January 6, 2024", "", &["December 6, 2024".into()], &[]),
            ["2024-01-06"]
        );
        assert_eq!(unverified("51.7", "", &evidence, &[]), ["51.7"]);
        assert_eq!(
            unverified("'fabricated string'", "", &evidence, &[]),
            ["fabricated string"]
        );
    }
}
