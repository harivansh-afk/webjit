//! Incremental statement boundaries and permitted import validation.
use super::*;
/// One-line lookahead keeps compound tails (`else`, `except`, etc.) attached.
/// Ruff decides lexical/syntactic completeness, including brackets, triple-quoted
/// strings, f-strings and explicit backslash continuations. Blank lines never end a suite.
#[derive(Default)]
pub(super) struct StatementChunks {
    pending: String,
    start: usize,
    lines: usize,
}
impl StatementChunks {
    pub(super) fn push(&mut self, line: &str) -> Option<(usize, String)> {
        let trimmed = line.trim();
        let keyword = trimmed
            .split(|c: char| !c.is_ascii_alphanumeric() && c != '_')
            .next()
            .unwrap_or("");
        let tail = matches!(keyword, "else" | "elif" | "except" | "finally");
        let boundary = !line.starts_with(char::is_whitespace)
            && !trimmed.is_empty()
            && !trimmed.starts_with('#')
            && !tail
            && !self.pending.trim().is_empty()
            && parse_module(&self.pending).is_ok_and(|p| !p.syntax().body.is_empty());
        let ready = boundary.then(|| (self.start, std::mem::take(&mut self.pending)));
        if self.pending.is_empty() {
            self.start = self.lines + 1;
        }
        self.pending.push_str(line);
        self.pending.push('\n');
        self.lines += 1;
        ready
    }
    pub(super) fn finish(&mut self) -> Option<(usize, String)> {
        (!self.pending.trim().is_empty()).then(|| (self.start, std::mem::take(&mut self.pending)))
    }
}

#[derive(Default)]
pub(super) struct Imports {
    pub(super) error: Option<String>,
}
impl Imports {
    fn check(&mut self, name: &str) {
        if !matches!(name, "re" | "json" | "math") {
            self.error = Some(format!(
                "ImportError: only re, json and math are allowed (got {name})"
            ));
        }
    }
}
impl<'a> Visitor<'a> for Imports {
    fn visit_stmt(&mut self, stmt: &'a ast::Stmt) {
        match stmt {
            ast::Stmt::Import(s) => {
                for alias in &s.names {
                    self.check(alias.name.as_str());
                }
            }
            ast::Stmt::ImportFrom(s) => {
                self.check(s.module.as_ref().map(|s| s.as_str()).unwrap_or(""));
                if s.level != 0 {
                    self.error = Some("ImportError: relative imports are disabled".into());
                }
            }
            _ => {}
        }
        walk_stmt(self, stmt);
    }
    fn visit_expr(&mut self, expr: &'a ast::Expr) {
        if let ast::Expr::Name(n) = expr {
            if matches!(n.id.as_str(), "eval" | "exec" | "__import__") {
                self.error = Some("RuntimeError: dynamic code is disabled".into());
            }
        }
        walk_expr(self, expr);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn chunks(src: &str) -> Vec<(usize, String)> {
        let mut c = StatementChunks::default();
        let mut out: Vec<_> = src.lines().filter_map(|s| c.push(s)).collect();
        out.extend(c.finish());
        out
    }
    #[test]
    fn optional_attribute_reads_are_literal_and_read_only() {
        assert_eq!(
            optional_attribute_read(
                "document.querySelector('.date time').getAttribute('datetime')"
            ),
            Some("document.querySelector('.date time')?.getAttribute('datetime') ?? null".into())
        );
        for source in [
            "document.querySelector(selector).getAttribute('date')",
            "document.querySelector('a').getAttribute(write())",
            "(write(), document.querySelector('a').getAttribute('b'))",
            "document.querySelector('a').getAttribute('b'); write()",
            "document.querySelector('a').click()",
        ] {
            assert_eq!(optional_attribute_read(source), None, "{source}");
        }
    }

    #[test]
    fn chunks_blocks_and_tails() {
        let src = "x = []\nfor i in range(3):\n    if i:\n        x.append(i)\n    else:\n        pass\nelse:\n    x.append(4)\ndone(str(x))";
        let c = chunks(src);
        assert_eq!(c.iter().map(|(n, _)| *n).collect::<Vec<_>>(), [1, 2, 9]);
        assert!(c[1].1.contains("else:\n    x.append(4)"));
        let c =
            chunks("try:\n    fail()\nexcept Exception:\n    pass\nfinally:\n    pass\ndone('ok')");
        assert_eq!(c.len(), 2);
    }
    #[test]
    fn chunks_strings_brackets_comments_and_continuations() {
        for src in [
            "x = [\n1,\n2]\ndone(str(x))",
            "x = '''a\nb\nc'''\ndone(x)",
            "x = 1 + \\\n2\ndone(str(x))",
            "# header\nx = (\n  f'{1 + 2}'\n)\n# comment\ndone(x)",
        ] {
            let c = chunks(src);
            assert_eq!(c.len(), 2, "{src}: {c:?}");
        }
    }
    #[test]
    fn incomplete_suite_stays_buffered() {
        let mut c = StatementChunks::default();
        assert!(c.push("if True:").is_none());
        assert!(c.push("    navigate('https://example.com')").is_none());
        assert!(c.push("").is_none());
        assert!(c.push("else:").is_none());
        assert!(c.push("    pass").is_none());
        assert!(c.push("done('ok')").is_some());
    }
}
