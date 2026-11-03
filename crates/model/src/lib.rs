//! Anthropic Messages API client: one tool, `run_program`, whose input is the program text.
//!
//! Reads `ANTHROPIC_BASE_URL`, `ANTHROPIC_API_KEY` or `ANTHROPIC_AUTH_TOKEN`, `ANTHROPIC_MODEL`
//! (program calls) and `BDU_MODEL_FAST` (formatting an answer from values already read).

use std::time::Duration;

use anyhow::{bail, Context, Result};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

pub const LANGUAGE: &str = include_str!("language.md");
pub const LANGUAGE_PY: &str = include_str!("language_py.md");
pub fn language() -> &'static str {
    if std::env::var("BDU_LANG").as_deref() == Ok("py") {
        "py"
    } else {
        "dsl"
    }
}
fn prompt() -> &'static str {
    if language() == "py" {
        LANGUAGE_PY
    } else {
        LANGUAGE
    }
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
pub struct Usage {
    #[serde(default)]
    pub input_tokens: u64,
    #[serde(default)]
    pub output_tokens: u64,
    #[serde(default)]
    pub cache_read_input_tokens: u64,
    #[serde(default)]
    pub cache_creation_input_tokens: u64,
}

#[derive(Clone, Debug)]
pub struct Reply {
    /// Raw assistant content blocks, appended verbatim to the conversation.
    pub content: Value,
    pub text: String,
    pub program: Option<(String, String)>, // (tool_use_id, program text)
    pub usage: Usage,
    pub model: String,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Check {
    pub satisfied: bool,
    pub missing: String,
}

fn parse_check(content: &Value) -> Result<Check> {
    let blocks = content
        .as_array()
        .context("check content must be an array")?;
    let checks: Vec<_> = blocks
        .iter()
        .filter(|b| b["type"] == "tool_use" && b["name"] == "check")
        .collect();
    if checks.len() != 1 {
        bail!("expected exactly one check tool result");
    }
    serde_json::from_value(checks[0]["input"].clone()).context("invalid check JSON")
}

pub struct Client {
    http: reqwest::Client,
    base: String,
    auth: (String, String),
    pub model: String,
    pub fast_model: String,
}

impl Client {
    pub fn from_env() -> Result<Self> {
        let base = std::env::var("ANTHROPIC_BASE_URL")
            .unwrap_or_else(|_| "https://api.anthropic.com".into())
            .trim_end_matches('/')
            .to_string();
        let auth = if let Ok(k) = std::env::var("ANTHROPIC_API_KEY") {
            ("x-api-key".to_string(), k)
        } else if let Ok(t) = std::env::var("ANTHROPIC_AUTH_TOKEN") {
            ("authorization".to_string(), format!("Bearer {t}"))
        } else {
            bail!("set ANTHROPIC_API_KEY or ANTHROPIC_AUTH_TOKEN")
        };
        let model = std::env::var("ANTHROPIC_MODEL").unwrap_or_else(|_| "claude-opus-5-5".into());
        let fast_model = std::env::var("BDU_MODEL_FAST").unwrap_or_else(|_| model.clone());
        Ok(Self {
            http: reqwest::Client::builder()
                .timeout(Duration::from_secs(180))
                .build()?,
            base,
            auth,
            model,
            fast_model,
        })
    }

    fn tool() -> Value {
        json!({
            "name": "run_program",
            "description": "Run a complete browser program against the current page.",
            "input_schema": {"type": "object",
                "properties": {"language": {"type": "string", "enum": [language()]},
                    "program": {"type": "string", "description": "Complete program source"}},
                "required": ["language", "program"]}
        })
    }

    /// Independent completion review using the executor's model and no conversation state.
    pub async fn check(
        &self,
        goal: &str,
        brief: &str,
        programs: &[String],
        answer: &str,
    ) -> Result<(Check, Usage)> {
        let body = json!({
            "model": self.model, "max_tokens": 2048,
            "system": include_str!("check.md"),
            "tools": [{"name": "check", "description": "Check whether the goal is established by the evidence.",
                "strict": true,
                "input_schema": {"type": "object", "properties": {
                    "satisfied": {"type": "boolean"}, "missing": {"type": "string"}},
                    "required": ["satisfied", "missing"], "additionalProperties": false}}],
            "messages": [{"role": "user", "content": format!("GOAL:\n{goal}\n\nFINAL BRIEF:\n{brief}\n\nACTION HISTORY (program texts; failed steps may not have executed):\n{}\n\nANSWER:\n{answer}", programs.join("\n---\n"))}]
        });
        let resp = self
            .http
            .post(format!("{}/v1/messages", self.base))
            .header(&self.auth.0, &self.auth.1)
            .header("anthropic-version", "2023-06-01")
            .json(&body)
            .send()
            .await
            .context("self-check request")?;
        let status = resp.status();
        let v: Value = resp.json().await.context("self-check response")?;
        if !status.is_success() {
            bail!(
                "self-check HTTP {status}: {}",
                v["error"]["message"].as_str().unwrap_or("error")
            );
        }
        Ok((
            parse_check(&v["content"]).unwrap_or_else(|_| Check {
                satisfied: false,
                missing: "Completion review did not provide a valid check result; verify every goal condition against the page and return a concrete supported answer".into(),
            }),
            serde_json::from_value(v["usage"].clone())?,
        ))
    }

    /// Stream program lines while retaining the complete assistant turn.
    pub async fn call_stream(
        &self,
        model: &str,
        messages: &[Value],
        mut on_line: impl FnMut(StreamEvent),
    ) -> Result<Reply> {
        use futures_util::StreamExt;
        let resp = self.http.post(format!("{}/v1/messages", self.base))
            .header(&self.auth.0, &self.auth.1)
            .header("anthropic-version", "2023-06-01")
            // Without this beta, tool input arrives as one delta at the end and nothing overlaps.
            .header("anthropic-beta", "fine-grained-tool-streaming-2025-05-14")
            .json(&json!({"model": model, "max_tokens": 4096, "stream": true,
                "system": [{"type": "text", "text": prompt(), "cache_control": {"type": "ephemeral"}}],
                "tools": [Self::tool()], "messages": messages}))
            .send().await.context("anthropic request")?;
        let status = resp.status();
        if !status.is_success() {
            bail!("anthropic {}: {}", status, resp.text().await?);
        }
        let mut parser = StreamParser::default();
        let mut bytes = resp.bytes_stream();
        while let Some(chunk) = bytes.next().await {
            parser.feed(&chunk?, &mut on_line)?;
        }
        parser.finish(model)
    }

    /// One call. `messages` is the running conversation (user/assistant/tool_result turns).
    pub async fn call(&self, model: &str, messages: &[Value]) -> Result<Reply> {
        let body = json!({
            "model": model,
            "max_tokens": 4096,
            "system": [{"type": "text", "text": prompt(), "cache_control": {"type": "ephemeral"}}],
            "tools": [Self::tool()],
            "messages": messages,
        });
        let resp = self
            .http
            .post(format!("{}/v1/messages", self.base))
            .header(&self.auth.0, &self.auth.1)
            .header("anthropic-version", "2023-06-01")
            .header("content-type", "application/json")
            .json(&body)
            .send()
            .await
            .context("anthropic request")?;
        let status = resp.status();
        let v: Value = resp.json().await.context("anthropic response")?;
        if !status.is_success() {
            bail!(
                "anthropic {}: {}",
                status,
                v["error"]["message"].as_str().unwrap_or("error")
            );
        }
        let content = v["content"].clone();
        let mut text = String::new();
        let mut program = None;
        for b in content.as_array().into_iter().flatten() {
            match b["type"].as_str() {
                Some("text") => {
                    if !text.is_empty() {
                        text.push(' ');
                    }
                    text.push_str(b["text"].as_str().unwrap_or_default());
                }
                Some("tool_use") if b["name"] == "run_program" && program.is_none() => {
                    program = Some((
                        b["id"].as_str().unwrap_or_default().to_string(),
                        b["input"]["program"]
                            .as_str()
                            .unwrap_or_default()
                            .to_string(),
                    ));
                }
                _ => {}
            }
        }
        let usage: Usage = serde_json::from_value(v["usage"].clone()).unwrap_or_default();
        Ok(Reply {
            content,
            text,
            program,
            usage,
            model: model.to_string(),
        })
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum StreamEvent {
    Line(String),
    Language(String),
    Text(String),
}

#[derive(Default)]
struct ProgramLines {
    json: String,
    emitted: usize,
    finished: bool,
    language_emitted: bool,
}
impl ProgramLines {
    fn push(&mut self, fragment: &str, emit: &mut impl FnMut(StreamEvent)) {
        self.json.push_str(fragment);
        // Walk JSON string tokens rather than searching for an escaped key in values.
        let bytes = self.json.as_bytes();
        let mut i = 0;
        while i < bytes.len() {
            if bytes[i] != b'"' {
                i += 1;
                continue;
            }
            let start = i;
            i += 1;
            while i < bytes.len() {
                if bytes[i] == b'\\' {
                    i += 2;
                } else if bytes[i] == b'"' {
                    break;
                } else {
                    i += 1;
                }
            }
            if i >= bytes.len() {
                return;
            }
            let key = serde_json::from_str::<String>(&self.json[start..=i]).ok();
            i += 1;
            if key.as_deref() == Some("language") && !self.language_emitted {
                // Decode just this field even while the remaining JSON is incomplete.
                let rest = self.json[i..].trim_start();
                if let Some(rest) = rest.strip_prefix(':') {
                    let mut values =
                        serde_json::Deserializer::from_str(rest.trim_start()).into_iter::<String>();
                    if let Some(Ok(language)) = values.next() {
                        emit(StreamEvent::Language(language));
                        self.language_emitted = true;
                    }
                }
            }
            if key.as_deref() != Some("program") {
                continue;
            }
            while i < bytes.len() && bytes[i].is_ascii_whitespace() {
                i += 1;
            }
            if bytes.get(i) != Some(&b':') {
                continue;
            }
            i += 1;
            while i < bytes.len() && bytes[i].is_ascii_whitespace() {
                i += 1;
            }
            if bytes.get(i) != Some(&b'"') {
                return;
            }
            let start = i;
            i += 1;
            let mut end = i;
            let mut closed = false;
            while i < bytes.len() {
                if bytes[i] == b'"' {
                    closed = true;
                    break;
                }
                if bytes[i] == b'\\' {
                    if i + 1 >= bytes.len() {
                        break;
                    }
                    let width = if bytes[i + 1] == b'u' { 6 } else { 2 };
                    if i + width > bytes.len() {
                        break;
                    }
                    i += width;
                } else {
                    i += 1;
                }
                end = i;
            }
            let encoded = format!("{}\"", &self.json[start..end]);
            if let Ok(decoded) = serde_json::from_str::<String>(&encoded) {
                let tail = &decoded[self.emitted..];
                let mut consumed = 0;
                for line in tail.split_inclusive('\n') {
                    if line.ends_with('\n') {
                        emit(StreamEvent::Line(
                            line.trim_end_matches('\n').trim_end_matches('\r').into(),
                        ));
                        consumed += line.len();
                    }
                }
                self.emitted += consumed;
                if closed && !self.finished {
                    if self.emitted < decoded.len() {
                        emit(StreamEvent::Line(decoded[self.emitted..].into()));
                        self.emitted = decoded.len();
                    }
                    self.finished = true;
                }
            }
            return;
        }
    }
}

#[derive(Default)]
struct StreamParser {
    pending: Vec<u8>,
    data: Vec<String>,
    event_name: String,
    content: Vec<Value>,
    inputs: std::collections::HashMap<usize, ProgramLines>,
    usage: Value,
    program_index: Option<usize>,
    stopped: bool,
}
impl StreamParser {
    fn feed(&mut self, bytes: &[u8], emit: &mut impl FnMut(StreamEvent)) -> Result<()> {
        self.pending.extend_from_slice(bytes);
        while let Some(end) = self.pending.iter().position(|b| *b == b'\n') {
            let raw: Vec<_> = self.pending.drain(..=end).collect();
            let line = std::str::from_utf8(&raw)?.trim_end_matches(['\r', '\n']);
            if line.is_empty() {
                if !self.data.is_empty() {
                    let mut v: Value = serde_json::from_str(&self.data.join("\n"))?;
                    self.data.clear();
                    if v.get("type").is_none() {
                        v["type"] = json!(self.event_name);
                    }
                    self.event(v, emit)?;
                }
                self.event_name.clear();
            } else if let Some(event) = line.strip_prefix("event:") {
                self.event_name = event.trim().into();
            } else if let Some(data) = line.strip_prefix("data:") {
                self.data
                    .push(data.strip_prefix(' ').unwrap_or(data).into());
            }
        }
        Ok(())
    }
    fn event(&mut self, v: Value, emit: &mut impl FnMut(StreamEvent)) -> Result<()> {
        let index = v["index"].as_u64().unwrap_or_default() as usize;
        match v["type"].as_str() {
            Some("error") => bail!("anthropic stream: {}", v["error"]),
            Some("message_start") => self.usage = v["message"]["usage"].clone(),
            Some("content_block_start") => {
                if index != self.content.len() {
                    bail!("out-of-order content block");
                }
                let block = v["content_block"].clone();
                if block["type"] == "text" {
                    if let Some(t) = block["text"].as_str().filter(|t| !t.is_empty()) {
                        emit(StreamEvent::Text(t.into()));
                    }
                } else if block["type"] == "tool_use" {
                    if block["name"] == "run_program" && self.program_index.is_none() {
                        self.program_index = Some(index);
                        if let Some(language) = block["input"]["language"].as_str() {
                            emit(StreamEvent::Language(language.into()));
                        }
                        if let Some(program) = block["input"]["program"].as_str() {
                            for line in program.lines() {
                                emit(StreamEvent::Line(line.into()));
                            }
                        }
                    }
                    self.inputs.insert(index, ProgramLines::default());
                }
                self.content.push(block);
            }
            Some("content_block_delta") => {
                let block = self
                    .content
                    .get_mut(index)
                    .context("missing content block")?;
                match v["delta"]["type"].as_str() {
                    Some("text_delta") => {
                        let text = v["delta"]["text"].as_str().unwrap_or_default();
                        let full = block["text"].as_str().unwrap_or_default().to_string() + text;
                        block["text"] = json!(full);
                        emit(StreamEvent::Text(text.into()));
                    }
                    Some("input_json_delta") => {
                        if let Some(input) = self.inputs.get_mut(&index) {
                            let fragment = v["delta"]["partial_json"].as_str().unwrap_or_default();
                            if self.program_index == Some(index) {
                                input.push(fragment, emit);
                            } else {
                                input.json.push_str(fragment);
                            }
                        }
                    }
                    _ => {}
                }
            }
            Some("content_block_stop") => {
                if let Some(input) = self.inputs.get(&index).filter(|i| !i.json.is_empty()) {
                    self.content[index]["input"] = serde_json::from_str(&input.json)?;
                    if self.program_index == Some(index) && !input.language_emitted {
                        if let Some(language) = self.content[index]["input"]["language"].as_str() {
                            emit(StreamEvent::Language(language.into()));
                        }
                    }
                }
            }
            Some("message_delta") => {
                if let Some(usage) = v["usage"].as_object() {
                    for (k, value) in usage {
                        self.usage[k] = value.clone();
                    }
                }
            }
            Some("message_stop") => self.stopped = true,
            _ => {}
        }
        Ok(())
    }
    fn finish(self, model: &str) -> Result<Reply> {
        if !self.stopped {
            bail!("anthropic stream ended before message_stop");
        }
        let text = self
            .content
            .iter()
            .filter(|b| b["type"] == "text")
            .filter_map(|b| b["text"].as_str())
            .collect::<Vec<_>>()
            .join(" ");
        let program = self
            .content
            .iter()
            .find(|b| b["type"] == "tool_use" && b["name"] == "run_program")
            .map(|b| {
                (
                    b["id"].as_str().unwrap_or_default().into(),
                    b["input"]["program"].as_str().unwrap_or_default().into(),
                )
            });
        Ok(Reply {
            content: json!(self.content),
            text,
            program,
            usage: serde_json::from_value(self.usage).unwrap_or_default(),
            model: model.into(),
        })
    }
}

#[cfg(test)]
mod stream_tests {
    use super::*;

    #[test]
    fn string_lines_split_three_ways_and_escapes() {
        let program = "fill textbox = \"say \\\"hi\\\"\"\nreturn café 😀\nnext";
        let encoded = json!({"program": program}).to_string();
        let mut lines = ProgramLines::default();
        let mut events = Vec::new();
        // Every byte boundary that is also a UTF-8 boundary, including partial escapes.
        for ch in encoded.chars() {
            lines.push(&ch.to_string(), &mut |e| events.push(e));
        }
        assert_eq!(
            events,
            program
                .lines()
                .map(|l| StreamEvent::Line(l.into()))
                .collect::<Vec<_>>()
        );
        let mut lines = ProgramLines::default();
        let mut events = Vec::new();
        for part in [
            r#"{"program":"navi"#,
            r#"gate https://"#,
            r#"x\nreturn \"ok\""}"#,
        ] {
            lines.push(part, &mut |e| events.push(e));
        }
        assert_eq!(
            events,
            [
                StreamEvent::Line("navigate https://x".into()),
                StreamEvent::Line("return \"ok\"".into())
            ]
        );
    }

    #[test]
    fn sse_reconstructs_reply_usage_and_lines() {
        let events = vec![
            json!({"type":"message_start","message":{"usage":{"input_tokens":12,"cache_read_input_tokens":4}}}),
            json!({"type":"content_block_start","index":0,"content_block":{"type":"text","text":""}}),
            json!({"type":"content_block_delta","index":0,"delta":{"type":"text_delta","text":"Thinking…"}}),
            json!({"type":"content_block_stop","index":0}),
            json!({"type":"content_block_start","index":1,"content_block":{"type":"tool_use","id":"tool_1","name":"run_program","input":{}}}),
            json!({"type":"content_block_delta","index":1,"delta":{"type":"input_json_delta","partial_json":"{\"program\":\"read x = main\\nret"}}),
            json!({"type":"content_block_delta","index":1,"delta":{"type":"input_json_delta","partial_json":"urn {x}\"}"}}),
            json!({"type":"content_block_stop","index":1}),
            json!({"type":"message_delta","usage":{"output_tokens":19}}),
            json!({"type":"message_stop"}),
        ];
        let wire = events
            .iter()
            .map(|v| {
                format!(
                    "event: {}\r\ndata: {v}\r\n\r\n",
                    v["type"].as_str().unwrap()
                )
            })
            .collect::<String>();
        let mut parser = StreamParser::default();
        let mut got = Vec::new();
        for chunk in wire.as_bytes().chunks(3) {
            parser.feed(chunk, &mut |e| got.push(e)).unwrap();
        }
        let reply = parser.finish("model").unwrap();
        assert_eq!(
            got,
            [
                StreamEvent::Text("Thinking…".into()),
                StreamEvent::Line("read x = main".into()),
                StreamEvent::Line("return {x}".into())
            ]
        );
        assert_eq!(reply.text, "Thinking…");
        assert_eq!(
            reply.program,
            Some(("tool_1".into(), "read x = main\nreturn {x}".into()))
        );
        assert_eq!(
            reply.content[1]["input"]["program"],
            "read x = main\nreturn {x}"
        );
        assert_eq!(reply.usage.input_tokens, 12);
        assert_eq!(reply.usage.cache_read_input_tokens, 4);
        assert_eq!(reply.usage.output_tokens, 19);
    }

    #[test]
    fn event_name_and_unicode_escape_boundaries() {
        let mut parser = StreamParser::default();
        parser
            .feed(b": ping\nevent: message_stop\ndata: {}\n\n", &mut |_| {})
            .unwrap();
        assert!(parser.finish("m").is_ok());
        let mut lines = ProgramLines::default();
        let mut got = Vec::new();
        for fragment in [
            r#"{"program":"return \uD83D"#,
            r#"\uDE00\nnext\u0"#,
            r#"041"}"#,
        ] {
            lines.push(fragment, &mut |e| got.push(e));
        }
        assert_eq!(
            got,
            [
                StreamEvent::Line("return 😀".into()),
                StreamEvent::Line("nextA".into())
            ]
        );
    }

    #[test]
    fn rejects_truncated_and_error_streams() {
        assert!(StreamParser::default().finish("m").is_err());
        assert!(StreamParser::default()
            .feed(
                b"event: error\ndata: {\"type\":\"error\",\"error\":{\"message\":\"bad\"}}\n\n",
                &mut |_| {}
            )
            .is_err());
    }
}

#[cfg(test)]
mod reconstruction_tests {
    use super::*;

    #[test]
    fn emits_before_tool_end_and_reconstructs_other_tool_inputs() {
        let mut parser = StreamParser::default();
        let mut got = Vec::new();
        parser.event(json!({"type":"content_block_start","index":0,"content_block":{"type":"tool_use","id":"a","name":"run_program","input":{}}}), &mut |e| got.push(e)).unwrap();
        parser.event(json!({"type":"content_block_delta","index":0,"delta":{"type":"input_json_delta","partial_json":"{\"program\":\"navigate a\\nret"}}), &mut |e| got.push(e)).unwrap();
        assert_eq!(got, [StreamEvent::Line("navigate a".into())]);
        parser.event(json!({"type":"content_block_delta","index":0,"delta":{"type":"input_json_delta","partial_json":"urn done\"}"}}), &mut |e| got.push(e)).unwrap();
        parser
            .event(json!({"type":"content_block_stop","index":0}), &mut |e| {
                got.push(e)
            })
            .unwrap();
        parser.event(json!({"type":"content_block_start","index":1,"content_block":{"type":"tool_use","id":"b","name":"run_program","input":{}}}), &mut |e| got.push(e)).unwrap();
        parser.event(json!({"type":"content_block_delta","index":1,"delta":{"type":"input_json_delta","partial_json":"{\"program\":\"return second\"}"}}), &mut |e| got.push(e)).unwrap();
        parser
            .event(json!({"type":"content_block_stop","index":1}), &mut |e| {
                got.push(e)
            })
            .unwrap();
        parser
            .event(json!({"type":"message_stop"}), &mut |e| got.push(e))
            .unwrap();
        let reply = parser.finish("m").unwrap();
        assert_eq!(got.len(), 2);
        assert_eq!(reply.content[1]["input"]["program"], "return second");
        assert_eq!(reply.program.unwrap().0, "a");
    }
}

#[cfg(test)]
mod language_tests {
    use super::*;
    #[test]
    fn language_precedes_lines_during_partial_tool_input() {
        let mut input = ProgramLines::default();
        let mut events = Vec::new();
        input.push(r#"{"language":"p"#, &mut |e| events.push(e));
        assert!(events.is_empty());
        input.push(r#"y","program":"x = 1\ndone(str(x))"}"#, &mut |e| {
            events.push(e)
        });
        assert_eq!(
            events,
            [
                StreamEvent::Language("py".into()),
                StreamEvent::Line("x = 1".into()),
                StreamEvent::Line("done(str(x))".into())
            ]
        );
    }
    #[test]
    fn trailing_language_field_survives_full_stream() {
        let mut parser = StreamParser::default();
        let mut events = Vec::new();
        parser.event(json!({"type":"content_block_start","index":0,"content_block":{"type":"tool_use","id":"a","name":"run_program","input":{}}}), &mut |e| events.push(e)).unwrap();
        parser.event(json!({"type":"content_block_delta","index":0,"delta":{"type":"input_json_delta","partial_json":"{\"program\":\"done('ok')\",\"language\":\"py\"}"}}), &mut |e| events.push(e)).unwrap();
        parser
            .event(json!({"type":"content_block_stop","index":0}), &mut |e| {
                events.push(e)
            })
            .unwrap();
        assert!(events.contains(&StreamEvent::Language("py".into())));
    }
}

#[cfg(test)]
mod check_tests {
    use super::*;
    #[test]
    fn check_tool_json_requires_one_typed_result() {
        let block = json!({"type":"tool_use", "name":"check", "input":{"satisfied":false,"missing":"Apply California filter"}});
        let parsed = parse_check(&json!([block.clone()])).unwrap();
        assert!(!parsed.satisfied);
        assert_eq!(parsed.missing, "Apply California filter");
        assert!(parse_check(&json!([block.clone(), block])).is_err());
        for input in [
            json!({"satisfied":"true","missing":""}),
            json!({"satisfied":true}),
            json!({"satisfied":true,"missing":"","extra":1}),
        ] {
            assert!(
                parse_check(&json!([{"type":"tool_use","name":"check","input":input}])).is_err()
            );
        }
        assert!(parse_check(&json!([])).is_err());
    }
}
