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
fn sample_excerpt(value: &Value) -> Value {
    match value {
        Value::String(s) if s.chars().count() > 120 => {
            Value::String(format!("{}…", s.chars().take(120).collect::<String>()))
        }
        Value::Array(a) => Value::Array(a.iter().take(1).map(sample_excerpt).collect()),
        Value::Object(o) => {
            let mut excerpt = serde_json::Map::new();
            let mut bytes = 2;
            for (key, value) in o.iter().take(4) {
                let field = sample_excerpt(value);
                let size = serde_json::to_string(key).unwrap().len() + field.to_string().len() + 2;
                if bytes + size > 480 {
                    continue;
                }
                bytes += size;
                excerpt.insert(key.clone(), field);
            }
            Value::Object(excerpt)
        }
        _ => value.clone(),
    }
}
impl Catalog {
    /// Character budget includes header, whitespace, and the top function's real sample.
    /// Omit complete entries instead of truncating call syntax or JSON.
    /// One entry per line: signature, the task it answered, and how to run it.
    pub fn brief_section(
        &self,
        url: &str,
        task: &str,
        page_type: Option<&str>,
        max_chars: usize,
    ) -> String {
        const HEADER: &str = "functions: ";
        const SEPARATOR: &str = "\n  ";
        let mut entries = Vec::new();
        let mut sample = String::new();
        // Named and answer-linked functions lead. A proven program that already
        // answered a task is this site's saved capability even without a name;
        // recorded endpoint candidates stay out until an answer links them.
        let mut ranked = self.rank(url, task, page_type, self.functions.len());
        ranked.sort_by_key(|(f, _, _)| !(f.named || f.evidence_linked));
        for (f, _, _) in ranked {
            let shown =
                f.named || f.evidence_linked || (f.kind == Kind::Program && f.stats.successes > 0);
            if !f.contract.proven
                || !shown
                || f.disabled_on_hosts
                    .contains(&webjit_core::url::site_key(url).unwrap_or_default())
            {
                continue;
            }
            if let Scope::Platform(owner) = &f.scope {
                if self.platform(url) != Some(owner) {
                    continue;
                }
            }
            let line = self.hint_line(&f);
            let first_sample = if entries.is_empty() {
                f.sample
                    .as_ref()
                    .map(|row| {
                        let mut row = row.clone();
                        crate::privacy::scrub(&mut row);
                        let excerpt = sample_excerpt(&row);
                        format!(
                            "{SEPARATOR}sample: {excerpt}{}",
                            if excerpt == row { "" } else { " (excerpt)" }
                        )
                    })
                    .unwrap_or_default()
            } else {
                String::new()
            };
            let size = HEADER.len()
                + entries.iter().map(String::len).sum::<usize>()
                + entries.len() * SEPARATOR.len()
                + line.len()
                + sample.len()
                + first_sample.len();
            if size > max_chars {
                continue;
            }
            if entries.is_empty() {
                sample = first_sample;
            }
            entries.push(line);
            if entries.len() == 8 {
                break;
            }
        }
        let Some((first, rest)) = entries.split_first() else {
            return if max_chars >= "functions: none".len() {
                "functions: none".into()
            } else {
                String::new()
            };
        };
        let mut out = format!("{HEADER}{first}{sample}");
        for entry in rest {
            out.push_str(SEPARATOR);
            out.push_str(entry);
        }
        out
    }
    /// Signature, the task the function answered, and a concrete call.
    pub fn hint_line(&self, f: &Function) -> String {
        let mut line = self.signature(f);
        let task = f
            .docstring
            .task
            .split_whitespace()
            .skip_while(|word| word.contains("://"))
            .collect::<Vec<_>>()
            .join(" ");
        if !task.is_empty() {
            let shown = if task.chars().count() > 90 {
                format!("{}…", task.chars().take(89).collect::<String>())
            } else {
                task.clone()
            };
            line.push_str(&format!("; task: {shown}"));
        }
        let args = f
            .signature
            .params
            .iter()
            .map(|p| {
                format!(
                    "{}={}",
                    p.name,
                    p.default
                        .as_ref()
                        .map(literal)
                        .unwrap_or_else(|| p.r#type.python().to_owned())
                )
            })
            .collect::<Vec<_>>()
            .join(", ");
        if let Some(reason) = &f.replay_blocked {
            line.push_str(&format!("; not replayable: {reason}"));
            return line;
        }
        line.push_str(&format!("; run {}({args})", self.aliases[&f.id]));
        if f.kind == Kind::Program && !task.is_empty() {
            line.push_str(", or look(url, task)");
        }
        line
    }
    pub fn signature(&self, f: &Function) -> String {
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
        let sites = f.search_sites();
        let search = if sites.is_empty() {
            String::new()
        } else {
            format!(
                " [writes: {}; search: {}]",
                if f.contract.write_kinds.is_empty() {
                    "none".into()
                } else {
                    f.contract
                        .write_kinds
                        .iter()
                        .map(|k| k.as_str())
                        .collect::<Vec<_>>()
                        .join(", ")
                },
                sites.join(", ")
            )
        };
        format!(
            "{}({params}) -> {}{search}",
            self.aliases[&f.id],
            returns(f)
        )
    }
    pub fn descriptions(&self, url: &str, task: &str, query: &str, k: usize) -> Value {
        Value::Array(
            self.more(url, task, query, k)
                .into_iter()
                .map(|(f, score, why)| {
                    let mut description = serde_json::json!({"name":self.aliases[&f.id], "id":f.id, "site":f.scope,
                "signature":self.signature(&f), "docstring":f.docstring, "sample":f.sample,
                "stats":f.stats, "candidate":!f.named && !f.evidence_linked,
                "contract":f.contract, "score":score, "ranking":why});
                    // The stored form is what replays: refs already rewritten as selectors.
                    if let Origin::Program { source, .. } = &f.origin {
                        description["program"] = Value::String(source.clone());
                    }
                    if let Some(reason) = &f.replay_blocked {
                        description["not_replayable"] = Value::String(reason.clone());
                    }
                    description
                })
                .collect(),
        )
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
        format!("def _function_bound_call(id, names, positional, keywords):\n    if len(positional) > len(names): raise TypeError('too many function arguments')\n    values = dict(zip(names, positional))\n    for key, value in keywords.items():\n        if key in values: raise TypeError('duplicate function argument: '+key)\n        values[key] = value\n    return _functions_call(id, values)\n\n_FUNCTION_ARG_MISSING = (\"__webjit_missing__\",)\n{out}\nsite = _FunctionsSite()\ndef functions(query, k=8):\n    return _functions_search(query, k)\n")
    }
}
