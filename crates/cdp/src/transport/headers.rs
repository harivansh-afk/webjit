use super::*;
pub(super) fn insert(headers: &mut HeaderMap, name: &str, value: &str) -> Result<(), String> {
    headers.insert(
        HeaderName::from_bytes(name.as_bytes()).map_err(|e| e.to_string())?,
        HeaderValue::from_str(value).map_err(|e| e.to_string())?,
    );
    Ok(())
}
pub(super) fn merge_headers(dest: &mut HeaderMap, value: &Value) -> Result<(), String> {
    if let Some(headers) = value.as_object() {
        for (name, v) in headers {
            let key = name.to_ascii_lowercase();
            if key.starts_with(':') {
                continue;
            } // HTTP/2 pseudo headers belong to reqwest.
            if matches!(
                key.as_str(),
                "cookie"
                    | "host"
                    | "origin"
                    | "referer"
                    | "user-agent"
                    | "content-length"
                    | "connection"
                    | "accept-encoding"
            ) || key.starts_with("sec-")
                || key.starts_with("proxy-")
            {
                continue;
            }
            if let Some(text) = v.as_str().filter(|s| !s.starts_with("<redacted")) {
                insert(dest, &key, text)?;
            }
        }
    }
    Ok(())
}
pub(super) async fn refresh(
    session: &impl Session,
    base: &Url,
    headers: &mut HeaderMap,
) -> Result<bool, String> {
    let storage = evaluate(session, format!("location.origin === {} ? [Object.fromEntries(Object.entries(localStorage)),Object.fromEntries(Object.entries(sessionStorage))] : null", json!(base.origin().ascii_serialization()))).await?;
    fn leaves(value: &Value, key: &str, out: &mut Vec<(String, String)>) {
        match value {
            Value::Object(o) => {
                for (k, v) in o {
                    leaves(v, k, out)
                }
            }
            Value::Array(a) => {
                for v in a {
                    leaves(v, key, out)
                }
            }
            Value::String(s) => {
                out.push((key.to_ascii_lowercase(), s.clone()));
                if let Ok(v) = serde_json::from_str::<Value>(s) {
                    if v.is_object() {
                        leaves(&v, key, out)
                    }
                }
            }
            _ => {}
        }
    }
    let mut values = vec![];
    leaves(&storage, "", &mut values);
    let mut changed = false;
    for (name, value) in headers
        .iter_mut()
        .filter(|(n, _)| session_header(n.as_str()))
    {
        let key = name.as_str();
        let matches: Vec<_> = values
            .iter()
            .filter(|(k, _)| {
                k == key
                    || k.replace('_', "-") == key.trim_start_matches("x-")
                    || (key == "authorization"
                        && matches!(
                            k.as_str(),
                            "token"
                                | "access_token"
                                | "accesstoken"
                                | "access-token"
                                | "bearer"
                                | "auth_token"
                        ))
                    || (key.contains("csrf") && k.contains("csrf"))
                    || (key.contains("api-key")
                        && matches!(k.as_str(), "apikey" | "api_key" | "api-key"))
            })
            .map(|(_, v)| v)
            .collect();
        // Ambiguous storage fails closed; let the page perform its own auth logic.
        if matches.len() == 1 {
            let fresh = if key == "authorization" && !matches[0].starts_with("Bearer ") {
                format!("Bearer {}", matches[0])
            } else {
                matches[0].clone()
            };
            if value.to_str().ok() != Some(&fresh) {
                *value = HeaderValue::from_str(&fresh).map_err(|e| e.to_string())?;
                changed = true;
            }
        }
    }
    Ok(changed)
}

/// Strict origin policy: never export page query data, fragments or userinfo.
/// A recorded referrer may narrow the current page's referrer, never change its origin.
pub(super) struct RequestPolicy {
    pub send_origin: bool,
    referrer: Option<Url>,
}
impl RequestPolicy {
    pub fn from_options(base: &Url, options: &Value) -> Result<Self, String> {
        let referrer = match options.get("referrer") {
            None | Some(Value::Null) => Some(base.clone()),
            Some(Value::String(s)) if s.is_empty() => None,
            Some(Value::String(s)) => {
                let url = base.join(s).map_err(|e| {
                    format!(
                        "invalid fetch referrer: {e}; use a same-origin URL or an empty referrer"
                    )
                })?;
                if url.origin() != base.origin() {
                    return Err("fetch referrer has a foreign origin; use the current page or an empty referrer".into());
                }
                Some(url)
            }
            _ => {
                return Err(
                    "fetch referrer must be a URL string; use an empty string to omit it".into(),
                )
            }
        };
        let send_origin = match options.get("send_origin") {
            None | Some(Value::Null) => true,
            Some(Value::Bool(b)) => *b,
            _ => return Err("fetch send_origin must be a boolean; pass true or false".into()),
        };
        let referrer = referrer.map(|mut u| {
            let _ = u.set_username("");
            let _ = u.set_password(None);
            u.set_query(None);
            u.set_fragment(None);
            u
        });
        Ok(Self {
            send_origin,
            referrer,
        })
    }
    pub fn referrer_for(&self, target: &Url) -> Option<String> {
        let source = self.referrer.as_ref()?;
        if !matches!(source.scheme(), "http" | "https")
            || source.scheme() == "https" && target.scheme() == "http"
        {
            None
        } else if source.origin() == target.origin() {
            Some(source.to_string())
        } else {
            Some(format!("{}/", source.origin().ascii_serialization()))
        }
    }
}
