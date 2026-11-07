use super::*;
use rusqlite::{params, Connection};

fn fixture(path: &Path, rows: &[(&str, usize, u64)]) -> Result<Connection> {
    let mut db = Connection::open(path)?;
    db.execute_batch("PRAGMA journal_mode=WAL; CREATE TABLE urls(id INTEGER PRIMARY KEY, url TEXT); CREATE TABLE visits(id INTEGER PRIMARY KEY, url INTEGER, visit_time INTEGER);")?;
    let tx = db.transaction()?;
    for (i, (url, count, last)) in rows.iter().enumerate() {
        tx.execute("INSERT INTO urls VALUES (?1,?2)", params![i as i64, url])?;
        for _ in 0..*count {
            tx.execute(
                "INSERT INTO visits(url,visit_time) VALUES (?1,?2)",
                params![i as i64, (*last as i64 + 11_644_473_600) * 1_000_000],
            )?;
        }
    }
    tx.commit()?;
    Ok(db)
}

#[test]
fn ranks_recent_visits_deduplicates_psl_and_reads_locked_wal() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("History");
    let now = 1_800_000_000;
    let db = fixture(
        &path,
        &[
            ("https://news.example.co.uk/articles", 5, now),
            ("https://news.example.co.uk/", 2, now),
            ("https://www.example.co.uk/", 4, now),
            ("https://stale.org/", 15, now - 80 * 86400),
            ("https://fresh.org/read", 6, now),
            ("https://old.org/", 999, now - 100 * 86400),
            ("https://alice.github.io/", 1, now),
            ("https://bob.github.io/", 1, now),
            ("https://secret.com/", 999, now),
            ("https://example.com/login", 999, now),
        ],
    )?;
    db.execute_batch("BEGIN EXCLUSIVE")?;
    let rows = history::read(
        &[path],
        Duration::from_secs(90 * 86400),
        50,
        &["secret.com".into()],
        now,
    )?;
    assert_eq!(
        rows.iter().map(|s| s.domain.as_str()).collect::<Vec<_>>(),
        [
            "example.co.uk",
            "fresh.org",
            "stale.org",
            "alice.github.io",
            "bob.github.io"
        ]
    );
    assert_eq!(rows[0].visits, 11);
    assert_eq!(rows[0].root, "https://news.example.co.uk/");
    assert_eq!(
        rows[0].path.as_deref(),
        Some("https://news.example.co.uk/articles")
    );
    assert_eq!(
        history::read(
            &[dir.path().into()],
            Duration::from_secs(90 * 86400),
            2,
            &[],
            now
        )?
        .len(),
        2
    );
    db.execute_batch("ROLLBACK")?;
    Ok(())
}

#[test]
fn unsafe_history_and_redirects_are_excluded() {
    for raw in [
        "file:///etc/passwd",
        "chrome://settings",
        "https://localhost/",
        "http://127.0.0.1/",
        "http://[::1]/",
        "http://10.0.0.1/",
        "http://192.168.1.1/",
        "http://169.254.169.254/",
        "http://2130706433/",
        "https://printer.local/",
        "https://localhost.localdomain/",
        "https://router.home.arpa/",
        "https://app.internal/",
        "https://sso.example.com/",
        "https://example.com/account",
        "https://example.com/LOGIN",
        "https://example.com/signin",
        "https://example.com/sign-in",
        "https://example.com/#/signin",
        "https://example.com/#access_token=secret",
        "https://example.com/oauth2/authorize",
        "https://example.com/checkout",
        "https://example.com/%6cogin",
        "https://example.com/?next=/account",
        "https://example.com/?token=abc",
        "https://user:secret@example.com/",
        "https://example.com/delete/5",
        "https://example.com/logout",
        "https://example.com/action?do=delete",
    ] {
        assert!(safe_url(raw, &[]).is_none(), "{raw}");
    }
    assert!(safe_url("https://cdn.blocked.org/a", &["blocked.org".into()]).is_none());
    assert!(safe_url("https://notblocked.org/a", &["blocked.org".into()]).is_some());
    assert_eq!(
        safe_url("https://example.com/news#private", &[])
            .unwrap()
            .as_str(),
        "https://example.com/news"
    );
}

#[test]
fn detects_selected_profiles_on_linux_and_macos() -> Result<()> {
    let dir = tempfile::tempdir()?;
    for browser in [
        "google-chrome",
        "chromium",
        "BraveSoftware/Brave-Browser",
        "microsoft-edge",
    ] {
        let root = dir.path().join(browser);
        std::fs::create_dir_all(root.join("Profile 2"))?;
        std::fs::write(root.join("Profile 2/History"), [])?;
        std::fs::write(
            root.join("Local State"),
            r#"{"profile":{"last_used":"Profile 2"}}"#,
        )?;
    }
    assert_eq!(history::profiles(dir.path(), dir.path(), false).len(), 4);
    let root = dir
        .path()
        .join("Library/Application Support/Google/Chrome/Default");
    std::fs::create_dir_all(&root)?;
    std::fs::write(root.join("History"), [])?;
    assert_eq!(
        history::profiles(dir.path(), dir.path(), true),
        [root.join("History")]
    );
    Ok(())
}

#[test]
fn resume_keeps_done_and_retries_failed_partial_and_budget_skips() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("manifest.json");
    let mut m = Manifest::load(&path)?;
    let site = Site {
        domain: "example.com".into(),
        root: "https://example.com/".into(),
        path: None,
        visits: 5,
        last_seen: 1,
    };
    assert!(m.pending(&site));
    for status in ["failed", "partial", "skipped", "done"] {
        let row = Row {
            site: site.domain.clone(),
            status: status.into(),
            functions: 3,
            completed_urls: BTreeSet::from([site.root.clone()]),
            ..Row::default()
        };
        m.rows.insert(site.domain.clone(), row);
        m.save(&path)?;
        let loaded = Manifest::load(&path)?;
        assert_eq!(loaded.pending(&site), status != "done");
        assert!(loaded.rows[&site.domain]
            .completed_urls
            .contains(&site.root));
    }
    assert!(!path.with_file_name("manifest.json.tmp").exists());
    std::fs::write(&path, "corrupt")?;
    assert!(Manifest::load(&path)
        .err()
        .unwrap()
        .to_string()
        .contains("restore or remove"));
    Ok(())
}

#[test]
fn cli_plan_profile_and_bounds_parse() {
    use clap::Parser;
    for args in [
        vec![
            "webjit",
            "backfill",
            "plan",
            "--profile",
            "/fixture",
            "--sites",
            "10",
        ],
        vec!["webjit", "backfill", "--profile", "/fixture", "plan"],
        vec!["webjit", "--profile", "backfill", "--profile", "/fixture"],
    ] {
        assert!(crate::Cli::try_parse_from(args).is_ok());
    }
    for args in [
        vec!["webjit", "backfill", "--sites", "0"],
        vec!["webjit", "backfill", "--concurrency", "0"],
        vec!["webjit", "backfill", "--budget", "0s"],
        vec!["webjit", "backfill", "--since", "garbage"],
    ] {
        assert!(crate::Cli::try_parse_from(args).is_err());
    }
}

// Comparison look processes own sessions separate from backfill. Close their
// exact saved target IDs over this test's live connection; CLI close is best effort.
async fn close_look(browser: &webjit_cdp::Browser, data: &Path, session: &str) -> Result<()> {
    let file = format!(
        "{}.json",
        session
            .bytes()
            .map(|b| format!("{b:02x}"))
            .collect::<String>()
    );
    for entry in std::fs::read_dir(data.join("run"))? {
        let path = entry?.path().join(&file);
        if path.is_file() {
            let saved: Value = serde_json::from_slice(&std::fs::read(path)?)?;
            return browser
                .close_target(
                    saved["target"]
                        .as_str()
                        .context("look session lacks target ID")?,
                )
                .await;
        }
    }
    anyhow::bail!("missing comparison look session {session}")
}

/// Runs only against a disposable browser and data directory. The census proves
/// selection came from normally loaded public pages; current blocks stay explicit.
#[tokio::test]
#[ignore = "requires isolated WEBJIT_CDP and WEBJIT_BIN pointing to the release CLI"]
async fn live_ten_census_sites_and_six_before_after() -> Result<()> {
    let endpoint = std::env::var("WEBJIT_CDP")?;
    ensure!(
        reqwest::Url::parse(&endpoint)?.port() != Some(19222),
        "Never use Hari's daily browser"
    );
    let executable = PathBuf::from(std::env::var("WEBJIT_BIN")?);
    let browser = webjit_cdp::Browser::connect(&endpoint).await?;
    ensure!(
        browser
            .targets()
            .await?
            .iter()
            .all(|t| t.kind != "page" || t.url == "about:blank"),
        "Use an isolated browser without content tabs"
    );
    let initial_targets: BTreeSet<_> = browser
        .targets()
        .await?
        .into_iter()
        .filter(|t| t.kind == "page")
        .map(|t| t.id)
        .collect();
    let selected = [
        "books.toscrape.com",
        "news.ycombinator.com",
        "docs.rs",
        "developer.mozilla.org",
        "the-internet.herokuapp.com",
        "duckduckgo.com",
        "pypi.org",
        "en.wikipedia.org",
        "github.com",
        "cookpad.com",
    ];
    let census: Vec<Value> = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../bench/results/census/sites.jsonl"),
    )?
    .lines()
    .map(serde_json::from_str)
    .collect::<std::result::Result<_, _>>()?;
    let mut sites = Vec::new();
    for host in selected {
        let record = census
            .iter()
            .find(|r| {
                r["load_status"] == "loaded"
                    && reqwest::Url::parse(r["start_url"].as_str().unwrap_or(""))
                        .is_ok_and(|u| u.host_str() == Some(host))
            })
            .or_else(|| {
                census.iter().find(|r| {
                    r["load_failure_reason"] == ""
                        && r["http_status"] == 200
                        && reqwest::Url::parse(r["start_url"].as_str().unwrap_or(""))
                            .is_ok_and(|u| u.host_str() == Some(host))
                })
            })
            .with_context(|| format!("{host} needs a normally loaded census record"))?;
        let url = safe_url(record["start_url"].as_str().unwrap(), &[]).unwrap();
        let root = format!("{}/", url.origin().ascii_serialization());
        sites.push(Site {
            domain: psl::domain_str(host).unwrap().into(),
            path: (url.as_str() != root).then(|| url.to_string()),
            root,
            visits: 1,
            last_seen: now(),
        });
    }
    let temp = tempfile::tempdir()?;
    let warm_data = temp.path().join("warm");
    let envs = |command: &mut tokio::process::Command, data: &Path| {
        command
            .env("XDG_DATA_HOME", data.join("data"))
            .env("XDG_STATE_HOME", data.join("state"))
            .env("XDG_RUNTIME_DIR", data.join("run"));
    };
    let mut before = Vec::new();
    let metrics = |text: &str| {
        (
            text.lines().filter(|l| l.starts_with("sdk:")).count(),
            text.lines().filter(|l| l.starts_with("sources:")).count(),
            text.lines().filter(|l| l.starts_with("route:")).count(),
            text.len(),
        )
    };
    for (i, site) in sites.iter().take(6).enumerate() {
        println!("Cold look: {}", site.root);
        let data = temp.path().join(format!("cold-{i}"));
        std::fs::create_dir_all(data.join("run"))?;
        let mut command = tokio::process::Command::new(&executable);
        envs(&mut command, &data);
        let session = format!("before-{i}");
        let output = tokio::time::timeout(
            Duration::from_secs(30),
            command
                .args([
                    "--cdp",
                    &endpoint,
                    "--session",
                    &session,
                    "look",
                    &site.root,
                ])
                .kill_on_drop(true)
                .output(),
        )
        .await??;
        ensure!(
            output.status.success(),
            "before look failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        before.push(metrics(&String::from_utf8_lossy(&output.stdout)));
        close_look(&browser, &data, &session).await?;
    }
    std::fs::create_dir_all(warm_data.join("run"))?;
    let history = temp.path().join("History");
    let entries: Vec<_> = sites
        .iter()
        .map(|s| (s.path.as_deref().unwrap_or(&s.root), 1, now()))
        .collect();
    drop(fixture(&history, &entries)?);
    let mut command = tokio::process::Command::new(&executable);
    envs(&mut command, &warm_data);
    let start = Instant::now();
    let output = tokio::time::timeout(
        Duration::from_secs(90),
        command
            .args(["--json", "--cdp", &endpoint, "backfill", "--profile"])
            .arg(&history)
            .args(["--sites", "10", "--deadline", "12s", "--budget", "85s"])
            .kill_on_drop(true)
            .output(),
    )
    .await??;
    ensure!(
        output.status.success(),
        "backfill failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let report: Value = serde_json::from_slice(&output.stdout)?;
    println!("{}", report["text"].as_str().unwrap());
    ensure!(
        start.elapsed() < Duration::from_secs(85),
        "backfill exceeded budget"
    );
    let rows = report["rows"].as_array().unwrap();
    ensure!(rows.len() == 10, "expected 10 planned sites");
    ensure!(
        rows.iter()
            .any(|r| r["functions"].as_u64().unwrap_or(0) > 0),
        "no functions emitted"
    );
    ensure!(
        rows.iter().any(|r| r["sources"].as_u64().unwrap_or(0) > 0),
        "no sources persisted"
    );
    ensure!(
        rows.iter()
            .any(|r| r["page_types"].as_u64().unwrap_or(0) > 0),
        "no graph page types persisted"
    );
    let atlas = warm_data.join("data/webjit/atlas");
    // Verify artifacts, rather than trusting report counters.
    ensure!(atlas.is_dir(), "atlas missing at {}", atlas.display());
    let mut graph_files = 0;
    let mut sdk_files = 0;
    let mut source_files = 0;
    for entry in std::fs::read_dir(&atlas)? {
        let path = entry?.path();
        for (name, count) in [
            ("graph.json", &mut graph_files),
            ("endpoints.json", &mut sdk_files),
            ("sources.json", &mut source_files),
        ] {
            let file = path.join(name);
            if file.is_file() {
                let value: Value = serde_json::from_slice(&std::fs::read(file)?)?;
                let entries = if name == "graph.json" {
                    &value["pages"]
                } else {
                    &value
                };
                ensure!(
                    entries.as_object().is_some_and(|o| !o.is_empty())
                        || entries.as_array().is_some_and(|a| !a.is_empty()),
                    "empty {name} catalog"
                );
                *count += 1;
            }
        }
    }
    ensure!(
        graph_files > 0 && sdk_files > 0 && source_files > 0,
        "missing persisted artifacts"
    );
    println!("Artifacts: {sdk_files} SDK catalogs, {source_files} source catalogs, {graph_files} host graphs");
    println!("| Site | Before sdk/sources/route | After sdk/sources/route | Brief bytes before → after |\n|---|---:|---:|---:|");
    for (i, site) in sites.iter().take(6).enumerate() {
        let mut command = tokio::process::Command::new(&executable);
        envs(&mut command, &warm_data);
        println!("Warm look: {}", site.root);
        let session = format!("after-{i}");
        let output = tokio::time::timeout(
            Duration::from_secs(30),
            command
                .args([
                    "--cdp",
                    &endpoint,
                    "--session",
                    &session,
                    "look",
                    &site.root,
                ])
                .kill_on_drop(true)
                .output(),
        )
        .await??;
        ensure!(
            output.status.success(),
            "after look failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        let after = metrics(&String::from_utf8_lossy(&output.stdout));
        let b = before[i];
        println!(
            "| {} | {}/{}/{} | {}/{}/{} | {} → {} |",
            site.domain, b.0, b.1, b.2, after.0, after.1, after.2, b.3, after.3
        );
        close_look(&browser, &warm_data, &session).await?;
    }
    // A second invocation must visit zero sites that finished successfully.
    let mut command = tokio::process::Command::new(&executable);
    envs(&mut command, &warm_data);
    let output = command
        .args(["--json", "--cdp", &endpoint, "backfill", "--profile"])
        .arg(&history)
        .args(["--sites", "10", "--budget", "1s"])
        .output()
        .await?;
    ensure!(output.status.success(), "resume failed");
    let resume: Value = serde_json::from_slice(&output.stdout)?;
    let done = rows.iter().filter(|r| r["status"] == "done").count();
    ensure!(
        resume["rows"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|r| r["status"] == "done")
            .count()
            == done,
        "resume lost completed sites"
    );
    ensure!(
        resume["attempted"].as_u64().unwrap() as usize <= 10 - done,
        "resume revisited completed sites"
    );
    println!("Resume: {}", String::from_utf8_lossy(&output.stdout));
    // Target.closeTarget acknowledges the close before Target.targetDestroyed.
    // Ignore non-page targets (e.g. transient site workers) and await page teardown.
    let cleanup_end = Instant::now() + Duration::from_secs(2);
    loop {
        let targets = browser.targets().await?;
        let final_targets: BTreeSet<_> = targets
            .iter()
            .filter(|t| t.kind == "page")
            .map(|t| t.id.clone())
            .collect();
        if initial_targets == final_targets {
            break;
        }
        ensure!(Instant::now() < cleanup_end, "page target mismatch after cleanup: expected {initial_targets:?}, got {final_targets:?}");
        tokio::time::sleep(Duration::from_millis(25)).await;
    }
    println!("Tabs: original page targets unchanged after cleanup");
    let mut command = tokio::process::Command::new(&executable);
    envs(&mut command, &warm_data);
    let output = command
        .args(["--json", "--cdp", &endpoint, "doctor"])
        .output()
        .await?;
    let doctor: Value = serde_json::from_slice(&output.stdout)?;
    ensure!(
        doctor["backfill"]["last_backfill"].as_u64().is_some(),
        "doctor omitted last backfill time"
    );
    println!("Doctor backfill: {}", doctor["backfill"]);
    Ok(())
}
