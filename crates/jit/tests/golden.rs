use serde_json::Value;
use std::path::PathBuf;
fn fixture(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(name)
}
fn read(path: PathBuf) -> Value {
    serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap()
}
#[test]
fn python_template_and_generation_goldens() {
    for name in ["json", "html", "graphql", "cursor"] {
        let dir = fixture(name);
        let rs = webjit_jit::ingest::records(&dir.join("requests.jsonl")).unwrap();
        assert_eq!(
            serde_json::json!(webjit_jit::template::templates(&rs)),
            read(dir.join("templates.json")),
            "{name} templates"
        );
        let mut es = read(dir.join("labelled.json")).as_array().unwrap().clone();
        let source = webjit_jit::generate::generate(&mut es);
        assert_eq!(
            source,
            std::fs::read_to_string(dir.join("sdk.py")).unwrap(),
            "{name} CPython source"
        );
        let monty = webjit_jit::generate::generate_monty(&mut es);
        assert_eq!(
            monty,
            std::fs::read_to_string(dir.join("sdk.monty.py")).unwrap(),
            "{name} Monty source"
        );
        assert_eq!(
            serde_json::json!(es),
            read(dir.join("generated.json")),
            "{name} generated metadata"
        );
    }
}
#[tokio::test]
async fn python_ingest_goldens() {
    for name in ["json", "html"] {
        let dir = fixture(name);
        let dest = std::env::temp_dir().join(format!(
            "webjit-golden-{name}-{}",
            webjit_jit::ingest::stamp()
        ));
        let records = webjit_jit::ingest::records(&dir.join("requests.jsonl")).unwrap();
        webjit_jit::ingest::compile_host(&records, &dest)
            .await
            .unwrap();
        assert_eq!(
            read(dest.join("endpoints.json")),
            read(dir.join("python-atlas/example.com/endpoints.json")),
            "{name} ingest"
        );
        assert_eq!(
            read(dest.join("labels.json")),
            read(dir.join("python-atlas/example.com/labels.json"))
        );
        std::fs::remove_dir_all(dest).unwrap();
    }
}
#[test]
fn genson_schema_differential() {
    let cases: Value = serde_json::from_str(include_str!("fixtures/schemas.json")).unwrap();
    for (i, c) in cases.as_array().unwrap().iter().enumerate() {
        assert_eq!(
            webjit_jit::schema::build(c["samples"].as_array().unwrap()),
            c["schema"],
            "schema case {i}"
        );
    }
}
