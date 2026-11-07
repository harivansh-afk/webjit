//! Lossless event ingestion. Bodies are fetched separately so CDP replies never block ingestion.
use serde_json::{json, Value};
use std::{
    collections::{HashMap, HashSet},
    time::Instant,
};

pub const BODY_LIMIT: u64 = 1024 * 1024;

pub struct Recording {
    enabled: bool,
    body_bytes: usize,
    start: Instant,
    pub rows: Vec<Value>,
    request_ids: Vec<(String, String)>,
    pub replay_requests: HashSet<(String, String)>,
    pending: HashMap<(String, String), usize>,
    marks: HashMap<String, Value>,
    next_action: u64,
    pub bodies_pending: usize,
    // Deliberately excluded from rows/jsonl/atlas. New browser requests replace these.
    live_headers: HashMap<(String, String, String), Value>,
}
impl Default for Recording {
    fn default() -> Self {
        Self {
            body_bytes: 0,
            enabled: std::env::var("WEBJIT_JIT").as_deref() != Ok("0"),
            start: Instant::now(),
            rows: vec![],
            request_ids: vec![],
            replay_requests: HashSet::new(),
            pending: HashMap::new(),
            marks: HashMap::new(),
            next_action: 0,
            bodies_pending: 0,
            live_headers: HashMap::new(),
        }
    }
}

pub fn session_header(name: &str) -> bool {
    let key = name.to_ascii_lowercase();
    if matches!(
        key.as_str(),
        "x-powered-by" | "x-generator" | "x-discourse-route" | "x-shopify-stage" | "x-gitlab-meta"
    ) {
        return false;
    }
    [
        "cookie",
        "authorization",
        "token",
        "secret",
        "api-key",
        "apikey",
        "csrf",
    ]
    .iter()
    .any(|s| key.contains(s))
        || key.starts_with("x-")
}
pub fn redact(headers: &Value) -> Value {
    use sha2::{Digest, Sha256};
    let mut headers = headers.as_object().cloned().unwrap_or_default();
    for (name, value) in &mut headers {
        let text = value
            .as_str()
            .map(str::to_owned)
            .unwrap_or_else(|| value.to_string());
        let already_redacted = text == "<redacted>"
            || text
                .strip_prefix("<redacted sha256:")
                .and_then(|s| s.strip_suffix('>'))
                .is_some_and(|s| s.len() == 64 && s.bytes().all(|b| b.is_ascii_hexdigit()));
        if session_header(name) && !already_redacted {
            *value = json!(format!(
                "<redacted sha256:{:x}>",
                Sha256::digest(text.as_bytes())
            ));
        }
    }
    Value::Object(headers)
}
/// Escape Unicode line separators as well as LF, including for Python splitlines readers.
pub fn jsonl(row: &Value) -> serde_json::Result<String> {
    Ok(serde_json::to_string(row)?
        .replace('\u{0085}', "\\u0085")
        .replace('\u{2028}', "\\u2028")
        .replace('\u{2029}', "\\u2029"))
}

pub fn json_mime(mime: &str) -> bool {
    let mime = mime
        .split(';')
        .next()
        .unwrap_or("")
        .trim()
        .to_ascii_lowercase();
    mime == "application/json" || mime == "text/json" || mime.ends_with("+json")
}
impl Recording {
    pub fn enabled(&self) -> bool {
        self.enabled
    }

    fn ms(&self) -> u64 {
        self.start.elapsed().as_millis() as u64
    }
    pub fn mark(&mut self, session: &str, kind: &str, target: &str) -> Value {
        if !self.enabled {
            return Value::Null;
        }
        self.next_action += 1;
        let mark = json!({"index": self.next_action, "kind": kind, "target": target, "mark_ms": self.ms()});
        self.marks.insert(session.into(), mark.clone());
        mark
    }
    pub fn action(&self, session: &str) -> Value {
        self.marks.get(session).cloned().unwrap_or(Value::Null)
    }
    fn response(&mut self, i: usize, response: &Value) {
        self.rows[i]["response"] = json!({"status": response["status"], "mime": response["mimeType"], "headers": redact(&response["headers"]), "body": null, "body_truncated": true, "size": response["encodedDataLength"].as_u64().unwrap_or(0)});
    }
    /// Returns the row to populate with getResponseBody after loadingFinished.
    pub fn event(&mut self, session: &str, method: &str, p: &Value) -> Option<usize> {
        if !self.enabled || (self.rows.len() >= 2048 && method == "Network.requestWillBeSent") {
            return None;
        }
        let id = p["requestId"].as_str().unwrap_or_default();
        let key = (session.to_string(), id.to_string());
        let now = self.ms();
        match method {
            "Network.requestWillBeSentExtraInfo" => {
                if let Some(i) = self.request_ids.iter().rposition(|id| id == &key) {
                    let row = &self.rows[i];
                    let origin = row["origin"].as_str().unwrap_or("").to_owned();
                    let url = row["request"]["url"].as_str().unwrap_or("").to_owned();
                    let method = row["request"]["method"]
                        .as_str()
                        .unwrap_or("GET")
                        .to_owned();
                    // Redirect hops reuse requestId and ExtraInfo may arrive late.
                    // JS credentials come from requestWillBeSent; never transplant a
                    // late hop's private headers onto another origin's endpoint.
                    let mut headers = self
                        .headers_for(session, &origin, &url, &method)
                        .as_object()
                        .cloned()
                        .unwrap_or_default();
                    for (name, value) in p["headers"]
                        .as_object()
                        .into_iter()
                        .flatten()
                        .filter(|(n, _)| !session_header(n))
                    {
                        headers.insert(name.clone(), value.clone());
                    }
                    let headers = Value::Object(headers);
                    self.remember_headers(session, &origin, &url, &method, &headers);
                    self.rows[i]["request"]["headers"] = redact(&headers);
                }
            }
            "Network.requestWillBeSent" => {
                if let Some(i) = self.pending.remove(&key) {
                    if p["redirectResponse"].is_object() {
                        self.response(i, &p["redirectResponse"]);
                    }
                    self.rows[i]["timing"]["finished_ms"] = json!(now);
                }
                let page_url = p["documentURL"].as_str().unwrap_or_default();
                let origin = reqwest::Url::parse(page_url)
                    .map(|u| u.origin().ascii_serialization())
                    .unwrap_or_default();
                let r = &p["request"];
                self.remember_headers(
                    session,
                    &origin,
                    r["url"].as_str().unwrap_or(""),
                    r["method"].as_str().unwrap_or("GET"),
                    &r["headers"],
                );
                let initiator = match p["initiator"]["type"].as_str() {
                    Some("script") => "script",
                    Some("parser") => "parser",
                    _ => "other",
                };
                let i = self.rows.len();
                self.request_ids.push(key.clone());
                self.rows.push(json!({"session": session, "origin": origin, "page_url": page_url, "seq": i + 1,
                    "action": self.action(session),
                    "request": {"url": r["url"], "method": r["method"], "headers": redact(&r["headers"]), "post_data": r["postData"], "resource_type": p["type"], "frame_id": p["frameId"], "initiator": initiator},
                    "response": {"status": 0, "mime": "", "headers": {}, "body": null, "body_truncated": true, "size": 0},
                    "timing": {"started_ms": now, "finished_ms": null}}));
                self.pending.insert(key, i);
            }
            "Network.responseReceived" => {
                if let Some(&i) = self.pending.get(&key) {
                    self.response(i, &p["response"]);
                }
            }
            "Network.loadingFinished" | "Network.loadingFailed" => {
                if let Some(i) = self.pending.remove(&key) {
                    self.rows[i]["timing"]["finished_ms"] = json!(now);
                    let size = p["encodedDataLength"].as_u64().unwrap_or(0);
                    self.rows[i]["response"]["size"] = json!(size);
                    let mime = self.rows[i]["response"]["mime"].as_str().unwrap_or("");
                    if method == "Network.loadingFinished"
                        && size < BODY_LIMIT
                        && (json_mime(mime)
                            || mime == "text/html"
                            || mime == "application/xhtml+xml")
                    {
                        self.bodies_pending += 1;
                        return Some(i);
                    }
                }
            }
            _ => {}
        }
        None
    }
    pub fn body(&mut self, i: usize, body: Option<String>) {
        self.bodies_pending -= 1;
        if let Some(body) = body {
            // Compressed transfer size is not the decoded body size.
            if body.len() < BODY_LIMIT as usize && self.body_bytes + body.len() <= 32 * 1024 * 1024
            {
                self.body_bytes += body.len();
                self.rows[i]["response"]["body"] = json!(body);
                self.rows[i]["response"]["body_truncated"] = json!(false);
            }
        }
    }
    pub fn remember_headers(
        &mut self,
        session: &str,
        page_origin: &str,
        raw: &str,
        method: &str,
        headers: &Value,
    ) {
        if let Ok(mut url) = reqwest::Url::parse(raw) {
            url.set_query(None);
            url.set_fragment(None);
            // Bound session memory just as the public recording is bounded.
            if self.live_headers.len() < 2048 {
                self.live_headers.insert(
                    (
                        session.into(),
                        page_origin.into(),
                        format!("{method} {url}"),
                    ),
                    headers.clone(),
                );
            }
        }
    }
    pub fn headers_for(&self, session: &str, page_origin: &str, raw: &str, method: &str) -> Value {
        let Ok(mut url) = reqwest::Url::parse(raw) else {
            return json!({});
        };
        url.set_query(None);
        url.set_fragment(None);
        self.live_headers
            .get(&(
                session.into(),
                page_origin.into(),
                format!("{method} {url}"),
            ))
            .cloned()
            .unwrap_or_else(|| json!({}))
    }
    /// Host replays cannot grant themselves new origins via a refused redirect.
    pub fn observed_origins(&self, session: &str) -> Vec<String> {
        let mut origins: Vec<_> = self
            .rows
            .iter()
            .zip(&self.request_ids)
            .filter(|(row, id)| row["session"] == session && !self.replay_requests.contains(*id))
            .filter_map(|(row, _)| row["request"]["url"].as_str())
            .filter_map(|raw| reqwest::Url::parse(raw).ok())
            .filter(|u| matches!(u.scheme(), "http" | "https"))
            .map(|u| u.origin().ascii_serialization())
            .collect();
        origins.sort();
        origins.dedup();
        origins
    }
    /// Record process-side reads without expanding the browser-observed origin policy.
    #[allow(clippy::too_many_arguments)]
    pub fn host_response(
        &mut self,
        session: &str,
        page: &str,
        url: &str,
        method: &str,
        body: &Value,
        status: u16,
        mime: &str,
        text: &str,
    ) {
        if !self.enabled
            || self.rows.len() >= 2048
            || self.body_bytes + text.len() > 32 * 1024 * 1024
        {
            return;
        }
        let id = (session.to_owned(), format!("host-{}", self.rows.len()));
        self.replay_requests.insert(id.clone());
        self.request_ids.push(id);
        self.body_bytes += text.len();
        let origin = reqwest::Url::parse(page)
            .map(|u| u.origin().ascii_serialization())
            .unwrap_or_default();
        self.rows.push(json!({"session":session,"origin":origin,"page_url":page,"action":self.action(session),
            "request":{"url":url,"method":method,"post_data":if body.is_null(){Value::Null}else{json!(body.as_str().map(str::to_owned).unwrap_or_else(||body.to_string()))},"headers":{},"resource_type":"Fetch","transport":"process"},
            "response":{"status":status,"mime":mime,"body":text,"body_truncated":false}}));
    }
    pub fn requests(&self, session: &str, filter: Option<&str>) -> Value {
        json!(self.rows.iter().filter(|r| r["session"] == session && filter.is_none_or(|f| r["request"]["url"].as_str().unwrap_or("").contains(f))).map(|r| {
            let response = &r["response"];
            let body = response["body"].as_str().map(|b| if json_mime(response["mime"].as_str().unwrap_or("")) { serde_json::from_str(b).unwrap_or_else(|_| json!(b)) } else { json!(b) }).unwrap_or(Value::Null);
            json!({"url":r["request"]["url"], "method":r["request"]["method"], "status":response["status"], "mime":response["mime"], "size":response["size"], "action":r["action"]["index"], "body":body})
        }).collect::<Vec<_>>())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn disabled_recording_never_captures_or_requests_bodies() {
        let mut recorder = Recording {
            enabled: false,
            ..Default::default()
        };
        assert!(recorder
            .mark("s", "navigate", "https://example.com")
            .is_null());
        for method in [
            "Network.requestWillBeSent",
            "Network.responseReceived",
            "Network.loadingFinished",
        ] {
            assert!(recorder
                .event(
                    "s",
                    method,
                    &json!({"requestId":"1", "request":{"url":"https://example.com"}})
                )
                .is_none());
        }
        assert!(recorder.rows.is_empty());
        assert_eq!(recorder.bodies_pending, 0);
    }

    #[test]
    fn unicode_separators_stay_on_one_jsonl_line() {
        let row = json!({"body":"a\u{0085}b\u{2028}c\u{2029}d\n"});
        let line = jsonl(&row).unwrap();
        assert!(!line.contains(['\u{0085}', '\u{2028}', '\u{2029}', '\n']));
        assert_eq!(serde_json::from_str::<Value>(&line).unwrap(), row);
    }

    #[test]
    fn format_redaction_redirects_and_limits() {
        let mut log = Recording::default();
        let request = json!({"requestId":"1", "documentURL":"https://example.com/page", "type":"XHR", "initiator":{"type":"script"}, "request":{"url":"https://example.com/api", "method":"GET", "headers":{"Cookie":"private", "AUTHORIZATION":"secret", "Accept":"application/json"}}});
        log.event("s", "Network.requestWillBeSent", &request);
        assert!(log.rows[0]["action"].is_null());
        log.mark("s", "click", "button \"Search\"");
        let mut redirected = request.clone();
        redirected["redirectResponse"] =
            json!({"status":302,"mimeType":"text/html","headers":{"Set-Cookie":"secret"}});
        log.event("s", "Network.requestWillBeSent", &redirected);
        // A redirect preserves its own response and creates a new sequence entry.
        assert_eq!(log.rows[0]["response"]["status"], 302);
        assert_eq!(log.rows[1]["action"]["index"], 1);
        log.event("s", "Network.responseReceived", &json!({"requestId":"1","response":{"status":200,"mimeType":"application/problem+json","headers":{"set-cookie":"secret"}}}));
        let i = log
            .event(
                "s",
                "Network.loadingFinished",
                &json!({"requestId":"1","encodedDataLength":42}),
            )
            .unwrap();
        log.body(i, Some("{\"ok\":true}".into()));
        assert_eq!(log.requests("s", Some("/api"))[1]["body"]["ok"], true);
        assert_eq!(log.requests("other", None), json!([]));
        let row = &log.rows[1];
        assert_eq!(row.as_object().unwrap().len(), 8);
        assert!(row["response"]["headers"]["set-cookie"]
            .as_str()
            .unwrap()
            .starts_with("<redacted sha256:"));
        assert!(row["request"]["headers"]["AUTHORIZATION"]
            .as_str()
            .unwrap()
            .starts_with("<redacted sha256:"));
        assert_eq!(row["response"]["body_truncated"], false);
        assert_eq!(row["origin"], "https://example.com");
        assert_eq!(row["timing"].as_object().unwrap().len(), 2);
        let line = serde_json::to_string(row).unwrap();
        assert!(!line.contains("secret"));
        assert_eq!(serde_json::from_str::<Value>(&line).unwrap(), *row);
        let mut next = request.clone();
        next["requestId"] = json!("2");
        log.event("s", "Network.requestWillBeSent", &next);
        log.event("s", "Network.responseReceived", &json!({"requestId":"2","response":{"status":200,"mimeType":"application/json","headers":{}}}));
        let i = log
            .event(
                "s",
                "Network.loadingFinished",
                &json!({"requestId":"2","encodedDataLength":42}),
            )
            .unwrap();
        log.body(i, Some("x".repeat(BODY_LIMIT as usize)));
        assert!(log.rows[i]["response"]["body"].is_null());
        assert_eq!(log.rows[i]["response"]["body_truncated"], true);
        assert_eq!(log.bodies_pending, 0);
    }
}
