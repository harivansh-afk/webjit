pub(super) fn textual(mime: &str) -> bool {
    let mime = mime.to_ascii_lowercase();
    mime.starts_with("text/")
        || mime.contains("json")
        || mime.contains("xml")
        || mime.contains("javascript")
        || mime.is_empty()
}
pub(super) fn decode(bytes: &[u8], mime: &str) -> (String, bool) {
    let label = mime
        .split(';')
        .skip(1)
        .filter_map(|p| p.trim().split_once('='))
        .find(|(k, _)| k.eq_ignore_ascii_case("charset"))
        .map(|(_, v)| v.trim_matches(['\'', '"']));
    let encoding = label
        .and_then(|l| encoding_rs::Encoding::for_label(l.as_bytes()))
        .unwrap_or(encoding_rs::UTF_8);
    let (text, _, errors) = encoding.decode(bytes);
    (
        text.into_owned(),
        errors || label.is_some_and(|l| encoding_rs::Encoding::for_label(l.as_bytes()).is_none()),
    )
}

use super::{Method, BODY_LIMIT};
use serde_json::{json, Value};
pub(super) struct Decoded {
    pub data: Value,
    pub text: String,
    pub json: Value,
    pub encoding_errors: bool,
    pub truncated: bool,
    pub bytes_read: usize,
}
/// Enforce the cap while streaming decoded bytes, before the next allocation.
/// Return the number already read so the engine can decide whether a read may retry.
pub(super) async fn read(
    response: &mut reqwest::Response,
    status: u16,
    method: &Method,
    mime: &str,
) -> Result<Decoded, (reqwest::Error, usize)> {
    let declared = response.content_length();
    let mut bytes = Vec::new();
    let mut truncated = false;
    while let Some(chunk) = response.chunk().await.map_err(|e| (e, bytes.len()))? {
        let remaining = BODY_LIMIT - bytes.len();
        bytes.extend_from_slice(&chunk[..chunk.len().min(remaining)]);
        if chunk.len() > remaining
            || bytes.len() == BODY_LIMIT && declared.is_some_and(|n| n > BODY_LIMIT as u64)
        {
            truncated = true;
            break;
        }
    }
    let (text, decode_errors) = decode(&bytes, mime);
    let parsed =
        if !truncated && textual(mime) && !matches!(status, 204 | 304) && *method != Method::HEAD {
            serde_json::from_str::<Value>(&text).ok()
        } else {
            None
        };
    let (data, encoding_errors) = if matches!(status, 204 | 304) || *method == Method::HEAD {
        (Value::Null, false)
    } else if textual(mime) {
        (
            if truncated {
                json!(text)
            } else {
                parsed.clone().unwrap_or(json!(text))
            },
            decode_errors,
        )
    } else {
        (
            json!({"binary":true,"size":if truncated{declared}else{Some(bytes.len() as u64)},"type":mime,"bytes_read":bytes.len()}),
            false,
        )
    };
    Ok(Decoded {
        data,
        text,
        json: parsed.unwrap_or(Value::Null),
        encoding_errors,
        truncated,
        bytes_read: bytes.len(),
    })
}
