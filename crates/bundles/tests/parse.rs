use webjit_bundles::{analyse, Candidate};
fn fixture(text: &str) -> Vec<Candidate> {
    analyse("https://app.example/app.js", text).unwrap()
}
fn has(c: &[Candidate], method: &str, url: &str) -> bool {
    c.iter()
        .any(|c| c.method == method && c.url_template == url)
}
#[test]
fn next_fetch_templates() {
    let c = fixture(include_str!("fixtures/next.js"));
    assert!(has(&c, "GET", "/api/catalog?q={query}&page={page}"));
    assert!(has(&c, "GET", "/api/featured"));
    assert!(has(&c, "POST", "/api/checkout"));
    let e = c.iter().find(|c| c.url_template.contains("?q=")).unwrap();
    assert_eq!(e.params, ["page", "query"]);
    assert!(e.source.end > e.source.start);
    assert!(c.iter().all(|c| c.status == "candidate"));
}
#[test]
fn clients_and_xhr() {
    let c = fixture(include_str!("fixtures/axios.js"));
    assert!(has(&c, "GET", "https://app.example/api/v2/products/{id}"));
    assert!(has(&c, "POST", "https://app.example/api/v2/products"));
    assert!(has(&c, "GET", "/api/v3/offers"));
    assert!(has(&c, "GET", "/api/stock"));
    assert!(has(&c, "GET", "/api/xhr"));
}
#[test]
fn graphql_docs_and_hashes() {
    let c = fixture(include_str!("fixtures/graphql.js"));
    assert!(c
        .iter()
        .any(|c| c.kind == "persisted_query" && c.graphql["operationName"] == "Products"));
    let c = c
        .iter()
        .find(|c| c.url_template == "/graphql" && c.graphql["operationName"] == "Products")
        .unwrap();
    assert_eq!(c.params, ["category"]);
    assert!(c.graphql["query"]
        .as_str()
        .unwrap()
        .starts_with("query Products"));
}
#[test]
fn route_objects_and_arrays() {
    let c = fixture(include_str!("fixtures/routes.js"));
    for url in [
        "/products",
        "/products/{productId}",
        "/api/items",
        "/help",
        "/items/{id}",
        "/api/rows",
        "/offers/{slug}",
    ] {
        assert!(has(&c, "GET", url), "{url}: {c:?}");
    }
}
#[test]
fn webpack_scopes_forward_constants_and_reassignment() {
    let c = fixture(include_str!("fixtures/webpack.js"));
    for url in [
        "/api/one/{id}",
        "/api/two",
        "/api/unknown/{r}",
        "/api/items",
        "{x}/rows",
    ] {
        assert!(has(&c, "GET", url), "{url}: {c:?}");
    }
    assert!(!has(&c, "GET", "/old/rows"));
}
#[test]
fn invalid_js_is_not_a_literal_regex_scan() {
    assert!(analyse("broken.js", "const = ; fetch('/api/fake')").is_err());
    assert!(fixture("const s=\"fetch('/api/fake')\";/* fetch('/api/comment') */").is_empty());
}
#[test]
fn minified_two_megabytes_under_300ms() {
    let mut source = String::with_capacity(2 * 1024 * 1024 + 200);
    // Real syntax throughout, many scoped declarations/calls, not comment padding.
    while source.len() < 2 * 1024 * 1024 {
        source.push_str("(()=>{const root='/api';function f(id){return fetch(root+'/items/'+id)}const a=[1,2,3];return a.map(x=>x+1)})();");
    }
    let now = std::time::Instant::now();
    let c = fixture(&source);
    let elapsed = now.elapsed();
    eprintln!("2 MiB parse and analysis: {elapsed:?}");
    assert!(has(&c, "GET", "/api/items/{id}"));
    if !cfg!(debug_assertions) {
        assert!(
            elapsed < std::time::Duration::from_millis(300),
            "parse and analysis took {elapsed:?}"
        );
    }
}

#[test]
fn query_options_numeric_constants_and_short_persisted_ids() {
    let c=fixture("const version=2, api=axios.create({baseURL:'/api'});api.get(`/v${version}/items`,{params:{q:query,limit:10}});const persistedIds={Products:'doc_123'};fetch('/api/page/'+(1+2));");
    assert!(has(&c, "GET", "/api/v2/items?limit=10&q={query}"), "{c:?}");
    assert!(has(&c, "GET", "/api/page/3"), "{c:?}");
    assert!(c
        .iter()
        .any(|c| c.kind == "persisted_query" && c.graphql["documentId"] == "doc_123"));
}

#[test]
fn repeated_calls_cannot_hide_a_later_endpoint() {
    let source = format!(
        "{}fetch('/api/late');",
        "fetch('/api/repeated');".repeat(5000)
    );
    let c = fixture(&source);
    assert_eq!(c.len(), 2);
    assert!(has(&c, "GET", "/api/late"));
    let c = fixture("const routes={items:'/api/items'};fetch('/api/items');");
    assert_eq!(c.len(), 1);
    assert_eq!(c[0].kind, "call");
    assert!(c[0].confidence > 0.8);
}
