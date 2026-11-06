//! Process HTTP with browser session state. CDP is the cookie authority on every hop.
use async_trait::async_trait;
use reqwest::{
    header::{HeaderMap, HeaderName, HeaderValue},
    Client, Method, Url,
};
use serde_json::{json, Value};
use std::{
    collections::HashMap,
    time::{Duration, SystemTime, UNIX_EPOCH},
};
use webjit_cdp::{recording::session_header, Page};

pub const BODY_LIMIT: usize = 1024 * 1024;
pub const REDIRECT_LIMIT: usize = 10;
pub fn query_safe(graph: &Value) -> bool {
    use sha2::{Digest, Sha256};
    crate::replay::gql_safe(graph)
        && graph["extensions"]["persistedQuery"]["sha256Hash"]
            .as_str()
            .is_none_or(|hash| {
                graph["query"]
                    .as_str()
                    .is_some_and(|q| format!("{:x}", Sha256::digest(q.as_bytes())) == hash)
            })
}
pub fn url_graphql(raw: &str) -> Value {
    let graph = crate::replay::url_graphql(raw);
    if !graph.is_null() {
        return graph;
    }
    let Ok(url) = Url::parse(raw) else {
        return Value::Null;
    };
    let pairs: HashMap<_, _> = url.query_pairs().collect();
    if !pairs.contains_key("extensions") {
        return Value::Null;
    }
    let mut graph = json!({});
    for name in ["query", "operationName", "variables", "extensions"] {
        if let Some(v) = pairs.get(name) {
            graph[name] = if matches!(name, "variables" | "extensions") {
                serde_json::from_str(v).unwrap_or(Value::Null)
            } else {
                json!(v)
            };
        }
    }
    graph
}

/// The second implementation is the hermetic CDP fixture: HTTP itself is never mocked.
#[async_trait]
pub trait Session: Sync {
    async fn command(&self, method: &str, params: Value) -> Result<Value, String>;
    fn headers(&self, origin: &str, url: &str, method: &str) -> Value;
}
#[async_trait]
impl Session for Page {
    async fn command(&self, method: &str, params: Value) -> Result<Value, String> {
        self.conn
            .send(
                method,
                params,
                (method != "Browser.getVersion").then_some(self.session.as_str()),
            )
            .await
            .map_err(|e| format!("{method}: {e}; reconnect Chrome and retry"))
    }
    fn headers(&self, origin: &str, url: &str, method: &str) -> Value {
        self.conn
            .recording
            .lock()
            .unwrap()
            .headers_for(&self.session, origin, url, method)
    }
}
async fn evaluate(session: &impl Session, expression: String) -> Result<Value, String> {
    let result = session
        .command(
            "Runtime.evaluate",
            json!({"expression":expression,"returnByValue":true,"awaitPromise":true}),
        )
        .await?;
    if !result["exceptionDetails"].is_null() {
        return Err(format!(
            "page evaluation failed: {}; revisit the page",
            result["exceptionDetails"]
        ));
    }
    Ok(result["result"]["value"].clone())
}
fn permitted(url: &Url, origins: &[String]) -> bool {
    matches!(url.scheme(), "http" | "https")
        && url.username().is_empty()
        && url.password().is_none()
        && origins.contains(&url.origin().ascii_serialization())
}
/// Persisted hashes with no parsed operation are unproven, so require write permission.
/// A hash plus a query is checked against the actual operation, never its name.
pub fn is_write(url: &str, method: &str, body: &Value) -> bool {
    let body = body
        .as_str()
        .and_then(|s| serde_json::from_str::<Value>(s).ok())
        .unwrap_or_else(|| body.clone());
    let graph = if body.is_object()
        && (body.get("query").is_some()
            || body.get("extensions").is_some()
            || body.get("operationName").is_some())
    {
        body
    } else {
        url_graphql(url)
    };
    if !graph.is_null() {
        return !query_safe(&graph);
    }
    !matches!(method.to_ascii_uppercase().as_str(), "GET" | "HEAD")
}
/// A per-run guard. Record before sending: even a timed-out write may have committed.
pub fn guard_write(
    seen: &mut HashMap<String, String>,
    url: &str,
    method: &str,
    body: &Value,
    allow: bool,
    again: bool,
) -> Result<bool, String> {
    use sha2::{Digest, Sha256};
    let write = is_write(url, method, body);
    if !write {
        return Ok(false);
    }
    if !allow {
        return Err(
            "fetch requires allow_write=True for writes or unproven GraphQL operations".into(),
        );
    }
    let mut canonical = body
        .as_str()
        .and_then(|s| serde_json::from_str::<Value>(s).ok())
        .unwrap_or_else(|| body.clone());
    canonical.sort_all_objects();
    let mut normalized = Url::parse(url)
        .map_err(|e| format!("invalid write URL: {e}; use a complete HTTP(S) URL"))?;
    normalized.set_fragment(None);
    let key = format!(
        "_webjit_write_{:x}",
        Sha256::digest(
            format!("{} {normalized} {canonical}", method.to_ascii_uppercase()).as_bytes()
        )
    );
    if seen.insert(key, "attempted".into()).is_some() && !again {
        return Err("identical write already attempted in this program run; inspect the result, or pass again=True explicitly".into());
    }
    Ok(true)
}
fn insert(headers: &mut HeaderMap, name: &str, value: &str) -> Result<(), String> {
    headers.insert(
        HeaderName::from_bytes(name.as_bytes()).map_err(|e| e.to_string())?,
        HeaderValue::from_str(value).map_err(|e| e.to_string())?,
    );
    Ok(())
}
fn merge_headers(dest: &mut HeaderMap, value: &Value) -> Result<(), String> {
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
fn cookie_header(cookies: &Value, target: &Url) -> String {
    // Chrome already scopes this list. Defend against stale/overbroad protocol peers too.
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs_f64();
    let host = target.host_str().unwrap_or("");
    let mut selected: Vec<_> = cookies["cookies"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|c| {
            let domain = c["domain"].as_str().unwrap_or(host);
            let domain_ok = if let Some(d) = domain.strip_prefix('.') {
                host == d || host.ends_with(&format!(".{d}"))
            } else {
                host == domain
            };
            let path = c["path"].as_str().unwrap_or("/");
            let path_ok = target.path() == path
                || target
                    .path()
                    .strip_prefix(path)
                    .is_some_and(|rest| path.ends_with('/') || rest.starts_with('/'));
            domain_ok
                && path_ok
                && (c["secure"] != true || target.scheme() == "https")
                && c["expires"]
                    .as_f64()
                    .is_none_or(|expiry| expiry < 0.0 || expiry > now)
        })
        .collect();
    selected.sort_by_key(|c| std::cmp::Reverse(c["path"].as_str().unwrap_or("/").len()));
    selected
        .into_iter()
        .filter_map(|c| {
            let (n, v) = (c["name"].as_str()?, c["value"].as_str()?);
            (!n.contains(['\r', '\n', ';']) && !v.contains(['\r', '\n', ';']))
                .then(|| format!("{n}={v}"))
        })
        .collect::<Vec<_>>()
        .join("; ")
}
fn set_cookie(raw: &str, url: &Url) -> Result<Value, String> {
    let cookie =
        cookie::Cookie::parse(raw.to_owned()).map_err(|e| format!("invalid Set-Cookie: {e}"))?;
    let mut params = json!({"name":cookie.name(),"value":cookie.value(),"url":url.as_str(),"secure":cookie.secure().unwrap_or(false),"httpOnly":cookie.http_only().unwrap_or(false)});
    if let Some(domain) = cookie.domain() {
        let domain = domain.trim_start_matches('.');
        let host = url.host_str().unwrap_or("");
        if host != domain && !host.ends_with(&format!(".{domain}")) {
            return Err("Set-Cookie domain does not match response host".into());
        }
        params["domain"] = json!(format!(".{domain}"));
    }
    let default_path = url
        .path()
        .rsplit_once('/')
        .map(|(p, _)| if p.is_empty() { "/" } else { p })
        .unwrap_or("/");
    params["path"] = json!(cookie
        .path()
        .filter(|p| p.starts_with('/'))
        .unwrap_or(default_path));
    if let Some(site) = cookie.same_site() {
        params["sameSite"] = json!(site.to_string());
    }
    if let Some(age) = cookie.max_age() {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs_f64();
        params["expires"] = json!(if age.whole_seconds() <= 0 {
            1.0
        } else {
            now + age.whole_seconds() as f64
        });
    } else if let Some(expiry) = cookie.expires_datetime() {
        params["expires"] = json!(expiry.unix_timestamp() as f64);
    }
    Ok(params)
}
fn textual(mime: &str) -> bool {
    let mime = mime.to_ascii_lowercase();
    mime.starts_with("text/")
        || mime.contains("json")
        || mime.contains("xml")
        || mime.contains("javascript")
        || mime.is_empty()
}
fn decode(bytes: &[u8], mime: &str) -> (String, bool) {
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
async fn refresh(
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

/// All limits are enforced over decoded bytes; writes are sent once even on auth failure.
#[allow(clippy::too_many_arguments)]
pub async fn execute(
    session: &impl Session,
    url: &str,
    method: &str,
    mut body: Value,
    headers: Value,
    allow_write: bool,
    mut allowed: Vec<String>,
    options: Value,
) -> Result<Value, String> {
    let context = evaluate(
        session,
        "({url:location.href,language:navigator.language,languages:navigator.languages})".into(),
    )
    .await?;
    let base = Url::parse(
        context["url"]
            .as_str()
            .ok_or("Chrome did not return the page URL; revisit the page")?,
    )
    .map_err(|e| e.to_string())?;
    if options["page_origin"]
        .as_str()
        .is_some_and(|o| o != base.origin().ascii_serialization())
    {
        return Err(
            "SDK page moved from its recorded origin; look at the current page again".into(),
        );
    }
    let mut target = base.join(url).map_err(|e| e.to_string())?;
    target.set_fragment(None);
    allowed.push(base.origin().ascii_serialization());
    if options["mode"] == "same-origin" {
        allowed.retain(|o| o == &base.origin().ascii_serialization());
    }
    let write = is_write(target.as_str(), method, &body);
    if write && !allow_write {
        return Err(
            "fetch requires allow_write=True for writes or unproven GraphQL operations".into(),
        );
    }
    let mut method =
        Method::from_bytes(method.to_ascii_uppercase().as_bytes()).map_err(|e| e.to_string())?;
    let version = session.command("Browser.getVersion", json!({})).await?;
    let agent = version["userAgent"]
        .as_str()
        .ok_or("Chrome did not return a User-Agent; reconnect Chrome")?;
    let timeout = options["timeout_ms"]
        .as_u64()
        .unwrap_or(30_000)
        .clamp(1, 30_000);
    let builder = Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .timeout(Duration::from_millis(timeout))
        .retry(reqwest::retry::never());
    #[cfg(test)]
    let builder = if options["http2_prior_knowledge"] == true {
        builder.http2_prior_knowledge()
    } else {
        builder
    };
    let client = builder.build().map_err(|e| e.to_string())?;
    let mut supplied = HeaderMap::new();
    let live = session.headers(
        &base.origin().ascii_serialization(),
        target.as_str(),
        method.as_str(),
    );
    merge_headers(&mut supplied, &live)?;
    merge_headers(&mut supplied, &headers)?;
    // A fresh CLI process has no live recorder history. Atlas headers contain only
    // names and hashes; recover current values from the page rather than persisting them.
    if let Some(hints) = options["auth_headers"].as_object() {
        let mut candidate = supplied.clone();
        for name in hints
            .keys()
            .filter(|n| session_header(n) && !n.contains("cookie"))
        {
            if !candidate.contains_key(name) {
                insert(&mut candidate, name, "")?;
            }
        }
        if refresh(session, &base, &mut candidate)
            .await
            .unwrap_or(false)
        {
            supplied = candidate
                .into_iter()
                .filter_map(|(n, v)| Some((n?, v)))
                .filter(|(_, v)| !v.is_empty())
                .collect();
        }
    }
    if !supplied.contains_key("accept") {
        insert(&mut supplied, "accept", "*/*")?;
    }
    if !supplied.contains_key("accept-language") {
        insert(
            &mut supplied,
            "accept-language",
            context["language"].as_str().unwrap_or("en-US"),
        )?;
    }
    let replayed = supplied.keys().any(|n| session_header(n.as_str()))
        || options["auth_headers"]
            .as_object()
            .is_some_and(|h| !h.is_empty());
    let mut auth_attempted = false;
    let mut refreshed = false;
    let mut hops = 0;
    let mut retries = 0;
    let mut cookies_applied = 0;
    let mut cookie_errors = vec![];
    let mut credential_boundary = false;
    'request: loop {
        if !permitted(&target, &allowed) {
            return Err(format!("fetch refused URL or redirect {target}; allowed origins: {}; visit the target normally first",allowed.join(", ")));
        }
        let cookies = session
            .command("Network.getCookies", json!({"urls":[target.as_str()]}))
            .await?;
        let mut request = client
            .request(method.clone(), target.clone())
            .headers(supplied.clone())
            .header("user-agent", agent)
            .header("origin", base.origin().ascii_serialization())
            .header("referer", base.as_str())
            .header(
                "sec-fetch-site",
                if target.origin() == base.origin() {
                    "same-origin"
                } else {
                    "cross-site"
                },
            )
            .header("sec-fetch-mode", "cors")
            .header("sec-fetch-dest", "empty");
        // Crossing a host boundary never carries credentials, even if a domain cookie covers both.
        if !credential_boundary {
            let cookie = cookie_header(&cookies, &target);
            if !cookie.is_empty() {
                request = request.header("cookie", cookie);
            }
        }
        if !body.is_null() {
            request = if let Some(s) = body.as_str() {
                request.body(s.to_owned())
            } else {
                request.json(&body)
            };
        }
        let response = request.send().await;
        let mut response = match response {
            Ok(r) => r,
            Err(e)
                if method == Method::GET
                    && !write
                    && retries < 1
                    && (e.is_timeout() || e.is_connect() || e.is_request()) =>
            {
                retries += 1;
                continue;
            }
            Err(e) => {
                return Err(format!(
                "host fetch failed: {e}; check the connection and URL (writes are never retried)"
            ))
            }
        };
        let status = response.status().as_u16();
        for raw in response.headers().get_all("set-cookie") {
            match raw
                .to_str()
                .map_err(|e| e.to_string())
                .and_then(|s| set_cookie(s, &target))
            {
                Ok(params) => match session.command("Network.setCookie", params).await {
                    Ok(r) if r["success"] == true => cookies_applied += 1,
                    Ok(_) => cookie_errors.push("Chrome rejected Set-Cookie".to_owned()),
                    Err(e) => cookie_errors.push(e),
                },
                Err(e) => cookie_errors.push(e),
            }
        }
        if matches!(status, 301 | 302 | 303 | 307 | 308) && !write {
            if let Some(location) = response.headers().get("location") {
                if hops == REDIRECT_LIMIT {
                    return Err("fetch exceeded 10 redirects; use the final allowed URL".into());
                }
                let next = target
                    .join(location.to_str().map_err(|e| e.to_string())?)
                    .map_err(|e| e.to_string())?;
                if !permitted(&next, &allowed) {
                    return Err(format!(
                        "fetch refused redirect to {next}; visit the target normally first"
                    ));
                }
                if next.origin() != target.origin() {
                    supplied = supplied
                        .iter()
                        .filter(|(name, _)| {
                            matches!(name.as_str(), "accept" | "accept-language" | "content-type")
                        })
                        .map(|(n, v)| (n.clone(), v.clone()))
                        .collect();
                }
                credential_boundary |= next.host_str() != target.host_str();
                if status == 303 && method != Method::HEAD
                    || matches!(status, 301 | 302) && method == Method::POST
                {
                    method = Method::GET;
                    body = Value::Null;
                    supplied.remove("content-type");
                }
                target = next;
                hops += 1;
                continue;
            }
        }
        if matches!(status, 502..=504) && method == Method::GET && !write && retries < 1 {
            retries += 1;
            continue;
        }
        if matches!(status, 401 | 403 | 419)
            && replayed
            && method == Method::GET
            && !write
            && !auth_attempted
            && !credential_boundary
        {
            auth_attempted = true;
            if refresh(session, &base, &mut supplied)
                .await
                .unwrap_or(false)
            {
                refreshed = true;
                continue;
            }
            if target.origin() == base.origin() {
                return in_page(
                    session,
                    &base,
                    &target,
                    &method,
                    &body,
                    &supplied,
                    cookies_applied,
                )
                .await;
            }
        }
        let mime = response
            .headers()
            .get("content-type")
            .and_then(|v| v.to_str().ok())
            .unwrap_or("")
            .to_owned();
        let protocol = format!("{:?}", response.version());
        let declared = response.content_length();
        let mut bytes = Vec::new();
        let mut truncated = false;
        loop {
            let chunk = match response.chunk().await {
                Ok(Some(chunk)) => chunk,
                Ok(None) => break,
                Err(_) if method == Method::GET && !write && retries < 1 => {
                    retries += 1;
                    continue 'request;
                }
                Err(e) => {
                    return Err(format!(
                    "response body failed after {} decoded bytes: {e:?}; request a smaller result",
                    bytes.len()
                ))
                }
            };
            let remaining = BODY_LIMIT - bytes.len();
            bytes.extend_from_slice(&chunk[..chunk.len().min(remaining)]);
            if chunk.len() > remaining {
                truncated = true;
                break;
            }
            if bytes.len() == BODY_LIMIT && declared.is_some_and(|n| n > BODY_LIMIT as u64) {
                truncated = true;
                break;
            }
        }
        let (data, encoding_errors) = if matches!(status, 204 | 304) || method == Method::HEAD {
            (Value::Null, false)
        } else if textual(&mime) {
            let (text, errors) = decode(&bytes, &mime);
            (
                if truncated {
                    json!(text)
                } else {
                    serde_json::from_str(&text).unwrap_or(json!(text))
                },
                errors,
            )
        } else {
            (
                json!({"binary":true,"size":if truncated{declared}else{Some(bytes.len() as u64)},"type":mime,"bytes_read":bytes.len()}),
                false,
            )
        };
        let mut result = json!({"status":status,"url":target.as_str(),"body":data,"content_type":mime,"transport":if refreshed{"process-storage-refresh"}else{"process"},"protocol":protocol,"truncated":truncated,"bytes_read":bytes.len(),"encoding_errors":encoding_errors,"redirects":hops,"retries":retries,"set_cookie_applied":cookies_applied,"set_cookie_errors":cookie_errors});
        if truncated {
            result["truncation"] = json!({"limit":BODY_LIMIT,"reason":"decoded response exceeds 1 MiB; request a smaller result"});
        }
        if write {
            result["changed"] = json!({"status":status,"response_summary":result["body"].to_string().chars().take(512).collect::<String>(),"set_cookie_applied":cookies_applied});
            result["requires_effect_contract"] = json!(true);
        }
        return Ok(result);
    }
}

async fn in_page(
    session: &impl Session,
    base: &Url,
    target: &Url,
    method: &Method,
    body: &Value,
    headers: &HeaderMap,
    cookies_applied: usize,
) -> Result<Value, String> {
    let headers: HashMap<_, _> = headers
        .iter()
        .filter(|(n, _)| !session_header(n.as_str()))
        .filter_map(|(n, v)| Some((n.as_str(), v.to_str().ok()?)))
        .collect();
    // redirect:error prevents page fetch from escaping the checked origin policy.
    let expression = format!(
        r#"(async()=>{{if(location.origin!=={})throw Error('page origin changed');const r=await fetch({},{{method:{},headers:{},body:{},credentials:'include',redirect:'error',signal:AbortSignal.timeout(30000)}});let chunks=[],size=0,truncated=false;if(r.body){{const rd=r.body.getReader();while(true){{const c=await rd.read();if(c.done)break;const n=Math.min(c.value.length,{}-size);chunks.push(c.value.slice(0,n));size+=n;if(n<c.value.length){{truncated=true;await rd.cancel();break}}}}}}let b=new Uint8Array(size),i=0;for(const c of chunks){{b.set(c,i);i+=c.length}}const type=r.headers.get('content-type')||'';let body=null;if(![204,304].includes(r.status)){{if(/^(text\/)|json|xml|javascript/.test(type)){{const m=/charset\s*=\s*["']?([^;"'\s]+)/i.exec(type);const text=new TextDecoder(m?m[1]:'utf-8').decode(b);body=text;try{{if(!truncated)body=JSON.parse(text)}}catch{{}}}}else body={{binary:true,size:truncated?null:size,type}}}}return{{status:r.status,url:r.url,body,content_type:type,transport:'page-fetch',truncated,bytes_read:size,set_cookie_applied:{},set_cookie_managed_by_browser:true,...(truncated?{{truncation:{{limit:{},reason:'decoded response exceeds 1 MiB'}}}}:{{}})}}}})()"#,
        json!(base.origin().ascii_serialization()),
        json!(target.as_str()),
        json!(method.as_str()),
        json!(headers),
        if matches!(*method, Method::GET | Method::HEAD) {
            Value::Null
        } else if body.is_string() {
            body.clone()
        } else {
            json!(body.to_string())
        },
        BODY_LIMIT,
        cookies_applied,
        BODY_LIMIT
    );
    evaluate(session, expression).await
}

/// CLI and live tests share this exact entry point, including recording and header refresh.
#[allow(clippy::too_many_arguments)]
pub async fn fetch(
    page: &Page,
    url: &str,
    method: &str,
    body: Value,
    headers: Value,
    allow_write: bool,
    allowed: Vec<String>,
    options: Value,
) -> Result<Value, String> {
    let result = execute(
        page,
        url,
        method,
        body.clone(),
        headers,
        allow_write,
        allowed,
        options,
    )
    .await?;
    let page_url = page
        .eval("location.href")
        .await
        .map_err(|e| e.to_string())?;
    if result["truncated"] != true && result["body"]["binary"] != true {
        let text = result["body"]
            .as_str()
            .map(str::to_owned)
            .unwrap_or_else(|| result["body"].to_string());
        page.conn.recording.lock().unwrap().host_response(
            &page.session,
            page_url.as_str().unwrap_or(""),
            result["url"].as_str().unwrap_or(url),
            method,
            &body,
            result["status"].as_u64().unwrap_or(0) as u16,
            result["content_type"].as_str().unwrap_or(""),
            &text,
        );
    }
    Ok(result)
}
#[cfg(test)]
#[path = "sdk_fetch_tests.rs"]
mod tests;
