use crate::*;
use serde_json::Value;
use std::collections::BTreeSet;
fn literal(v: &Value) -> String {
    match v {
        Value::Null => "None".into(),
        Value::Bool(b) => {
            if *b {
                "True".into()
            } else {
                "False".into()
            }
        }
        Value::Array(a) => format!("[{}]", a.iter().map(literal).collect::<Vec<_>>().join(", ")),
        Value::Object(o) => {
            let mut keys = o.keys().collect::<Vec<_>>();
            keys.sort();
            format!(
                "{{{}}}",
                keys.iter()
                    .map(|k| format!(
                        "{}: {}",
                        literal(&Value::String((*k).clone())),
                        literal(&o[*k])
                    ))
                    .collect::<Vec<_>>()
                    .join(", ")
            )
        }
        _ => v.to_string(),
    }
}
fn returns(f: &Function) -> String {
    match &f.returns {
        Returns::Scalar(t) => t.python().into(),
        Returns::Rows(schema) => {
            let mut fields = schema["properties"]
                .as_object()
                .into_iter()
                .flatten()
                .map(|(k, v)| format!("{k}:{}", webjit_jit::generate::py_type(v)))
                .collect::<Vec<_>>();
            fields.sort();
            format!("rows{{{}}}", fields.join(","))
        }
    }
}
fn flat(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}
impl Catalog {
    /// Character budget includes header, whitespace, and the top function's real sample.
    /// Omit complete entries instead of truncating call syntax or JSON.
    pub fn brief_section(
        &self,
        url: &str,
        task: &str,
        page_type: Option<&str>,
        max_chars: usize,
    ) -> String {
        let mut out = String::new();
        for (f, _, _) in self.rank(url, task, page_type, 32) {
            let params = f
                .signature
                .params
                .iter()
                .map(|p| {
                    format!(
                        "{}:{}{}",
                        p.name,
                        p.r#type.python(),
                        p.default
                            .as_ref()
                            .map(|v| format!("={}", literal(v)))
                            .unwrap_or_default()
                    )
                })
                .collect::<Vec<_>>()
                .join(", ");
            let mut line = format!(
                "\n  site.{}({params}) -> {}  # {}  [{}, n{} uses]",
                self.aliases[&f.id],
                returns(&f),
                flat(&f.docstring.summary),
                f.kind.as_str(),
                f.stats.uses
            );
            if out.is_empty() {
                if let Some(sample) = &f.sample {
                    let mut sample = sample.clone();
                    crate::privacy::scrub(&mut sample);
                    line.push_str(&format!("\n    sample: {}", sample));
                }
            }
            let header = if out.is_empty() { "functions:" } else { "" };
            if out.chars().count() + header.chars().count() + line.chars().count() > max_chars {
                break;
            }
            out.push_str(header);
            out.push_str(&line);
        }
        out
    }
    /// Taskless default for runtimes that haven't installed a task context yet.
    pub fn prelude(&self, url: &str) -> String {
        self.prelude_for(url, "", None, 32)
    }
    /// `_functions_call(id, args)` and `_functions_search(query, k)` are host functions.
    /// IDs select dispatch, never a source string supplied by the model.
    pub fn prelude_for(&self, url: &str, task: &str, page_type: Option<&str>, k: usize) -> String {
        let mut out="# Host owns dispatch, guards, slot binding, and the execution budget.\nclass _FunctionsSite:\n".to_owned();
        let mut names = BTreeSet::new();
        for (f, _, _) in self.rank(url, task, page_type, k) {
            let name = &self.aliases[&f.id];
            if !names.insert(name) {
                continue;
            }
            // All generated args are required in Python; dispatcher fills defaults.
            // A keyword-only sentinel avoids changing parameter order or null defaults.
            let args = f
                .signature
                .params
                .iter()
                .map(|p| format!(", {}=_FUNCTION_ARG_MISSING", p.name))
                .collect::<String>();
            let values = f
                .signature
                .params
                .iter()
                .map(|p| format!("{}: {}", literal(&Value::String(p.name.clone())), p.name))
                .collect::<Vec<_>>()
                .join(", ");
            out.push_str(&format!("    def {name}(self{args}):\n        {}\n        args = {{{values}}}\n        args = {{k: v for k, v in args.items() if v != _FUNCTION_ARG_MISSING}}\n        return _functions_call({}, args)\n",literal(&Value::String(format!("{}\n{}",f.docstring.summary,f.docstring.task))),literal(&Value::String(f.id))));
        }
        if names.is_empty() {
            out.push_str("    pass\n");
        }
        // A tuple sentinel is outside JSON types and supported by Monty.
        format!("_FUNCTION_ARG_MISSING = (\"__webjit_missing__\",)\n{out}\nsite = _FunctionsSite()\ndef functions(query, k=8):\n    return _functions_search(query, k)\n")
    }
}
