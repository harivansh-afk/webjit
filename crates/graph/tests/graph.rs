use graph::{page_type, tree_from_html, Store};
use serde_json::{json, Value};
use std::{
    fs,
    path::PathBuf,
    sync::atomic::{AtomicU64, Ordering},
};
const MAIN: &str = include_str!("fixtures/main.html");
const SEARCH: &str = include_str!("fixtures/search.html");
const ARTICLE: &str = include_str!("fixtures/article.html");
struct Temp(PathBuf);
impl Temp {
    fn new() -> Self {
        static N: AtomicU64 = AtomicU64::new(0);
        let p = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../.local/graph-tests")
            .join(format!(
                "{}-{}",
                std::process::id(),
                N.fetch_add(1, Ordering::Relaxed)
            ));
        fs::create_dir_all(&p).unwrap();
        Self(p)
    }
}
impl Drop for Temp {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
fn fixtures(host: &str) -> [webjit_core::Tree; 3] {
    [
        tree_from_html(&format!("https://{host}/wiki/Main_Page"), MAIN),
        tree_from_html(
            &format!("https://{host}/w/index.php?search=Rust&title=Special:Search"),
            SEARCH,
        ),
        tree_from_html(&format!("https://{host}/wiki/Rust"), ARTICLE),
    ]
}
fn records(tree: &webjit_core::Tree, body: &str) -> Vec<Value> {
    vec![
        json!({"page_url":tree.url,"origin":"https://a.test","request":{"url":tree.url,"method":"GET"},"response":{"status":200,"mime":"text/html","body":body}}),
    ]
}
fn train(store: &Store) -> [webjit_core::Tree; 3] {
    let trees = fixtures("a.test");
    let effects: Vec<Value> = serde_json::from_str(include_str!("fixtures/effects.json")).unwrap();
    store
        .record_report(
            &trees[0],
            &effects[0],
            &trees[1],
            &records(&trees[1], SEARCH),
        )
        .unwrap();
    store
        .record_report(
            &trees[1],
            &effects[1],
            &trees[2],
            &records(&trees[2], ARTICLE),
        )
        .unwrap();
    trees
}
#[test]
fn hash_is_host_content_ref_count_and_wrapper_independent() {
    let a = fixtures("a.test");
    let mut b = fixtures("b.test");
    b[0] = tree_from_html("https://b.test/wiki/MediaWiki", &MAIN.replace("</main>", "<form><input type='radio' aria-label='Small'><input type='radio' aria-label='Standard'></form></main>"));
    b[2] = tree_from_html(
        "https://b.test/wiki/Completely_different",
        &ARTICLE
            .replace("Rust", "A private changing title")
            .replace("</article>", "<p>Another paragraph.</p></article>"),
    );
    for (a, b) in a.iter().zip(&b) {
        assert_eq!(
            page_type(a, Some("mediawiki")).id,
            page_type(b, Some("mediawiki")).id
        );
    }
    let types: std::collections::BTreeSet<_> = a
        .iter()
        .map(|t| page_type(t, Some("mediawiki")).id)
        .collect();
    assert_eq!(types.len(), 3);
    let mut b = tree_from_html(
        "https://b.test/w/index.php?title=Special:Search&search=Other",
        &SEARCH.replace("</ul>", "<li><a href='/wiki/Other'>Other</a></li></ul>"),
    );
    b.root.r#ref = 999;
    assert_eq!(
        page_type(&a[1], Some("mediawiki")).id,
        page_type(&b, Some("mediawiki")).id
    );
}
#[test]
fn structural_forms_and_page_families_differ() {
    let a = tree_from_html("https://shop.test/products/red", "<main><h1>A</h1></main>");
    let b = tree_from_html("https://shop.test/products/blue", "<main><h1>B</h1></main>");
    assert_eq!(page_type(&a, None).id, page_type(&b, None).id);
    assert_eq!(page_type(&a, None).label, "product detail");
    let login = tree_from_html(
        "https://shop.test/login",
        "<main><form><input name='password' aria-label='Password'></form></main>",
    );
    assert_eq!(page_type(&login, None).label, "login");
    assert_ne!(page_type(&a, None).id, page_type(&login, None).id);
    let form = tree_from_html(
        "https://shop.test/products/red",
        "<main><form><select name='size'></select></form></main>",
    );
    assert_ne!(page_type(&a, None).id, page_type(&form, None).id);
}
#[test]
fn effects_record_counts_slots_and_join_only_observed_page_calls() {
    let temp = Temp::new();
    let store = Store::open(&temp.0);
    fs::create_dir_all(temp.0.join("a.test")).unwrap();
    fs::write(temp.0.join("a.test/endpoints.json"),serde_json::to_vec(&json!([
        {"function":"search_pages","method":"GET","origin":"https://a.test","template":"/api.php","params":[{"name":"search","location":"query"}],"row_fields":[{"name":"snippet"},{"name":"title"}]},
        {"function":"other_selector","method":"GET","origin":"https://a.test","template":"/api.php","params":[{"name":"id","location":"query"}],"row_fields":[{"name":"secret"}]}
    ])).unwrap()).unwrap();
    let trees = fixtures("a.test");
    let mut r = records(&trees[1], SEARCH);
    r.push(json!({"page_url":trees[1].url,"request":{"url":"https://a.test/api.php?search=private-query","method":"GET"},"response":{"status":200,"body_truncated":false}}));
    let effects: Vec<Value> = serde_json::from_str(include_str!("fixtures/effects.json")).unwrap();
    for _ in 0..2 {
        store
            .record_report(&trees[0], &effects[0], &trees[1], &r)
            .unwrap();
    }
    store
        .record_report(&trees[1], &effects[2], &trees[2], &r)
        .unwrap();
    let g = store.load("mediawiki").unwrap();
    assert_eq!(g.edges.len(), 1);
    assert_eq!(g.edges[0].count, 2);
    assert!(g.edges[0].last_seen > 0);
    assert_eq!(g.edges[0].action.slot.as_deref(), Some("query"));
    let search = &g.pages[&g.edges[0].to];
    assert!(search
        .calls
        .iter()
        .any(|c| c.fields.contains(&"snippet".into())));
    assert!(!search.page_type.fields.contains(&"secret".into()));
    let main = &g.pages[&g.edges[0].from];
    assert!(main.calls.is_empty());
    let bytes = fs::read_to_string(temp.0.join(".platforms/mediawiki/graph.json")).unwrap();
    assert!(
        !bytes.contains("private-query") && !bytes.contains("a.test") && !bytes.contains("Rust")
    );
}
#[test]
fn routing_reuses_platform_and_ranks_destination_fields_with_search_path() {
    let temp = Temp::new();
    let store = Store::open(&temp.0);
    let trees = train(&store);
    let from = page_type(&trees[0], Some("mediawiki"));
    let mut g = store.load("mediawiki").unwrap();
    let search = page_type(&trees[1], Some("mediawiki"));
    g.pages
        .get_mut(&search.id)
        .unwrap()
        .calls
        .push(graph::DataCall {
            function: "read_page".into(),
            method: "GET".into(),
            template: "/search?page={page}".into(),
            fields: Vec::new(),
            source: None,
        });
    // A shorter generic article route must not hide the slot-bearing search path.
    let mut shortcut = g
        .edges
        .iter()
        .find(|e| e.action.role == "link")
        .unwrap()
        .clone();
    shortcut.from = from.id.clone();
    g.edges.push(shortcut);
    for path in [
        temp.0.join("a.test/graph.json"),
        temp.0.join(".platforms/mediawiki/graph.json"),
    ] {
        fs::write(path, serde_json::to_vec(&g).unwrap()).unwrap();
    }
    let paths = store
        .route(
            "mediawiki",
            &from.id,
            "find the page about X and read its first paragraph",
        )
        .unwrap();
    assert_eq!(
        paths[0].labels,
        vec!["main page", "search results", "article"]
    );
    assert_eq!(paths[0].actions.len(), 2);
    assert!(paths[0].destination_fields.contains(&"paragraph".into()));
    assert_eq!(
        store.route("a.test", &from.id, "paragraph").unwrap()[0]
            .labels
            .last()
            .unwrap(),
        "article"
    );
    fs::create_dir_all(temp.0.join("b.test")).unwrap();
    fs::write(
        temp.0.join("b.test/platform.json"),
        r#"{"https://b.test":{"id":"mediawiki","conflicted":false}}"#,
    )
    .unwrap();
    let section = store
        .brief_section(
            "https://b.test/wiki/MediaWiki",
            "find read first paragraph",
            500,
        )
        .unwrap();
    assert!(!store
        .route("b.test", &from.id, "paragraph")
        .unwrap()
        .is_empty());
    assert!(section.contains("route: main page -> search results -> article"));
    assert!(section.contains("{query}"));
    assert!(section.contains("{title}"));
    assert!(section.chars().count() <= 500);
    let compact = store
        .brief_section("https://b.test/wiki/MediaWiki", "find read paragraph", 240)
        .unwrap();
    assert!(compact.starts_with("route:"));
    assert!(compact.chars().count() <= 240);
    assert!(store
        .brief_section("https://b.test/wiki/MediaWiki", "unmatched", 240)
        .unwrap()
        .is_empty());
    assert!(store
        .brief_section("https://b.test/wiki/MediaWiki", "paragraph", 12)
        .unwrap()
        .is_empty());
    assert!(store
        .route("unknown.test", &from.id, "paragraph")
        .unwrap()
        .is_empty());
    assert!(store
        .route("mediawiki", &from.id, "no-matching-terms")
        .unwrap()
        .is_empty());
}
#[test]
fn corrupt_files_and_invalid_scopes_fail_closed() {
    let temp = Temp::new();
    let store = Store::open(&temp.0);
    assert!(store.load("../escape").is_err());
    fs::create_dir_all(temp.0.join("a.test")).unwrap();
    fs::write(temp.0.join("a.test/graph.json"), "broken").unwrap();
    assert!(store
        .load("a.test")
        .unwrap_err()
        .to_string()
        .contains("restore or remove"));
    let trees = fixtures("a.test");
    assert!(store.observe(&trees[0], None, &[]).is_err());
    assert_eq!(
        fs::read_to_string(temp.0.join("a.test/graph.json")).unwrap(),
        "broken"
    );
}
#[tokio::test]
async fn seed_is_bounded_same_origin_get_and_follows_only_search_get_forms() {
    use tokio::{
        io::{AsyncReadExt, AsyncWriteExt},
        net::TcpListener,
    };
    let temp = Temp::new();
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let requests = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let log = requests.clone();
    let server = tokio::spawn(async move {
        loop {
            let (mut stream, _) = listener.accept().await.unwrap();
            let mut buf = [0; 4096];
            let n = stream.read(&mut buf).await.unwrap();
            let first = String::from_utf8_lossy(&buf[..n])
                .lines()
                .next()
                .unwrap()
                .to_string();
            log.lock().unwrap().push(first.clone());
            let path = first.split_whitespace().nth(1).unwrap();
            let body = if path == "/" {
                "<meta name='generator' content='WordPress 6.8'><form action='/'><input type='search' name='s'></form><form action='/unsafe' method='post'><input name='s'></form><main><a href='/article/'>Article</a><a href='http://127.0.0.1:1/offsite'>Away</a><a href='/delete'>Delete</a><a href='/redirect'>Redirect</a></main>"
            } else if path.starts_with("/?s=") {
                "<meta name='generator' content='WordPress 6.8'><main><ul><li><a href='/article/'>A</a></li><li><a href='/article/'>B</a></li></ul></main>"
            } else {
                "<meta name='generator' content='WordPress 6.8'><main><article><p>Paragraph</p></article></main>"
            };
            let response = if path == "/redirect" {
                "HTTP/1.1 302 Found\r\nLocation: http://127.0.0.1:1/escape\r\nContent-Length: 0\r\nConnection: close\r\n\r\n".into()
            } else {
                format!("HTTP/1.1 200 OK\r\nContent-Type: text/html\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",body.len(),body)
            };
            stream.write_all(response.as_bytes()).await.unwrap();
        }
    });
    let report = graph::seed(&temp.0, "wordpress", &format!("http://{addr}/"))
        .await
        .unwrap();
    let previous_requests = requests.lock().unwrap().len();
    let smaller = Temp::new();
    let bounded = graph::seed_with_policy(
        &smaller.0,
        "wordpress",
        &format!("http://{addr}/"),
        2,
        std::time::Duration::from_secs(2),
        |url| !url.contains("s=") && !url.contains("redirect"),
    )
    .await
    .unwrap();
    assert_eq!(bounded.requests, 2);
    assert_eq!(bounded.pages, 2);
    assert_eq!(bounded.transitions, 1);
    assert!(requests.lock().unwrap()[previous_requests..]
        .iter()
        .all(|r| !r.contains("s=") && !r.contains("redirect")));
    server.abort();
    assert!(report.pages >= 3 && report.requests <= 30 && report.transitions >= 2);
    assert!(!report.errors.is_empty());
    let log = requests.lock().unwrap();
    assert!(log.iter().all(|r| r.starts_with("GET ")));
    assert!(log.iter().any(|r| r.contains("s=Rust")));
    assert!(!log.iter().any(|r| r.contains("unsafe")
        || r.contains("delete")
        || r.contains("escape")
        || r.contains("offsite")));
}

#[test]
fn fill_then_enter_keeps_slot_setup_and_cross_origin_is_not_an_edge() {
    let temp = Temp::new();
    let store = Store::open(&temp.0);
    let trees = fixtures("a.test");
    let fill = json!({"kind":"fill","outcome":"effect","effect":{"value_changed":true},"graph_target":{"role":"searchbox","name":"Search"},"submit":false});
    store
        .record_report(&trees[0], &fill, &trees[0], &records(&trees[0], MAIN))
        .unwrap();
    let key = json!({"kind":"key","keys":"Enter","outcome":"effect","effect":{"url_changed":true}});
    store
        .record_report(&trees[0], &key, &trees[1], &records(&trees[1], SEARCH))
        .unwrap();
    let paths = store
        .route(
            "mediawiki",
            &page_type(&trees[0], Some("mediawiki")).id,
            "search",
        )
        .unwrap();
    assert_eq!(
        paths[0]
            .actions
            .iter()
            .map(|a| a.kind.as_str())
            .collect::<Vec<_>>(),
        vec!["fill", "key"]
    );
    assert_eq!(paths[0].actions[0].slot.as_deref(), Some("query"));
    let foreign = fixtures("b.test");
    store
        .record_report(&trees[1], &key, &foreign[2], &records(&foreign[2], ARTICLE))
        .unwrap();
    assert_eq!(store.load("mediawiki").unwrap().edges.len(), 1);
}

#[test]
fn route_uses_source_weights_without_promoting_sitemap_to_answer_fields() {
    let temp = Temp::new();
    let store = Store::open(&temp.0);
    let trees = train(&store);
    let mut g = store.load("mediawiki").unwrap();
    let start = page_type(&trees[0], Some("mediawiki"));
    let search = page_type(&trees[1], Some("mediawiki"));
    let article = page_type(&trees[2], Some("mediawiki"));
    g.pages
        .get_mut(&search.id)
        .unwrap()
        .calls
        .push(graph::DataCall {
            function: "hydration.products".into(),
            method: "snapshot".into(),
            template: "/search".into(),
            fields: vec!["price".into()],
            source: Some(sources::Source::Hydration),
        });
    g.pages
        .get_mut(&article.id)
        .unwrap()
        .calls
        .push(graph::DataCall {
            function: "products".into(),
            method: "GET".into(),
            template: "/api/products".into(),
            fields: vec!["price".into()],
            source: None,
        });
    fs::write(
        temp.0.join(".platforms/mediawiki/graph.json"),
        serde_json::to_vec(&g).unwrap(),
    )
    .unwrap();
    assert_eq!(
        store.route("mediawiki", &start.id, "price").unwrap()[0]
            .labels
            .last()
            .unwrap(),
        "search results"
    );
    fs::write(temp.0.join("source-weights.json"), serde_json::to_vec(&json!({
        "hosts": {"mediawiki": {"hydration": {"contribution": 0.1, "updated_at": g.pages[&search.id].last_seen}}},
        "platforms": {}
    })).unwrap()).unwrap();
    assert_eq!(
        store.route("mediawiki", &start.id, "price").unwrap()[0]
            .labels
            .last()
            .unwrap(),
        "article"
    );
    assert!(store.route("mediawiki", &start.id, "price").unwrap()[0]
        .destination_fields
        .contains(&"price".into()));
    let ranked = store.route("mediawiki", &start.id, "price").unwrap();
    assert!(ranked.iter().any(|path| path.score < 2.5));
    let brief = store
        .brief_from("mediawiki", &start.id, "price", 1000)
        .unwrap();
    assert_eq!(
        brief.lines().count(),
        1,
        "weak source-only route must be omitted: {brief}"
    );
    assert!(brief.contains("-> article"));
}

#[tokio::test]
async fn real_executor_effect_boundaries_record_even_when_program_later_deopts() {
    use webjit_core::{Effect, Ref, Surface, SurfaceError, Tree};
    struct Mock {
        trees: [Tree; 3],
        at: std::sync::Mutex<usize>,
    }
    #[async_trait::async_trait]
    impl Surface for Mock {
        async fn tree(&self) -> Result<Tree, SurfaceError> {
            Ok(self.trees[*self.at.lock().unwrap()].clone())
        }
        async fn brief(&self, _: usize) -> Result<String, SurfaceError> {
            Ok(self.tree().await?.render())
        }
        async fn url(&self) -> Result<String, SurfaceError> {
            Ok(self.tree().await?.url)
        }
        async fn navigate(&self, _: &str) -> Result<(), SurfaceError> {
            unreachable!()
        }
        async fn fill(&self, _: Ref, _: &str, _: bool) -> Result<Effect, SurfaceError> {
            Ok(Effect {
                value_changed: true,
                dom_mutated: true,
                ..Default::default()
            })
        }
        async fn key(&self, _: &str) -> Result<Effect, SurfaceError> {
            *self.at.lock().unwrap() = 1;
            Ok(Effect {
                navigation_started: true,
                url_changed: true,
                ..Default::default()
            })
        }
        async fn click(&self, _: Ref) -> Result<Effect, SurfaceError> {
            *self.at.lock().unwrap() = 2;
            Ok(Effect {
                navigation_started: true,
                url_changed: true,
                ..Default::default()
            })
        }
        async fn select(&self, _: Ref, _: &str) -> Result<Effect, SurfaceError> {
            unreachable!()
        }
        async fn scroll(&self, _: i64) -> Result<(), SurfaceError> {
            unreachable!()
        }
        async fn settle(&self) -> Result<bool, SurfaceError> {
            Ok(true)
        }
    }
    let temp = Temp::new();
    let store = Store::open(&temp.0);
    let recorder = store.clone();
    let observer: webjit_program::TransitionObserver =
        std::sync::Arc::new(move |before, report, after| {
            let store = recorder.clone();
            Box::pin(async move {
                let body = if after.url.contains("index.php") {
                    SEARCH
                } else {
                    ARTICLE
                };
                store
                    .record_report(&before, &report, &after, &records(&after, body))
                    .map_err(|e| e.to_string())
            })
        });
    let surface = std::sync::Arc::new(Mock {
        trees: fixtures("a.test"),
        at: std::sync::Mutex::new(0),
    });
    let mut executor = webjit_program::Executor::new(surface).with_transition_observer(observer);
    let outcome=executor.run_python("fill('searchbox Search', 'Rust')\nkey('Enter')\nclick('link Rust')\nassert False, 'later task guard failed'").await;
    assert_eq!(outcome.status, webjit_program::Status::Deopt);
    assert_eq!(store.load("mediawiki").unwrap().edges.len(), 2);
    assert!(
        !executor
            .action_outcomes
            .iter()
            .any(|r| r.get("graph_error").is_some()),
        "{:?}",
        executor.action_outcomes
    );
}

#[test]
fn deferred_endpoint_publication_refreshes_existing_page_types() {
    let temp = Temp::new();
    let store = Store::open(&temp.0);
    let trees = train(&store);
    let id = page_type(&trees[2], Some("mediawiki")).id;
    fs::write(temp.0.join("a.test/endpoints.json"),serde_json::to_vec(&json!([{"function":"read_article","method":"GET","origin":"https://a.test","template":"/api/article/{id}","params":[],"row_fields":[{"name":"first_paragraph"}]}])).unwrap()).unwrap();
    let mut r = records(&trees[2], ARTICLE);
    r.push(json!({"page_url":trees[2].url,"graph_page_type":id,"request":{"url":"https://a.test/api/article/123","method":"GET"},"response":{"status":200}}));
    store.refresh(&r).unwrap();
    assert!(store.load("mediawiki").unwrap().pages[&id]
        .calls
        .iter()
        .any(|c| c.function == "read_article"));
}

#[test]
fn future_captcha_announcement_links_are_not_access_walls() {
    let tree=tree_from_html("https://a.test/", "<title>MediaWiki</title><main><a href='/wiki/hCaptcha'>hCaptcha will be required</a><p>Read the documentation here.</p></main>");
    assert_eq!(webjit_core::blocked_tree(&tree).as_deref(), Some("captcha"));
    assert!(graph::blocked_page(&tree).is_none());
    for body in [
        "<main><h1>Complete CAPTCHA</h1></main>",
        "<main><button>Verify you are human</button></main>",
        "<main><a href='/challenge'>Complete CAPTCHA</a></main>",
        "<main><p>CAPTCHA required to continue</p></main>",
    ] {
        assert!(graph::blocked_page(&tree_from_html("https://a.test/", body)).is_some());
    }
}

#[test]
fn versioned_source_snapshots_still_join_observed_graph_pages() {
    let temp = Temp::new();
    let store = Store::open(&temp.0);
    let tree = fixtures("a.test")[0].clone();
    let record = sources::Record::new(
        sources::Source::Hydration,
        &tree.url,
        "mediawiki",
        "__INITIAL_STATE__".into(),
        json!({"products":[{"id":1,"name":"Desk","price":12}]}),
    )
    .unwrap();
    sources::ingest(&temp.0, &tree.url, &[record], webjit_jit::schema::build).unwrap();
    let page = store.observe(&tree, Some("mediawiki"), &[]).unwrap();
    let graph = store.load("mediawiki").unwrap();
    assert!(graph.pages[&page.id]
        .calls
        .iter()
        .any(|call| call.function == "hydration.products"
            && call.fields.contains(&"price".into())
            && call.source == Some(sources::Source::Hydration)));
}
