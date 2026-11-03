//! Mechanism tests only: disposable headless Chrome, no models or real sites.
#[path = "../src/profile.rs"]
mod profile;
#[path = "../src/surface.rs"]
mod surface;

use bdu_cdp::Browser;
use bdu_core::{Surface, Target};
use std::{
    sync::Arc,
    time::{Duration, Instant},
};
use surface::ChromeSurface;
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpListener,
};

async fn fixture() -> anyhow::Result<(
    Arc<Browser>,
    ChromeSurface,
    String,
    tokio::task::JoinHandle<()>,
)> {
    let listener = TcpListener::bind("127.0.0.1:0").await?;
    let origin = format!("http://{}", listener.local_addr()?);
    let server = tokio::spawn(async move {
        while let Ok((mut socket, _)) = listener.accept().await {
            tokio::spawn(async move {
                let mut buf = [0; 4096];
                let n = socket.read(&mut buf).await.unwrap_or(0);
                let data = String::from_utf8_lossy(&buf[..n]).starts_with("GET /data ");
                if data {
                    tokio::time::sleep(Duration::from_millis(600)).await;
                }
                let body = if data {
                    "Actual products"
                } else {
                    "<!doctype html><title>Read fixture</title><main><h1>Ready</h1></main>"
                };
                let reply = format!("HTTP/1.1 200 OK\r\nContent-Type: text/html\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len());
                let _ = socket.write_all(reply.as_bytes()).await;
            });
        }
    });
    let browser = Arc::new(Browser::connect(&std::env::var("BDU_CDP")?).await?);
    let id = browser.new_target("about:blank", true).await?;
    let s = ChromeSurface::attach(&browser, &id, false).await?;
    s.navigate(&origin).await?;
    s.settle().await?;
    Ok((browser, s, id, server))
}

async fn changing(script: &str, expected: &str, min_ms: u128) -> anyhow::Result<()> {
    let (browser, s, id, server) = fixture().await?;
    let result = async {
        s.page.eval(script).await?;
        let start = Instant::now();
        s.read_ready(None).await?;
        assert!(
            start.elapsed().as_millis() >= min_ms,
            "returned before data and quiet window"
        );
        assert!(start.elapsed() < Duration::from_secs(5));
        assert!(s.tree().await?.root.text().contains(expected));
        Ok::<_, anyhow::Error>(())
    }
    .await;
    browser.close_target(&id).await?;
    server.abort();
    result
}

#[tokio::test]
#[ignore = "disposable headless Chrome only"]
async fn route_data_after_600ms() -> anyhow::Result<()> {
    changing(
        r#"(() => {
      document.querySelector('main').textContent='Loading';
      history.pushState({}, '', '/route');
      fetch('/data').then(r=>r.text()).then(t=>document.querySelector('main').textContent=t);
      return true;
    })()"#,
        "Actual products",
        850,
    )
    .await
}

#[tokio::test]
#[ignore = "disposable headless Chrome only"]
async fn skeleton_swaps_to_content() -> anyhow::Result<()> {
    changing(
        r#"(() => {
      document.querySelector('main').innerHTML='<div class="skeleton" style="width:180px;height:20px;background:#ccc"> </div>';
      setTimeout(()=>document.querySelector('main').innerHTML='<h1>Actual content</h1>',600);
      return true;
    })()"#,
        "Actual content",
        850,
    )
    .await
}

#[tokio::test]
#[ignore = "disposable headless Chrome only"]
async fn aria_busy_toggles() -> anyhow::Result<()> {
    changing(
        r#"(() => {
      const main=document.querySelector('main');
      main.setAttribute('aria-busy','true');
      setTimeout(()=>{main.setAttribute('aria-busy','false');main.textContent='Finished';},600);
      return true;
    })()"#,
        "Finished",
        850,
    )
    .await
}

#[tokio::test]
#[ignore = "disposable headless Chrome only"]
async fn never_finishing_spinner_fails_closed() -> anyhow::Result<()> {
    let (browser, s, id, server) = fixture().await?;
    let result = async {
        s.page
            .eval("document.querySelector('main').innerHTML='<div role=progressbar>Working</div>'")
            .await?;
        let start = Instant::now();
        let error = s.read_ready(None).await.unwrap_err().to_string();
        assert!(
            error.contains("5000 ms") && error.contains("progressbar"),
            "{error}"
        );
        assert!(start.elapsed() >= Duration::from_secs(5));
        assert!(start.elapsed() < Duration::from_secs(7));
        let brief_start = Instant::now();
        let brief = s.verified_brief(1500).await?;
        eprintln!(
            "post-cap brief: {:.3} ms",
            brief_start.elapsed().as_secs_f64() * 1000.0
        );
        assert!(
            brief_start.elapsed() < Duration::from_secs(3),
            "deopt brief repeated the full cap"
        );
        assert!(brief.starts_with("READ NOT READY:"), "{brief}");
        assert!(
            !brief.contains("Working"),
            "busy shell leaked into brief: {brief}"
        );
        // A new action must not inherit the previous read's failed budget.
        s.page
            .eval(
                r#"(() => {
          const main=document.querySelector('main');
          const button=document.createElement('button');
          button.textContent='Continue';
          button.onclick=()=>{
            main.textContent='Loading';
            setTimeout(()=>main.textContent='After action',600);
          };
          main.replaceChildren(button);
          return true;
        })()"#,
            )
            .await?;
        // The fixture mutated the DOM outside Surface, so invalidate its cached tree.
        s.settle().await?;
        let tree = s.tree().await?;
        let button = tree
            .root
            .walk()
            .find(|n| n.role == "button" && n.name == "Continue")
            .unwrap()
            .r#ref;
        s.click(button).await?;
        let next = s.verified_brief(1500).await?;
        assert!(
            next.contains("After action"),
            "new action skipped its wait: {next}"
        );
        assert!(!next.contains("READ NOT READY"));
        Ok::<_, anyhow::Error>(())
    }
    .await;
    browser.close_target(&id).await?;
    server.abort();
    result
}

#[tokio::test]
#[ignore = "disposable headless Chrome only"]
async fn scoped_read_ignores_other_landmark_and_hidden_loading() -> anyhow::Result<()> {
    let (browser, s, id, server) = fixture().await?;
    let result = async {
        s.page.eval("document.body.innerHTML='<main aria-label=Answer>Answer<div hidden>Loading</div><div style=opacity:0><span>Loading</span></div><div class=placeholder style=height:0></div></main><aside><div role=progressbar>Loading</div></aside>'").await?;
        let target = Target { role: "main".into(), name: "Answer".into(), ..Default::default() };
        s.read_ready(Some(&target)).await?;
        Ok::<_, anyhow::Error>(())
    }.await;
    browser.close_target(&id).await?;
    server.abort();
    result
}

#[tokio::test]
#[ignore = "disposable headless Chrome only"]
async fn read_all_waits_for_matches_across_landmarks() -> anyhow::Result<()> {
    let (browser, s, id, server) = fixture().await?;
    let result = async {
        s.page.eval(r#"(() => {
          document.body.innerHTML='<main><article>First answer</article></main><section><article aria-busy=true>Loading</article></section>';
          setTimeout(()=>{const a=document.querySelector('section article');a.textContent='Second answer';a.setAttribute('aria-busy','false');},600);
          return true;
        })()"#).await?;
        let start = Instant::now();
        let target = Target {role:"article".into(),..Default::default()};
        s.read_ready_all(Some(&target)).await?;
        assert!(start.elapsed().as_millis() >= 850);
        assert!(s.tree().await?.root.text().contains("Second answer"));
        Ok::<_,anyhow::Error>(())
    }.await;
    browser.close_target(&id).await?;
    server.abort();
    result
}
