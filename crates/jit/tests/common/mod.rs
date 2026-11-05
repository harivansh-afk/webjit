#![allow(dead_code)]
use serde_json::{json, Value};
pub fn record(path: &str, value: Value) -> Value {
    json!({"origin":"https://example.com","action":{"kind":"search"},"request":{"url":format!("https://example.com{path}"),"method":"GET","post_data":null,"headers":{}},"response":{"status":200,"mime":"application/json","body":value.to_string(),"body_truncated":false}})
}
pub fn data() -> Value {
    json!({"results":[{"name":"Book","cost":12.5,"meta":{"sku":"a"}}]})
}
pub fn labelled(records: &[Value]) -> Vec<Value> {
    let mut es = webjit_jit::template::templates(records);
    for e in &mut es {
        e["data"] = json!(true);
        e["safe"] = json!(true);
        e["safe_probability"] = json!(0.99);
        e["semantics"] = json!("search");
        e["field_labels"] = json!([{"path":["results","*","name"],"semantics":"title"},{"path":["results","*","cost"],"semantics":"price"}]);
        for p in e["params"].as_array_mut().unwrap() {
            p["semantics"] = json!(if p["name"] == "page" { "page" } else { "query" });
        }
    }
    es
}
pub fn generated(records: &[Value]) -> Vec<Value> {
    let mut es = labelled(records);
    webjit_jit::generate::generate(&mut es);
    es
}
pub struct Temp(pub std::path::PathBuf);
impl Temp {
    pub fn new() -> Self {
        let p = std::env::temp_dir().join(format!("jit-spec-{}", webjit_jit::ingest::stamp()));
        std::fs::create_dir_all(&p).unwrap();
        Self(p)
    }
}
impl Drop for Temp {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}
pub fn detail() -> Value {
    json!({"id":"detail","function":"detail_item","generated":true,"semantics":"detail","origin":"https://example.com","template":"/api/item/{id}","params":[{"name":"id","python_name":"id","type":"int","location":"path","semantics":"id","example":1}]})
}
pub fn cache_labels(records: &[Value], dest: &std::path::Path) {
    let cache = dest.join("decisions");
    std::fs::create_dir_all(&cache).unwrap();
    for e in webjit_jit::template::templates(records) {
        let (qs, _, ev) = webjit_jit::label::plan(&e);
        let digest = webjit_jit::label::digest(&json!([qs, ev]));
        let answers = vec![
            json!({"endpoint":e["id"],"target":{"kind":"data","key":null},"answer":true,"probability":0.99}),
            json!({"endpoint":e["id"],"target":{"kind":"semantics","key":null},"answer":"detail","probability":0.99}),
            json!({"endpoint":e["id"],"target":{"kind":"safe","key":null},"answer":true,"probability":0.99}),
        ];
        std::fs::write(
            cache.join(format!("labels-{digest}.json")),
            json!({"answers":answers}).to_string(),
        )
        .unwrap();
    }
}
pub fn endpoints(dest: &std::path::Path) -> Vec<Value> {
    serde_json::from_slice::<Value>(&std::fs::read(dest.join("endpoints.json")).unwrap())
        .unwrap()
        .as_array()
        .unwrap()
        .clone()
}
