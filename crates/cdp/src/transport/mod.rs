//! Canonical bounded process HTTP transport. Callers classify writes before dispatch.
use crate::{recording::session_header, Page};
use reqwest::{
    header::{HeaderMap, HeaderName, HeaderValue},
    Client, Method, Url,
};
use serde_json::{json, Value};
use std::{
    collections::HashMap,
    sync::OnceLock,
    time::{Duration, SystemTime, UNIX_EPOCH},
};
mod cookies;
mod headers;
mod response;
pub use cookies::{cookie_header, set_cookie};
use headers::{insert, merge_headers, refresh};
pub const BODY_LIMIT: usize = 1024 * 1024;
pub const REDIRECT_LIMIT: usize = 10;
/// The second implementation is the hermetic CDP fixture: HTTP itself is never mocked.
pub trait Session: Sync {
    fn command(
        &self,
        method: &str,
        params: Value,
    ) -> impl std::future::Future<Output = Result<Value, String>> + Send;
    fn headers(&self, origin: &str, url: &str, method: &str) -> Value;
}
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
pub fn permitted(url: &Url, origins: &[String]) -> bool {
    matches!(url.scheme(), "http" | "https")
        && url.username().is_empty()
        && url.password().is_none()
        && origins.contains(&url.origin().ascii_serialization())
}
/// All limits are enforced over decoded bytes; writes are sent once even on auth failure.
#[allow(clippy::too_many_arguments)]
pub async fn execute(
    session: &impl Session,
    url: &str,
    method: &str,
    body: Value,
    headers: Value,
    classify: impl Fn(&str, &str, &Value) -> Result<bool, String>,
    allowed: Vec<String>,
    options: Value,
) -> Result<Value, String> {
    let client = process_client(options["http2_prior_knowledge"] == true)?;
    execute_with_client(
        session, url, method, body, headers, classify, allowed, options, client,
    )
    .await
}

/// All limits are enforced over decoded bytes; writes are sent once even on auth failure.
#[allow(clippy::too_many_arguments)]
async fn execute_with_client(
    session: &impl Session,
    url: &str,
    method: &str,
    mut body: Value,
    headers: Value,
    classify: impl Fn(&str, &str, &Value) -> Result<bool, String>,
    mut allowed: Vec<String>,
    options: Value,
    client: &Client,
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
    let write = classify(target.as_str(), method, &body)?;
    let mut method =
        Method::from_bytes(method.to_ascii_uppercase().as_bytes()).map_err(|e| e.to_string())?;
    let unvisited = !permitted(&target, &allowed);
    let explicit_credentials = headers
        .as_object()
        .is_some_and(|h| h.keys().any(|n| session_header(&n.to_ascii_lowercase())))
        || options["auth_headers"]
            .as_object()
            .is_some_and(|h| !h.is_empty());
    let anonymous = (!unvisited && options["cookies"] == "none")
        || (unvisited
            && target.scheme() == "https"
            && target.username().is_empty()
            && target.password().is_none()
            && method == Method::GET
            && !write
            && body.is_null()
            && !explicit_credentials
            && options["mode"] != "same-origin");
    if unvisited && !anonymous {
        return Err(format!("fetch refused URL or redirect {target}; allowed origins: {}; visit the target normally first for non-GET or credential-bearing requests", allowed.join(", ")));
    }
    if anonymous {
        if method != Method::GET || write || !body.is_null() || explicit_credentials {
            return Err("fetch refused credentials or writes in anonymous mode; visit the target normally first".into());
        }
        // This request may follow redirects on its own origin, without granting
        // a browser-observed origin or permission for any credentialed request.
        allowed.push(target.origin().ascii_serialization());
    }
    let version = session.command("Browser.getVersion", json!({})).await?;
    let agent = version["userAgent"]
        .as_str()
        .ok_or("Chrome did not return a User-Agent; reconnect Chrome")?;
    let timeout = options["timeout_ms"]
        .as_u64()
        .unwrap_or(30_000)
        .clamp(1, 30_000);
    let policy = headers::RequestPolicy::from_options(&base, &options)?;
    let mut supplied = HeaderMap::new();
    let live = session.headers(
        &base.origin().ascii_serialization(),
        target.as_str(),
        method.as_str(),
    );
    if !anonymous {
        merge_headers(&mut supplied, &live)?;
    }
    merge_headers(&mut supplied, &headers)?;
    // A fresh CLI process has no live recorder history. Atlas headers contain only
    // names and hashes; recover current values from the page rather than persisting them.
    if let Some(hints) = options["auth_headers"].as_object().filter(|_| !anonymous) {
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
    if options["function_tier"] == "page" {
        if write {
            return Err(
                "writes cannot fall through to another tier; inspect the first result".into(),
            );
        }
        if !permitted(&target, &allowed) {
            return Err(
                "function page fetch refused unobserved origin; visit the site first".into(),
            );
        }
        return in_page(
            session, &base, &target, &method, &body, &supplied, 0, &policy,
        )
        .await;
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
        let cookies = if anonymous {
            json!({"cookies":[]})
        } else {
            session
                .command("Network.getCookies", json!({"urls":[target.as_str()]}))
                .await?
        };
        let mut request = client
            .request(method.clone(), target.clone())
            .timeout(Duration::from_millis(timeout))
            .headers(supplied.clone())
            .header("user-agent", agent)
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
        if policy.send_origin {
            request = request.header("origin", base.origin().ascii_serialization());
        }
        if let Some(referrer) = policy.referrer_for(&target) {
            request = request.header("referer", referrer);
        }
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
        for raw in response
            .headers()
            .get_all("set-cookie")
            .iter()
            .filter(|_| !anonymous)
        {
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
                if target.scheme() == "https" && next.scheme() == "http" {
                    return Err(
                        "fetch refused HTTPS to HTTP redirect downgrade; use the HTTPS target"
                            .into(),
                    );
                }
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
                credential_boundary |= next.origin() != target.origin();
                if status == 303 && method != Method::HEAD
                    || matches!(status, 301 | 302) && method == Method::POST
                {
                    method = Method::GET;
                    body = Value::Null;
                    supplied.remove("content-type");
                }
                // A read redirect is never permission to dispatch a new write,
                // even when the caller explicitly allowed the original request.
                if classify(next.as_str(), method.as_str(), &body)? {
                    return Err("fetch redirect would dispatch a write; inspect the redirect and request that write explicitly with an effect contract".into());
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
            && options["function_tier"].is_null()
            && !credential_boundary
            && !anonymous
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
                    &policy,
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
        let headers: HashMap<_, _> = response
            .headers()
            .iter()
            .map(|(k, v)| {
                (
                    k.as_str().to_owned(),
                    String::from_utf8_lossy(v.as_bytes()).into_owned(),
                )
            })
            .collect();
        let response::Decoded { data, text, json, encoding_errors, truncated, bytes_read } = match response::read(&mut response, status, &method, &mime).await {
            Ok(decoded) => decoded,
            Err(_) if method == Method::GET && !write && retries < 1 => {
                retries += 1;
                continue 'request;
            }
            Err((error, bytes_read)) => return Err(format!("response body failed after {bytes_read} decoded bytes: {error:?}; request a smaller result")),
        };
        let mut result = json!({"status":status,"url":target.as_str(),"body":data,"text":text,"json":json,"headers":headers,"content_type":mime,"transport":if refreshed{"process-storage-refresh"}else{"process"},"protocol":protocol,"truncated":truncated,"bytes_read":bytes_read,"encoding_errors":encoding_errors,"redirects":hops,"retries":retries,"set_cookie_applied":cookies_applied,"set_cookie_errors":cookie_errors,"cookies":if anonymous {"none"} else {"profile"}});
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

#[allow(clippy::too_many_arguments)]
async fn in_page(
    session: &impl Session,
    base: &Url,
    target: &Url,
    method: &Method,
    body: &Value,
    headers: &HeaderMap,
    cookies_applied: usize,
    policy: &headers::RequestPolicy,
) -> Result<Value, String> {
    let headers: HashMap<_, _> = headers
        .iter()
        .filter(|(n, _)| !session_header(n.as_str()))
        .filter_map(|(n, v)| Some((n.as_str(), v.to_str().ok()?)))
        .collect();
    // redirect:error prevents page fetch from escaping the checked origin policy.
    let expression = format!(
        r#"(async()=>{{if(location.origin!=={})throw Error('page origin changed');const r=await fetch({},{{method:{},headers:{},body:{},credentials:'include',redirect:'error',referrer:{},referrerPolicy:'strict-origin-when-cross-origin',signal:AbortSignal.timeout(30000)}});let chunks=[],size=0,truncated=false;if(r.body){{const rd=r.body.getReader();while(true){{const c=await rd.read();if(c.done)break;const n=Math.min(c.value.length,{}-size);chunks.push(c.value.slice(0,n));size+=n;if(n<c.value.length){{truncated=true;await rd.cancel();break}}}}}}let b=new Uint8Array(size),i=0;for(const c of chunks){{b.set(c,i);i+=c.length}}const type=r.headers.get('content-type')||'';const m=/charset\s*=\s*["']?([^;"'\s]+)/i.exec(type);const text=new TextDecoder(m?m[1]:'utf-8').decode(b);let body=null,parsed=null;if(![204,304].includes(r.status)){{if(/^(text\/)|json|xml|javascript/.test(type)){{body=text;try{{if(!truncated)body=parsed=JSON.parse(text)}}catch{{}}}}else body={{binary:true,size:truncated?null:size,type}}}}return{{status:r.status,url:r.url,body,text,json:parsed,headers:Object.fromEntries(r.headers),content_type:type,transport:'page-fetch',truncated,bytes_read:size,set_cookie_applied:{},set_cookie_managed_by_browser:true,...(truncated?{{truncation:{{limit:{},reason:'decoded response exceeds 1 MiB'}}}}:{{}})}}}})()"#,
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
        json!(policy.referrer_for(target).unwrap_or_default()),
        BODY_LIMIT,
        cookies_applied,
        BODY_LIMIT
    );
    evaluate(session, expression).await
}

/// Record complete textual results without granting observed origins.
pub async fn record_response(
    page: &Page,
    url: &str,
    method: &str,
    body: &Value,
    result: &Value,
) -> Result<(), String> {
    let page_url = page
        .eval("location.href")
        .await
        .map_err(|e| e.to_string())?;
    if result["truncated"] != true && result["body"]["binary"] != true {
        let text = result["body"]
            .as_str()
            .map(str::to_owned)
            .unwrap_or_else(|| result["body"].to_string());
        let mut recording = page.conn.recording.lock().unwrap();
        let index = recording.rows.len();
        recording.host_response(
            &page.session,
            page_url.as_str().unwrap_or(""),
            result["url"].as_str().unwrap_or(url),
            method,
            body,
            result["status"].as_u64().unwrap_or(0) as u16,
            result["content_type"].as_str().unwrap_or(""),
            &text,
        );
        if recording.rows.len() > index {
            recording.rows[index]["request"]["cookies"] = result["cookies"].clone();
        }
    }
    Ok(())
}

// Discovery and process HTTP deliberately use different trust/proxy policies.
fn process_client(http2: bool) -> Result<&'static Client, String> {
    static HTTP: OnceLock<Result<Client, String>> = OnceLock::new();
    static H2: OnceLock<Result<Client, String>> = OnceLock::new();
    let slot = if http2 { &H2 } else { &HTTP };
    slot.get_or_init(|| {
        let builder = Client::builder()
            .redirect(reqwest::redirect::Policy::none())
            .retry(reqwest::retry::never());
        let builder = if http2 {
            builder.http2_prior_knowledge()
        } else {
            builder
        };
        builder.build().map_err(|e| {
            format!("cannot create process HTTP client: {e}; check TLS/proxy configuration")
        })
    })
    .as_ref()
    .map_err(Clone::clone)
}

#[cfg(test)]
mod tests;
