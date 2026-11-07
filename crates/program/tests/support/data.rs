//! An owned loopback JSON server and a content-free surface whose `fetch`
//! performs real HTTP against it. Shared by the fetch and provenance tests.
#![allow(dead_code)]
use async_trait::async_trait;
use std::sync::{Arc, Mutex};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use webjit_core::{Effect, Ref, Surface, SurfaceError, Tree};
use webjit_program::Executor;

pub const KB: usize = 1024;
pub const MB: usize = 1024 * KB;

type Route = (&'static str, Arc<[u8]>);

pub struct Server {
    pub url: String,
    task: tokio::task::JoinHandle<()>,
}
impl Drop for Server {
    fn drop(&mut self) {
        self.task.abort();
    }
}
/// Serves each route by path prefix; anything else answers `{}`.
pub async fn server(routes: Vec<(&'static str, Vec<u8>)>) -> Server {
    // Accepted sockets inherit a small send buffer; this host's loopback stalls
    // on larger bursts, and a healthy one is simply chattier.
    let socket = tokio::net::TcpSocket::new_v4().unwrap();
    socket.set_send_buffer_size(64 * KB as u32).unwrap();
    socket.bind("127.0.0.1:0".parse().unwrap()).unwrap();
    let listener = socket.listen(16).unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    let routes: Arc<Vec<Route>> = Arc::new(
        routes
            .into_iter()
            .map(|(path, body)| (path, Arc::from(body)))
            .collect(),
    );
    let task = tokio::spawn(async move {
        loop {
            let (mut socket, _) = listener.accept().await.unwrap();
            let routes = routes.clone();
            tokio::spawn(async move {
                let mut raw = vec![];
                let mut buf = [0; 8192];
                while !raw.windows(4).any(|x| x == b"\r\n\r\n") {
                    let n = socket.read(&mut buf).await.unwrap_or(0);
                    if n == 0 {
                        return;
                    }
                    raw.extend_from_slice(&buf[..n]);
                }
                let head = String::from_utf8_lossy(&raw);
                let path = head.split_whitespace().nth(1).unwrap_or("/");
                let body = routes
                    .iter()
                    .find(|(prefix, _)| path.starts_with(prefix))
                    .map(|(_, body)| body.clone())
                    .unwrap_or_else(|| Arc::from(&b"{}"[..]));
                let head = format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                    body.len()
                );
                let _ = socket.write_all(head.as_bytes()).await;
                let _ = socket.write_all(&body).await;
                let _ = socket.shutdown().await;
            });
        }
    });
    Server { url, task }
}

/// A page with no content whose `fetch` performs real HTTP against the loopback server.
pub struct DataSurface {
    url: Mutex<String>,
}
#[async_trait]
impl Surface for DataSurface {
    async fn tree(&self) -> Result<Tree, SurfaceError> {
        Ok(Tree {
            url: self.url.lock().unwrap().clone(),
            ..Default::default()
        })
    }
    async fn brief(&self, _budget: usize) -> Result<String, SurfaceError> {
        Ok(String::new())
    }
    async fn navigate(&self, url: &str) -> Result<(), SurfaceError> {
        *self.url.lock().unwrap() = url.into();
        Ok(())
    }
    async fn click(&self, _r: Ref) -> Result<Effect, SurfaceError> {
        Err(SurfaceError::Action("no controls".into()))
    }
    async fn fill(&self, _r: Ref, _text: &str, _submit: bool) -> Result<Effect, SurfaceError> {
        Err(SurfaceError::Action("no controls".into()))
    }
    async fn select(&self, _r: Ref, _value: &str) -> Result<Effect, SurfaceError> {
        Err(SurfaceError::Action("no controls".into()))
    }
    async fn key(&self, _keys: &str) -> Result<Effect, SurfaceError> {
        Err(SurfaceError::Action("no controls".into()))
    }
    async fn scroll(&self, _dy: i64) -> Result<(), SurfaceError> {
        Ok(())
    }
    async fn settle(&self) -> Result<bool, SurfaceError> {
        Ok(true)
    }
    async fn url(&self) -> Result<String, SurfaceError> {
        Ok(self.url.lock().unwrap().clone())
    }
    async fn fetch(
        &self,
        url: &str,
        method: &str,
        _body: serde_json::Value,
        _headers: serde_json::Value,
        _allow_write: bool,
    ) -> Result<serde_json::Value, SurfaceError> {
        assert_eq!(method, "GET");
        let response = reqwest::get(url)
            .await
            .map_err(|e| SurfaceError::Action(e.to_string()))?;
        let status = response.status().as_u16();
        let text = response
            .text()
            .await
            .map_err(|e| SurfaceError::Action(e.to_string()))?;
        let json: serde_json::Value =
            serde_json::from_str(&text).unwrap_or(serde_json::Value::Null);
        let body = if json.is_null() {
            serde_json::json!(text)
        } else {
            json.clone()
        };
        Ok(
            serde_json::json!({"status":status,"url":url,"body":body,"text":text,"json":json,
            "headers":{"content-type":"application/json"},"content_type":"application/json",
            "truncated":false,"bytes_read":text.len(),"encoding_errors":false,"cookies":"none"}),
        )
    }
}

pub fn executor(url: &str) -> Executor {
    Executor::new(Arc::new(DataSurface {
        url: Mutex::new(url.to_owned()),
    }))
    .with_sdk(None)
    .with_task("first widget")
}
