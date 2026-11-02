//! Python fnmatch-style URL globbing. Unlike filesystem globs, wildcards cross
//! slashes, backslashes and braces are literal, and unclosed brackets are literal.
//! Dynamic programming avoids exponential backtracking on repeated stars.
pub(crate) fn matches(pattern: &str, text: &str) -> bool {
    let pattern: Vec<char> = pattern.chars().collect();
    let text: Vec<char> = text.chars().collect();
    let mut previous = vec![false; text.len() + 1];
    previous[0] = true;
    let mut i = 0;
    while i < pattern.len() {
        let ch = pattern[i];
        i += 1;
        let mut class = None;
        if ch == '[' {
            let negated = pattern.get(i) == Some(&'!');
            let start = i + usize::from(negated);
            let mut end = start;
            if pattern.get(end) == Some(&']') {
                end += 1;
            }
            while end < pattern.len() && pattern[end] != ']' {
                end += 1;
            }
            if end < pattern.len() {
                class = Some((&pattern[start..end], negated));
                i = end + 1;
            }
        }
        let mut next = vec![false; text.len() + 1];
        if ch == '*' {
            next[0] = previous[0];
            for j in 1..=text.len() {
                next[j] = previous[j] || next[j - 1];
            }
        } else {
            for (j, &c) in text.iter().enumerate() {
                let accepted = if let Some((items, negated)) = class {
                    let mut found = false;
                    let mut k = 0;
                    while k < items.len() {
                        if k + 2 < items.len() && items[k + 1] == '-' {
                            found |= items[k] <= c && c <= items[k + 2];
                            k += 3;
                        } else {
                            found |= items[k] == c;
                            k += 1;
                        }
                    }
                    found != negated
                } else {
                    ch == '?' || ch == c
                };
                next[j + 1] = previous[j] && accepted;
            }
        }
        previous = next;
    }
    previous[text.len()]
}

#[cfg(test)]
mod tests {
    use super::matches;
    macro_rules! cases { ($($name:ident: $pattern:expr, $text:expr => $expected:expr;)*) => { $(#[test] fn $name() { assert_eq!(matches($pattern,$text),$expected); })* }; }
    cases! {
        double_star: "**/secure/*", "https://x/secure/a/b" => true;
        single_star: "*/secure/*", "https://x/secure/a/b" => true;
        whole_string: "a", "ab" => false;
        question: "a?c", "abc" => true;
        unicode: "?", "é" => true;
        braces_literal: "https://x/{a,b}", "https://x/{a,b}" => true;
        braces_no_alternation: "https://x/{a,b}", "https://x/a" => false;
        unclosed_bracket: "a[b", "a[b" => true;
        character_class: "[a-c]", "b" => true;
        negated_class: "[!a-c]", "z" => true;
        negated_class_rejects: "[!a-c]", "b" => false;
        bracket_in_class: "[]]", "]" => true;
        caret_is_literal: "[^a]", "^" => true;
        empty_class_literal: "[]", "[]" => true;
        empty_negation_literal: "[!]", "[!]" => true;
        reversed_range: "[z-a]", "z" => false;
        hyphen_literal: "[-a]", "-" => true;
        backslash_literal: r"a\*", r"a\foo" => true;
        newline_wildcard: "*", "a\nb" => true;
        empty: "", "" => true;
        star_empty: "*", "" => true;
        case_sensitive: "ABC", "abc" => false;
    }
}
