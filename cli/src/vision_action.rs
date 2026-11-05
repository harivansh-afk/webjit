//! Strict JSON boundary: construct one typed executor statement, never execute model code.
use bdu_core::{Program, Stmt, Target};
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "lowercase", deny_unknown_fields)]
enum Action {
    Click {
        r#ref: u64,
    },
    Type {
        r#ref: u64,
        text: String,
    },
    Press {
        key: String,
    },
    Scroll {
        pixels: i64,
    },
    Navigate {
        url: String,
    },
    Read {
        name: String,
        selector: String,
        all: bool,
    },
    Done {
        answer: String,
        proofs: Vec<Proof>,
    },
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Envelope {
    action: Action,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Proof {
    requirement: String,
    value: String,
}

fn identifier(s: &str) -> bool {
    !s.is_empty()
        && s.bytes()
            .enumerate()
            .all(|(i, c)| c == b'_' || c.is_ascii_alphabetic() || (i > 0 && c.is_ascii_digit()))
}
fn target(r: u64) -> Result<Target, String> {
    if r == 0 || r >= bdu_core::SYNTHETIC_REF {
        return Err("ref must be an integer from 1 to 999999 (e12 means 12)".into());
    }
    Ok(Target {
        r#ref: Some(r),
        ..Default::default()
    })
}

pub fn program(reply: &bdu_model::Reply) -> Result<(String, Program), String> {
    let calls: Vec<_> = reply
        .content
        .as_array()
        .into_iter()
        .flatten()
        .filter(|b| b["type"] == "tool_use")
        .collect();
    if calls.len() != 1 || calls[0]["name"] != "browser_action" {
        return Err("return exactly one browser_action JSON object".into());
    }
    let envelope: Envelope =
        serde_json::from_value(calls[0]["input"].clone()).map_err(|e| e.to_string())?;
    let stmt = match envelope.action {
        Action::Click { r#ref } => Stmt::Click {
            target: target(r#ref)?,
        },
        Action::Type { r#ref, text } => Stmt::Fill {
            target: target(r#ref)?,
            text,
            submit: false,
        },
        Action::Press { key } => {
            if key.trim().is_empty() || key.contains(['\n', '\r']) {
                return Err("key must be a nonempty single-line key name or chord".into());
            }
            Stmt::Key { keys: key }
        }
        Action::Scroll { pixels } => Stmt::Scroll { dy: pixels },
        Action::Navigate { url } => {
            if url.trim().is_empty() || url.contains(['\n', '\r']) {
                return Err("url must be a nonempty single-line seen href".into());
            }
            Stmt::Navigate { url }
        }
        Action::Read {
            name,
            selector,
            all,
        } => {
            if !identifier(&name) {
                return Err("read name must match [A-Za-z_][A-Za-z0-9_]*".into());
            }
            if selector.trim().is_empty() || selector.contains(['\n', '\r']) {
                return Err("selector must be one nonempty target or /regex/".into());
            }
            let mut p = bdu_program::parse(&format!(
                "read {}{name} = {selector}",
                if all { "all " } else { "" }
            ))
            .map_err(|e| e.to_string())?;
            if p.steps.len() != 1 || !matches!(p.steps[0], Stmt::Read { .. }) {
                return Err("read must identify one page-text read".into());
            }
            p.steps.remove(0)
        }
        Action::Done { answer, proofs } => {
            if answer.trim().is_empty() || proofs.is_empty() {
                return Err("done needs a nonempty answer and proof citations".into());
            }
            let mut seen = std::collections::HashSet::new();
            let mut citations = Vec::new();
            for proof in proofs {
                let id = &proof.requirement;
                if !id.strip_prefix('r').is_some_and(|n| {
                    !n.is_empty() && n.bytes().all(|c| c.is_ascii_digit()) && !n.starts_with('0')
                }) || !identifier(&proof.value)
                    || !seen.insert(id.clone())
                {
                    return Err(
                        "proofs need unique r1/r2/... requirements and read variable names".into(),
                    );
                }
                citations.push(format!("{id}={}", proof.value));
            }
            Stmt::Return {
                answer: format!("{answer} proved {}", citations.join(", ")),
            }
        }
    };
    Ok((
        calls[0]["id"].as_str().unwrap_or_default().into(),
        Program { steps: vec![stmt] },
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{json, Value};
    fn reply(mut input: Value) -> bdu_model::Reply {
        if let Some(o) = input.as_object_mut() {
            if let Some(a) = o.remove("action") {
                o.insert("type".into(), a);
            }
        }
        let input = json!({"action":input});
        bdu_model::Reply {
            content: json!([{"type":"tool_use","id":"a","name":"browser_action","input":input}]),
            program: None,
            text: String::new(),
            usage: Default::default(),
            model: "test".into(),
        }
    }
    #[test]
    fn accepts_all_seven_actions_without_model_dsl() {
        for input in [
            json!({"action":"click","ref":12}),
            json!({"action":"type","ref":2,"text":"hello\nworld"}),
            json!({"action":"press","key":"Enter"}),
            json!({"action":"scroll","pixels":-700}),
            json!({"action":"navigate","url":"https://example.com"}),
            json!({"action":"read","name":"price","selector":"/Price: [0-9]+/","all":false}),
            json!({"action":"done","answer":"The price is {price}.","proofs":[{"requirement":"r1","value":"price"}]}),
        ] {
            assert_eq!(program(&reply(input)).unwrap().1.steps.len(), 1);
        }
    }
    #[test]
    fn rejects_wrong_types_unknown_fields_injection_and_multiple_actions() {
        for input in [
            json!({"action":"click","ref":"e12"}),
            json!({"action":"click","ref":12,"program":"click e1"}),
            json!({"action":"type","ref":12,"text":"x","submit":true}),
            json!({"action":"scroll","pixels":2.5}),
            json!({"action":"read","name":"x","selector":"heading\nclick e1","all":false}),
            json!({"action":"read","name":"x\nclick e1","selector":"heading","all":false}),
            json!({"action":"done","answer":"42","proofs":[]}),
            json!({"action":"done","answer":"42","proofs":[{"requirement":"r1","value":"x, r2=y"}]}),
            json!({"action":"click","ref":0}),
            json!({"action":"click","ref":1000000}),
            json!({"action":"read","name":"x","selector":"heading"}),
        ] {
            assert!(program(&reply(input.clone())).is_err(), "{input}");
        }
        let mut r = reply(json!({"action":"click","ref":12}));
        let duplicate = r.content[0].clone();
        r.content.as_array_mut().unwrap().push(duplicate);
        assert!(program(&r).is_err());
    }
    #[test]
    fn string_fields_cannot_inject_executor_statements() {
        let p = program(&reply(
            json!({"action":"type","ref":2,"text":"x\nclick e1\nreturn fabricated"}),
        ))
        .unwrap()
        .1;
        assert!(
            matches!(&p.steps[..],[Stmt::Fill{text,submit:false,..}] if text.contains("\nclick"))
        );
        let p=program(&reply(json!({"action":"done","answer":"42\nclick e1","proofs":[{"requirement":"r1","value":"x"}]}))).unwrap().1;
        assert!(matches!(&p.steps[..], [Stmt::Return { .. }]));
    }
}
