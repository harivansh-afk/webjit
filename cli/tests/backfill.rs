//! Real CLI privacy/resume contract without a browser, network or model.
use anyhow::Result;
use rusqlite::{params, Connection};
use serde_json::{json, Value};
use std::{
    path::Path,
    process::Command,
    time::{SystemTime, UNIX_EPOCH},
};

fn command(root: &Path) -> Command {
    let mut c = Command::new(env!("CARGO_BIN_EXE_webjit"));
    c.env("XDG_DATA_HOME", root.join("data"))
        .env("XDG_STATE_HOME", root.join("state"))
        .env("XDG_RUNTIME_DIR", root.join("run"))
        .env_remove("WEBJIT_CDP")
        .args(["--json", "--cdp", "http://127.0.0.1:1", "backfill"]);
    c
}

#[test]
fn plan_and_completed_resume_never_connect_or_compile() -> Result<()> {
    let temp = tempfile::tempdir()?;
    let root = temp.path();
    let history = root.join("History");
    let db = Connection::open(&history)?;
    db.execute_batch("CREATE TABLE urls(id INTEGER PRIMARY KEY,url TEXT); CREATE TABLE visits(url INTEGER,visit_time INTEGER);")?;
    db.execute("INSERT INTO urls VALUES(1,'https://example.com/'),(2,'https://example.com/account'),(3,'https://denied.org/')",[])?;
    let time = (SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs() as i64 + 11_644_473_600)
        * 1_000_000;
    for id in 1..=3 {
        db.execute("INSERT INTO visits VALUES(?1,?2)", params![id, time])?;
    }
    let output = command(root)
        .args(["plan", "--profile"])
        .arg(&history)
        .args(["--deny", "denied.org"])
        .output()?;
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let report: Value = serde_json::from_slice(&output.stdout)?;
    assert_eq!(report["sites"].as_array().unwrap().len(), 1);
    assert_eq!(report["sites"][0]["root"], "https://example.com/");
    assert!(
        !root.join("data").exists() && !root.join("state").exists(),
        "plan wrote persistent state"
    );
    let state = root.join("state/webjit/backfill");
    std::fs::create_dir_all(&state)?;
    let row = json!({"site":"example.com","phase":"complete","platform":null,"functions":3,"sources":2,"page_types":1,"transitions":0,"status":"done","errors":[],"completed_urls":["https://example.com/"],"seeded":false});
    std::fs::write(
        state.join("manifest.json"),
        serde_json::to_vec(
            &json!({"version":1,"started_at":1,"finished_at":2,"rows":{"example.com":row}}),
        )?,
    )?;
    let output = command(root)
        .arg("--profile")
        .arg(&history)
        .args(["--deny", "denied.org"])
        .output()?;
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let report: Value = serde_json::from_slice(&output.stdout)?;
    assert_eq!(report["attempted"], 0);
    assert_eq!(report["rows"][0]["status"], "done");
    assert_eq!(report["rows"][0]["functions"], 3);
    assert!(
        !root.join("data").exists(),
        "resume started browser or compiled again"
    );
    Ok(())
}
