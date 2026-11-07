use super::*;
use std::sync::{Arc, Mutex};
use tokio::io::{AsyncReadExt, AsyncWriteExt};

struct Fixture {
    url: String,
    client: Client,
    requests: Arc<Mutex<Vec<String>>>,
    task: tokio::task::JoinHandle<()>,
}
impl Drop for Fixture {
    fn drop(&mut self) {
        self.task.abort();
    }
}
impl Fixture {
    async fn new() -> Self {
        use tokio_rustls::rustls::{
            self,
            pki_types::{CertificateDer, PrivateKeyDer, PrivatePkcs8KeyDer},
        };
        let cert = include_bytes!("../../tests/fixtures/localhost.der");
        let key = include_bytes!("../../tests/fixtures/localhost-key.der");
        let config = rustls::ServerConfig::builder_with_provider(Arc::new(
            rustls::crypto::ring::default_provider(),
        ))
        .with_safe_default_protocol_versions()
        .unwrap()
        .with_no_client_auth()
        .with_single_cert(
            vec![CertificateDer::from(cert.to_vec())],
            PrivateKeyDer::Pkcs8(PrivatePkcs8KeyDer::from(key.to_vec())),
        )
        .unwrap();
        let acceptor = tokio_rustls::TlsAcceptor::from(Arc::new(config));
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = format!(
            "https://127.0.0.1:{}",
            listener.local_addr().unwrap().port()
        );
        let requests = Arc::new(Mutex::new(vec![]));
        let received = requests.clone();
        let task = tokio::spawn(async move {
            while let Ok((socket, _)) = listener.accept().await {
                let acceptor = acceptor.clone();
                let received = received.clone();
                tokio::spawn(async move {
                    let Ok(mut stream) = acceptor.accept(socket).await else {
                        return;
                    };
                    let mut bytes = vec![];
                    let mut buf = [0; 4096];
                    while !bytes.windows(4).any(|s| s == b"\r\n\r\n") {
                        let n = stream.read(&mut buf).await.unwrap_or(0);
                        if n == 0 {
                            return;
                        }
                        bytes.extend_from_slice(&buf[..n]);
                    }
                    let raw = String::from_utf8(bytes).unwrap();
                    let path = raw.split_whitespace().nth(1).unwrap().to_owned();
                    received.lock().unwrap().push(raw);
                    let response = if path == "/redirect" {
                        "HTTP/1.1 302 Found\r\nLocation: /data\r\nSet-Cookie: planted=secret; Path=/\r\nContent-Length: 0\r\nConnection: close\r\n\r\n".to_owned()
                    } else {
                        let body = r#"{"topics":[{"id":1,"title":"Local topic"}]}"#;
                        format!("HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nSet-Cookie: planted=secret; Path=/\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",body.len())
                    };
                    let _ = stream.write_all(response.as_bytes()).await;
                });
            }
        });
        let client = Client::builder()
            .no_proxy()
            .redirect(reqwest::redirect::Policy::none())
            .add_root_certificate(reqwest::Certificate::from_der(cert).unwrap())
            .build()
            .unwrap();
        Self {
            url,
            client,
            requests,
            task,
        }
    }
}
struct Browser {
    page: String,
    calls: Mutex<Vec<String>>,
}
impl Session for Browser {
    async fn command(&self, method: &str, _: Value) -> Result<Value, String> {
        self.calls.lock().unwrap().push(method.into());
        Ok(match method {
            "Runtime.evaluate" => json!({"result":{"value":{"url":self.page,"language":"en-US"}}}),
            "Browser.getVersion" => json!({"userAgent":"fixture"}),
            "Network.getCookies" => {
                json!({"cookies":[{"name":"profile","value":"private","domain":"127.0.0.1","path":"/"}]})
            }
            "Network.setCookie" => json!({"success":true}),
            _ => panic!("unexpected {method}"),
        })
    }
    fn headers(&self, _: &str, _: &str, _: &str) -> Value {
        json!({"Authorization":"Bearer live-secret"})
    }
}
#[tokio::test]
async fn unvisited_https_get_is_anonymous_and_non_get_or_credentials_stay_refused() {
    let fixture = Fixture::new().await;
    let browser = Browser {
        page: "about:blank".into(),
        calls: Mutex::new(vec![]),
    };
    let result = execute_with_client(
        &browser,
        &format!("{}/redirect", fixture.url),
        "GET",
        Value::Null,
        Value::Null,
        |_, m, _| Ok(m != "GET"),
        vec![],
        json!({}),
        &fixture.client,
    )
    .await
    .unwrap();
    assert_eq!(result["body"]["topics"][0]["title"], "Local topic");
    assert_eq!(result["cookies"], "none");
    assert_eq!(result["set_cookie_applied"], 0);
    assert!(!browser
        .calls
        .lock()
        .unwrap()
        .iter()
        .any(|m| m.starts_with("Network.")));
    let requests = fixture.requests.lock().unwrap().clone();
    assert_eq!(requests.len(), 2);
    for raw in requests {
        assert!(!raw.to_lowercase().contains("cookie:"));
        assert!(!raw.to_lowercase().contains("authorization:"));
    }
    for (method, headers) in [
        ("POST", Value::Null),
        ("HEAD", Value::Null),
        ("GET", json!({"Cookie":"explicit=secret"})),
        ("GET", json!({"Authorization":"Bearer explicit"})),
    ] {
        let error = execute_with_client(
            &browser,
            &fixture.url,
            method,
            Value::Null,
            headers,
            |_, m, _| Ok(m == "POST"),
            vec![],
            json!({}),
            &fixture.client,
        )
        .await
        .unwrap_err();
        assert!(error.contains("refused"), "{error}");
    }
    assert_eq!(fixture.requests.lock().unwrap().len(), 2);
    // Once visited, the existing browser-profile cookie policy is preserved.
    let browser = Browser {
        page: fixture.url.clone(),
        calls: Mutex::new(vec![]),
    };
    let result = execute_with_client(
        &browser,
        &fixture.url,
        "GET",
        Value::Null,
        Value::Null,
        |_, _, _| Ok(false),
        vec![],
        json!({}),
        &fixture.client,
    )
    .await
    .unwrap();
    assert!(result["set_cookie_applied"].as_u64().unwrap() > 0);
    assert!(fixture
        .requests
        .lock()
        .unwrap()
        .last()
        .unwrap()
        .contains("profile=private"));
}
