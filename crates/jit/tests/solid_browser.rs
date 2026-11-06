//! Explicit live acceptance. All tests require WEBJIT_CDP on an isolated stock Chromium.
mod common;
use anyhow::{anyhow, Result};
use common::Temp;
use serde_json::{json, Value};
use std::sync::{
    atomic::{AtomicUsize, Ordering},
    Arc,
};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use webjit_core::{Effect, Ref, Surface, SurfaceError, Tree};
use webjit_program::{Executor, Status};

struct Live(webjit_cdp::Page);
fn error(e: impl ToString) -> SurfaceError {
    SurfaceError::Action(e.to_string())
}
#[async_trait::async_trait]
impl Surface for Live {
    async fn tree(&self) -> Result<Tree, SurfaceError> {
        Ok(Tree {
            url: self.url().await?,
            ..Default::default()
        })
    }
    async fn url(&self) -> Result<String, SurfaceError> {
        Ok(self
            .0
            .eval("location.href")
            .await
            .map_err(error)?
            .as_str()
            .unwrap_or("")
            .into())
    }
    async fn brief(&self, _: usize) -> Result<String, SurfaceError> {
        Ok("live acceptance".into())
    }
    async fn settle(&self) -> Result<bool, SurfaceError> {
        Ok(true)
    }
    async fn js(&self, expression: &str) -> Result<Value, SurfaceError> {
        self.0.js(expression).await.map_err(error)
    }
    async fn navigate(&self, url: &str) -> Result<(), SurfaceError> {
        navigate(&self.0, url).await.map_err(error)
    }
    async fn fetch(
        &self,
        url: &str,
        method: &str,
        body: Value,
        headers: Value,
        allow: bool,
    ) -> Result<Value, SurfaceError> {
        self.sdk_fetch(url, method, body, headers, json!({"allow_write":allow}))
            .await
    }
    async fn sdk_fetch(
        &self,
        url: &str,
        method: &str,
        body: Value,
        headers: Value,
        options: Value,
    ) -> Result<Value, SurfaceError> {
        let allowed = self
            .0
            .conn
            .recording
            .lock()
            .unwrap()
            .observed_origins(&self.0.session);
        webjit_program::sdk_fetch::fetch(
            &self.0,
            url,
            method,
            body,
            headers,
            options["allow_write"].as_bool().unwrap_or(false),
            allowed,
            options,
        )
        .await
        .map_err(error)
    }
    async fn click(&self, _: Ref) -> Result<Effect, SurfaceError> {
        unreachable!()
    }
    async fn fill(&self, _: Ref, _: &str, _: bool) -> Result<Effect, SurfaceError> {
        unreachable!()
    }
    async fn select(&self, _: Ref, _: &str) -> Result<Effect, SurfaceError> {
        unreachable!()
    }
    async fn key(&self, _: &str) -> Result<Effect, SurfaceError> {
        unreachable!()
    }
    async fn scroll(&self, _: i64) -> Result<(), SurfaceError> {
        unreachable!()
    }
}
async fn navigate(page: &webjit_cdp::Page, url: &str) -> Result<()> {
    let nav = page.cmd("Page.navigate", json!({"url":url})).await?;
    if nav["errorText"].is_string() {
        return Err(anyhow!("navigation {url}: {}", nav["errorText"]));
    }
    for _ in 0..200 {
        if page.eval("document.readyState").await? == "complete" {
            page.conn.flush_recording().await;
            return Ok(());
        }
        tokio::time::sleep(std::time::Duration::from_millis(50)).await;
    }
    Err(anyhow!("navigation deadline for {url}"))
}
async fn tab() -> Result<(webjit_cdp::Browser, webjit_cdp::Page)> {
    let browser = webjit_cdp::Browser::connect(&std::env::var("WEBJIT_CDP")?).await?;
    let id = browser.new_target("about:blank", true).await?;
    let page = browser.attach(&id).await?;
    Ok((browser, page))
}
fn rows(page: &webjit_cdp::Page) -> Vec<Value> {
    webjit_jit::collect::records(&page.conn)
        .into_iter()
        .filter(|r| r["session"] == page.session)
        .collect()
}
fn invocation(e: &Value) -> String {
    format!(
        "site.{}({})",
        e["function"].as_str().unwrap(),
        e["params"]
            .as_array()
            .unwrap()
            .iter()
            .map(|p| webjit_jit::naming::repr(
                &webjit_jit::pagination::cast(&p["example"], p["type"].as_str().unwrap())
                    .unwrap_or(p["example"].clone())
            ))
            .collect::<Vec<_>>()
            .join(", ")
    )
}

#[tokio::test]
#[ignore = "public Wikipedia search; WEBJIT_CDP must be disposable stock Chromium"]
async fn wikipedia_first_brief_and_same_visit_program() -> Result<()> {
    let (browser, page) = tab().await?;
    let tmp = Temp::new();
    let url =
        "https://en.wikipedia.org/w/index.php?title=Special%3ASearch&search=Rust+programming&ns0=1";
    let result=async {
        navigate(&page,url).await?;
        let recorded=rows(&page);
        println!("FIRST_VISIT url={} responses={}",page.eval("location.href").await?,json!(recorded.iter().map(|r|json!({"url":r["request"]["url"],"status":r["response"]["status"],"bytes":r["response"]["body"].as_str().map(str::len),"truncated":r["response"]["body_truncated"]})).collect::<Vec<_>>()));
        let start=std::time::Instant::now();
        let brief=webjit_jit::brief_section_at(&tmp.0,url,&recorded,6000);
        println!("FIRST_BRIEF compile_ms={:.3}\n{brief}",start.elapsed().as_secs_f64()*1000.0);
        assert!(brief.starts_with("sdk:"),"no first-visit SDK: {brief}");
        let sdk=webjit_program::sdk::Sdk::load(&tmp.0,url).map_err(anyhow::Error::msg)?.unwrap();
        let e=sdk.endpoints.iter().find(|e|e["generated"]==true).unwrap();
        let program=format!("rows = {}\nassert len(rows) > 0\nassert 'Wikipedia' in rows[0]['title']\ndone(rows[0]['title'])",invocation(e));
        let result=Executor::new(Arc::new(Live(page.clone()))).with_sdk(Some(sdk)).run_python(&program).await;
        println!("PROGRAM\n{program}\nRESULT status={:?} answer={} reason={}",result.status,result.answer,result.reason);
        assert_eq!(result.status,Status::Done,"{}",result.reason);Ok(())
    }.await;
    browser.close_target(&page.target).await?;
    result
}

struct Spa {
    url: String,
    token: Arc<AtomicUsize>,
    hits: Arc<AtomicUsize>,
    task: tokio::task::JoinHandle<()>,
}
impl Drop for Spa {
    fn drop(&mut self) {
        self.task.abort();
    }
}
async fn spa() -> Result<Spa> {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
    let url = format!("http://{}", listener.local_addr()?);
    let token = Arc::new(AtomicUsize::new(1));
    let hits = Arc::new(AtomicUsize::new(0));
    let t = token.clone();
    let h = hits.clone();
    let task = tokio::spawn(async move {
        loop {
            let (mut s, _) = listener.accept().await.unwrap();
            let t = t.clone();
            let h = h.clone();
            tokio::spawn(async move {
                let mut bytes = [0; 16384];
                let n = s.read(&mut bytes).await.unwrap_or(0);
                let raw = String::from_utf8_lossy(&bytes[..n]);
                let lower = raw.to_ascii_lowercase();
                let path = raw.split_whitespace().nth(1).unwrap_or("");
                let (status,mime,extra,body)=match path {
            "/"=>(200,"text/html","",r#"<main>SPA fixture</main><script>localStorage.setItem('access_token','token-1');window.credentialSlot='access_token';const nativeFetch=window.fetch.bind(window);window.fetch=(url,options={})=>nativeFetch(url,{...options,headers:{...options.headers,Authorization:'Bearer '+localStorage.getItem(window.credentialSlot),'X-Requested-With':'XMLHttpRequest'}});fetch('/items').then(r=>r.json()).then(r=>document.querySelector('main').textContent=r.items[0].title)</script>"#.to_owned()),
            "/items"=>{let revision=t.load(Ordering::SeqCst);let n=h.fetch_add(1,Ordering::SeqCst)+1;if lower.contains(&format!("authorization: bearer token-{revision}\r\n")){(200,"application/json","",json!({"items":[{"title":"SPA item","revision":revision,"request":n}]}).to_string())}else{(401,"application/json","",json!({"error":"expired bearer"}).to_string())}},
            "/seed"=>(200,"application/json","Set-Cookie: coherence=process; HttpOnly; SameSite=Strict; Path=/\r\n",json!({"seeded":true}).to_string()),
            "/cookie"=>(200,"application/json","",json!({"coherent":lower.contains("coherence=process")}).to_string()),
            _=>(404,"text/plain","","missing".into())
        };
                let reply=format!("HTTP/1.1 {status} Test\r\nContent-Type: {mime}\r\n{extra}Content-Length: {}\r\nConnection: close\r\n\r\n{body}",body.len());
                let _ = s.write_all(reply.as_bytes()).await;
            });
        }
    });
    Ok(Spa {
        url,
        token,
        hits,
        task,
    })
}
#[tokio::test]
#[ignore = "local bearer SPA; WEBJIT_CDP must be disposable stock Chromium"]
async fn bearer_storage_replay_then_token_refresh() -> Result<()> {
    let spa = spa().await?;
    let (browser, page) = tab().await?;
    let tmp = Temp::new();
    let result = async {
        navigate(&page, &spa.url).await?;
        for _ in 0..100 {
            if page
                .eval("document.querySelector('main').textContent")
                .await?
                == "SPA item"
            {
                break;
            }
            tokio::time::sleep(std::time::Duration::from_millis(20)).await;
        }
        page.conn.flush_recording().await;
        let brief = webjit_jit::brief_section_at(&tmp.0, &spa.url, &rows(&page), 3000);
        println!("FIRST_BRIEF\n{brief}");
        let sdk = webjit_program::sdk::Sdk::load(&tmp.0, &spa.url)
            .map_err(anyhow::Error::msg)?
            .unwrap();
        let e = sdk
            .endpoints
            .iter()
            .find(|e| e["generated"] == true && e["template"] == "/items")
            .unwrap();
        let call = invocation(e);
        let program = format!(
            "rows = {call}\nassert rows[0]['revision'] == 1\ndone(str(rows[0]['revision']))"
        );
        let surface = Arc::new(Live(page.clone()));
        let first = Executor::new(surface.clone())
            .with_sdk(Some(sdk.clone()))
            .run_python(&program)
            .await;
        println!(
            "REPLAY_PROGRAM\n{program}\nRESULT status={:?} answer={} reason={}",
            first.status, first.answer, first.reason
        );
        assert_eq!(first.status, Status::Done, "{}", first.reason);
        spa.token.store(2, Ordering::SeqCst);
        page.eval("localStorage.setItem('access_token','token-2')")
            .await?;
        let response = webjit_program::sdk_fetch::fetch(
            &page,
            "/items",
            "GET",
            Value::Null,
            Value::Null,
            false,
            vec![],
            json!({}),
        )
        .await
        .map_err(anyhow::Error::msg)?;
        println!("AFTER_STORAGE_CHANGE {response}");
        assert_eq!(response["body"]["items"][0]["revision"], 2);
        assert_eq!(response["transport"], "process-storage-refresh");
        let program = format!(
            "rows = {call}\nassert rows[0]['revision'] == 2\ndone(str(rows[0]['revision']))"
        );
        let second = Executor::new(surface)
            .with_sdk(Some(sdk))
            .run_python(&program)
            .await;
        println!(
            "REFRESH_PROGRAM\n{program}\nRESULT status={:?} answer={} reason={} hits={}",
            second.status,
            second.answer,
            second.reason,
            spa.hits.load(Ordering::SeqCst)
        );
        assert_eq!(second.status, Status::Done, "{}", second.reason);
        // An opaque storage key defeats inference; the page's own fetch interceptor
        // still knows how to attach its current token. Exercise real Runtime.fetch.
        spa.token.store(3,Ordering::SeqCst);
        page.eval("localStorage.removeItem('access_token'); localStorage.setItem('opaque_credential','token-3'); window.credentialSlot='opaque_credential'").await?;
        let fallback=webjit_program::sdk_fetch::fetch(&page,"/items","GET",Value::Null,Value::Null,false,vec![],json!({})).await.map_err(anyhow::Error::msg)?;
        println!("AFTER_OPAQUE_STORAGE_CHANGE {fallback}");
        assert_eq!(fallback["transport"],"page-fetch");
        assert_eq!(fallback["body"]["items"][0]["revision"],3);
        let persisted = std::fs::read_to_string(tmp.0.join("127.0.0.1/endpoints.json"))?;
        assert!(!persisted.contains("token-1"));
        assert!(!persisted.contains("token-2"));
        assert!(!persisted.contains("token-3"));
        assert!(persisted.contains("sha256:"));
        Ok(())
    }
    .await;
    browser.close_target(&page.target).await?;
    result
}
#[tokio::test]
#[ignore = "local cookie coherence; WEBJIT_CDP must be disposable stock Chromium"]
async fn process_set_cookie_visible_to_page_and_next_process_fetch() -> Result<()> {
    let spa = spa().await?;
    let (browser, page) = tab().await?;
    let result = async {
        navigate(&page, &spa.url).await?;
        let seeded = webjit_program::sdk_fetch::fetch(
            &page,
            "/seed",
            "GET",
            Value::Null,
            Value::Null,
            false,
            vec![],
            json!({}),
        )
        .await
        .map_err(anyhow::Error::msg)?;
        println!("PROCESS_SEED {seeded}");
        assert_eq!(seeded["set_cookie_applied"], 1);
        let in_page = page
            .js("fetch('/cookie',{credentials:'include'}).then(r=>r.json())")
            .await?;
        println!("PAGE_FETCH {in_page}");
        assert_eq!(in_page["coherent"], true);
        assert!(!page
            .eval("document.cookie")
            .await?
            .as_str()
            .unwrap_or("")
            .contains("coherence"));
        let process = webjit_program::sdk_fetch::fetch(
            &page,
            "/cookie",
            "GET",
            Value::Null,
            Value::Null,
            false,
            vec![],
            json!({}),
        )
        .await
        .map_err(anyhow::Error::msg)?;
        println!("PROCESS_FETCH {process}");
        assert_eq!(process["body"]["coherent"], true);
        Ok(())
    }
    .await;
    browser.close_target(&page.target).await?;
    result
}
#[tokio::test]
#[ignore = "five public pages; WEBJIT_CDP must be disposable stock Chromium"]
async fn inline_timing_five_real_pages() -> Result<()> {
    let (browser, page) = tab().await?;
    let result = async {
        for url in [
            "https://en.wikipedia.org/w/index.php?title=Special%3ASearch&search=Rust+programming&ns0=1",
            "https://news.ycombinator.com/",
            "https://example.com/",
            "https://www.rust-lang.org/learn",
            "https://httpbin.org/json",
        ] {
            let tmp = Temp::new();
            let before = rows(&page).len();
            if let Err(e) = navigate(&page, url).await {
                println!("TIMING url={url} navigation_error={e}");
                continue;
            }
            let all = rows(&page);
            let recorded = all.get(before..).unwrap_or(&[]);
            let final_url = page.eval("location.href").await?;
            let current = final_url.as_str().unwrap();
            let start = std::time::Instant::now();
            let functions = webjit_jit::inline_functions_at(&tmp.0, recorded, current);
            let ms = start.elapsed().as_secs_f64() * 1000.0;
            println!(
                "TIMING url={url} final={current} ms={ms:.3} functions={} records={} status={}",
                functions.len(),
                recorded.len(),
                recorded
                    .iter()
                    .find(|r| r["request"]["resource_type"] == "Document")
                    .map(|r| r["response"]["status"].to_string())
                    .unwrap_or_default()
            );
        }
        Ok(())
    }
    .await;
    browser.close_target(&page.target).await?;
    result
}
