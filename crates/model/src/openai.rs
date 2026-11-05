//! Chat Completions transport and incremental tool-call reconstruction.
use std::collections::BTreeMap;

use anyhow::{bail, Context, Result};
use futures_util::StreamExt;
use serde_json::{json, Value};

use super::{prompt, Client, ProgramLines, Reply, StreamEvent, Usage};

impl Client {
    fn openai_body(&self, model: &str, messages: &[Value]) -> Value {
        let tool = Self::tool();
        let mut conversation = vec![json!({"role": "system", "content": prompt()})];
        conversation.extend_from_slice(messages);
        json!({
            "model": model, "stream": true, "stream_options": {"include_usage": true},
            "messages": conversation, "tool_choice": "auto",
            "tools": [{"type": "function", "function": {
                "name": tool["name"], "description": tool["description"],
                "parameters": tool["input_schema"]
            }}]
        })
    }

    pub(super) async fn openai_stream(
        &self,
        model: &str,
        messages: &[Value],
        mut emit: impl FnMut(StreamEvent),
    ) -> Result<Reply> {
        let response = self
            .http
            .post(format!("{}/chat/completions", self.base))
            .header(&self.auth.0, &self.auth.1)
            .json(&self.openai_body(model, messages))
            .send()
            .await
            .context("openai request")?;
        let status = response.status();
        if !status.is_success() {
            bail!("openai {}: {}", status, response.text().await?);
        }
        let mut parser = OpenAiStream::default();
        let mut bytes = response.bytes_stream();
        while let Some(chunk) = bytes.next().await {
            parser.feed(&chunk?, &mut emit)?;
        }
        parser.finish(model, &mut emit)
    }
}

fn usage(value: &Value) -> Usage {
    let cached = value["prompt_tokens_details"]["cached_tokens"]
        .as_u64()
        .unwrap_or_default();
    Usage {
        // Anthropic reports uncached input separately; the CLI adds the cache counters.
        input_tokens: value["prompt_tokens"]
            .as_u64()
            .unwrap_or_default()
            .saturating_sub(cached),
        output_tokens: value["completion_tokens"].as_u64().unwrap_or_default(),
        cache_read_input_tokens: cached,
        cache_creation_input_tokens: 0,
        ..Default::default()
    }
}

#[derive(Default)]
struct ToolCall {
    id: String,
    name: String,
    input: ProgramLines,
}

#[derive(Default)]
struct OpenAiStream {
    pending: Vec<u8>,
    data: Vec<String>,
    text: String,
    refusal: String,
    calls: BTreeMap<usize, ToolCall>,
    program_index: Option<usize>,
    usage: Usage,
    finish_reason: Option<String>,
    done: bool,
}

impl OpenAiStream {
    fn feed(&mut self, bytes: &[u8], emit: &mut impl FnMut(StreamEvent)) -> Result<()> {
        self.pending.extend_from_slice(bytes);
        while let Some(end) = self.pending.iter().position(|b| *b == b'\n') {
            let raw: Vec<_> = self.pending.drain(..=end).collect();
            let line = std::str::from_utf8(&raw)?.trim_end_matches(['\r', '\n']);
            if line.is_empty() {
                if self.data.is_empty() {
                    continue;
                }
                let data = self.data.join("\n");
                self.data.clear();
                if data == "[DONE]" {
                    self.done = true;
                } else {
                    self.event(
                        serde_json::from_str(&data).context("openai stream JSON")?,
                        emit,
                    )?;
                }
            } else if let Some(data) = line.strip_prefix("data:") {
                self.data
                    .push(data.strip_prefix(' ').unwrap_or(data).into());
            }
        }
        Ok(())
    }

    fn event(&mut self, value: Value, emit: &mut impl FnMut(StreamEvent)) -> Result<()> {
        if let Some(error) = value.get("error") {
            bail!("openai stream: {error}");
        }
        if value["usage"].is_object() {
            self.usage = usage(&value["usage"]);
        }
        for choice in value["choices"].as_array().into_iter().flatten() {
            // We request the default single completion. Never combine alternate choices.
            if choice["index"].as_u64().unwrap_or_default() != 0 {
                continue;
            }
            if let Some(reason) = choice["finish_reason"].as_str() {
                if !matches!(reason, "stop" | "tool_calls") {
                    bail!("openai stream stopped with {reason}");
                }
                self.finish_reason = Some(reason.into());
            }
            let delta = &choice["delta"];
            if let Some(text) = delta["content"].as_str() {
                self.text.push_str(text);
                emit(StreamEvent::Text(text.into()));
            }
            if let Some(refusal) = delta["refusal"].as_str() {
                self.refusal.push_str(refusal);
            }
            for fragment in delta["tool_calls"].as_array().into_iter().flatten() {
                let index = fragment["index"]
                    .as_u64()
                    .context("missing tool call index")? as usize;
                let call = self.calls.entry(index).or_default();
                if let Some(id) = fragment["id"].as_str() {
                    call.id.push_str(id);
                }
                if let Some(name) = fragment["function"]["name"].as_str() {
                    call.name.push_str(name);
                }
                let args = fragment["function"]["arguments"]
                    .as_str()
                    .unwrap_or_default();
                if call.name == "run_program" && self.program_index.is_none() {
                    self.program_index = Some(index);
                    // Some compatible servers send arguments before completing the name.
                    let buffered = std::mem::take(&mut call.input.json);
                    call.input.push(&buffered, emit);
                }
                if self.program_index == Some(index) {
                    call.input.push(args, emit);
                } else {
                    call.input.json.push_str(args);
                }
            }
        }
        Ok(())
    }

    fn finish(self, model: &str, emit: &mut impl FnMut(StreamEvent)) -> Result<Reply> {
        if !self.done || self.finish_reason.is_none() {
            bail!("openai stream ended before completion");
        }
        let mut content = json!({"role": "assistant", "content": if self.text.is_empty() { Value::Null } else { json!(self.text) }});
        if !self.refusal.is_empty() {
            content["refusal"] = json!(self.refusal);
        }
        let mut calls = Vec::new();
        let mut program = None;
        for (index, call) in self.calls {
            if call.id.is_empty() || call.name.is_empty() {
                bail!("incomplete openai tool call");
            }
            if self.program_index == Some(index) {
                let args: Value =
                    serde_json::from_str(&call.input.json).context("openai tool arguments")?;
                if !call.input.language_emitted {
                    if let Some(language) = args["language"].as_str() {
                        emit(StreamEvent::Language(language.into()));
                    }
                }
                program = Some((
                    call.id.clone(),
                    args["program"]
                        .as_str()
                        .context("missing program string")?
                        .into(),
                ));
            }
            calls.push(json!({"id": call.id, "type": "function", "function": {
                "name": call.name, "arguments": call.input.json
            }}));
        }
        if !calls.is_empty() {
            content["tool_calls"] = json!(calls);
        }
        Ok(Reply {
            content,
            text: self.text,
            program,
            usage: self.usage,
            model: model.into(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{assistant_reply, tool_result, user_text};

    fn chunk(delta: Value) -> Value {
        json!({"choices": [{"index": 0, "delta": delta, "finish_reason": null}]})
    }

    fn wire(events: &[Value]) -> String {
        let mut wire = String::from(": keepalive\r\n\r\n");
        for event in events {
            wire.push_str(&format!("data: {event}\r\n\r\n"));
        }
        wire.push_str("data: [DONE]\r\n\r\n");
        wire
    }

    #[test]
    fn arbitrary_byte_boundaries_stream_lines_and_round_trip_messages() {
        let program = "navigate https://example.com\nreturn café 😀 and literal \\n";
        let args = json!({"language": "dsl", "program": program}).to_string();
        let mut events = vec![
            chunk(json!({"role": "assistant", "content": "Thinking…"})),
            chunk(
                json!({"tool_calls": [{"index": 0, "id": "call_a", "type": "function",
                "function": {"name": "run_program", "arguments": ""}}]}),
            ),
        ];
        // Split JSON escapes (including the newline in the program) between deltas.
        for ch in args.chars() {
            events.push(chunk(
                json!({"tool_calls": [{"index": 0, "function": {"arguments": ch.to_string()}}]}),
            ));
        }
        let extra_args = r#"{"program":"return second"}"#;
        events.push(chunk(
            json!({"tool_calls": [{"index": 1, "id": "call_b", "type": "function",
            "function": {"name": "run_program", "arguments": extra_args}}]}),
        ));
        events.push(json!({"choices": [{"index": 0, "delta": {}, "finish_reason": "tool_calls"}]}));
        events.push(
            json!({"choices": [], "usage": {"prompt_tokens": 20, "completion_tokens": 9,
            "prompt_tokens_details": {"cached_tokens": 7}}}),
        );
        let wire = wire(&events);
        for width in [1, 2, 3, 7, wire.len()] {
            let mut parser = OpenAiStream::default();
            let mut got = Vec::new();
            for bytes in wire.as_bytes().chunks(width) {
                parser.feed(bytes, &mut |event| got.push(event)).unwrap();
            }
            let reply = parser.finish("test", &mut |event| got.push(event)).unwrap();
            assert_eq!(
                got,
                [
                    StreamEvent::Text("Thinking…".into()),
                    StreamEvent::Language("dsl".into()),
                    StreamEvent::Line("navigate https://example.com".into()),
                    StreamEvent::Line("return café 😀 and literal \\n".into())
                ]
            );
            assert_eq!(reply.program, Some(("call_a".into(), program.into())));
            assert_eq!(reply.text, "Thinking…");
            assert_eq!(reply.usage.input_tokens, 13);
            assert_eq!(reply.usage.cache_read_input_tokens, 7);
            assert_eq!(reply.usage.output_tokens, 9);
            let assistant = assistant_reply(&reply);
            assert_eq!(assistant["role"], "assistant");
            assert_eq!(assistant["content"], "Thinking…");
            assert_eq!(assistant["tool_calls"][0]["function"]["arguments"], args);
            assert_eq!(
                assistant["tool_calls"][1]["function"]["arguments"],
                extra_args
            );
            let mut messages = vec![user_text("goal"), assistant];
            messages.extend(tool_result(&reply.content, Some("call_a"), "explored"));
            assert_eq!(
                messages[2],
                json!({"role": "tool", "tool_call_id": "call_a", "content": "explored"})
            );
            assert_eq!(messages[3]["tool_call_id"], "call_b");
            assert!(messages[3]["content"]
                .as_str()
                .unwrap()
                .contains("NOT executed"));
            assert_eq!(
                tool_result(&reply.content, None, "invalid")[1]["content"],
                "invalid"
            );
        }
    }

    #[test]
    fn emits_before_completion_and_preserves_trailing_language() {
        let mut parser = OpenAiStream::default();
        let mut got = Vec::new();
        parser
            .event(
                chunk(json!({"tool_calls": [{"index": 0, "id": "a", "function": {
            "name": "run_program", "arguments": "{\"program\":\"read x = main\\nret"}}]})),
                &mut |e| got.push(e),
            )
            .unwrap();
        assert_eq!(got, [StreamEvent::Line("read x = main".into())]);
        parser
            .event(
                chunk(json!({"tool_calls": [{"index": 0, "function": {
            "arguments": "urn {x}\",\"language\":\"dsl\"}"}}]})),
                &mut |e| got.push(e),
            )
            .unwrap();
        parser.feed(b"data: {\"choices\":[{\"index\":0,\"delta\":{},\"finish_reason\":\"tool_calls\"}]}\n\ndata: [DONE]\n\n", &mut |e| got.push(e)).unwrap();
        let reply = parser.finish("test", &mut |e| got.push(e)).unwrap();
        assert_eq!(got.last(), Some(&StreamEvent::Language("dsl".into())));
        assert_eq!(reply.program.unwrap().1, "read x = main\nreturn {x}");
    }

    #[test]
    fn text_only_reply_and_missing_usage() {
        let mut parser = OpenAiStream::default();
        parser
            .feed(
                wire(&[
                    chunk(json!({"content": "hello"})),
                    json!({"choices": [{"index": 0, "delta": {}, "finish_reason": "stop"}]}),
                ])
                .as_bytes(),
                &mut |_| {},
            )
            .unwrap();
        let reply = parser.finish("test", &mut |_| {}).unwrap();
        assert!(reply.program.is_none());
        assert_eq!(reply.usage.input_tokens, 0);
        assert_eq!(
            assistant_reply(&reply),
            json!({"role": "assistant", "content": "hello"})
        );
        assert_eq!(
            tool_result(&reply.content, None, "use tool"),
            vec![user_text("use tool")]
        );
    }

    #[test]
    fn rejects_errors_truncation_and_malformed_arguments() {
        assert!(OpenAiStream::default().finish("test", &mut |_| {}).is_err());
        for event in [
            json!({"error": {"message": "capacity"}}),
            json!({"choices": [{"index": 0, "delta": {}, "finish_reason": "length"}]}),
            json!({"choices": [{"index": 0, "delta": {}, "finish_reason": "content_filter"}]}),
        ] {
            assert!(OpenAiStream::default().event(event, &mut |_| {}).is_err());
        }
        for args in ["{", "{}", r#"{"program":42}"#] {
            let mut parser = OpenAiStream::default();
            parser.feed(wire(&[chunk(json!({"tool_calls": [{"index": 0, "id": "a", "function": {
                "name": "run_program", "arguments": args}}]})),
                json!({"choices": [{"index": 0, "delta": {}, "finish_reason": "tool_calls"}]})]).as_bytes(), &mut |_| {}).unwrap();
            assert!(parser.finish("test", &mut |_| {}).is_err());
        }
        let mut parser = OpenAiStream::default();
        parser.feed(b"data: [DONE]\n\n", &mut |_| {}).unwrap();
        assert!(parser.finish("test", &mut |_| {}).is_err());
    }

    #[test]
    fn request_uses_shared_schema_prompt_and_native_history() {
        let client = Client::from_settings(
            |key| match key {
                "WEBJIT_PROVIDER" => Some("openai".into()),
                "OPENAI_API_KEY" => Some("test-key".into()),
                _ => None,
            },
            false,
        )
        .unwrap();
        let history = vec![
            user_text("goal"),
            json!({"role": "assistant", "content": null,
            "tool_calls": [{"id": "a", "type": "function", "function": {"name": "run_program", "arguments": "{}"}}]}),
            json!({"role": "tool", "tool_call_id": "a", "content": "result"}),
        ];
        let body = client.openai_body("custom", &history);
        assert_eq!(body["model"], "custom");
        assert_eq!(
            body["messages"][0],
            json!({"role": "system", "content": prompt()})
        );
        assert_eq!(&body["messages"].as_array().unwrap()[1..], history);
        assert_eq!(
            body["tools"][0]["function"]["parameters"],
            Client::tool()["input_schema"]
        );
        assert_eq!(body["tools"][0]["function"]["name"], "run_program");
        assert_eq!(body["tool_choice"], "auto");
        assert_eq!(body["stream"], true);
        assert_eq!(body["stream_options"]["include_usage"], true);
    }
}
