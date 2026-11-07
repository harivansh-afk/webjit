//! Compiler entry point must work without external runtimes or model credentials.
mod support;
use std::process::Command;
#[test]
fn native_ingest_cli_accepts_array_reports_and_removes_only_successful_recordings() {
    let root = support::unique_root("cli-ingest");
    let run = root.join("run");
    std::fs::create_dir_all(&run).unwrap();
    let input = run.join("requests.jsonl");
    std::fs::write(
        &input,
        include_str!("../../crates/jit/tests/fixtures/json/requests.jsonl"),
    )
    .unwrap();
    let mut command = Command::new(env!("CARGO_BIN_EXE_webjit"));
    let out = support::isolated(&mut command, &root)
        .env("PATH", "")
        .args(["jit", "ingest"])
        .arg(&input)
        .arg("--atlas")
        .arg(root.join("atlas"))
        .arg("--remove-recording")
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let reports: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(reports[0]["status"], "ok");
    assert!(!input.exists());
    let endpoints: serde_json::Value = serde_json::from_slice(
        &std::fs::read(root.join("atlas/example.com/endpoints.json")).unwrap(),
    )
    .unwrap();
    assert_eq!(endpoints[0]["generated"], true);
    assert_eq!(endpoints[0]["function"], "search_items");
    assert!(endpoints[0]["not_generated_reason"].is_null());
    std::fs::remove_dir_all(root).unwrap();
}
