//! A session is one tab. The file holds the target id so one-shot commands find it again.

use std::path::PathBuf;

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Default)]
pub struct Session {
    pub target: String,
    pub cdp: String,
}

pub fn dir() -> PathBuf {
    use std::hash::{Hash, Hasher};
    let mut hash = std::collections::hash_map::DefaultHasher::new();
    webjit_core::data_dir().hash(&mut hash);
    let root = std::env::var_os("XDG_RUNTIME_DIR")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            std::env::temp_dir().join(format!("webjit-{}", unsafe { libc::getuid() }))
        });
    root.join(format!("webjit-{:x}", hash.finish()))
}

pub fn path(name: &str) -> PathBuf {
    {
        // Encode names rather than treating client input as a filesystem path.
        let encoded: String = name.bytes().map(|b| format!("{b:02x}")).collect();
        dir().join(format!("{encoded}.json"))
    }
}

pub fn load(name: &str) -> Option<Session> {
    let s = std::fs::read_to_string(path(name)).ok()?;
    serde_json::from_str(&s).ok()
}

pub async fn lock(name: &str) -> Result<std::fs::File> {
    crate::browser::lock(path(name).with_extension("lock")).await
}

pub fn save(name: &str, s: &Session) -> Result<()> {
    use std::os::unix::fs::PermissionsExt;
    std::fs::create_dir_all(dir())?;
    std::fs::set_permissions(dir(), std::fs::Permissions::from_mode(0o700))?;
    crate::browser::files::write_atomic(&path(name), &serde_json::to_vec(s)?)
        .context("Cannot save session; check runtime directory permissions and retry")
}

pub fn clear(name: &str) {
    // Never unlink the stable flock file: another caller may already hold it.
    for extension in [
        "json",
        "refs.json",
        "task.json",
        "navigation.json",
        "prefetch.json",
    ] {
        let _ = std::fs::remove_file(path(name).with_extension(extension));
    }
}

pub async fn attach(
    browser: &webjit_cdp::Browser,
    target: &str,
    endpoint: &str,
) -> Result<crate::surface::ChromeSurface> {
    let external = crate::browser::attached(endpoint);
    let surface = crate::surface::ChromeSurface::attach(browser, target, !external).await?;
    if external {
        // Focus emulation keeps rAF and input alive without selecting the tab.
        // It reports visibility=visible, so use the user's anchor tab to prove
        // non-activation, or disable emulation briefly on our tab for inspection.
        surface
            .page
            .cmd(
                "Page.setWebLifecycleState",
                serde_json::json!({"state":"active"}),
            )
            .await?;
    }
    Ok(surface)
}

pub async fn persist_requests(conn: &webjit_cdp::Connection) -> Result<PathBuf> {
    use std::io::Write;
    conn.flush_recording().await;
    let path = crate::jit::run_dir()?.join("requests.jsonl");
    let mut file = std::io::BufWriter::new(std::fs::File::create(&path)?);
    for row in &conn.recording.lock().unwrap().rows {
        writeln!(file, "{}", webjit_cdp::recording::jsonl(row)?)?;
    }
    file.flush()?;
    Ok(path)
}

/// Session creation always owns a fresh target; never adopt a user's page.
#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use webjit_core::Surface;

    // Ops records graph observations for HTTP pages. Keep lifecycle fixtures
    // local while exercising the same path used by normal browser sessions.
    async fn fixture(html: &'static str) -> Result<(String, tokio::task::JoinHandle<()>)> {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
        let url = format!("http://{}/", listener.local_addr()?);
        let server = tokio::spawn(async move {
            while let Ok((mut stream, _)) = listener.accept().await {
                tokio::spawn(async move {
                    let _ = stream.read(&mut [0; 8192]).await;
                    let response = format!("HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{html}", html.len());
                    let _ = stream.write_all(response.as_bytes()).await;
                });
            }
        });
        Ok((url, server))
    }

    #[tokio::test]
    #[ignore = "requires a disposable Chromium at WEBJIT_CDP"]
    async fn background_target_stays_hidden_and_does_not_activate() -> Result<()> {
        let browser = webjit_cdp::Browser::connect(&std::env::var("WEBJIT_CDP")?).await?;
        // Both tabs belong to this test. Never inspect existing user pages.
        let anchor = browser.new_target("about:blank", false).await?;
        let mut opened = vec![anchor.clone()];
        let result = async {
            let anchor_page = browser.attach(&anchor).await?;
            anchor_page.bring_to_front().await?;
            let target = browser.new_target("about:blank", true).await?;
            opened.push(target.clone());
            let surface = crate::surface::ChromeSurface::attach(&browser, &target, false).await?;
            surface.page.cmd("Emulation.setFocusEmulationEnabled", json!({"enabled":false})).await?;
            surface.navigate("data:text/html,<title>Background proof</title><main>Background read</main>").await?;
            surface.settle().await?;
            anyhow::ensure!(surface.tree().await?.title == "Background proof");
            anyhow::ensure!(surface.page.eval("document.visibilityState").await? == "hidden");
            anyhow::ensure!(anchor_page.eval("document.visibilityState").await? == "visible");
            anyhow::ensure!(anchor_page.eval("location.href").await? == "about:blank");
            let targets = browser.conn.send("Target.getTargets", json!({}), None).await?;
            println!("Target.getTargets: {targets}");
            println!("anchor=about:blank visible; session=Background proof hidden; background lift/settle passed");
            Ok(())
        }.await;
        for target in opened {
            browser.close_target(&target).await?;
        }
        result
    }

    #[tokio::test]
    #[ignore = "requires a disposable Chromium at WEBJIT_CDP"]
    async fn cached_session_recovers_after_user_closes_its_tab() -> Result<()> {
        let endpoint = std::env::var("WEBJIT_CDP")?;
        let browser = webjit_cdp::Browser::connect(&endpoint).await?;
        let anchor = browser.new_target("about:blank", false).await?;
        let name = format!("closed-tab-test-{}", std::process::id());
        let ops = crate::ops::Ops::new(Some(endpoint));
        let (url, server) =
            fixture("<title>Recovered</title><main>Session survived</main>").await?;
        let result = async {
            let page = browser.attach(&anchor).await?;
            page.bring_to_front().await?;
            ops.look(&name, Some(&url), None).await?;
            let first = load(&name).context("session not saved")?.target;
            browser.close_target(&first).await?;
            let brief = ops.look(&name, Some(&url), None).await?;
            let second = load(&name).context("replacement session not saved")?.target;
            anyhow::ensure!(first != second && brief.contains("Session survived"));
            anyhow::ensure!(page.eval("document.visibilityState").await? == "visible");
            let window = browser
                .conn
                .send(
                    "Browser.getWindowForTarget",
                    json!({"targetId":second}),
                    None,
                )
                .await?;
            let anchor_window = browser
                .conn
                .send(
                    "Browser.getWindowForTarget",
                    json!({"targetId":anchor}),
                    None,
                )
                .await?;
            anyhow::ensure!(window["windowId"] == anchor_window["windowId"]);
            println!("cached session recovered from user-closed tab; anchor stayed visible");
            Ok(())
        }
        .await;
        server.abort();
        ops.close(&name).await?;
        browser.close_target(&anchor).await?;
        result
    }

    #[tokio::test]
    #[ignore = "requires disposable Chromium at WEBJIT_CDP; run session tests serially"]
    async fn background_program_click_fill_select_press_preserves_anchor() -> Result<()> {
        let endpoint = std::env::var("WEBJIT_CDP")?;
        let browser = webjit_cdp::Browser::connect(&endpoint).await?;
        let anchor = browser.new_target("about:blank", false).await?;
        let name = format!("background-input-test-{}", std::process::id());
        let ops = crate::ops::Ops::new(Some(endpoint));
        let (url, server) = fixture("<main><button onclick=\"document.getElementById('out').textContent='Clicked'\">Click me</button><input aria-label=Message><select aria-label=Choice><option>A</option><option>B</option></select><p id=out>Ready</p></main>").await?;
        let result = async {
            let page = browser.attach(&anchor).await?;
            page.bring_to_front().await?;
            page.eval("window.changes=[];document.addEventListener('visibilitychange',()=>changes.push(document.visibilityState))").await?;
            ops.look(&name, Some(&url), None).await?;
            let output = ops.do_task(&name, "click('button Click me')\nfill('textbox Message', 'Background fill')\nselect('combobox Choice', 'B')\npress('Backspace')\ndone(read('main'))", "Exercise background input").await?;
            anyhow::ensure!(output.success, "{}", output.text());
            let target = load(&name).context("session not saved")?.target;
            let session = browser.attach(&target).await?;
            anyhow::ensure!(session.eval("document.querySelector('input').value").await? == "Background fil");
            anyhow::ensure!(session.eval("document.querySelector('select').value").await? == "B");
            anyhow::ensure!(session.eval("document.getElementById('out').textContent").await? == "Clicked");
            // Emulation is owned by Ops' CDP session, so a separate observer
            // cannot disable it. The same-window anchor proves non-activation.
            let window = browser.conn.send("Browser.getWindowForTarget", json!({"targetId":target}), None).await?;
            let anchor_window = browser.conn.send("Browser.getWindowForTarget", json!({"targetId":anchor}), None).await?;
            anyhow::ensure!(window["windowId"] == anchor_window["windowId"]);
            anyhow::ensure!(page.eval("document.visibilityState").await? == "visible");
            anyhow::ensure!(page.eval("location.href").await? == "about:blank");
            anyhow::ensure!(page.eval("changes").await? == json!([]));
            println!("background program: click=Clicked, fill+Backspace=Background fil, select=B; anchor about:blank visible, visibility events=[]");
            Ok(())
        }.await;
        server.abort();
        ops.close(&name).await?;
        browser.close_target(&anchor).await?;
        result
    }
}
