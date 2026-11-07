use serde_json::{json, Value};
use std::{
    collections::{BTreeMap, BTreeSet},
    path::PathBuf,
    sync::atomic::{AtomicU64, Ordering},
};
use webjit_functions::*;
struct Temp(PathBuf);
impl Temp {
    fn new() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let root = std::env::temp_dir().join(format!(
            "webjit-functions-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir_all(&root).unwrap();
        Self(root)
    }
}
impl Drop for Temp {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}
fn endpoint() -> Value {
    json!({"id":"books","origin":"https://books.test","method":"GET","template":"/opaque/12345","params":[{"name":"query","type":"str"}],"response_schema":{"type":"array","items":{"type":"object","properties":{"title":{"type":"string"},"price":{"type":"integer"}}}},"response_samples":[[{"title":"Dune","price":10}]]})
}
fn function(id: &str, text: &str, scope: Scope) -> Function {
    let mut f = from_endpoint(&endpoint()).unwrap();
    f.id = id.into();
    f.name = text.into();
    f.evidence_linked = true;
    f.scope = scope;
    f.docstring.summary = text.into();
    f.docstring.task = String::new();
    f.stats = Stats {
        created: 100,
        ..Stats::default()
    };
    f
}
fn host() -> Scope {
    Scope::Host("books.test".into())
}
fn catalog(functions: Vec<Function>) -> Catalog {
    Catalog::new(
        functions,
        BTreeMap::from([("books.test".into(), "shopify".into())]),
    )
    .unwrap()
    .at_time(1000)
}
#[test]
fn endpoint_adapter_uses_fields_and_operations_and_real_redacted_samples() {
    let mut e = endpoint();
    e["response_samples"][0][0]["access_token"] = json!("private");
    let f = from_endpoint(&e).unwrap();
    assert_eq!(f.name, "get_price_title");
    assert!(!f.name.contains("opaque"));
    assert_eq!(f.sample.as_ref().unwrap()["access_token"], "[redacted]");
    assert_eq!(f.sample.as_ref().unwrap()["title"], "Dune");
    assert_eq!(f.signature.params[0].r#type, Type::Str);
    assert_eq!(f.contract.idempotency, Idempotency::ReadOnly);
    e["graphql"] = json!({"operationName":"SearchBooks","query":"query SearchBooks { books { title price } }"});
    e["method"] = json!("POST");
    assert_eq!(from_endpoint(&e).unwrap().name, "search_books");
    assert!(from_endpoint(&e).unwrap().contract.proven);
    e["graphql"]["query"] = json!("mutation SearchBooks { removeBook(id: 1) }");
    assert!(!from_endpoint(&e).unwrap().contract.proven);
    for bad in [json!(42), json!({}), json!({"id":"x","params":[]})] {
        assert!(from_endpoint(&bad).is_err());
    }
    e.as_object_mut().unwrap().remove("origin");
    e["platform"] = json!("shopify");
    assert_eq!(
        from_endpoint(&e).unwrap().scope,
        Scope::Platform("shopify".into())
    );
}
#[test]
fn provider_adapters_compile_hydration_jsonld_and_reject_discovery() {
    for (source, value) in [
        (
            sources::Source::Hydration,
            json!({"products":[{"title":"Dune","price":10,"password":"private"}]}),
        ),
        (
            sources::Source::JsonLd,
            json!({"@type":"Product","name":"Dune","price":10,"password":"private"}),
        ),
    ] {
        let record = sources::Record::new(
            source,
            "https://books.test/products",
            "shopify",
            "/payload".into(),
            value,
        )
        .unwrap();
        let fs = from_provider(&record).unwrap();
        assert_eq!(fs.len(), 1);
        let f = &fs[0];
        assert_eq!(f.kind, Kind::Published);
        assert_eq!(f.scope, host());
        assert_eq!(f.sample.as_ref().unwrap()["password"], "[redacted]");
        assert!(matches!(&f.origin,Origin::Provider {provider,..} if *provider==source));
        assert_eq!(f.source_weight, source.prior());
    }
    let r = sources::Record::new(
        sources::Source::Sitemap,
        "https://books.test/",
        "",
        "/".into(),
        json!([]),
    )
    .unwrap();
    assert!(from_provider(&r).is_err());
}
fn evidence() -> ProgramEvidence {
    ProgramEvidence {
        url: "https://books.test/".into(),
        platform: Some("shopify".into()),
        proof: BTreeMap::from([
            ("price".into(), "read".into()),
            ("__webjit_runtime_contract:4".into(), "guard".into()),
        ]),
        result: Some(json!([{"price":10,"token":"private"}])),
        page_types: BTreeSet::from(["listing".into()]),
    }
}
#[test]
fn program_adapter_preserves_task_source_slots_and_contract() {
    let slot = Param {
        name: "query".into(),
        r#type: Type::Str,
        default: None,
        slot: Some(Slot {
            literal: json!("Dune"),
        }),
    };
    let source = "fill('textbox Search', 'Dune')\ndone(read('main'))";
    let reports = [
        json!({"kind":"write_contract","report":{"identity":"hash","effect":{"value_changed":true}}}),
    ];
    let f = from_program(
        "Read Dune price",
        source,
        vec![slot.clone()],
        &[],
        &evidence(),
        &reports,
    )
    .unwrap();
    assert_eq!(f.name, "read_price");
    assert_eq!(f.docstring.task, "Read Dune price");
    assert!(f.contract.proven);
    assert_eq!(f.contract.write_kinds, vec![WriteKind::Fill]);
    assert_eq!(f.contract.idempotency, Idempotency::Guarded);
    assert_eq!(f.contract.post_effect.len(), 1);
    assert_eq!(f.signature.params, vec![slot]);
    assert_eq!(f.sample.unwrap()["token"], "[redacted]");
    assert!(matches!(&f.origin,Origin::Program {source:body,..} if body==source));
    let mut e = evidence();
    e.proof.clear();
    assert!(
        !from_program("Read price", source, vec![], &[], &e, &[])
            .unwrap()
            .contract
            .proven
    );
    assert!(from_program("Read price", "if (", vec![], &[], &e, &[]).is_err());
}
#[test]
fn migration_preserves_all_metadata_and_is_idempotent() {
    let t = Temp::new();
    let store = Store::open(&t.0);
    let fixture = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/registry");
    let report = store.import_registry(&fixture).unwrap();
    assert_eq!(report.imported, 1);
    assert_eq!(report.unproven, 0);
    let f = store.load(&host()).unwrap().functions.remove(0);
    let raw: Value =
        serde_json::from_str(include_str!("fixtures/registry/books.test/read-price.json")).unwrap();
    assert!(matches!(&f.origin,Origin::Program {registry:Some(v),..} if v==&raw));
    assert_eq!(f.signature.params[0].slot.as_ref().unwrap().literal, "{p1}");
    assert_eq!(
        (f.stats.successes, f.stats.failures, f.stats.created),
        (3, 1, 100)
    );
    assert_eq!(f.contract.post_effect[0]["identity"], "abc");
    assert!(f.contract.proven);
    store.import_registry(&fixture).unwrap();
    assert_eq!(store.load(&host()).unwrap().functions.len(), 1);
    let input = Temp::new();
    std::fs::create_dir(input.0.join("books.test")).unwrap();
    let mut old = raw;
    old.as_object_mut().unwrap().remove("schema_version");
    old.as_object_mut().unwrap().remove("writes");
    std::fs::write(input.0.join("books.test/legacy.json"), old.to_string()).unwrap();
    assert_eq!(store.import_registry(&input.0).unwrap().unproven, 1);
    let all = store.load(&host()).unwrap();
    assert!(all
        .functions
        .iter()
        .any(|f| !f.contract.proven && f.contract.write_kinds == [WriteKind::Unknown]));
    let limited = Store::open(t.0.join("limited")).with_limits(Limits {
        functions: 0,
        bytes: 10000,
    });
    assert!(limited.import_registry(&fixture).is_err());
}
#[test]
fn ranking_scope_relevance_boosts_disabled_and_determinism() {
    let h = function("host", "read_price", host());
    let p = function(
        "platform",
        "read_inventory_price",
        Scope::Platform("shopify".into()),
    );
    let foreign = function("foreign", "read_price", Scope::Host("other.test".into()));
    let mut irrelevant = function("irrelevant", "read_author", host());
    irrelevant.returns = Returns::Scalar(Type::Str);
    let c = catalog(vec![irrelevant.clone(), foreign, p, h.clone()]);
    let ranked = c.rank("https://books.test/", "inventory prices", None, 10);
    assert_eq!(ranked[0].0.id, "host");
    assert_eq!(ranked.last().unwrap().0.id, "platform");
    assert_eq!(ranked.len(), 3);
    assert_eq!(
        ranked,
        c.rank("https://books.test/", "inventory prices", None, 10)
    );
    let mut boosted = h.clone();
    boosted.id = "boosted".into();
    boosted.stats.successes = 10;
    boosted.stats.last_success = Some(1000);
    boosted.page_types.insert("listing".into());
    boosted.source_weight = 1.5;
    let c = catalog(vec![h.clone(), boosted.clone()]);
    assert_eq!(
        c.rank("https://books.test/", "price", Some("listing"), 1)[0]
            .0
            .id,
        "boosted"
    );
    boosted.stats.failures = 1000;
    boosted.disabled_on_hosts.insert("books.test".into());
    let c = catalog(vec![boosted, h]);
    assert_eq!(
        c.rank("https://books.test/", "price", None, 1)[0].0.id,
        "host"
    );
    assert!(c.rank("file:///tmp/a", "price", None, 10).is_empty());
    assert!(c.rank("https://books.test/", "price", None, 0).is_empty());
    assert_eq!(
        c.more("https://books.test/", "read", "price", 2),
        c.rank("https://books.test/", "read price", None, 2)
    );
}
#[test]
fn unknown_hosts_only_see_published_platform_descriptors() {
    let mut published = function("published", "read_price", Scope::Platform("shopify".into()));
    published.kind = Kind::Published;
    published.origin = Origin::Provider {
        provider: sources::Source::JsonLd,
        path: "/".into(),
        page_url: "https://other.test/".into(),
    };
    let c = catalog(vec![
        function("api", "get_price", Scope::Platform("shopify".into())),
        published,
        function("host", "read_price", host()),
    ]);
    let found = c.rank("https://unknown.test/", "price", None, 10);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].0.id, "published");
}
#[test]
fn brief_leads_with_saved_programs_their_task_parameters_and_call_syntax() {
    let task = "https://books.test/ price of Dune";
    let source =
        "navigate('https://books.test/')\nclick(find('Dune')[0])\ndone(read('p.price_color'))";
    // The recorded click was a GET link navigation: a read-only program.
    let link_click = json!({"kind":"click","graph_target":{"role":"link"},"effect":{"navigation_started":true,"request_started":true,"non_get_request":false}});
    let mut saved = from_program(
        task,
        source,
        goal_slots(task, source).unwrap(),
        &[],
        &evidence(),
        &[link_click],
    )
    .unwrap();
    saved.id = "saved".into();
    saved.name = "book_price".into();
    saved.named = true;
    assert!(saved.contract.proven, "{:?}", saved.contract);
    let hint = catalog(vec![saved.clone()]).brief_section("https://books.test/", "", None, 1400);
    assert!(hint.starts_with("functions: book_price("), "{hint}");
    assert!(
        hint.contains("; task: price of Dune; run book_price(")
            && hint.contains("p1=\"Dune\"")
            && hint.contains(", or look(url, task)"),
        "{hint}"
    );
    assert!(!hint.contains("https://books.test/ price"), "{hint}");
    let two = catalog(vec![saved, function("api", "get_price", host())]).brief_section(
        "https://books.test/",
        "",
        None,
        1400,
    );
    let lines = two.lines().collect::<Vec<_>>();
    assert!(lines[0].starts_with("functions: book_price("), "{two}");
    let api = lines
        .iter()
        .find(|l| l.starts_with("  get_price("))
        .unwrap_or_else(|| panic!("{two}"));
    assert!(
        api.contains("; run get_price(query=str)") && !api.contains("look("),
        "{two}"
    );
    assert!(!lines.iter().any(|l| l.trim_end().ends_with(':')), "{two}");
    assert_eq!(
        catalog(vec![]).brief_section("https://books.test/", "", None, 1400),
        "functions: none"
    );
}
#[test]
fn blocked_programs_stay_listed_with_their_reason_but_never_replay() {
    let temp = Temp::new();
    let store = Store::open(&temp.0);
    let task = "https://books.test/ price of Dune";
    let source = "navigate('https://books.test/')\ndone(read('e42'))";
    let mut saved = from_program(
        task,
        source,
        goal_slots(task, source).unwrap(),
        &[],
        &evidence(),
        &[],
    )
    .unwrap();
    saved.id = "blocked".into();
    saved.name = "book_price".into();
    saved.named = true;
    saved.replay_blocked = Some("ref e42 is not in the page overview".into());
    store.upsert(saved.clone()).unwrap();
    assert!(store.find_program(task).unwrap().is_none());
    let error = match saved.bind_program(&BTreeMap::new()) {
        Ok(_) => panic!("blocked program bound"),
        Err(error) => error.to_string(),
    };
    assert!(
        error.contains("not replayable") && error.contains("e42"),
        "{error}"
    );
    let hint = catalog(vec![saved.clone()]).brief_section("https://books.test/", "", None, 1400);
    assert!(
        hint.contains("; not replayable: ref e42 is not in the page overview")
            && !hint.contains("look("),
        "{hint}"
    );
    let shown = catalog(vec![saved.clone()]).descriptions("https://books.test/", "", "price", 4);
    assert_eq!(shown[0]["program"], source);
    assert_eq!(
        shown[0]["not_replayable"],
        "ref e42 is not in the page overview"
    );
    saved.replay_blocked = None;
    store.upsert(saved).unwrap();
    assert!(store.find_program(task).unwrap().is_some());
}
#[test]
fn rendering_is_budgeted_and_shares_stable_callable_names_with_prelude() {
    let mut verbose = function("verbose", "article", host());
    verbose.named = true;
    verbose.sample = Some(json!("Long article ".repeat(1000)));
    let hint = catalog(vec![verbose]).brief_section("https://books.test/", "", None, 1400);
    assert!(
        hint.contains("article(") && hint.contains(" (excerpt)"),
        "{hint}"
    );
    let c = catalog(vec![
        function("a", "read_price", host()),
        function("b", "read_price", Scope::Platform("shopify".into())),
    ]);
    let full = c.brief_section("https://books.test/", "price", None, 2000);
    assert!(full.starts_with("functions: read_price(query:str) -> rows"));
    assert!(full.contains("sample: {"));
    assert!(!full.contains("uses]"));
    for budget in 0..full.chars().count() + 2 {
        assert!(
            c.brief_section("https://books.test/", "price", None, budget)
                .chars()
                .count()
                <= budget
        );
    }
    let prelude = c.prelude("https://books.test/");
    for (f, _, _) in c.rank("https://books.test/", "price", None, 8) {
        assert!(prelude.contains(&format!("def {}(", c.alias(&f.id))));
    }
    use monty::{MontyRepl, ReplProgress};
    use monty_types::{CompileOptions, PrintWriter, ResourceLimits, ResourceTracker};
    let code = format!(
        "{prelude}\n_functions_call = lambda id, args: args\nsite.read_price(query='Dune')"
    );
    let result = MontyRepl::new(
        "functions.py",
        ResourceTracker::new(ResourceLimits::default()),
        CompileOptions::default(),
    )
    .feed_start(&code, vec![], PrintWriter::Disabled);
    assert!(
        matches!(result, Ok(ReplProgress::Complete { .. })),
        "{:?}",
        result.err().map(|e| e.error.to_string())
    );
}
#[test]
fn versioning_cap_lru_permissions_and_corruption_are_explicit() {
    let t = Temp::new();
    let store = Store::open(&t.0).with_limits(Limits {
        functions: 2,
        bytes: 65536,
    });
    store.upsert(function("a", "read_price", host())).unwrap();
    store.upsert(function("b", "read_price", host())).unwrap();
    store.record(&host(), "a", false, 200).unwrap();
    let mut fresh = function("c", "read_price", host());
    fresh.stats.created = 300;
    store.upsert(fresh).unwrap();
    let doc = store.load(&host()).unwrap();
    assert_eq!(
        doc.functions
            .iter()
            .map(|f| f.id.as_str())
            .collect::<Vec<_>>(),
        vec!["a", "c"]
    );
    assert_eq!(doc.functions[0].stats.uses, 1);
    assert_eq!(doc.functions[0].stats.failures, 1);
    store.upsert(function("a", "changed_name", host())).unwrap();
    assert_eq!(store.load(&host()).unwrap().functions[0].stats.uses, 1);
    let path = t.0.join("books.test/functions.json");
    let original = std::fs::read(&path).unwrap();
    use std::os::unix::fs::PermissionsExt;
    assert_eq!(
        std::fs::metadata(&path).unwrap().permissions().mode() & 0o777,
        0o600
    );
    assert_eq!(
        std::fs::metadata(path.parent().unwrap())
            .unwrap()
            .permissions()
            .mode()
            & 0o777,
        0o700
    );
    for value in [
        json!({"format_version":2,"functions":[]}),
        json!({"functions":[]}),
        json!([42]),
    ] {
        std::fs::write(&path, value.to_string()).unwrap();
        assert!(store
            .load(&host())
            .unwrap_err()
            .to_string()
            .contains("unsupported"));
        assert!(store.upsert(function("d", "read_price", host())).is_err());
        assert_eq!(std::fs::read_to_string(&path).unwrap(), value.to_string());
    }
    std::fs::write(&path, &original).unwrap();
    let decoded: Document = serde_json::from_slice(&original).unwrap();
    assert_eq!(decoded.format_version, FORMAT_VERSION);
    assert!(store.load(&Scope::Platform("..".into())).is_err());
    assert!(store.record(&host(), "missing", true, 10).is_err());
}
#[test]
fn ranking_5000_functions_timing() {
    let fs = (0..5000)
        .map(|i| {
            let mut f = function(
                &format!("id{i:05}"),
                &format!("read_inventory_price_{i}"),
                host(),
            );
            f.docstring.task = "Find product prices and inventory for the current shop".into();
            f.stats.successes = (i % 30) as u64;
            f.stats.last_success = Some(1000);
            f
        })
        .collect();
    let c = catalog(fs);
    for _ in 0..30 {
        std::hint::black_box(c.rank("https://books.test/", "product price inventory", None, 8));
    }
    let mut ns = Vec::new();
    for _ in 0..101 {
        let start = std::time::Instant::now();
        std::hint::black_box(c.rank("https://books.test/", "product price inventory", None, 8));
        ns.push(start.elapsed().as_nanos());
    }
    ns.sort();
    let median = ns[50] as f64 / 1000.0;
    let p95 = ns[95] as f64 / 1000.0;
    println!("rank 5000 functions k=8: median {median:.1} us, p95 {p95:.1} us (101 calls, 30 warmups; index construction excluded)");
    if !cfg!(debug_assertions) {
        assert!(
            median < 1000.0,
            "ranking median {median:.1} us exceeds 1 ms"
        );
    }
}

#[test]
fn explicit_null_defaults_roundtrip_and_bind_without_inventing_required_defaults() {
    let t = Temp::new();
    let store = Store::open(&t.0);
    let mut f = function("null_default", "read_price", host());
    f.signature.params = vec![
        Param {
            name: "optional".into(),
            r#type: Type::Any,
            default: Some(Value::Null),
            slot: None,
        },
        Param {
            name: "required".into(),
            r#type: Type::Str,
            default: None,
            slot: None,
        },
    ];
    store.upsert(f.clone()).unwrap();
    let f2 = store.load(&host()).unwrap().functions.remove(0);
    assert_eq!(f, f2);
    let bound = f2
        .bind(
            "books.test",
            &BTreeMap::from([("required".into(), json!("Dune"))]),
        )
        .unwrap();
    assert!(bound["optional"].is_null());
    assert!(f2
        .bind("books.test", &BTreeMap::new())
        .unwrap_err()
        .to_string()
        .contains("required"));
}
#[test]
fn dispatch_routes_all_origins_and_rejects_wrong_scope_arguments_and_proof() {
    #[derive(Default)]
    struct Fake {
        called: Vec<Kind>,
    }
    impl Runtime for Fake {
        type Output = Value;
        fn api(&mut self, f: &Function, args: &BTreeMap<String, Value>) -> anyhow::Result<Value> {
            self.called.push(f.kind);
            Ok(json!(args))
        }
        fn provider(
            &mut self,
            f: &Function,
            args: &BTreeMap<String, Value>,
        ) -> anyhow::Result<Value> {
            self.called.push(f.kind);
            Ok(json!(args))
        }
        fn program(
            &mut self,
            f: &Function,
            args: &BTreeMap<String, Value>,
        ) -> anyhow::Result<Value> {
            self.called.push(f.kind);
            Ok(json!(args))
        }
    }
    let mut fake = Fake::default();
    let args = BTreeMap::from([("query".into(), json!("Dune"))]);
    let api = function("api", "read_price", host());
    let provider = from_provider(
        &sources::Record::new(
            sources::Source::JsonLd,
            "https://books.test/",
            "shopify",
            "/".into(),
            json!({"@type":"Product","name":"Dune"}),
        )
        .unwrap(),
    )
    .unwrap()
    .remove(0);
    let program = from_program(
        "Read price",
        "done(read('main'))",
        vec![],
        &[],
        &evidence(),
        &[],
    )
    .unwrap();
    for f in [&api, &provider, &program] {
        let supplied = if f.kind == Kind::Api {
            &args
        } else {
            &BTreeMap::new()
        };
        dispatch(&mut fake, f, "https://books.test/", None, supplied).unwrap();
    }
    assert_eq!(fake.called, vec![Kind::Api, Kind::Published, Kind::Program]);
    assert!(dispatch(&mut fake, &api, "https://other.test/", None, &args).is_err());
    assert!(dispatch(
        &mut fake,
        &api,
        "https://books.test/",
        None,
        &BTreeMap::from([("query".into(), json!(42))])
    )
    .is_err());
    let mut unproven = api.clone();
    unproven.contract.proven = false;
    assert!(dispatch(&mut fake, &unproven, "https://books.test/", None, &args).is_err());
    let mut disabled = api.clone();
    disabled.disabled_on_hosts.insert("books.test".into());
    assert!(dispatch(&mut fake, &disabled, "https://books.test/", None, &args).is_err());
    let mut platform = api;
    platform.scope = Scope::Platform("shopify".into());
    assert!(dispatch(&mut fake, &platform, "https://books.test/", None, &args).is_err());
    dispatch(
        &mut fake,
        &platform,
        "https://books.test/",
        Some("shopify"),
        &args,
    )
    .unwrap();
    assert_eq!(fake.called.len(), 4);
}
#[test]
fn store_catalog_resolves_exact_origin_platform_and_loads_weights_once() {
    let t = Temp::new();
    let store = Store::open(&t.0);
    store.upsert(function("h", "read_price", host())).unwrap();
    store
        .upsert(function(
            "p",
            "read_price",
            Scope::Platform("shopify".into()),
        ))
        .unwrap();
    std::fs::write(
        t.0.join("books.test/platform.json"),
        json!({"format_version":1,"https://books.test":{"id":"shopify","conflicted":false}})
            .to_string(),
    )
    .unwrap();
    let c = store.catalog("https://books.test/").unwrap();
    assert_eq!(c.rank("https://books.test/", "price", None, 8).len(), 2);
    std::fs::write(t.0.join("source-weights.json"), "broken").unwrap();
    assert_eq!(c.rank("https://books.test/", "price", None, 8).len(), 2);
    assert!(store.catalog("https://books.test/").is_err());
    std::fs::remove_file(t.0.join("source-weights.json")).unwrap();
    assert_eq!(
        store
            .catalog("http://books.test/")
            .unwrap()
            .rank("http://books.test/", "price", None, 8)
            .len(),
        1
    );
    std::fs::write(
        t.0.join("books.test/platform.json"),
        json!({"https://books.test":{"id":"shopify","conflicted":true}}).to_string(),
    )
    .unwrap();
    assert_eq!(
        store
            .catalog("https://books.test/")
            .unwrap()
            .rank("https://books.test/", "price", None, 8)
            .len(),
        1
    );
}
#[test]
fn individual_rank_boosts_and_keywords_affect_order() {
    let mut base = function("z", "read_price", host());
    base.returns = Returns::Scalar(Type::Str);
    let mut other = base.clone();
    other.id = "a".into();
    for mode in 0..5 {
        let mut boosted = base.clone();
        match mode {
            0 => boosted.stats.successes = 5,
            1 => boosted.stats.last_success = Some(1000),
            2 => {
                boosted.page_types.insert("listing".into());
            }
            3 => boosted.source_weight = 2.0,
            _ => other.stats.failures = 5,
        }
        let c = catalog(vec![other.clone(), boosted]);
        assert_eq!(
            c.rank("https://books.test/", "price", Some("listing"), 1)[0]
                .0
                .id,
            "z",
            "mode {mode}"
        );
    }
    let mut irrelevant = base.clone();
    irrelevant.id = "a".into();
    irrelevant.name = "read_author".into();
    irrelevant.docstring.summary = "Read authors".into();
    let c = catalog(vec![irrelevant, base]);
    assert_eq!(
        c.rank("https://books.test/", "prices", None, 1)[0].0.id,
        "z"
    );
}

#[test]
fn bounded_byte_storage_and_busy_lock_preserve_the_committed_file() {
    let t = Temp::new();
    let mut a = function("a", "read_price", host());
    a.stats.created = 100;
    let mut b = a.clone();
    b.id = "b".into();
    b.stats.created = 200;
    let one = serde_json::to_vec_pretty(&Document {
        format_version: FORMAT_VERSION,
        functions: vec![a.clone()],
    })
    .unwrap()
    .len() as u64;
    let store = Store::open(&t.0).with_limits(Limits {
        functions: 10,
        bytes: one + 16,
    });
    store.upsert(a.clone()).unwrap();
    store.upsert(b).unwrap();
    assert_eq!(store.load(&host()).unwrap().functions[0].id, "b");
    let path = t.0.join("books.test/functions.json");
    let original = std::fs::read(&path).unwrap();
    let mut oversized = a.clone();
    oversized.docstring.task = "x".repeat(one as usize);
    assert!(store.upsert(oversized).is_err());
    assert_eq!(std::fs::read(&path).unwrap(), original);
    use std::os::fd::AsRawFd;
    let file = std::fs::File::open(t.0.join("books.test/.functions.lock")).unwrap();
    assert_eq!(
        unsafe { libc::flock(file.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) },
        0
    );
    assert!(store.upsert(a).unwrap_err().to_string().contains("busy"));
    assert_eq!(std::fs::read(&path).unwrap(), original);
}
#[test]
fn slice_three_sample_redaction_keeps_types_and_public_values() {
    let mut e = endpoint();
    e["response_samples"][0][0] = json!({"title":"Dune","token":123,"password":true,"nested":"{\"apiKey\":\"private\",\"price\":10}","link":"https://user:secret@books.test/token/private?q=Dune&api_key=private#secret","items":[{"name":"api_key","value":"private"}],"auth":"Bearer private","form":"price=10&token=private","headers":{"X-Session":"private","X-Powered-By":"public"},"js":{"kind":"js","target":"private"},"template":"/token/private"});
    let f = from_endpoint(&e).unwrap();
    let sample = f.sample.unwrap();
    assert_eq!(sample["title"], "Dune");
    assert_eq!(sample["token"], 0);
    assert_eq!(sample["password"], false);
    assert!(!sample.to_string().contains("private"));
    assert!(!sample["link"].as_str().unwrap().contains("user"));
    assert_eq!(
        serde_json::from_str::<Value>(sample["nested"].as_str().unwrap()).unwrap()["price"],
        10
    );
}
#[test]
fn program_write_without_effect_contract_remains_unproven() {
    let f = from_program(
        "Fill Dune",
        "fill('textbox', 'Dune')",
        vec![],
        &[],
        &evidence(),
        &[],
    )
    .unwrap();
    assert!(!f.contract.proven);
    assert_eq!(f.contract.idempotency, Idempotency::Unknown);
    let f = from_program(
        "Read price",
        "js('document.title')",
        vec![],
        &[],
        &evidence(),
        &[],
    )
    .unwrap();
    assert!(!f.contract.proven);
    let mut e = evidence();
    e.result = Some(json!([]));
    assert!(
        from_program("Read price", "done(read('main'))", vec![], &[], &e, &[])
            .unwrap()
            .sample
            .is_none()
    );
}

#[test]
fn candidates_never_enter_hints_and_named_functions_outrank_candidates() {
    let mut named = function("named", "named_read", host());
    named.named = true;
    named.evidence_linked = false;
    let mut candidate = function("candidate", "price", host());
    candidate.evidence_linked = false;
    candidate.stats.successes = 10000;
    let c = catalog(vec![candidate, named]);
    let hint = c.brief_section("https://books.test/", "price", None, 1400);
    assert!(hint.contains("named_read("), "{hint}");
    assert!(!hint.contains(" price("), "{hint}");
    // An unnamed program that already answered is shown after named functions;
    // one that never succeeded is not.
    let task = "https://books.test/ price of Dune";
    let source = "navigate('https://books.test/')\ndone(read('p.price_color'))";
    let mut answered = from_program(
        task,
        source,
        goal_slots(task, source).unwrap(),
        &[],
        &evidence(),
        &[],
    )
    .unwrap();
    answered.id = "answered".into();
    answered.name = "price_of_dune".into();
    answered.stats.successes = 1;
    let mut unused = answered.clone();
    unused.id = "unused".into();
    unused.name = "unused_program".into();
    unused.stats.successes = 0;
    let with_program = catalog(vec![
        answered,
        unused,
        function("named", "named_read", host()),
    ]);
    let hint = with_program.brief_section("https://books.test/", "price of Dune", None, 1400);
    assert!(hint.starts_with("functions: named_read("), "{hint}");
    assert!(
        hint.contains("\n  price_of_dune(")
            && hint.contains("; task: price of Dune; run price_of_dune("),
        "{hint}"
    );
    assert!(!hint.contains("unused_program("), "{hint}");
    assert_eq!(
        c.rank("https://books.test/", "price", None, 2)[0].0.id,
        "named"
    );
    let descriptions = c.descriptions("https://books.test/", "", "price", 10);
    assert_eq!(descriptions.as_array().unwrap().len(), 2);
    assert!(descriptions
        .as_array()
        .unwrap()
        .iter()
        .any(|f| f["candidate"] == true));
}

#[test]
fn slots_bind_complete_expressions_and_keep_structural_literals_intact() {
    let structural = "query='Dune'\n_function_bound_call('endpoint', ['query'], [query], {})\ndone(query,save='book_details')";
    let slots = goal_slots(
        "Read Dune from endpoint with query; save book_details",
        structural,
    )
    .unwrap();
    assert_eq!(slots.len(), 1);
    assert_eq!(slots[0].default, Some(json!("Dune")));
    let source = "query='Dune'\nfind(query)\ndone(read('main'),save='book_details')";
    let slots = goal_slots("Read Dune details", source).unwrap();
    assert_eq!(slots.len(), 1);
    let mut f = from_program(
        "Read Dune details",
        source,
        slots,
        &[],
        &ProgramEvidence {
            url: "https://books.test/".into(),
            platform: None,
            proof: BTreeMap::from([
                ("automatic grounding".into(), "read".into()),
                ("__webjit_runtime_contract:4".into(), "guard".into()),
            ]),
            result: None,
            page_types: BTreeSet::new(),
        },
        &[],
    )
    .unwrap();
    f.named = true;
    let attack = "x'\n); navigate('https://evil.test') #";
    let args = f
        .bind(
            "books.test",
            &BTreeMap::from([("p1".into(), json!(attack))]),
        )
        .unwrap();
    let bound = bind_program(&f, &args).unwrap();
    assert!(ruff_python_parser::parse_module(&bound).is_ok());
    assert!(bound.starts_with(&format!("query={}", json!(attack))));
    assert!(bound.contains("read('main')"));
    assert!(first_navigation_url(&bound).is_none());
}

#[test]
fn named_functions_own_their_name_and_saved_dependencies_keep_their_id() {
    let endpoint = function("endpoint", "read_price", host());
    let before = catalog(vec![endpoint.clone()]);
    let bound = before
        .bind_calls(
            "call=site.read_price\nanswer=call(query='Dune')",
            &BTreeSet::from(["endpoint".into()]),
        )
        .unwrap();
    let mut named = function("named", "read_price", host());
    named.named = true;
    let after = catalog(vec![endpoint, named]);
    assert_eq!(after.resolve("read_price").unwrap().id, "named");
    let code=format!("{}\n_functions_call=lambda id,args: {{'id':id,'args':args}}\n{bound}\nassert answer['id']=='endpoint'\nassert answer['args']['query']=='Dune'",after.prelude("https://books.test/"));
    use monty::{MontyRepl, ReplProgress};
    use monty_types::{CompileOptions, PrintWriter, ResourceLimits, ResourceTracker};
    let result = MontyRepl::new(
        "bindings.py",
        ResourceTracker::new(ResourceLimits::default()),
        CompileOptions::default(),
    )
    .feed_start(&code, vec![], PrintWriter::Disabled);
    assert!(
        matches!(result, Ok(ReplProgress::Complete { .. })),
        "{:?}",
        result.err().map(|e| e.error.to_string())
    );
    assert_eq!(
        before
            .bind_calls(
                "site=custom\nsite.read_price()",
                &BTreeSet::from(["endpoint".into()])
            )
            .unwrap(),
        "site=custom\nsite.read_price()"
    );
}

#[test]
fn program_endpoint_retains_task_name_and_topic_rows_in_ranked_brief() {
    let task = "titles of the five newest topics in the support category";
    let data = json!({"users":[{"username":"Alice"}],"topic_list":{"topics":[{"title":"Newest","id":7,"created_at":"2026-11-07"}]}});
    let e = json!({"id":"latest","origin":"https://books.test","method":"GET","template":"/latest.json?order={order}","program_fetch":true,"task":"titles of the five newest topics","function":"latest_topics","params":[{"name":"order","python_name":"order","type":"str"}],"response_schema":webjit_jit::schema::build(std::slice::from_ref(&data)),"response_samples":[data]});
    let mut f = from_endpoint(&e).unwrap();
    f.evidence_linked = true;
    assert_eq!(f.name, "latest_topics");
    assert_eq!(f.sample.as_ref().unwrap()["title"], "Newest");
    assert_eq!(f.signature.params[0].name, "order");
    let catalog = catalog(vec![function("hot", "list_hot_users", host()), f]);
    let brief = catalog.brief_section("https://books.test", task, None, 800);
    assert!(
        brief
            .lines()
            .next()
            .unwrap()
            .contains("latest_topics(order:str)"),
        "{brief}"
    );
}

#[test]
fn all_skips_noncanonical_host_directories_left_by_earlier_releases() {
    let temp = Temp::new();
    let store = Store::open(&temp.0);
    store
        .upsert(function(
            "hn",
            "top_story",
            Scope::Host("news.ycombinator.com".into()),
        ))
        .unwrap();
    let stale = temp.0.join("www.gradescope.com");
    std::fs::create_dir_all(&stale).unwrap();
    std::fs::write(stale.join("functions.json"), b"{}").unwrap();
    let names: Vec<_> = store.all().unwrap().into_iter().map(|f| f.name).collect();
    assert_eq!(names, vec!["top_story"]);
}
