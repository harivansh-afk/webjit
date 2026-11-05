use super::*;
use tokio::io::{AsyncReadExt, AsyncWriteExt};

#[tokio::test]
#[ignore = "requires disposable headless Chromium at WEBJIT_CDP; no model calls"]
async fn navigation_policy_and_error_landings() -> Result<()> {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
    let root = format!("http://{}/", listener.local_addr()?);
    let server = tokio::spawn(async move {
        while let Ok((mut socket, _)) = listener.accept().await {
            tokio::spawn(async move {
                let mut buf = [0; 4096];
                let n = socket.read(&mut buf).await.unwrap_or(0);
                let request = String::from_utf8_lossy(&buf[..n]);
                let path = request.split_whitespace().nth(1).unwrap_or("/");
                let status = match path {
                    "/missing" => 404,
                    "/unavailable" => 503,
                    _ => 200,
                };
                let body = match path {
                    "/" => "<title>Home</title><main><a href='/known'>Known</a><a href='/missing'>Missing</a><a href='/unavailable'>Unavailable</a><a href='/heading'>Heading</a><a href='/title'>Title</a><a href='/iframe'>Frame</a><a href='/read-only'>Read only</a><a href='/redirect'>Redirect</a></main>",
                    "/heading" => "<title>Ordinary</title><main><h1>No longer available</h1></main>",
                    "/title" => "<title>Page Not Found</title><main>Empty</main>",
                    "/iframe" => "<title>Healthy</title><main><h1>Welcome</h1><iframe src='/missing'></iframe><img src='/unavailable'></main>",
                    _ => "<title>Ordinary</title><main><h1>Welcome</h1>Content</main>",
                };
                let response = if path == "/redirect" {
                    "HTTP/1.1 302 Found\r\nLocation: /missing\r\nContent-Length: 0\r\nConnection: close\r\n\r\n".to_string()
                } else {
                    format!("HTTP/1.1 {status} Test\r\nContent-Type: text/html\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len())
                };
                let _ = socket.write_all(response.as_bytes()).await;
            });
        }
    });
    let browser = Arc::new(Browser::connect(&std::env::var("WEBJIT_CDP")?).await?);
    let id = browser.new_target("about:blank", false).await?;
    let result: Result<()> = async {
        let surface = Arc::new(ChromeSurface::attach(&browser, &id, false).await?);
        surface.navigate(&root).await?;
        surface.settle().await?;
        let mut exec = Executor::new(surface.clone()).with_navigation_policy(Some(&root));
        // Only links emitted in the brief are allowed, not all nodes in its backing tree.
        exec.remember_brief(&format!("url {root}\ne1 link Known -> /known"))
            .await?;
        for url in [
            format!("{root}read-only"),
            "https://other.invalid/".into(),
            format!("{root}guessed"),
        ] {
            let o = exec
                .run(
                    &parse(&format!("navigate {url}\nreturn bad"))?,
                    HashMap::new(),
                )
                .await;
            assert_eq!(o.status, Status::Deopt);
            assert!(o.reason.contains("that address was not seen on the site"));
            assert_eq!(surface.url().await?, root);
        }
        let o = exec
            .run(
                &parse(&format!("navigate {root}x/../known\nreturn known"))?,
                HashMap::new(),
            )
            .await;
        assert_eq!(o.status, Status::Done, "{}", o.reason);
        // Start another goal run so a failure brief cannot supply these read-only links.
        let mut exec = Executor::new(surface.clone()).with_navigation_policy(Some(&root));
        let o = exec
            .run(
                &parse(&format!("navigate {root}\nread lines links = main"))?,
                HashMap::new(),
            )
            .await;
        assert!(o.vars["links"].contains("read-only"));
        let o = exec
            .run(
                &parse(&format!("navigate {root}read-only\nreturn read"))?,
                HashMap::new(),
            )
            .await;
        assert_eq!(o.status, Status::Done, "{}", o.reason);
        // Both navigate and URL-changing click stop before a read/return, including
        // HTTP errors with innocent titles, soft errors and redirected HTTP errors.
        for (path, name) in [
            ("missing", "Missing"),
            ("unavailable", "Unavailable"),
            ("heading", "Heading"),
            ("title", "Title"),
            ("redirect", "Redirect"),
        ] {
            for click in [false, true] {
                let operation = if click {
                    format!("click link \"{name}\"")
                } else {
                    format!("navigate {root}{path}")
                };
                let o = exec
                    .run(
                        &parse(&format!(
                            "navigate {root}\n{operation}\nread bad = main\nreturn bad"
                        ))?,
                        HashMap::new(),
                    )
                    .await;
                assert_eq!(o.status, Status::Deopt, "{operation}");
                assert!(
                    o.reason.starts_with("landed on an error page ("),
                    "{operation}: {}",
                    o.reason
                );
                assert!(!o.vars.contains_key("bad"));
            }
        }
        let o = exec
            .run(
                &parse(&format!(
                    "navigate {root}iframe\nread good = main\nreturn healthy"
                ))?,
                HashMap::new(),
            )
            .await;
        assert_eq!(o.status, Status::Done, "{}", o.reason);
        // A previous HTTP failure cannot poison the next successful document.
        let o = exec
            .run(
                &parse(&format!("navigate {root}known\nreturn healthy"))?,
                HashMap::new(),
            )
            .await;
        assert_eq!(o.status, Status::Done, "{}", o.reason);
        Ok(())
    }
    .await;
    browser.close_target(&id).await?;
    server.abort();
    result
}
