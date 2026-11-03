//! Deterministic CDP regressions; only opens/closes the requested `speed` session.
use bdu_cdp::Browser;
use serde_json::Value;
use std::process::{Command, Output};
use std::time::{Duration, Instant};
use tokio::io::{AsyncReadExt, AsyncWriteExt};

fn command(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_bdu"))
        .args(["--session", "speed", "--profile", "--json"])
        .args(args)
        .output()
        .unwrap()
}
fn ok(args: &[&str]) -> Value {
    let output = command(args);
    assert!(
        output.status.success(),
        "{args:?}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    eprintln!("{args:?}: {}", String::from_utf8_lossy(&output.stderr));
    serde_json::from_slice(&output.stdout).unwrap()
}
fn fast_command(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_bdu"))
        .args(["--session", "speed", "--profile", "--json"])
        .args(args)
        .env("BDU_SETTLE_FAST", "1")
        .output()
        .unwrap()
}
fn fast_ok(args: &[&str]) -> Value {
    let output = fast_command(args);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    serde_json::from_slice(&output.stdout).unwrap()
}
struct Close;
impl Drop for Close {
    fn drop(&mut self) {
        command(&["close"]);
    }
}

#[tokio::test(flavor = "multi_thread")]
#[ignore = "requires exclusive access to BDU_SESSION=speed on BDU_CDP"]
async fn background_frames_scoped_mutations_and_delayed_navigation() -> anyhow::Result<()> {
    let _close = Close;
    let html = r#"<!doctype html><title>Scoped quiet</title>
      <main><button onclick="this.textContent='Clicked'">Click me</button>
      <button id=moving onclick="this.dataset.x=this.getBoundingClientRect().x">Moving</button>
      <p id=content>Before</p><p aria-live=polite id=ticker>0</p></main><aside id=outside>0</aside>
      <script>
        requestAnimationFrame=()=>0;
        setInterval(()=>{ticker.textContent=Date.now();outside.textContent=Date.now();
          document.head.dataset.tick=Date.now()},20);
        setTimeout(()=>content.textContent='Ready',200);
      </script>"#;
    let encoded: String = html.bytes().map(|b| format!("%{b:02X}")).collect();
    let url = format!("data:text/html,{encoded}");
    let start = Instant::now();
    let opened = fast_ok(&["--background", "open", &url]);
    assert_eq!(opened["quiet"], true);
    assert!(
        start.elapsed() < Duration::from_millis(1300),
        "ignored tickers or rAF blocked quiet"
    );
    let output = fast_command(&["click", "button \"Click me\""]);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let clicked: Value = serde_json::from_slice(&output.stdout)?;
    assert_eq!(clicked["effect"]["dom_mutated"], true);
    // Chrome itself can delay Input dispatch acknowledgements in hidden tabs.
    // Assert the geometry wait specifically, independently of that CDP latency.
    let stable_ms: f64 = String::from_utf8_lossy(&output.stderr)
        .lines()
        .filter_map(|line| {
            let parts: Vec<_> = line.split_whitespace().collect();
            (parts.len() == 3 && parts[2] == "stable").then(|| parts[1].parse::<f64>().unwrap())
        })
        .sum();
    assert!(
        stable_ms > 40.0 && stable_ms < 400.0,
        "quad stability took {stable_ms} ms"
    );
    assert_eq!(clicked["quiet"], true);
    let browser = Browser::connect(&std::env::var("BDU_CDP")?).await?;
    let target = browser
        .targets()
        .await?
        .into_iter()
        .find(|t| t.url == url)
        .unwrap();
    let page = browser.attach(&target.id).await?;
    assert_eq!(page.eval("content.textContent").await?, "Ready");
    assert_eq!(
        page.eval("document.querySelector('button').textContent")
            .await?,
        "Clicked"
    );
    page.eval("moving.style.position='relative'").await?;
    let initial_x = page
        .eval("moving.getBoundingClientRect().x")
        .await?
        .as_f64()
        .unwrap();
    // Drive geometry from CDP, independently of the real window's native animation
    // clock (which may pause whenever another tab takes focus).
    let moving_page = page.clone();
    let motion = tokio::spawn(async move {
        for x in (10..=120).step_by(10) {
            moving_page
                .eval(&format!(
                    "moving.style.left='{x}px'; moving.getBoundingClientRect().x"
                ))
                .await?;
            tokio::time::sleep(Duration::from_millis(15)).await;
        }
        Ok::<_, anyhow::Error>(())
    });
    tokio::task::spawn_blocking(|| fast_ok(&["click", "button \"Moving\""])).await?;
    motion.await??;
    let landed_x = page
        .eval("Number(moving.dataset.x)")
        .await?
        .as_f64()
        .unwrap();
    assert!(
        landed_x - initial_x >= 119.0,
        "clicked moving target at {landed_x}, initial quad x was {initial_x}"
    );
    let strict = Command::new(env!("CARGO_BIN_EXE_bdu"))
        .args(["--session", "speed", "--json", "settle"])
        .env_remove("BDU_SETTLE_FAST")
        .env("BDU_SETTLE_MAX_MS", "450")
        .output()?;
    assert_eq!(
        serde_json::from_slice::<Value>(&strict.stdout)?["quiet"],
        false
    );

    let timed_out = Command::new(env!("CARGO_BIN_EXE_bdu"))
        .args([
            "--session",
            "speed",
            "--profile",
            "--json",
            "--background",
            "click",
            "button \"Clicked\"",
        ])
        .env_remove("BDU_SETTLE_FAST")
        .env("BDU_SETTLE_MAX_MS", "450")
        .output()?;
    assert!(
        timed_out.status.success(),
        "{}",
        String::from_utf8_lossy(&timed_out.stderr)
    );
    assert_eq!(
        serde_json::from_slice::<Value>(&timed_out.stdout)?["quiet"],
        false
    );
    let settles = String::from_utf8_lossy(&timed_out.stderr)
        .lines()
        .filter(|l| l.split_whitespace().last() == Some("settle"))
        .count();
    assert_eq!(
        settles, 1,
        "the immediate observation repeated a timed-out settle"
    );

    // Start navigation late in the response window, then delay its commit. An old
    // complete document must not be mistaken for the destination while it is pending.
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
    let addr = listener.local_addr()?;
    let server = tokio::spawn(async move {
        loop {
            let Ok((mut socket, _)) = listener.accept().await else {
                break;
            };
            tokio::spawn(async move {
                let mut buf = [0; 4096];
                let n = socket.read(&mut buf).await.unwrap_or(0);
                let request = String::from_utf8_lossy(&buf[..n]);
                let body = if request.starts_with("GET /next ") {
                    tokio::time::sleep(Duration::from_millis(550)).await;
                    "<title>Destination</title><main>New page</main>"
                } else {
                    "<title>Origin</title><main><button onclick=\"setTimeout(()=>location.href='/next',220)\">Go next</button></main>"
                };
                let response = format!("HTTP/1.1 200 OK\r\nContent-Type: text/html\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len());
                let _ = socket.write_all(response.as_bytes()).await;
            });
        }
    });
    let origin = format!("http://{addr}/");
    fast_ok(&["open", &origin]);
    let clicked = fast_ok(&["click", "button \"Go next\""]);
    server.abort();
    assert_eq!(clicked["effect"]["navigation_started"], true);
    assert_eq!(clicked["url"], format!("http://{addr}/next"));
    assert_eq!(fast_ok(&["get", "title"])["title"], "Destination");
    Ok(())
}

#[tokio::test(flavor = "multi_thread")]
#[ignore = "requires exclusive access to BDU_SESSION=speed on BDU_CDP"]
async fn click_below_fold_uses_document_coordinates_for_hit_test() -> anyhow::Result<()> {
    let _close = Close;
    let html = r#"<!doctype html><title>Below-fold target</title>
      <main style="height:4500px"><button style="position:absolute;top:3000px;left:100px"
      onclick="this.dataset.clicked='yes'"><span>Deep target</span></button></main>"#;
    let encoded: String = html.bytes().map(|b| format!("%{b:02X}")).collect();
    let url = format!("data:text/html,{encoded}");
    ok(&["open", &url]);
    let clicked = ok(&["click", "button \"Deep target\""]);
    assert_eq!(clicked["effect"]["dom_mutated"], true);
    let browser = Browser::connect(&std::env::var("BDU_CDP")?).await?;
    let target = browser
        .targets()
        .await?
        .into_iter()
        .find(|t| t.url == url)
        .unwrap();
    let page = browser.attach(&target.id).await?;
    assert!(page.eval("scrollY").await?.as_f64().unwrap() > 2000.0);
    assert_eq!(
        page.eval("document.querySelector('button').dataset.clicked")
            .await?,
        "yes"
    );
    Ok(())
}

#[tokio::test(flavor = "multi_thread")]
#[ignore = "requires exclusive access to BDU_SESSION=speed on BDU_CDP"]
async fn navigation_waits_for_deferred_content_beyond_in_page_cap() -> anyhow::Result<()> {
    let _close = Close;
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
    let addr = listener.local_addr()?;
    let server = tokio::spawn(async move {
        loop {
            let Ok((mut socket, _)) = listener.accept().await else {
                break;
            };
            tokio::spawn(async move {
                let mut buf = [0; 4096];
                let n = socket.read(&mut buf).await.unwrap_or(0);
                let request = String::from_utf8_lossy(&buf[..n]);
                let (kind, body) = if request.starts_with("GET /slow.js ") {
                    tokio::time::sleep(Duration::from_millis(1900)).await;
                    ("text/javascript", "document.querySelector('main').innerHTML='<button onclick=\"this.dataset.clicked=1\">Loaded target</button>'")
                } else if request.starts_with("GET /delayed ") {
                    ("text/html", "<title>Delayed content</title><main></main><script src=/slow.js defer></script>")
                } else {
                    (
                        "text/html",
                        "<main><a href=/delayed>Load slow page</a></main>",
                    )
                };
                let response = format!("HTTP/1.1 200 OK\r\nContent-Type: {kind}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len());
                let _ = socket.write_all(response.as_bytes()).await;
            });
        }
    });
    ok(&["open", &format!("http://{addr}/")]);
    let start = Instant::now();
    let clicked = ok(&["click", "link \"Load slow page\""]);
    // The default navigation cap is 2 s, so a 1.9 s deferred script may
    // consume the entire budget before a 300 ms content window. Content is
    // still available for the immediately following action.
    assert!(clicked["quiet"].is_boolean());
    assert!(start.elapsed() >= Duration::from_millis(1900));
    // No retry or explicit wait between navigation and the first action.
    let loaded = ok(&["click", "button \"Loaded target\""]);
    server.abort();
    assert_eq!(loaded["effect"]["dom_mutated"], true);
    Ok(())
}

#[tokio::test(flavor = "multi_thread")]
#[ignore = "requires exclusive access to BDU_SESSION=speed on BDU_CDP"]
async fn navigation_handoff_does_not_wait_for_ads_or_endless_content() -> anyhow::Result<()> {
    let _close = Close;
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
    let addr = listener.local_addr()?;
    let server = tokio::spawn(async move {
        loop {
            let Ok((mut socket, _)) = listener.accept().await else {
                break;
            };
            tokio::spawn(async move {
                let mut buf = [0; 4096];
                let n = socket.read(&mut buf).await.unwrap_or(0);
                let request = String::from_utf8_lossy(&buf[..n]);
                let body = if request.starts_with("GET /ad ") {
                    tokio::time::sleep(Duration::from_millis(2800)).await;
                    "ad"
                } else if request.starts_with("GET /data ") {
                    tokio::time::sleep(Duration::from_millis(600)).await;
                    "Route data ready"
                } else if request.starts_with("GET /spa-ready ") {
                    "<main><a href=/routed-ready onclick=\"event.preventDefault();history.pushState({},'',this.href);m.textContent='Loading';fetch('/data').then(r=>r.text()).then(t=>m.textContent=t)\">Data route</a><p id=m>Initial</p></main>"
                } else if request.starts_with("GET /spa ") {
                    "<main><a href=/routed onclick=\"event.preventDefault();history.pushState({},'',this.href);fetch('/ad')\">SPA route</a></main>"
                } else if request.starts_with("GET /commit ") {
                    tokio::time::sleep(Duration::from_millis(2500)).await;
                    "<main>Late commit</main>"
                } else if request.starts_with("GET /ticker ") {
                    "<main id=m>Tick</main><script>setInterval(()=>m.textContent=Date.now(),20)</script>"
                } else {
                    "<title>Usable before load</title><main><button onclick=\"this.dataset.clicked=1\">Ready</button><a href=/commit>Slow commit</a></main><img src=/ad>"
                };
                let response = format!("HTTP/1.1 200 OK\r\nContent-Type: text/html\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len());
                let _ = socket.write_all(response.as_bytes()).await;
            });
        }
    });
    let start = Instant::now();
    assert_eq!(ok(&["open", &format!("http://{addr}/")])["quiet"], true);
    assert!(
        start.elapsed() < Duration::from_millis(2200),
        "waited for slow ad load"
    );
    let browser = Browser::connect(&std::env::var("BDU_CDP")?).await?;
    let target = browser
        .targets()
        .await?
        .into_iter()
        .find(|t| t.url == format!("http://{addr}/"))
        .unwrap();
    let page = browser.attach(&target.id).await?;
    assert_eq!(page.eval("document.readyState").await?, "interactive");
    assert!(ok(&["snapshot", "--full"])["text"]
        .as_str()
        .unwrap()
        .contains("Ready"));
    command(&["close"]);
    let start = Instant::now();
    let strict = Command::new(env!("CARGO_BIN_EXE_bdu"))
        .args([
            "--session",
            "speed",
            "--json",
            "open",
            &format!("http://{addr}/strict"),
        ])
        .env("BDU_SETTLE_STRICT", "1")
        .output()?;
    assert!(
        strict.status.success(),
        "{}",
        String::from_utf8_lossy(&strict.stderr)
    );
    assert!(
        start.elapsed() >= Duration::from_millis(2800),
        "strict skipped load"
    );
    let bounded_output = command(&["click", "link \"Slow commit\""]);
    assert!(bounded_output.status.success());
    let bounded: Value = serde_json::from_slice(&bounded_output.stdout)?;
    assert_eq!(
        bounded["quiet"], false,
        "uncommitted navigation asserted quiet"
    );
    let settle_ms: f64 = String::from_utf8_lossy(&bounded_output.stderr)
        .lines()
        .filter_map(|line| {
            let parts: Vec<_> = line.split_whitespace().collect();
            (parts.len() == 3 && parts[2] == "settle").then(|| parts[1].parse::<f64>().unwrap())
        })
        .sum();
    assert!(
        (2000.0..2100.0).contains(&settle_ms),
        "uncommitted navigation barrier took {settle_ms} ms"
    );
    ok(&["open", &format!("http://{addr}/spa")]);
    let start = Instant::now();
    let routed = ok(&["click", "link \"SPA route\""]);
    assert_eq!(
        routed["quiet"], false,
        "pending route data must cap rather than assert quiet"
    );
    assert!(routed["url"].as_str().unwrap().ends_with("/routed"));
    assert!(
        // Include process startup, input dispatch and scheduler overhead. A full
        // fetch drain plus content quiet would exceed 3.1 s; quiet=false above
        // independently proves this was a capped handoff.
        start.elapsed() < Duration::from_millis(2800),
        "SPA route drained pending fetch"
    );
    ok(&["open", &format!("http://{addr}/spa-ready")]);
    let start = Instant::now();
    let routed = ok(&["click", "link \"Data route\""]);
    assert_eq!(routed["quiet"], true);
    assert!(
        start.elapsed() >= Duration::from_millis(850),
        "returned a stable loading shell before route data"
    );
    assert!(
        start.elapsed() < Duration::from_millis(2200),
        "route data exceeded the handoff budget"
    );
    assert!(ok(&["snapshot", "--full"])["text"]
        .as_str()
        .unwrap()
        .contains("Route data ready"));
    let start = Instant::now();
    assert_eq!(
        ok(&["open", &format!("http://{addr}/ticker")])["quiet"],
        false
    );
    assert!(
        start.elapsed() < Duration::from_millis(2400),
        "content churn exceeded navigation cap"
    );
    server.abort();
    Ok(())
}
