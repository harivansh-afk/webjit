//! Registry regressions expressed against the unified function store.
use serde_json::{json, Value};
use std::{
    collections::BTreeMap,
    fs,
    time::{Duration, Instant},
};
use webjit_functions::*;

fn scope() -> Scope {
    Scope::Host("books.test".into())
}
fn program(goal: &str, source: &str) -> Function {
    from_program(
        goal,
        source,
        goal_slots(goal, source).unwrap(),
        &[],
        &ProgramEvidence {
            url: "https://books.test/".into(),
            platform: None,
            proof: BTreeMap::from([
                ("title".into(), "read".into()),
                ("__webjit_runtime_contract:4".into(), "guard".into()),
            ]),
            result: Some(json!("Dune")),
            page_types: Default::default(),
        },
        &[],
    )
    .unwrap()
}
fn read() -> Function {
    program(
        "https://books.test/ Read Dune",
        "find('Dune')\ndone(read('main'))",
    )
}
fn fixture() -> (tempfile::TempDir, Store, Function) {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(dir.path());
    let f = read();
    store.upsert(f.clone()).unwrap();
    (dir, store, f)
}
fn retry(mut operation: impl FnMut() -> anyhow::Result<()>) {
    let deadline = Instant::now() + Duration::from_secs(20);
    loop {
        match operation() {
            Ok(()) => return,
            Err(e) => {
                assert!(
                    e.to_string().contains("busy") && Instant::now() < deadline,
                    "{e:#}"
                );
                std::thread::sleep(Duration::from_millis(1));
            }
        }
    }
}
#[test]
fn process_worker() {
    let Some(root) = std::env::var_os("WEBJIT_FUNCTION_PORT_ROOT") else {
        return;
    };
    let store = Store::open(root);
    let f = read();
    for _ in 0..12 {
        retry(|| store.upsert(f.clone()));
        retry(|| store.record(&scope(), &f.id, true, 20));
        retry(|| store.record(&scope(), &f.id, false, 21));
    }
}
#[test]
fn independent_processes_preserve_stores_counters_and_complete_json() {
    let (dir, store, f) = fixture();
    let path = dir.path().join("books.test/functions.json");
    let mut children = (0..4)
        .map(|_| {
            std::process::Command::new(std::env::current_exe().unwrap())
                .args(["--exact", "process_worker"])
                .env("WEBJIT_FUNCTION_PORT_ROOT", dir.path())
                .stdout(std::process::Stdio::null())
                .spawn()
                .unwrap()
        })
        .collect::<Vec<_>>();
    let deadline = Instant::now() + Duration::from_secs(30);
    while children.iter_mut().any(|c| c.try_wait().unwrap().is_none()) {
        let doc: Document = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        assert_eq!(doc.functions.len(), 1);
        assert!(doc.functions[0].contract.proven);
        assert!(Instant::now() < deadline);
        std::thread::sleep(Duration::from_millis(1));
    }
    for mut child in children {
        assert!(child.wait().unwrap().success());
    }
    let stats = &store.load(&scope()).unwrap().functions[0].stats;
    assert_eq!((stats.successes, stats.failures, stats.uses), (49, 48, 96));
    let mut doc = store.load(&scope()).unwrap();
    doc.functions[0].stats.successes = u64::MAX;
    doc.functions[0].stats.failures = u64::MAX;
    fs::write(&path, serde_json::to_vec(&doc).unwrap()).unwrap();
    store.record(&scope(), &f.id, true, 30).unwrap();
    store.record(&scope(), &f.id, false, 31).unwrap();
    let stats = &store.load(&scope()).unwrap().functions[0].stats;
    assert_eq!((stats.successes, stats.failures), (u64::MAX, u64::MAX));
}
#[test]
fn schema_evidence_and_generation_cache_fail_closed() {
    let (dir, store, _) = fixture();
    let path = dir.path().join("books.test/functions.json");
    let original = fs::read(&path).unwrap();
    assert!(store
        .find_program("https://books.test/ Read Dune")
        .unwrap()
        .is_some());
    // Every read sees the current envelope. No process-wide generation cache exists.
    let mut doc: Value = serde_json::from_slice(&original).unwrap();
    doc["functions"][0]["origin"]["evidence"]["proof"]
        .as_object_mut()
        .unwrap()
        .remove("__webjit_runtime_contract:4");
    fs::write(&path, doc.to_string()).unwrap();
    assert!(store
        .find_program("https://books.test/ Read Dune")
        .unwrap()
        .is_none());
    fs::write(&path, &original).unwrap();
    assert!(store
        .find_program("https://books.test/ Read Dune")
        .unwrap()
        .is_some());
    doc.as_object_mut().unwrap().remove("format_version");
    fs::write(&path, doc.to_string()).unwrap();
    assert!(store.load(&scope()).is_err());
    assert_eq!(fs::read_to_string(path).unwrap(), doc.to_string());
}
#[test]
fn future_envelopes_with_unknown_payloads_are_preserved() {
    let (dir, store, f) = fixture();
    let path = dir.path().join("books.test/functions.json");
    let bytes = br#"{"format_version":999,"new_payload":[1,2,3]}"#;
    fs::write(&path, bytes).unwrap();
    assert!(store.load(&scope()).is_err());
    assert!(store.record(&scope(), &f.id, true, 10).is_err());
    assert!(store.upsert(f).is_err());
    assert_eq!(fs::read(path).unwrap(), bytes);
}
#[test]
fn corrupt_and_oversized_entries_are_diagnostic_and_preserved() {
    let (dir, store, f) = fixture();
    let path = dir.path().join("books.test/functions.json");
    fs::write(&path, b"{interrupted").unwrap();
    assert!(store.load(&scope()).is_err());
    assert!(store.record(&scope(), &f.id, false, 10).is_err());
    assert_eq!(fs::read(&path).unwrap(), b"{interrupted");
    fs::File::create(&path)
        .unwrap()
        .set_len(16 * 1024 * 1024 + 1)
        .unwrap();
    assert!(store.load(&scope()).is_err());
    assert!(store.upsert(f).is_err());
    assert_eq!(fs::metadata(path).unwrap().len(), 16 * 1024 * 1024 + 1);
}
#[test]
fn count_and_byte_caps_preserve_recently_used_functions() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(dir.path()).with_limits(Limits {
        functions: 2,
        bytes: 16384,
    });
    for (id, age) in [("old", 1), ("recent", 2)] {
        let mut f = read();
        f.id = id.into();
        f.stats.created = age;
        f.stats.last_success = Some(age);
        store.upsert(f).unwrap();
    }
    store.record(&scope(), "old", false, 100).unwrap();
    let mut f = read();
    f.id = "new".into();
    f.stats.created = 200;
    f.stats.last_success = Some(200);
    store.upsert(f).unwrap();
    let doc = store.load(&scope()).unwrap();
    assert_eq!(doc.functions.len(), 2);
    assert!(doc.functions.iter().any(|f| f.id == "old"));
    assert!(!doc.functions.iter().any(|f| f.id == "recent"));
    assert!(
        fs::metadata(dir.path().join("books.test/functions.json"))
            .unwrap()
            .len()
            <= 16384
    );
}
#[test]
fn oversized_store_preserves_committed_entry_and_ignores_interrupted_temp() {
    let (dir, _, f) = fixture();
    let path = dir.path().join("books.test/functions.json");
    let original = fs::read(&path).unwrap();
    let store = Store::open(dir.path()).with_limits(Limits {
        functions: 10,
        bytes: original.len() as u64 + 64,
    });
    let mut huge = f.clone();
    huge.docstring.task = "x".repeat(20000);
    assert!(store.upsert(huge).is_err());
    assert_eq!(fs::read(&path).unwrap(), original);
    fs::write(
        path.parent().unwrap().join(".webjit-tmp-killed"),
        b"{partial",
    )
    .unwrap();
    assert_eq!(store.load(&scope()).unwrap().functions, vec![f]);
}
#[test]
fn path_identity_permissions_and_failed_mutations_are_explicit() {
    use std::os::unix::fs::PermissionsExt;
    let (dir, store, f) = fixture();
    for host in ["..", ".", "...", "a/b", "a:b", "www.example.com"] {
        assert!(store.load(&Scope::Host(host.into())).is_err(), "{host}");
    }
    assert!(store.record(&scope(), "../outside", true, 10).is_err());
    let path = dir.path().join("books.test/functions.json");
    assert_eq!(
        fs::metadata(&path).unwrap().permissions().mode() & 0o777,
        0o600
    );
    assert_eq!(
        fs::metadata(path.parent().unwrap())
            .unwrap()
            .permissions()
            .mode()
            & 0o777,
        0o700
    );
    fs::remove_file(&path).unwrap();
    fs::create_dir(&path).unwrap();
    assert!(store.upsert(f).is_err());
}
#[test]
fn writes_persist_and_legacy_requires_proof_until_restored() {
    let (dir, store, mut f) = fixture();
    f.contract.write_kinds = vec![WriteKind::Fill, WriteKind::Submit];
    store.upsert(f.clone()).unwrap();
    assert_eq!(
        store.load(&scope()).unwrap().functions[0]
            .contract
            .write_kinds,
        f.contract.write_kinds
    );
    let path = dir.path().join("books.test/functions.json");
    let mut doc = store.load(&scope()).unwrap();
    doc.functions[0].contract.proven = false;
    fs::write(path, serde_json::to_vec(&doc).unwrap()).unwrap();
    assert!(store.find_program(&f.docstring.task).unwrap().is_none());
    assert!(doc.functions[0].bind_program(&BTreeMap::new()).is_err());
    f.contract.write_kinds.clear();
    store.upsert(f.clone()).unwrap();
    assert!(store.find_program(&f.docstring.task).unwrap().is_some());
}
#[test]
fn skips_legacy_or_missing_proofs_without_mutating_originals() {
    let (dir, store, f) = fixture();
    let path = dir.path().join("books.test/functions.json");
    let mut doc = store.load(&scope()).unwrap();
    if let Origin::Program { evidence, .. } = &mut doc.functions[0].origin {
        evidence["proof"] = json!({"title":"read"});
    }
    let bytes = serde_json::to_vec(&doc).unwrap();
    fs::write(&path, &bytes).unwrap();
    assert!(store.find_program(&f.docstring.task).unwrap().is_none());
    assert_eq!(fs::read(path).unwrap(), bytes);
}
#[test]
fn parameterizes_fill_literals_that_appear_in_the_goal() {
    let goal = "https://books.test/ Search for Rust programming language";
    let source =
        "fill('searchbox Search','Rust programming language',submit=True)\ndone(read('main'))";
    let f = program(goal, source);
    assert_eq!(f.signature.params.len(), 1);
    assert_eq!(
        f.signature.params[0].default,
        Some(json!("Rust programming language"))
    );
}
#[test]
fn find_binds_new_arguments() {
    let (_dir, store, _) = fixture();
    let b = store
        .find_program("https://books.test/ Read Foundation")
        .unwrap()
        .unwrap();
    assert!(b.program.contains("\"Foundation\""));
    assert!(store
        .find_program("https://other.test/ Read Foundation")
        .unwrap()
        .is_none());
    assert!(store
        .find_program("https://books.test/ List sections")
        .unwrap()
        .is_none());
}
#[test]
fn site_key() {
    for (goal, host) in [
        (
            "open https://www.GitHub.com/vercel-labs/x now",
            "github.com",
        ),
        ("open HTTPS://Example.COM now", "example.com"),
    ] {
        assert_eq!(
            webjit_core::url::site_key(goal_url(goal).unwrap()).unwrap(),
            host
        );
    }
    assert!(goal_url("no url").is_none());
}
#[test]
fn template_spacing_and_requirement_labels_are_not_goal_wildcards() {
    let f = program(
        "https://books.test/ report the information link",
        "navigate('https://books.test/')\ndone(read('link Learn more'))",
    );
    assert!(f.signature.params.is_empty());
    let (_dir, store, _) = fixture();
    assert!(store
        .find_program("https://books.test/  Read   Dune")
        .unwrap()
        .is_some());
}
#[test]
fn ranks_site_tokens_platform_rate_and_recency_deterministically() {
    let mut a = read();
    a.named = true;
    a.name = "read_price".into();
    a.docstring.task = "book price".into();
    let mut b = a.clone();
    b.id = "other".into();
    b.scope = Scope::Host("other.test".into());
    b.stats.successes = 1000;
    let c = Catalog::new(vec![b, a.clone()], BTreeMap::new()).unwrap();
    assert_eq!(
        c.rank("https://books.test/", "book price", None, 1)[0].0.id,
        a.id
    );
    assert_eq!(
        c.rank("https://books.test/", "book price", None, 1)[0].0.id,
        c.rank("https://books.test/", "book price", None, 1)[0].0.id
    );
}
#[test]
fn rebinding_is_literal_only_and_binds_structured_contracts() {
    let mut f = read();
    let contracts = json!([{"identity":{"name":"Dune","href":"https://books.test/Dune?q=Dune","partial":"Dune extra","origin":"https://Dune/"},"effect":{"navigation":true}}]);
    if let Origin::Program { evidence, .. } = &mut f.origin {
        evidence["proof"][format!("__webjit_write_contracts:{contracts}")] = json!("guard");
    }
    let attack = "O'Reilly\n); navigate('https://evil.test') #";
    let bound = f
        .bind_program(&BTreeMap::from([("p1".into(), json!(attack))]))
        .unwrap();
    assert!(ruff_python_parser::parse_module(&bound.program).is_ok());
    let bound = f
        .bind_program(&BTreeMap::from([("p1".into(), json!("Soumission"))]))
        .unwrap();
    let proof = bound
        .proof
        .keys()
        .find_map(|k| k.strip_prefix("__webjit_write_contracts:"))
        .unwrap();
    let value: Value = serde_json::from_str(proof).unwrap();
    assert_eq!(
        value[0]["identity"]["href"],
        "https://books.test/Soumission?q=Soumission"
    );
    assert_eq!(value[0]["identity"]["name"], "Soumission");
    assert_eq!(value[0]["identity"]["partial"], "Dune extra");
    assert_eq!(value[0]["identity"]["origin"], "https://dune/");
    assert!(f
        .bind_program(&BTreeMap::from([("unknown".into(), json!("x"))]))
        .is_err());
}
#[test]
fn brief_is_bounded_and_has_actionable_matches() {
    let mut a = read();
    a.named = true;
    a.name = "book_title".into();
    let mut b = a.clone();
    b.id = "price".into();
    b.name = "book_price".into();
    let c = Catalog::new(vec![a, b], BTreeMap::new()).unwrap();
    let hint = c.brief_section("https://books.test/", "Read Dune", None, 500);
    assert!(hint.len() <= 500);
    assert!(
        hint.contains("book_title(p1:str=\"Dune\")")
            && hint.contains("book_price(p1:str=\"Dune\")"),
        "{hint}"
    );
    assert!(!hint.contains("reuse:"));
}

#[test]
fn http_program_tier_survives_upsert_and_records_only_accepted_results() {
    let (_dir, store, f) = fixture();
    store.record(&scope(), &f.id, false, 10).unwrap();
    store.remember_tier(&scope(), &f.id, "http").unwrap();
    store.upsert(f.clone()).unwrap();
    let saved = store.load(&scope()).unwrap().functions.remove(0);
    assert_eq!(saved.stats.tier.as_deref(), Some("http"));
    assert_eq!(saved.stats.failures, 1);
    assert_eq!(saved.stats.successes, 1);
    assert!(store.remember_tier(&scope(), &f.id, "unknown").is_err());
}
