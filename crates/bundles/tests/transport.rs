use serde_json::{json, Value};
use std::{
    collections::BTreeMap,
    sync::{Arc, Mutex},
};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpListener,
};
use webjit_bundles::{analyse, fetch_bundles, verify, Limits, Script};
use webjit_cdp::transport::Session;
struct Context {
    url: String,
}
impl Session for Context {
    async fn command(&self, method: &str, _: Value) -> Result<Value, String> {
        Ok(match method {
            "Runtime.evaluate" => {
                json!({"result":{"value":{"url":self.url,"language":"en-US","languages":["en-US"]}}})
            }
            "Browser.getVersion" => json!({"userAgent":"webjit-bundle-fixture"}),
            "Network.getCookies" => json!({"cookies":[]}),
            "Network.setCookie" => json!({"success":true}),
            _ => return Err(format!("unexpected command {method}")),
        })
    }
    fn headers(&self, _: &str, _: &str, _: &str) -> Value {
        json!({"authorization":"Bearer fixture-secret"})
    }
}
struct Server {
    url: String,
    hits: Arc<Mutex<Vec<String>>>,
    task: tokio::task::JoinHandle<()>,
}
impl Drop for Server {
    fn drop(&mut self) {
        self.task.abort();
    }
}
async fn server() -> Server {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    let hits = Arc::new(Mutex::new(vec![]));
    let seen = hits.clone();
    let task = tokio::spawn(async move {
        loop {
            let Ok((mut stream, _)) = listener.accept().await else {
                break;
            };
            let seen = seen.clone();
            tokio::spawn(async move {
                let mut bytes = vec![];
                let mut buf = [0; 4096];
                loop {
                    let n = stream.read(&mut buf).await.unwrap();
                    if n == 0 {
                        return;
                    }
                    bytes.extend_from_slice(&buf[..n]);
                    if bytes.windows(4).any(|b| b == b"\r\n\r\n") {
                        break;
                    }
                }
                let req = String::from_utf8_lossy(&bytes);
                assert!(
                    !req.to_ascii_lowercase().contains("authorization:"),
                    "discovery must omit credentials"
                );
                let path = req.split_whitespace().nth(1).unwrap().to_owned();
                seen.lock().unwrap().push(path.clone());
                let(mut status,mime,body,extra) = match path.as_str(){
   "/api/items"=>("200 OK","application/json",r#"{"items":[{"id":1,"name":"tea"}]}"#.to_owned(),""),
   "/graphql"=>("200 OK","application/json",r#"{"data":{"products":[{"id":1,"name":"tea"}]}}"#.to_owned(),""),
   "/api/empty"=>("200 OK","application/json","[]".into(),""),
   "/api/gql-errors"=>("200 OK","application/json",r#"{"data":null,"errors":[{"message":"denied"}]}"#.into(),""),
   "/page"=>("200 OK","text/html","<html><main><h1>Products</h1><table><tr><th>Name</th><th>Price</th></tr><tr><td>Tea</td><td>3</td></tr></table></main></html>".into(),""),
   "/redirect"=>("302 Found","text/plain","".into(),"Location: /api/checkout\r\n"),
   "/redirect-foreign"=>("302 Found","text/plain","".into(),"Location: http://127.0.0.1:1/escape\r\n"),
   "/small.js"=>("200 OK","text/javascript","fetch('/api/items')".into(),"ETag: \"small\"\r\n"),
   "/large.js"=>("200 OK","text/javascript",format!("/*{}é{}*/fetch('/api/items')","x".repeat(524285),"x".repeat(600000)),"ETag: \"large\"\r\n"),
   _=>("404 Not Found","application/json","{}".into(),""),
  };
                let mut body = body.into_bytes();
                if path.ends_with(".js") {
                    if let Some(range) = req.lines().find_map(|l| {
                        l.to_ascii_lowercase()
                            .strip_prefix("range: bytes=")
                            .map(str::to_owned)
                    }) {
                        let (a, b) = range.split_once('-').unwrap();
                        let a: usize = a.parse().unwrap();
                        let b: usize = b.trim().parse().unwrap();
                        if a >= body.len() {
                            status = "416 Range Not Satisfiable";
                            body.clear();
                        } else {
                            status = "206 Partial Content";
                            body = body[a..body.len().min(b + 1)].to_vec();
                        }
                    }
                }
                let mut response=format!("HTTP/1.1 {status}\r\nContent-Type: {mime}\r\nContent-Length: {}\r\n{extra}Connection: close\r\n\r\n",body.len()).into_bytes();
                response.extend_from_slice(&body);
                for chunk in response.chunks(8192) {
                    stream.write_all(chunk).await.unwrap();
                    tokio::time::sleep(std::time::Duration::from_millis(1)).await;
                }
                stream.shutdown().await.unwrap();
            });
        }
    });
    Server { url, hits, task }
}
fn atlas(name: &str) -> std::path::PathBuf {
    let path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../.local/bundles-tests")
        .join(format!("{name}-{}", std::process::id()));
    std::fs::create_dir_all(&path).unwrap();
    path
}
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn verifies_live_rows_and_keeps_unsafe_and_unresolved_candidates_private() {
    let s = server().await;
    let ctx = Context { url: s.url.clone() };
    let dir = atlas("verify");
    let mut c=analyse("app.js",r#"fetch('/api/items');fetch('/page');fetch('/api/empty');fetch('/api/auth');fetch('/api/checkout');fetch('/api/telemetry');fetch('/api/items',{method:'POST'});fetch('/api/items/'+id);fetch('/redirect');fetch('/redirect-foreign');fetch('http://127.0.0.1:1/api');const q=gql`query Products { products { id name } }`;fetch('/graphql',{method:'POST',body:JSON.stringify({query:q})});fetch('/api/gql-errors',{method:'POST',body:JSON.stringify({query:q})});const m=gql`mutation Remove { removeItem(id:1) }`;fetch('/graphql',{method:'POST',body:JSON.stringify({query:m})});"#).unwrap();
    // A caller cannot smuggle stored status into current proof.
    for c in &mut c {
        c.status = "verified".into();
    }
    let report = verify(&ctx, &s.url, c, &BTreeMap::new(), &dir, 30)
        .await
        .unwrap();
    assert_eq!(report.verified.len(), 3, "{report:?}");
    assert!(report.verified.iter().all(|v| v.function.contract.proven));
    assert!(report.verified.iter().any(|v| v
        .function
        .sample
        .as_ref()
        .is_some_and(|s| s["name"] == "tea")));
    assert!(report
        .candidates
        .iter()
        .all(|c| c.status == "candidate" && !c.reason.is_empty()));
    let hits = s.hits.lock().unwrap();
    for forbidden in ["/api/auth", "/api/checkout", "/api/telemetry"] {
        assert!(!hits.iter().any(|p| p == forbidden), "{hits:?}");
    }
    assert_eq!(
        hits.iter().filter(|p| p.as_str() == "/api/items").count(),
        1
    );
    assert!(dir.join("127.0.0.1/bundles/discovery.json").is_file());
}
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn fetches_largest_first_ranges_and_caches_by_url_and_current_etag() {
    let s = server().await;
    let ctx = Context { url: s.url.clone() };
    let dir = atlas("fetch");
    let _ = std::fs::remove_dir_all(&dir);
    let scripts = vec![
        Script {
            url: format!("{}/small.js", s.url),
            decoded_bytes: 20,
            etag: Some("\"small\"".into()),
        },
        Script {
            url: format!("{}/large.js", s.url),
            decoded_bytes: 1_100_000,
            etag: Some("\"large\"".into()),
        },
        Script {
            url: "http://127.0.0.1:1/evil.js".into(),
            decoded_bytes: 9_000_000,
            etag: None,
        },
    ];
    let limits = Limits {
        top_n: 1,
        ..Default::default()
    };
    let first = fetch_bundles(&ctx, &s.url, &scripts, &[], &dir, &limits)
        .await
        .unwrap();
    assert!(first.errors.is_empty(), "{first:?}");
    assert_eq!(first.bundles.len(), 1);
    assert!(first.bundles[0].url.ends_with("large.js"));
    assert!(first.bundles[0].source.ends_with("fetch('/api/items')"));
    assert!(first.bundles[0].source.contains('é'));
    assert!(first.analysed_bytes > 1_100_000);
    let count = s.hits.lock().unwrap().len();
    assert!(
        (3..=6).contains(&count),
        "shared transport permits one retry per range: {count}"
    );
    let second = fetch_bundles(&ctx, &s.url, &scripts, &[], &dir, &limits)
        .await
        .unwrap();
    assert!(second.bundles[0].cached);
    assert_eq!(second.fetched_bytes, 0);
    assert_eq!(s.hits.lock().unwrap().len(), count);
    let tiny = Limits {
        total_bytes: 100,
        ..Default::default()
    };
    let third = fetch_bundles(&ctx, &s.url, &scripts, &[], &dir, &tiny)
        .await
        .unwrap();
    assert!(third.bundles.is_empty());
    assert!(!third.errors.is_empty());
    assert_eq!(s.hits.lock().unwrap().len(), count);
}
