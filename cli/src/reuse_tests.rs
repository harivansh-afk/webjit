use super::*;
use std::collections::BTreeMap;
use tokio::io::{AsyncReadExt, AsyncWriteExt};

#[tokio::test]
#[ignore = "requires disposable Chromium at WEBJIT_CDP and isolated XDG dirs; no model calls"]
async fn books_price_reuse_with_a_different_title() -> Result<()> {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
    let root = format!("http://{}/", listener.local_addr()?);
    let server = tokio::spawn(async move {
        while let Ok((mut socket, _)) = listener.accept().await {
            tokio::spawn(async move {
                let mut buf = [0; 4096];
                let n = socket.read(&mut buf).await.unwrap_or(0);
                let request = String::from_utf8_lossy(&buf[..n]);
                let path = request.split_whitespace().nth(1).unwrap_or("/");
                let body = match path {
                    "/dune" => "<title>Dune</title><main><h1>Dune</h1><p>£10.00</p></main>",
                    "/foundation" => "<title>Foundation</title><main><h1>Foundation</h1><p>£25.00</p></main>",
                    _ => "<title>Books</title><main><a href='/dune'>Dune</a><a href='/foundation'>Foundation</a></main>",
                };
                let response = format!("HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len());
                let _ = socket.write_all(response.as_bytes()).await;
            });
        }
    });
    let browser = Arc::new(Browser::connect(&std::env::var("WEBJIT_CDP")?).await?);
    let target = browser.new_target("about:blank", false).await?;
    let result: Result<()> = async {
        let surface = Arc::new(ChromeSurface::attach(&browser, &target, false).await?);
        let source = format!(
            "navigate({})\nclick(find('Dune')[0])\ndone(read('main'))",
            serde_json::to_string(&root)?
        );
        let task = format!("At {root} get Dune price");
        let first = execute(
            browser.clone(),
            surface.clone(),
            &source,
            Some(&task),
            None,
            &[],
        )
        .await?;
        assert!(first.success, "{}", first.text());
        assert!(first.answer.contains("£10.00"), "{}", first.text());
        let reg = webjit_registry::Registry::open(webjit_registry::Registry::default_root());
        let bound = reg
            .find(&task)
            .context("first book program was not stored")?;
        let id = reg.nearest(root.as_str(), &task, 1)[0].id.clone();
        assert_eq!(bound.capability.params["p1"], "Dune");
        println!(
            "store Dune: success={} answer={:?}",
            first.success, first.answer
        );
        let options = DoOptions {
            reuse: Some(id.clone()),
            args: BTreeMap::from([("p1".into(), "Foundation".into())]),
            base: None,
            confirm_writes: false,
        };
        let request = request_source("", &options)?;
        let task = format!("At {root} report the price of Foundation");
        assert!(
            reg.find(&task).is_none(),
            "new task must be a near miss, not an exact template match"
        );
        let second = execute(
            browser.clone(),
            surface.clone(),
            &request,
            Some(&task),
            None,
            &[],
        )
        .await?;
        println!(
            "do(reuse={id:?}, args={{p1: Foundation}}): success={} replayed={} answer={:?}",
            second.success, second.replayed, second.answer
        );
        assert!(second.success && second.replayed, "{}", second.text());
        assert!(second.answer.contains("£25.00"), "{}", second.text());
        assert!(!second.answer.contains("£10.00"));
        let variant = reg.find(&task).context("new variant was not stored")?;
        assert_eq!(variant.capability.base.as_deref(), Some(id.as_str()));
        println!("variant base={id}; grounding checked; tab={target}");
        println!("{}", reg.brief_section(root.as_str(), &task).unwrap());

        let replacement = format!(
            "navigate({})\nclick(find('Foundation')[0])\nprice = read('main')\ndone(price)",
            serde_json::to_string(&root)?
        );
        let edited_task = format!("At {root} read Foundation price details");
        let request = request_source(
            &replacement,
            &DoOptions {
                base: Some(id.clone()),
                ..Default::default()
            },
        )?;
        let edited = execute(
            browser.clone(),
            surface.clone(),
            &request,
            Some(&edited_task),
            None,
            &[],
        )
        .await?;
        assert!(edited.success && !edited.replayed, "{}", edited.text());
        assert_eq!(
            reg.find(&edited_task).unwrap().capability.base.as_deref(),
            Some(id.as_str())
        );
        println!(
            "do(program=replacement, base={id:?}): success={} answer={:?}",
            edited.success, edited.answer
        );
        for (path, _) in reg
            .list(Some("127.0.0.1"))
            .into_iter()
            .filter(|(_, c)| c.goal_template.contains(&root))
        {
            std::fs::remove_file(path)?;
        }
        Ok(())
    }
    .await;
    browser.close_target(&target).await?;
    server.abort();
    result
}

#[test]
fn do_request_keeps_source_and_escaped_slots_separate() -> Result<()> {
    let source = "done(read('main'))";
    let options = DoOptions {
        reuse: Some("id".into()),
        args: BTreeMap::from([("p1".into(), "quote'\"\\\nnew line".into())]),
        base: None,
        confirm_writes: false,
    };
    let encoded = request_source(source, &options)?;
    let (header, actual) = encoded
        .strip_prefix("# webjit-do: ")
        .unwrap()
        .split_once('\n')
        .unwrap();
    assert_eq!(actual, source);
    assert_eq!(
        serde_json::from_str::<DoOptions>(header)?.args,
        options.args
    );
    Ok(())
}

#[tokio::test]
#[ignore = "requires disposable Chromium at WEBJIT_CDP and isolated XDG dirs; no model calls"]
async fn ordinary_programs_grow_graph_without_seeding() -> Result<()> {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
    let root = format!("http://{}/", listener.local_addr()?);
    let server = tokio::spawn(async move {
        while let Ok((mut socket, _)) = listener.accept().await {
            tokio::spawn(async move {
                let mut buf = [0; 4096];
                let n = socket.read(&mut buf).await.unwrap_or(0);
                let request = String::from_utf8_lossy(&buf[..n]);
                let path = request.split_whitespace().nth(1).unwrap_or("/");
                let body = match path {
                    "/dune" => "<title>Dune</title><main><h1>Dune</h1><p>£10.00</p></main>",
                    "/foundation" => "<title>Foundation</title><main><h1>Foundation</h1><p>£25.00</p></main>",
                    _ => "<title>Books</title><main><a href='/dune'>Dune</a><a href='/foundation'>Foundation</a></main>",
                };
                let response = format!("HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len());
                let _ = socket.write_all(response.as_bytes()).await;
            });
        }
    });
    let browser = Arc::new(Browser::connect(&std::env::var("WEBJIT_CDP")?).await?);
    let target = browser.new_target("about:blank", false).await?;
    let result: Result<()> = async {
        let surface = Arc::new(ChromeSurface::attach(&browser, &target, false).await?);
        let store = graph::Store::open(webjit_core::atlas_dir());
        let mut count = store
            .load("127.0.0.1")?
            .edges
            .iter()
            .map(|e| e.count)
            .sum::<u64>();
        for _ in 0..2 {
            let source = format!(
                "navigate({})\nclick('link Dune')\ndone(read('main'))",
                serde_json::to_string(&root)?
            );
            let result =
                execute(browser.clone(), surface.clone(), &source, None, None, &[]).await?;
            assert!(result.success, "{}", result.text());
            assert!(
                result
                    .action_outcomes
                    .iter()
                    .all(|a| a.get("graph_error").is_none()),
                "{:?}",
                result.action_outcomes
            );
            let graph = store.load("127.0.0.1")?;
            let next = graph
                .edges
                .iter()
                .filter(|e| e.evidence == "effect")
                .map(|e| e.count)
                .sum::<u64>();
            assert!(next > count, "ordinary do must grow graph evidence");
            count = next;
        }
        surface.navigate(&root).await?;
        surface.settle().await?;
        let brief = crate::brief::page(&surface, Some("read paragraph")).await?;
        assert!(brief.contains("route:"), "{brief}");
        println!("ordinary do twice: effect count={count}; unseeded look route present");
        Ok(())
    }
    .await;
    browser.close_target(&target).await?;
    server.abort();
    result
}
