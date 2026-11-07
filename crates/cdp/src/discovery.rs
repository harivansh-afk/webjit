//! Discovery has no proxy, redirect or remote-authority inheritance.
use anyhow::{bail, Context, Result};
use reqwest::{Client, Url};
use serde::Deserialize;
use std::{sync::OnceLock, time::Duration};

fn loopback(url: &Url) -> bool {
    url.host_str().is_some_and(|host| {
        host == "localhost"
            || host
                .trim_matches(['[', ']'])
                .parse::<std::net::IpAddr>()
                .is_ok_and(|ip| ip.is_loopback())
    })
}

fn same_local_peer(base: &Url, ws: &Url) -> bool {
    let canonical = |url: &Url| matches!(url.host_str(), Some("localhost" | "127.0.0.1" | "[::1]"));
    base.host() == ws.host()
        || ((base.host_str() == Some("localhost") || ws.host_str() == Some("localhost"))
            && canonical(base)
            && canonical(ws))
}

pub(crate) fn websocket(raw: &str, remote: bool) -> Result<Url> {
    let url = Url::parse(raw).context("invalid CDP WebSocket URL; inspect Chrome's endpoint")?;
    if !matches!(url.scheme(), "ws" | "wss")
        || !url.username().is_empty()
        || url.password().is_some()
        || url.fragment().is_some()
    {
        bail!("invalid CDP WebSocket scheme/credentials/fragment; use Chrome's ws:// or wss:// endpoint without credentials");
    }
    if !remote && !loopback(&url) {
        bail!("CDP WebSocket is not loopback; use an explicitly authorized remote CDP mode only if you trust that peer with browser cookies and execution");
    }
    Ok(url)
}

pub(crate) async fn discover(raw: &str, remote: bool) -> Result<String> {
    let mut base =
        Url::parse(raw).context("invalid CDP discovery URL; use an HTTP(S) browser endpoint")?;
    if !matches!(base.scheme(), "http" | "https")
        || !base.username().is_empty()
        || base.password().is_some()
        || base.query().is_some()
        || base.fragment().is_some()
    {
        bail!("invalid CDP discovery scheme/credentials/query/fragment; use an HTTP(S) browser endpoint without credentials");
    }
    if !remote && !loopback(&base) {
        bail!("CDP discovery is not loopback; use an explicitly authorized remote CDP mode only if you trust that peer with browser cookies and execution");
    }
    static CLIENT: OnceLock<Result<Client, String>> = OnceLock::new();
    let client = CLIENT
        .get_or_init(|| {
            Client::builder()
                .no_proxy()
                .redirect(reqwest::redirect::Policy::none())
                .retry(reqwest::retry::never())
                .build()
                .map_err(|e| e.to_string())
        })
        .as_ref()
        .map_err(anyhow::Error::msg)?;
    base.set_path(&format!(
        "{}/json/version",
        base.path().trim_end_matches('/')
    ));
    let mut response = client
        .get(base.clone())
        .timeout(crate::budget::scaled(Duration::from_secs(3)))
        .send()
        .await
        .with_context(|| format!("no Chrome at {base}; start it with --remote-debugging-port"))?
        .error_for_status()
        .context("CDP discovery failed; inspect the browser endpoint")?;
    const LIMIT: usize = 64 * 1024;
    let mut bytes = Vec::new();
    while let Some(chunk) = response
        .chunk()
        .await
        .context("CDP discovery response failed; reconnect Chrome")?
    {
        if bytes.len() + chunk.len() > LIMIT {
            bail!("CDP discovery exceeds 64 KiB; inspect the endpoint and reconnect Chrome");
        }
        bytes.extend_from_slice(&chunk);
    }
    #[derive(Deserialize)]
    struct Version {
        #[serde(rename = "webSocketDebuggerUrl")]
        ws: String,
    }
    let version: Version = serde_json::from_slice(&bytes)
        .context("invalid CDP discovery response; inspect /json/version and reconnect Chrome")?;
    let ws = websocket(&version.ws, remote)?;
    // Localhost may advertise its canonical loopback addresses, but a peer
    // cannot send us to a different loopback service or port. Remote identities must match exactly.
    if ws.port_or_known_default() != base.port_or_known_default()
        || (remote && ws.host() != base.host())
        || (!remote && !same_local_peer(&base, &ws))
        || (base.scheme() == "https" && ws.scheme() != "wss")
    {
        bail!("CDP discovery/WebSocket host, port or TLS policy disagrees; inspect /json/version and use the matching browser endpoint");
    }
    Ok(version.ws)
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};

    async fn discovery_peer(
        advertise: impl FnOnce(u16) -> String,
    ) -> (String, tokio::task::JoinHandle<()>) {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        let body =
            serde_json::json!({"webSocketDebuggerUrl":advertise(address.port())}).to_string();
        let task = tokio::spawn(async move {
            let (mut socket, _) = listener.accept().await.unwrap();
            let mut request = [0; 4096];
            let size = socket.read(&mut request).await.unwrap();
            assert!(String::from_utf8_lossy(&request[..size]).starts_with("GET /json/version "));
            socket
                .write_all(
                    format!(
                        "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                        body.len()
                    )
                    .as_bytes(),
                )
                .await
                .unwrap();
        });
        (format!("http://{address}"), task)
    }

    #[tokio::test]
    async fn local_discovery_never_trusts_a_remote_websocket() {
        for host in ["192.0.2.1", "example.invalid", "127.0.0.1.evil.invalid"] {
            let (base, task) =
                discovery_peer(|port| format!("ws://{host}:{port}/devtools/browser/id")).await;
            let error = crate::Connection::connect(&base)
                .await
                .err()
                .unwrap()
                .to_string();
            assert!(error.contains("not loopback"), "{error}");
            task.await.unwrap();
        }
    }

    #[tokio::test]
    async fn local_discovery_enforces_port_and_accepts_loopback_aliases() {
        let (base, task) =
            discovery_peer(|port| format!("ws://localhost:{port}/devtools/browser/id")).await;
        assert!(discover(&base, false)
            .await
            .unwrap()
            .starts_with("ws://localhost:"));
        task.await.unwrap();
        let (base, task) = discovery_peer(|_| "ws://127.0.0.1:1/devtools/browser/id".into()).await;
        assert!(discover(&base, false)
            .await
            .unwrap_err()
            .to_string()
            .contains("disagrees"));
        task.await.unwrap();
        let (base, task) =
            discovery_peer(|port| format!("ws://127.0.0.2:{port}/devtools/browser/id")).await;
        assert!(discover(&base, false)
            .await
            .unwrap_err()
            .to_string()
            .contains("disagrees"));
        task.await.unwrap();
    }

    #[tokio::test]
    async fn remote_mode_does_not_authorize_a_different_advertised_peer() {
        let (base, task) =
            discovery_peer(|port| format!("ws://192.0.2.1:{port}/devtools/browser/id")).await;
        assert!(discover(&base, true)
            .await
            .unwrap_err()
            .to_string()
            .contains("disagrees"));
        task.await.unwrap();
    }

    #[tokio::test]
    async fn default_remote_entry_points_fail_before_network_io() {
        let error = crate::Connection::connect("http://192.0.2.1:9222")
            .await
            .err()
            .unwrap()
            .to_string();
        assert!(error.contains("not loopback"), "{error}");
        let error = crate::Connection::connect_ws("ws://192.0.2.1:9222")
            .await
            .err()
            .unwrap()
            .to_string();
        assert!(error.contains("not loopback"), "{error}");
        assert!(websocket("wss://192.0.2.1:9222", true).is_ok());
        for raw in [
            "ws://user:secret@127.0.0.1:9222",
            "http://127.0.0.1:9222",
            "ws://127.0.0.1:9222/#fragment",
        ] {
            assert!(websocket(raw, false).is_err(), "{raw}");
        }
        assert!(websocket("ws://[::1]:9222/devtools/browser/id", false).is_ok());
    }
}
