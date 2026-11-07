//! Every HTTP response in these tests comes from an owned loopback Rust server.
use super::*;
use std::sync::{
    atomic::{AtomicUsize, Ordering},
    Arc, Mutex,
};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use webjit_cdp::transport::{cookie_header, set_cookie};

struct Server {
    url: String,
    task: tokio::task::JoinHandle<()>,
}
impl Drop for Server {
    fn drop(&mut self) {
        self.task.abort();
    }
}
struct Reply {
    status: u16,
    headers: String,
    body: Vec<u8>,
    delay: u64,
    chunked: bool,
    body_delay: u64,
}
impl Reply {
    fn json(v: Value) -> Self {
        Self {
            status: 200,
            headers: "Content-Type: application/json\r\n".into(),
            body: v.to_string().into_bytes(),
            delay: 0,
            chunked: false,
            body_delay: 0,
        }
    }
}
async fn server(f: impl Fn(&str) -> Reply + Send + Sync + 'static) -> Server {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    let f = Arc::new(f);
    let task = tokio::spawn(async move {
        loop {
            let (mut socket, _) = listener.accept().await.unwrap();
            let f = f.clone();
            tokio::spawn(async move {
                let mut raw = vec![];
                let mut buf = [0; 8192];
                loop {
                    let n = socket.read(&mut buf).await.unwrap_or(0);
                    if n == 0 {
                        return;
                    }
                    raw.extend_from_slice(&buf[..n]);
                    if raw.windows(4).any(|x| x == b"\r\n\r\n") {
                        break;
                    }
                }
                let text = String::from_utf8_lossy(&raw);
                let reply = f(&text);
                if reply.delay > 0 {
                    tokio::time::sleep(Duration::from_millis(reply.delay)).await;
                }
                let transfer = if reply.chunked {
                    "Transfer-Encoding: chunked\r\n".into()
                } else {
                    format!("Content-Length: {}\r\n", reply.body.len())
                };
                let head = format!(
                    "HTTP/1.1 {} Test\r\n{}{}Connection: close\r\n\r\n",
                    reply.status, reply.headers, transfer
                );
                let _ = socket.write_all(head.as_bytes()).await;
                if reply.body_delay > 0 {
                    tokio::time::sleep(Duration::from_millis(reply.body_delay)).await;
                }
                if reply.chunked {
                    for chunk in reply.body.chunks(7) {
                        let _ = socket
                            .write_all(format!("{:x}\r\n", chunk.len()).as_bytes())
                            .await;
                        let _ = socket.write_all(chunk).await;
                        let _ = socket.write_all(b"\r\n").await;
                    }
                    let _ = socket.write_all(b"0\r\n\r\n").await;
                } else {
                    for chunk in reply.body.chunks(16 * 1024) {
                        if socket.write_all(chunk).await.is_err() {
                            return;
                        }
                        tokio::task::yield_now().await;
                    }
                }
                let _ = socket.shutdown().await;
            });
        }
    });
    Server { url, task }
}
struct Mock {
    url: String,
    cookies: Mutex<Value>,
    calls: Mutex<Vec<(String, Value)>>,
    live: Value,
    storage: Value,
    page_response: Value,
    cookie_reads: AtomicUsize,
}
impl Mock {
    fn new(url: &str) -> Self {
        Self {
            url: format!("{url}/page"),
            cookies: Mutex::new(json!([])),
            calls: Mutex::new(vec![]),
            live: json!({}),
            storage: json!([]),
            page_response: json!({"status":200,"body":{"via":"page"},"transport":"page-fetch"}),
            cookie_reads: AtomicUsize::new(0),
        }
    }
}
impl Session for Mock {
    async fn command(&self, method: &str, p: Value) -> Result<Value, String> {
        self.calls.lock().unwrap().push((method.into(), p.clone()));
        Ok(match method {
            "Browser.getVersion" => json!({"userAgent":"Chrome/Test"}),
            "Runtime.evaluate" => {
                let expr = p["expression"].as_str().unwrap();
                json!({"result":{"value":if expr.starts_with("(async()=>"){self.page_response.clone()}else if expr.contains("Object.fromEntries"){self.storage.clone()}else{json!({"url":self.url,"language":"fr-FR","languages":["fr-FR","en"]})}}})
            }
            "Network.getCookies" => {
                self.cookie_reads.fetch_add(1, Ordering::SeqCst);
                json!({"cookies":self.cookies.lock().unwrap().clone()})
            }
            "Network.setCookie" => {
                let mut cookies = self.cookies.lock().unwrap();
                let a = cookies.as_array_mut().unwrap();
                a.retain(|c| c["name"] != p["name"]);
                let mut c = p;
                c["domain"] = json!(Url::parse(&self.url).unwrap().host_str().unwrap());
                a.push(c);
                json!({"success":true})
            }
            _ => panic!("unexpected CDP command {method}"),
        })
    }
    fn headers(&self, _: &str, _: &str, _: &str) -> Value {
        self.live.clone()
    }
}
async fn get(s: &Server, m: &Mock, path: &str) -> Value {
    execute(
        m,
        &format!("{}{path}", s.url),
        "GET",
        Value::Null,
        Value::Null,
        false,
        vec![],
        json!({}),
    )
    .await
    .unwrap()
}
fn echo(raw: &str) -> Reply {
    Reply::json(json!({"request":raw.to_ascii_lowercase()}))
}

#[tokio::test]
async fn cookies_domain_and_subdomain() {
    let s = server(echo).await;
    let m = Mock::new(&s.url);
    *m.cookies.lock().unwrap() = json!([{"name":"domain","value":"yes","domain":".127.0.0.1"},{"name":"other","value":"no","domain":"evil.test"}]);
    assert!(get(&s, &m, "/").await["body"]["request"]
        .as_str()
        .unwrap()
        .contains("cookie: domain=yes\r\n"));
    let cookies = json!({"cookies":[{"name":"d","value":"1","domain":".example.test"},{"name":"host","value":"2","domain":"example.test"}]});
    assert_eq!(
        cookie_header(&cookies, &Url::parse("https://sub.example.test/").unwrap()),
        "d=1"
    );
    assert_eq!(
        cookie_header(&cookies, &Url::parse("https://badexample.test/").unwrap()),
        ""
    );
}
#[tokio::test]
async fn cookies_path_boundary() {
    let s = server(echo).await;
    let m = Mock::new(&s.url);
    *m.cookies.lock().unwrap() = json!([{"name":"a","value":"1","path":"/api"}]);
    assert!(!get(&s, &m, "/apix").await["body"]["request"]
        .as_str()
        .unwrap()
        .contains("cookie:"));
    assert!(get(&s, &m, "/api/items").await["body"]["request"]
        .as_str()
        .unwrap()
        .contains("a=1"));
}
#[tokio::test]
async fn cookies_secure() {
    let s = server(echo).await;
    let m = Mock::new(&s.url);
    *m.cookies.lock().unwrap() = json!([{"name":"s","value":"1","secure":true}]);
    assert!(!get(&s, &m, "/").await["body"]["request"]
        .as_str()
        .unwrap()
        .contains("cookie:"));
    assert_eq!(
        cookie_header(
            &json!({"cookies":[{"name":"s","value":"1","secure":true}]}),
            &Url::parse("https://example.test/").unwrap()
        ),
        "s=1"
    );
}
#[tokio::test]
async fn cookies_http_only_and_same_site_first_party() {
    let s = server(echo).await;
    let m = Mock::new(&s.url);
    *m.cookies.lock().unwrap() =
        json!([{"name":"private","value":"1","httpOnly":true,"sameSite":"Strict"}]);
    assert!(get(&s, &m, "/").await["body"]["request"]
        .as_str()
        .unwrap()
        .contains("private=1"));
}
#[tokio::test]
async fn cookies_expired() {
    let s = server(echo).await;
    let m = Mock::new(&s.url);
    *m.cookies.lock().unwrap() = json!([{"name":"old","value":"1","expires":1.0},{"name":"session","value":"2","expires":-1}]);
    let r = get(&s, &m, "/").await;
    let text = r["body"]["request"].as_str().unwrap();
    assert!(text.contains("session=2"));
    assert!(!text.contains("old=1"));
}
#[tokio::test]
async fn cookies_looked_up_for_exact_url_every_call() {
    let s = server(echo).await;
    let m = Mock::new(&s.url);
    get(&s, &m, "/a").await;
    *m.cookies.lock().unwrap() = json!([{"name":"fresh","value":"2"}]);
    assert!(get(&s, &m, "/b").await["body"]["request"]
        .as_str()
        .unwrap()
        .contains("fresh=2"));
    let calls = m.calls.lock().unwrap();
    let urls: Vec<_> = calls
        .iter()
        .filter(|(n, _)| n == "Network.getCookies")
        .map(|(_, p)| p["urls"][0].clone())
        .collect();
    assert_eq!(
        urls,
        json!([format!("{}/a", s.url), format!("{}/b", s.url)])
            .as_array()
            .unwrap()
            .clone()
    );
}
#[tokio::test]
async fn set_cookie_session_coherence() {
    let s = server(|r| {
        if r.starts_with("GET /seed ") {
            let mut r = Reply::json(json!({"ok":true}));
            r.headers
                .push_str("Set-Cookie: sid=fresh; Path=/; HttpOnly; SameSite=Lax\r\n");
            r
        } else {
            echo(r)
        }
    })
    .await;
    let m = Mock::new(&s.url);
    assert_eq!(get(&s, &m, "/seed").await["set_cookie_applied"], 1);
    assert!(get(&s, &m, "/next").await["body"]["request"]
        .as_str()
        .unwrap()
        .contains("sid=fresh"));
    let calls = m.calls.lock().unwrap();
    let p = &calls
        .iter()
        .find(|(n, _)| n == "Network.setCookie")
        .unwrap()
        .1;
    assert_eq!(p["httpOnly"], true);
    assert_eq!(p["sameSite"], "Lax");
}
#[tokio::test]
async fn set_cookie_expiry_max_age_domain_and_default_path() {
    let s = server(echo).await;
    let m = Mock::new(&s.url);
    get(&s, &m, "/").await;
    let u = Url::parse("https://sub.example.test/api/items").unwrap();
    let p = set_cookie(
        "sid=x; Domain=example.test; Max-Age=0; Secure; HttpOnly",
        &u,
    )
    .unwrap();
    assert_eq!(p["expires"], 1.0);
    assert_eq!(p["path"], "/api");
    assert_eq!(p["domain"], ".example.test");
    assert!(set_cookie("sid=x; Domain=evil.test", &u).is_err());
    let p = set_cookie("sid=x; Expires=Wed, 21 Oct 2015 07:28:00 GMT", &u).unwrap();
    assert_eq!(p["expires"], 1445412480.0);
}
#[tokio::test]
async fn redirects_same_origin_final_url() {
    let s = server(|r| {
        if r.starts_with("GET /start ") {
            let mut x = Reply::json(json!({}));
            x.status = 302;
            x.headers
                .push_str("Location: /end\r\nSet-Cookie: hop=yes; Path=/\r\n");
            x
        } else {
            echo(r)
        }
    })
    .await;
    let m = Mock::new(&s.url);
    let r = get(&s, &m, "/start").await;
    assert_eq!(r["url"], format!("{}/end", s.url));
    assert_eq!(r["redirects"], 1);
    assert!(r["body"]["request"].as_str().unwrap().contains("hop=yes"));
    assert_eq!(m.cookie_reads.load(Ordering::SeqCst), 2);
}
#[tokio::test]
async fn redirects_refuse_unobserved_origin_before_send() {
    let hits = Arc::new(AtomicUsize::new(0));
    let h = hits.clone();
    let b = server(move |r| {
        h.fetch_add(1, Ordering::SeqCst);
        echo(r)
    })
    .await;
    let url = b.url.clone();
    let a = server(move |_| {
        let mut r = Reply::json(json!({}));
        r.status = 302;
        r.headers.push_str(&format!("Location: {url}/\r\n"));
        r
    })
    .await;
    let m = Mock::new(&a.url);
    let r = execute(
        &m,
        &a.url,
        "GET",
        Value::Null,
        Value::Null,
        false,
        vec![],
        json!({}),
    )
    .await
    .unwrap_err();
    assert!(r.contains("refused redirect"));
    assert_eq!(hits.load(Ordering::SeqCst), 0);
}
#[tokio::test]
async fn redirects_observed_origin_strips_auth_and_cross_host_cookies() {
    let b = server(echo).await;
    let url = b.url.replace("127.0.0.1", "localhost");
    let dest = url.clone();
    let a = server(move |_| {
        let mut r = Reply::json(json!({}));
        r.status = 302;
        r.headers.push_str(&format!("Location: {dest}/\r\n"));
        r
    })
    .await;
    let mut m = Mock::new(&a.url);
    m.live = json!({"Authorization":"Bearer secret","X-API-Key":"private","X-Requested-With":"XMLHttpRequest"});
    *m.cookies.lock().unwrap() = json!([{"name":"sid","value":"private"}]);
    let r = execute(
        &m,
        &a.url,
        "GET",
        Value::Null,
        Value::Null,
        false,
        vec![url],
        json!({}),
    )
    .await
    .unwrap();
    let raw = r["body"]["request"].as_str().unwrap();
    assert!(!raw.contains("secret"));
    assert!(!raw.contains("private"));
    assert!(!raw.contains("x-requested-with:"));
}
#[tokio::test]
async fn redirects_hop_cap() {
    let s = server(|_| {
        let mut r = Reply::json(json!({}));
        r.status = 302;
        r.headers.push_str("Location: /loop\r\n");
        r
    })
    .await;
    let m = Mock::new(&s.url);
    assert!(execute(
        &m,
        &s.url,
        "GET",
        Value::Null,
        Value::Null,
        false,
        vec![],
        json!({})
    )
    .await
    .unwrap_err()
    .contains("10 redirects"));
}
#[tokio::test]
async fn replay_page_auth_csrf_requested_with_and_api_keys() {
    let s = server(echo).await;
    let mut m = Mock::new(&s.url);
    m.live = json!({"Authorization":"Bearer one","X-CSRF-Token":"csrf","X-Requested-With":"XMLHttpRequest","X-API-Key":"key"});
    let r = get(&s, &m, "/").await;
    let raw = r["body"]["request"].as_str().unwrap();
    for h in [
        "authorization: bearer one",
        "x-csrf-token: csrf",
        "x-requested-with: xmlhttprequest",
        "x-api-key: key",
    ] {
        assert!(raw.contains(h), "{raw}");
    }
}
#[tokio::test]
async fn auth_refreshes_bearer_from_storage() {
    let s = server(|r| {
        let mut x = echo(r);
        if !r.contains("Bearer new") {
            x.status = 401;
        }
        x
    })
    .await;
    let mut m = Mock::new(&s.url);
    m.live = json!({"Authorization":"Bearer old"});
    m.storage = json!([{"access_token":"new"},{}]);
    let r = get(&s, &m, "/").await;
    assert_eq!(r["status"], 200);
    assert_eq!(r["transport"], "process-storage-refresh");
}
#[tokio::test]
async fn auth_403_falls_back_to_same_origin_page_fetch() {
    let s = server(|r| {
        let mut x = echo(r);
        x.status = 403;
        x
    })
    .await;
    let mut m = Mock::new(&s.url);
    m.live = json!({"Authorization":"Bearer old"});
    assert_eq!(get(&s, &m, "/").await["transport"], "page-fetch");
    let calls = m.calls.lock().unwrap();
    let js = calls
        .iter()
        .find(|(n, p)| {
            n == "Runtime.evaluate" && p["expression"].as_str().unwrap().starts_with("(async()=>")
        })
        .unwrap()
        .1["expression"]
        .as_str()
        .unwrap();
    assert!(js.contains("redirect:'error'"));
    assert!(js.contains("credentials:'include'"));
}
#[tokio::test]
async fn auth_419_refreshes_csrf_from_session_storage() {
    let s = server(|r| {
        let mut x = echo(r);
        if !r.contains("x-csrf-token: new") {
            x.status = 419;
        }
        x
    })
    .await;
    let mut m = Mock::new(&s.url);
    m.live = json!({"X-CSRF-Token":"old"});
    m.storage = json!([{}, {"csrf_token":"new"}]);
    let r = get(&s, &m, "/").await;
    assert_eq!(r["status"], 200);
    assert_eq!(r["transport"], "process-storage-refresh");
}
#[tokio::test]
async fn gzip_decoded() {
    use std::io::Write;
    let mut e = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default());
    e.write_all(b"{\"compressed\":true}").unwrap();
    let body = e.finish().unwrap();
    let s = server(move |_| {
        let mut r = Reply::json(json!({}));
        r.body = body.clone();
        r.headers.push_str("Content-Encoding: gzip\r\n");
        r
    })
    .await;
    assert_eq!(
        get(&s, &Mock::new(&s.url), "/").await["body"]["compressed"],
        true
    );
}
#[tokio::test]
async fn deflate_decoded() {
    use std::io::Write;
    let mut e = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::default());
    e.write_all(b"{\"compressed\":true}").unwrap();
    let body = e.finish().unwrap();
    let s = server(move |_| {
        let mut r = Reply::json(json!({}));
        r.body = body.clone();
        r.headers.push_str("Content-Encoding: deflate\r\n");
        r
    })
    .await;
    assert_eq!(
        get(&s, &Mock::new(&s.url), "/").await["body"]["compressed"],
        true
    );
}
#[tokio::test]
async fn brotli_decoded() {
    use std::io::Write;
    let mut body = vec![];
    {
        let mut e = brotli::CompressorWriter::new(&mut body, 4096, 3, 20);
        e.write_all(b"{\"compressed\":true}").unwrap();
    }
    let s = server(move |_| {
        let mut r = Reply::json(json!({}));
        r.body = body.clone();
        r.headers.push_str("Content-Encoding: br\r\n");
        r
    })
    .await;
    assert_eq!(
        get(&s, &Mock::new(&s.url), "/").await["body"]["compressed"],
        true
    );
}
#[tokio::test]
async fn chunked_decoded() {
    let s = server(|_| {
        let mut r = Reply::json(json!({"chunks":true}));
        r.chunked = true;
        r
    })
    .await;
    assert_eq!(
        get(&s, &Mock::new(&s.url), "/").await["body"]["chunks"],
        true
    );
}
#[tokio::test]
async fn json_html_and_text() {
    let s = server(|r| {
        let mut x = Reply::json(json!({"ok":true}));
        if r.contains("/html ") {
            x.headers = "Content-Type: text/html\r\n".into();
            x.body = b"<main>hello</main>".to_vec();
        }
        if r.contains("/text ") {
            x.headers = "Content-Type: text/plain\r\n".into();
            x.body = b"hello".to_vec();
        }
        x
    })
    .await;
    let m = Mock::new(&s.url);
    assert_eq!(get(&s, &m, "/json").await["body"]["ok"], true);
    assert_eq!(get(&s, &m, "/html").await["body"], "<main>hello</main>");
    assert_eq!(get(&s, &m, "/text").await["body"], "hello");
}
#[tokio::test]
async fn binary_preserves_metadata_and_adds_decoded_text() {
    let s = server(|_| {
        let mut r = Reply::json(json!({}));
        r.headers = "Content-Type: image/png\r\n".into();
        r.body = vec![0, 1, 255];
        r
    })
    .await;
    let r = get(&s, &Mock::new(&s.url), "/").await;
    assert_eq!(
        r["body"],
        json!({"binary":true,"size":3,"type":"image/png","bytes_read":3})
    );
    assert_eq!(r["text"], "\0\u{1}\u{fffd}");
    assert!(r["json"].is_null());
}
#[tokio::test]
async fn response_cap_has_explicit_truncation() {
    let s = server(|_| {
        let mut r = Reply::json(json!({}));
        r.body = vec![b'x'; BODY_LIMIT + 12];
        r
    })
    .await;
    let r = get(&s, &Mock::new(&s.url), "/").await;
    assert_eq!(r["truncated"], true);
    assert_eq!(r["bytes_read"], BODY_LIMIT);
    assert_eq!(r["text"].as_str().unwrap().len(), BODY_LIMIT);
    assert!(r["json"].is_null());
    assert_eq!(r["truncation"]["limit"], BODY_LIMIT);
    assert!(crate::sdk::complete_response(&r)
        .unwrap_err()
        .contains("incomplete_sdk_response"));
}
#[tokio::test]
async fn compressed_response_cap_counts_decoded_bytes() {
    use std::io::Write;
    let mut e = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default());
    e.write_all(&vec![b'x'; BODY_LIMIT + 10]).unwrap();
    let b = e.finish().unwrap();
    let s = server(move |_| {
        let mut r = Reply::json(json!({}));
        r.body = b.clone();
        r.headers.push_str("Content-Encoding: gzip\r\n");
        r
    })
    .await;
    assert_eq!(get(&s, &Mock::new(&s.url), "/").await["truncated"], true);
}
#[tokio::test]
async fn charset_windows_1252() {
    let s = server(|_| {
        let mut r = Reply::json(json!({}));
        r.headers = "Content-Type: text/plain; charset=windows-1252\r\n".into();
        r.body = b"caf\xe9".to_vec();
        r
    })
    .await;
    let r = get(&s, &Mock::new(&s.url), "/").await;
    assert_eq!(r["body"], "caf\u{e9}");
    assert_eq!(r["text"], r["body"]);
    assert!(r["json"].is_null());
    assert_eq!(r["encoding_errors"], false);
}
#[tokio::test]
async fn invalid_utf8_has_explicit_marker() {
    let s = server(|_| {
        let mut r = Reply::json(json!({}));
        r.headers = "Content-Type: text/plain\r\n".into();
        r.body = vec![255];
        r
    })
    .await;
    assert_eq!(
        get(&s, &Mock::new(&s.url), "/").await["encoding_errors"],
        true
    );
}
#[tokio::test]
async fn no_content_204_and_not_modified_304() {
    let s = server(|r| {
        let mut x = Reply::json(json!({}));
        x.status = if r.contains("/204 ") { 204 } else { 304 };
        x.body.clear();
        x
    })
    .await;
    let m = Mock::new(&s.url);
    for path in ["/204", "/304"] {
        let response = get(&s, &m, path).await;
        assert!(response["body"].is_null());
        assert_eq!(response["text"], "");
        assert!(response["json"].is_null());
    }
}
#[tokio::test]
async fn non_2xx_preserves_diagnostic_body() {
    let s = server(|_| {
        let mut x = Reply::json(json!({"error":"diagnosis"}));
        x.status = 422;
        x
    })
    .await;
    let r = get(&s, &Mock::new(&s.url), "/").await;
    assert_eq!(r["status"], 422);
    assert_eq!(r["body"]["error"], "diagnosis");
}
#[tokio::test]
async fn timeout_retries_get_once() {
    let hits = Arc::new(AtomicUsize::new(0));
    let h = hits.clone();
    let s = server(move |_| {
        let n = h.fetch_add(1, Ordering::SeqCst);
        let mut r = Reply::json(json!({"ok":true}));
        if n == 0 {
            r.delay = 750;
        }
        r
    })
    .await;
    let r = execute(
        &Mock::new(&s.url),
        &s.url,
        "GET",
        Value::Null,
        Value::Null,
        false,
        vec![],
        json!({"timeout_ms":250}),
    )
    .await
    .unwrap();
    assert_eq!(r["retries"], 1);
    assert_eq!(hits.load(Ordering::SeqCst), 2);
}
#[tokio::test]
async fn writes_never_retry_timeout_or_auth() {
    let hits = Arc::new(AtomicUsize::new(0));
    let h = hits.clone();
    let s = server(move |r| {
        h.fetch_add(1, Ordering::SeqCst);
        let mut x = echo(r);
        x.status = 401;
        x.delay = 750;
        x
    })
    .await;
    let mut m = Mock::new(&s.url);
    m.live = json!({"Authorization":"Bearer old"});
    let r = execute(
        &m,
        &s.url,
        "POST",
        json!({"a":1}),
        Value::Null,
        true,
        vec![],
        json!({"timeout_ms":250}),
    )
    .await;
    assert!(r.is_err());
    assert_eq!(hits.load(Ordering::SeqCst), 1);
    assert!(!m.calls.lock().unwrap().iter().any(|(_, p)| p["expression"]
        .as_str()
        .is_some_and(|s| s.contains("localStorage"))));
}
#[tokio::test]
async fn headers_match_browser_and_page() {
    let s = server(echo).await;
    let mut m = Mock::new(&s.url);
    m.live = json!({"Accept":"application/json","Accept-Language":"de-DE,de;q=0.9",":authority":"wrong.test",":path":"/wrong"});
    let r = get(&s, &m, "/").await;
    let raw = r["body"]["request"].as_str().unwrap();
    for h in [
        "user-agent: chrome/test",
        "accept: application/json",
        "accept-language: de-de,de;q=0.9",
        "sec-fetch-site: same-origin",
        "sec-fetch-mode: cors",
        "sec-fetch-dest: empty",
    ] {
        assert!(raw.contains(h), "{raw}");
    }
    assert!(raw.contains(&format!("origin: {}\r\n", s.url)));
    assert!(raw.contains(&format!("referer: {}/page\r\n", s.url)));
}
#[tokio::test]
async fn graphql_parser_query_mutation_persisted_hash_and_typed_variables() {
    let s = server(echo).await;
    let m = Mock::new(&s.url);
    use sha2::{Digest, Sha256};
    let query_text = "query Read($n:Int!,$tags:[String!]) { items(n:$n,tags:$tags) { id } }";
    let query = json!({"query":query_text,"variables":{"n":2,"tags":["x"]},"extensions":{"persistedQuery":{"sha256Hash":format!("{:x}",Sha256::digest(query_text.as_bytes()))}}});
    let r = execute(
        &m,
        &s.url,
        "POST",
        query.clone(),
        Value::Null,
        false,
        vec![],
        json!({}),
    )
    .await
    .unwrap();
    assert_eq!(r["status"], 200);
    assert!(!is_write(&s.url, "POST", &query));
    assert!(is_write(
        &s.url,
        "POST",
        &json!({"query":"mutation Read { remove { id } }"})
    ));
    assert!(is_write(
        &s.url,
        "POST",
        &json!({"extensions":{"persistedQuery":{"sha256Hash":"abc"}}})
    ));
    assert!(execute(
        &m,
        &s.url,
        "POST",
        json!({"query":"mutation X { x }"}),
        Value::Null,
        false,
        vec![],
        json!({})
    )
    .await
    .is_err());
    let writes = Arc::new(AtomicUsize::new(0));
    let count = writes.clone();
    let redirect = server(move |request| {
        if request.starts_with("GET /graphql?") {
            count.fetch_add(1, Ordering::SeqCst);
            let mut response = Reply::json(json!({"committed":true}));
            response.status = 503;
            response
        } else {
            let mut location = Url::parse("http://fixture.test/graphql").unwrap();
            location
                .query_pairs_mut()
                .append_pair("query", "mutation Write { remove { id } }");
            let mut response = Reply::json(json!({}));
            response.status = 302;
            response.headers.push_str(&format!(
                "Location: {}?{}\r\n",
                location.path(),
                location.query().unwrap()
            ));
            response
        }
    })
    .await;
    for allow in [false, true] {
        assert!(execute(
            &Mock::new(&redirect.url),
            &redirect.url,
            "GET",
            Value::Null,
            Value::Null,
            allow,
            vec![],
            json!({})
        )
        .await
        .is_err());
    }
    assert_eq!(
        writes.load(Ordering::SeqCst),
        0,
        "a read redirect must never dispatch or retry a GraphQL write"
    );
}
#[tokio::test]
async fn write_result_reports_change_and_cookies() {
    let s = server(|_| {
        let mut r = Reply::json(json!({"updated":true}));
        r.headers.push_str("Set-Cookie: sid=changed; Path=/\r\n");
        r
    })
    .await;
    let r = execute(
        &Mock::new(&s.url),
        &s.url,
        "POST",
        json!({"a":1}),
        Value::Null,
        true,
        vec![],
        json!({}),
    )
    .await
    .unwrap();
    assert_eq!(r["changed"]["status"], 200);
    assert_eq!(r["changed"]["set_cookie_applied"], 1);
    assert!(r["changed"]["response_summary"]
        .as_str()
        .unwrap()
        .contains("updated"));
    assert_eq!(r["requires_effect_contract"], true);
}
#[tokio::test]
async fn duplicate_write_refused_unless_again() {
    let s = server(echo).await;
    let m = Mock::new(&s.url);
    let mut seen = HashMap::new();
    assert!(guard_write(&mut seen, &s.url, "POST", &json!({"x":1}), true, false).unwrap());
    execute(
        &m,
        &s.url,
        "POST",
        json!({"x":1}),
        Value::Null,
        true,
        vec![],
        json!({}),
    )
    .await
    .unwrap();
    assert!(guard_write(&mut seen, &s.url, "POST", &json!({"x":1}), true, false).is_err());
    assert!(guard_write(&mut seen, &s.url, "POST", &json!({"x":1}), true, true).unwrap());
}
#[tokio::test]
async fn http2_transport() {
    use bytes::Bytes;
    use http_body_util::Full;
    use hyper::{body::Incoming, service::service_fn, Response};
    use hyper_util::rt::{TokioExecutor, TokioIo};
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let task = tokio::spawn(async move {
        let (stream, _) = listener.accept().await.unwrap();
        hyper::server::conn::http2::Builder::new(TokioExecutor::new())
            .serve_connection(
                TokioIo::new(stream),
                service_fn(|_: hyper::Request<Incoming>| async {
                    Ok::<_, std::convert::Infallible>(Response::new(Full::new(Bytes::from_static(
                        b"{\"h2\":true}",
                    ))))
                }),
            )
            .await
            .unwrap();
    });
    // Cleartext h2 needs prior knowledge; HTTPS negotiates h2 automatically in execute's client.
    let url = format!("http://{addr}");
    let r = execute(
        &Mock::new(&url),
        &url,
        "GET",
        Value::Null,
        Value::Null,
        false,
        vec![],
        json!({"http2_prior_knowledge":true}),
    )
    .await
    .unwrap();
    assert_eq!(r["protocol"], "HTTP/2.0");
    assert_eq!(r["body"]["h2"], true);
    task.abort();
}

#[tokio::test]
async fn body_timeout_retries_get_once() {
    // Leave the successful retry scheduler headroom under default-thread builds.
    // The first body still exceeds its deadline; exact retry/hit assertions stay.

    let hits = Arc::new(AtomicUsize::new(0));
    let h = hits.clone();
    let s = server(move |_| {
        let mut r = Reply::json(json!({"fresh":true}));
        if h.fetch_add(1, Ordering::SeqCst) == 0 {
            r.body_delay = 750;
        }
        r
    })
    .await;
    let r = execute(
        &Mock::new(&s.url),
        &s.url,
        "GET",
        Value::Null,
        Value::Null,
        false,
        vec![],
        json!({"timeout_ms":250}),
    )
    .await
    .unwrap();
    assert_eq!(r["body"]["fresh"], true);
    assert_eq!(r["retries"], 1);
    assert_eq!(hits.load(Ordering::SeqCst), 2);
}
#[tokio::test]
async fn write_auth_failure_is_never_retried_or_refreshed() {
    let hits = Arc::new(AtomicUsize::new(0));
    let h = hits.clone();
    let s = server(move |_| {
        h.fetch_add(1, Ordering::SeqCst);
        let mut r = Reply::json(json!({"error":"denied"}));
        r.status = 401;
        r
    })
    .await;
    let mut m = Mock::new(&s.url);
    m.live = json!({"Authorization":"Bearer old"});
    m.storage = json!([{"access_token":"new"}]);
    let r = execute(
        &m,
        &s.url,
        "POST",
        json!({"x":1}),
        Value::Null,
        true,
        vec![],
        json!({}),
    )
    .await
    .unwrap();
    assert_eq!(r["changed"]["status"], 401);
    assert_eq!(hits.load(Ordering::SeqCst), 1);
    assert!(!m.calls.lock().unwrap().iter().any(|(_, p)| p["expression"]
        .as_str()
        .is_some_and(|s| s.contains("localStorage"))));
}
#[tokio::test]
async fn write_redirect_returns_change_without_following() {
    let hits = Arc::new(AtomicUsize::new(0));
    let h = hits.clone();
    let s = server(move |_| {
        h.fetch_add(1, Ordering::SeqCst);
        let mut r = Reply::json(json!({"submitted":true}));
        r.status = 302;
        r.headers.push_str("Location: /next\r\n");
        r
    })
    .await;
    let r = execute(
        &Mock::new(&s.url),
        &s.url,
        "POST",
        json!({"x":1}),
        Value::Null,
        true,
        vec![],
        json!({}),
    )
    .await
    .unwrap();
    assert_eq!(r["changed"]["status"], 302);
    assert_eq!(r["redirects"], 0);
    assert_eq!(hits.load(Ordering::SeqCst), 1);
}
#[tokio::test]
async fn transient_http_failure_retries_only_get() {
    let hits = Arc::new(AtomicUsize::new(0));
    let h = hits.clone();
    let s = server(move |_| {
        h.fetch_add(1, Ordering::SeqCst);
        let mut r = Reply::json(json!({"diagnostic":"unavailable"}));
        r.status = 503;
        r
    })
    .await;
    assert_eq!(
        get(&s, &Mock::new(&s.url), "/").await["body"]["diagnostic"],
        "unavailable"
    );
    assert_eq!(hits.load(Ordering::SeqCst), 2);
    let r = execute(
        &Mock::new(&s.url),
        &s.url,
        "POST",
        json!({"x":1}),
        Value::Null,
        true,
        vec![],
        json!({}),
    )
    .await
    .unwrap();
    assert_eq!(r["status"], 503);
    assert_eq!(hits.load(Ordering::SeqCst), 3);
}
#[tokio::test]
async fn schema_drift_is_structured_and_disables_host() {
    let s = server(|_| Reply::json(json!({"items":[{"id":"wrong"}]}))).await;
    let root = std::env::temp_dir().join(format!(
        "webjit-transport-drift-{}-{}",
        std::process::id(),
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir_all(&root).unwrap();
    let file = root.join("disabled.json");
    let endpoint = json!({"function":"items","origin":s.url,"_disabled_file":file,"response_schema":{"type":"object","required":["items"],"properties":{"items":{"type":"array","items":{"type":"object","required":["id"],"properties":{"id":{"type":"integer"}}}}}},"row_path":["items"],"row_fields":[{"name":"id","path":["id"]}]});
    let response = get(&s, &Mock::new(&s.url), "/").await;
    let err = crate::sdk::rows(&endpoint, &response["body"]).unwrap_err();
    let err: Value = serde_json::from_str(&err).unwrap();
    assert_eq!(err["error"], "schema_drift");
    assert!(std::fs::read_to_string(&file).unwrap().contains("expected"));
    std::fs::remove_dir_all(root).unwrap();
}
#[tokio::test]
async fn post_graphql_auth_failure_is_not_retried() {
    let hits = Arc::new(AtomicUsize::new(0));
    let h = hits.clone();
    let s = server(move |_| {
        h.fetch_add(1, Ordering::SeqCst);
        let mut r = Reply::json(json!({"error":"expired"}));
        r.status = 401;
        r
    })
    .await;
    let mut m = Mock::new(&s.url);
    m.live = json!({"Authorization":"Bearer old"});
    m.storage = json!([{"access_token":"new"}]);
    let r = execute(
        &m,
        &s.url,
        "POST",
        json!({"query":"query Read { items { id } }"}),
        Value::Null,
        false,
        vec![],
        json!({}),
    )
    .await
    .unwrap();
    assert_eq!(r["status"], 401);
    assert_eq!(r["body"]["error"], "expired");
    assert_eq!(hits.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn referer_two_origins_strips_sensitive_page_components() {
    let first = server(echo).await;
    let second = server(echo).await;
    let mut session = Mock::new(&first.url);
    session.url = format!(
        "{}/private/path?token=secret#private-fragment",
        first.url.replacen("http://", "http://user:password@", 1)
    );
    for (url, expected) in [
        (first.url.clone(), format!("{}/private/path", first.url)),
        (second.url.clone(), format!("{}/", first.url)),
    ] {
        let result = execute(
            &session,
            &url,
            "GET",
            Value::Null,
            Value::Null,
            false,
            vec![second.url.clone()],
            json!({}),
        )
        .await
        .unwrap();
        let request = result["body"]["request"].as_str().unwrap();
        assert!(
            request.contains(&format!("referer: {expected}\r\n")),
            "{request}"
        );
        for secret in ["token=secret", "private-fragment", "user:password"] {
            assert!(!request.contains(secret), "{request}");
        }
    }
    let result = execute(
        &session,
        &second.url,
        "GET",
        Value::Null,
        Value::Null,
        false,
        vec![second.url.clone()],
        json!({"send_origin":false,"referrer":""}),
    )
    .await
    .unwrap();
    let request = result["body"]["request"].as_str().unwrap();
    assert!(!request.contains("referer:"), "{request}");
    assert!(!request.contains("origin:"), "{request}");
}

#[tokio::test]
async fn referer_https_to_http_is_never_downgraded() {
    let target = server(echo).await;
    let mut session = Mock::new("https://secure.example.test");
    session.url = "https://secure.example.test/private?token=secret#fragment".into();
    let result = execute(
        &session,
        &target.url,
        "GET",
        Value::Null,
        Value::Null,
        false,
        vec![target.url.clone()],
        json!({"referrer":session.url}),
    )
    .await
    .unwrap();
    let request = result["body"]["request"].as_str().unwrap();
    assert!(!request.contains("referer:"), "{request}");
    assert!(!request.contains("token=secret"), "{request}");
}

#[tokio::test]
async fn http_replay_uses_profile_cookies_and_grounds_fresh_json_without_a_page() {
    use crate::{
        http_replay::{plan, HttpSurface},
        Executor, Status,
    };
    let hits = Arc::new(AtomicUsize::new(0));
    let requests = hits.clone();
    let s = server(move |raw| {
        assert!(raw.contains("session=fixture"), "{raw}");
        assert!(raw.starts_with("GET /latest.json?order=created "), "{raw}");
        requests.fetch_add(1, Ordering::SeqCst);
        Reply::json(json!({"topics":[{"id":7,"title":"Fresh topic"}]}))
    })
    .await;
    let session = Mock::new("http://unrelated.test");
    *session.cookies.lock().unwrap() =
        json!([{"name":"session","value":"fixture","domain":"127.0.0.1","httpOnly":true}]);
    let surface = Arc::new(HttpSurface {
        anonymous: false,
        session,
        url: s.url.clone(),
    });
    let source = format!("navigate('{}')\ndata = fetch('/latest.json?order=created')\ndone([x['title'] for x in data['body']['topics']])", s.url);
    let browser = Arc::new(Mock::new(&s.url));
    *browser.cookies.lock().unwrap() =
        json!([{"name":"session","value":"fixture","domain":"127.0.0.1","httpOnly":true}]);
    let mut cold = Executor::new(browser.clone())
        .with_sdk(None)
        .with_task("titles of newest topics");
    let original = cold.run_python(&source).await;
    assert_eq!(original.status, Status::Done, "{}", original.reason);
    assert!(cold.proof_summary().is_some());
    assert_eq!(cold.fetch_records.len(), 1);
    assert!(browser
        .calls
        .lock()
        .unwrap()
        .iter()
        .any(|(m, _)| m == "Page.navigate"));
    let plan = plan(&source).unwrap();
    let mut exec = Executor::new(surface.clone())
        .with_sdk(None)
        .with_task("titles of newest topics");
    let result = exec.run_python(&plan.source).await;
    assert_eq!(result.status, Status::Done, "{}", result.reason);
    assert_eq!(result.answer, "[\"Fresh topic\"]");
    assert!(exec.proof_summary().is_some());
    assert_eq!(result.answer, original.answer);
    assert_eq!(hits.load(Ordering::SeqCst), 2);
    assert!(!surface
        .session
        .calls
        .lock()
        .unwrap()
        .iter()
        .any(|(m, _)| m == "Runtime.evaluate" || m == "Page.navigate"));
    assert_eq!(surface.session.cookie_reads.load(Ordering::SeqCst), 1);
    let result = exec
        .run_python("data = fetch('/latest.json?order=created')\ndone(['Fabricated result'])")
        .await;
    assert_eq!(result.status, Status::Done);
    assert!(exec.proof_summary().is_none());
}

#[tokio::test]
async fn fetch_only_transcript_on_blank_page_is_grounded_recorded_and_replayable() {
    use crate::{
        http_replay::{plan, HttpSurface},
        Executor, Status,
    };
    let s = server(|raw| {
        assert!(raw.starts_with("GET /latest.json?order=created&ascending=false "), "{raw}");
        Reply::json(json!({"users":[{"id":100,"username":"alice"}],"topic_list":{"topics":[
            {"title":"Older topic","id":7,"created_at":"2026-11-07T12:04:26.123Z","posts_count":2,"slug":"older-topic"},
            {"title":"Newest topic","id":8,"created_at":"2026-11-07T12:28:09.123Z","posts_count":1,"slug":"newest-topic"},
            {"title":"Pinned topic","id":9,"created_at":"2026-11-07T12:58:17.123Z","posts_count":1,"slug":"pinned-topic","pinned":true}
        ]}}))
    }).await;
    let source = include_str!("../tests/fixtures/fetch_topics.py")
        .replace("https://meta.discourse.org", &s.url);
    let browser = Arc::new(HttpSurface {
        anonymous: true,
        session: Mock::new("about:blank"),
        url: s.url.clone(),
    });
    let mut cold = Executor::new(browser.clone())
        .with_sdk(None)
        .with_task("newest topics and zero replies");
    let original = cold.run_python(&source).await;
    assert_eq!(original.status, Status::Done, "{}", original.reason);
    assert!(cold.unverified.is_empty(), "{:?}", cold.unverified);
    assert!(cold.proof_summary().is_some());
    assert_eq!(cold.fetch_records.len(), 1);
    assert_eq!(cold.fetch_records[0]["program_fetch"], true);
    assert_eq!(cold.fetch_records[0]["request"]["cookies"], "none");
    assert_eq!(browser.session.cookie_reads.load(Ordering::SeqCst), 0);
    assert!(crate::write_kinds(&source, &cold.action_outcomes).is_empty());
    let answer: Value = serde_json::from_str(&original.answer).unwrap();
    assert_eq!(answer[0]["id"], 8);
    assert_eq!(answer[0]["replies"], 0);
    assert_eq!(answer.as_array().unwrap().len(), 2);
    let plan = plan(&source).unwrap();
    let mut replay = Executor::new(Arc::new(HttpSurface {
        anonymous: false,
        session: Mock::new("about:blank"),
        url: plan.url,
    }))
    .with_sdk(None)
    .with_task("newest topics and zero replies");
    let result = replay.run_python(&plan.source).await;
    assert_eq!(result.status, Status::Done, "{}", result.reason);
    assert_eq!(result.answer, original.answer);
    assert!(replay.proof_summary().is_some());
    assert!(!browser
        .session
        .calls
        .lock()
        .unwrap()
        .iter()
        .any(|(m, _)| m == "Page.navigate"));
    // Reading one genuine field never grounds an invented field in the same dict.
    let invented = source.replace("'title':t['title']", "'title':'Fabricated topic'");
    let result = replay.run_python(&invented).await;
    assert_eq!(result.status, Status::Done);
    assert!(replay.proof_summary().is_none());
}

// Browser-side test double: navigation/settle are observed, HTTP is a real local socket.
#[async_trait::async_trait]
impl webjit_core::Surface for Mock {
    async fn tree(&self) -> Result<webjit_core::Tree, webjit_core::SurfaceError> {
        Ok(webjit_core::Tree {
            url: self.url.clone(),
            ..Default::default()
        })
    }
    async fn brief(&self, _: usize) -> Result<String, webjit_core::SurfaceError> {
        Ok(format!("url {}", self.url))
    }
    async fn url(&self) -> Result<String, webjit_core::SurfaceError> {
        Ok(self.url.clone())
    }
    async fn navigate(&self, url: &str) -> Result<(), webjit_core::SurfaceError> {
        self.calls
            .lock()
            .unwrap()
            .push(("Page.navigate".into(), json!({"url":url})));
        Ok(())
    }
    async fn settle(&self) -> Result<bool, webjit_core::SurfaceError> {
        Ok(true)
    }
    async fn click(
        &self,
        _: webjit_core::Ref,
    ) -> Result<webjit_core::Effect, webjit_core::SurfaceError> {
        panic!("unexpected click")
    }
    async fn fill(
        &self,
        _: webjit_core::Ref,
        _: &str,
        _: bool,
    ) -> Result<webjit_core::Effect, webjit_core::SurfaceError> {
        panic!("unexpected fill")
    }
    async fn select(
        &self,
        _: webjit_core::Ref,
        _: &str,
    ) -> Result<webjit_core::Effect, webjit_core::SurfaceError> {
        panic!("unexpected select")
    }
    async fn key(&self, _: &str) -> Result<webjit_core::Effect, webjit_core::SurfaceError> {
        panic!("unexpected key")
    }
    async fn scroll(&self, _: i64) -> Result<(), webjit_core::SurfaceError> {
        panic!("unexpected scroll")
    }
    async fn fetch(
        &self,
        url: &str,
        method: &str,
        body: Value,
        headers: Value,
        allow: bool,
    ) -> Result<Value, webjit_core::SurfaceError> {
        execute(self, url, method, body, headers, allow, vec![], json!({}))
            .await
            .map_err(webjit_core::SurfaceError::Action)
    }
}

#[tokio::test]
async fn fetch_shape_json_loads_regression() {
    use crate::{Executor, Status};
    let s = server(|raw| {
        assert!(raw.starts_with("GET /latest.json?order=created "), "{raw}");
        Reply::json(json!({"topics":[{"title":"Fresh topic"}]}))
    })
    .await;
    // The production program verbatim, with only its origin redirected to the local fixture.
    let source = "r = fetch('https://meta.discourse.org/latest.json?order=created')\ndata = json.loads(r['body'])\ndone(data['topics'][0]['title'])"
        .replace("https://meta.discourse.org", &s.url);
    let mut exec = Executor::new(Arc::new(Mock::new(&s.url))).with_sdk(None);
    let result = exec.run_python(&source).await;
    assert_eq!(result.status, Status::Done, "{}", result.reason);
    assert_eq!(result.answer, "Fresh topic");
}

#[tokio::test]
async fn fetch_shape_text_json_and_headers() {
    use crate::{Executor, Status};
    let s = server(|raw| {
        let mut reply = Reply::json(json!({}));
        reply.body = if raw.starts_with("GET /text ") {
            reply.headers = "Content-Type: text/plain\r\n".into();
            b"  plain text\n".to_vec()
        } else if raw.starts_with("GET /array ") {
            b" [1, 2] ".to_vec()
        } else if raw.starts_with("GET /string ") {
            b" \"hello\" ".to_vec()
        } else {
            b" { \"topics\": [ { \"title\": \"Fresh topic\" } ] }\n".to_vec()
        };
        reply
    })
    .await;
    let mut exec = Executor::new(Arc::new(Mock::new(&s.url))).with_sdk(None);
    let result = exec
        .run_python(
            r#"
r = fetch('/object')
assert r['text'] == ' { "topics": [ { "title": "Fresh topic" } ] }\n'
assert r['json'] == r['body']
assert json.loads(r['text']) == r['body']
assert r['headers']['content-type'] == 'application/json'
a = fetch('/array')
assert a['body'] == a['json'] == [1, 2]
assert a['text'] == ' [1, 2] '
assert json.loads(a['body']) is a['body']
t = fetch('/text')
assert t['body'] == t['text'] == '  plain text\n'
assert t['json'] is None
s = fetch('/string')
assert s['body'] == s['json'] == 'hello'
assert s['text'] == ' "hello" '
done(r['body']['topics'][0]['title'])
"#,
        )
        .await;
    assert_eq!(result.status, Status::Done, "{}", result.reason);
}

#[tokio::test]
async fn fetch_shape_json_loads_imports_bytes_and_errors() {
    use crate::{Executor, Status};
    let s = server(|_| Reply::json(json!({"title":"Fresh topic"}))).await;
    let mut exec = Executor::new(Arc::new(Mock::new(&s.url))).with_sdk(None);
    let result = exec
        .run_python(
            r#"
import json
import json as j, math
from json import loads as parse, dumps
from json import *
if True:
    from json import (
        loads as nested,
        JSONDecodeError,
    )
r = fetch('/object')
for load in [json.loads, j.loads, parse, nested, loads]:
    assert load(r['body']) is r['body']
    rows = [1, {'x': 2}]
    assert load(rows) is rows
    assert load(b'{"x":2}') == {'x': 2}
    assert load(s='{"x":2}') == {'x': 2}
    assert load(dumps(rows)) == rows
    try:
        load('{bad json')
        assert False
    except JSONDecodeError:
        pass
    try:
        load(42)
        assert False
    except TypeError:
        pass
assert math.sqrt(4) == 2
done(r['body']['title'])
"#,
        )
        .await;
    assert_eq!(result.status, Status::Done, "{}", result.reason);
}
