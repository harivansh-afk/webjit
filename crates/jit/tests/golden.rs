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
fn local_template_and_generation_goldens() {
    for name in ["json", "html", "graphql", "cursor"] {
        let dir = fixture(name);
        let rs = webjit_jit::ingest::records(&dir.join("requests.jsonl")).unwrap();
        assert_eq!(
            serde_json::json!(webjit_jit::template::templates(&rs)),
            read(dir.join("templates.json")),
            "{name} templates"
        );
        let mut es = webjit_jit::template::templates(&rs);
        webjit_jit::label::label(&mut es).unwrap();
        assert_eq!(
            serde_json::json!(es),
            read(dir.join("labelled.json")),
            "{name} mechanical classification"
        );
        let source = webjit_jit::generate::generate(&mut es).unwrap();
        assert_eq!(
            source,
            std::fs::read_to_string(dir.join("sdk.py")).unwrap(),
            "{name} CPython source"
        );
        let monty = webjit_jit::generate::generate_monty(&mut es).unwrap();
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
async fn local_ingest_goldens() {
    for name in ["json", "html", "graphql", "cursor"] {
        let dir = fixture(name);
        let dest = std::env::temp_dir().join(format!(
            "webjit-golden-{name}-{}",
            webjit_jit::ingest::stamp()
        ));
        let records = webjit_jit::ingest::records(&dir.join("requests.jsonl")).unwrap();
        webjit_jit::ingest::compile_host(&records, &dest)
            .await
            .unwrap();
        for file in ["endpoints.json", "sdk.py", "sdk.monty.py", "sdk_brief.md"] {
            assert_eq!(
                std::fs::read_to_string(dest.join(file)).unwrap(),
                std::fs::read_to_string(dir.join("atlas/example.com").join(file)).unwrap(),
                "{name} {file}"
            );
        }
        // A fresh compile must be byte stable, including source and metadata.
        let first = std::fs::read(dest.join("endpoints.json")).unwrap();
        webjit_jit::ingest::compile_host(&records, &dest)
            .await
            .unwrap();
        assert_eq!(
            std::fs::read_to_string(dest.join("endpoints.json")).unwrap(),
            String::from_utf8(first).unwrap()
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
