//! Built-in compiler orchestration. Ingest is isolated from the user's task.
use anyhow::{Context, Result};
use serde_json::{json, Value};
use std::{
    path::{Path, PathBuf},
    process::Stdio,
    time::Duration,
};
pub fn unavailable() -> Option<String> {
    std::env::var("OPENAI_API_KEY").ok().filter(|s|!s.is_empty()).is_none().then(||"no key: OPENAI_API_KEY is missing; Decisions labelling and warm answers are unavailable".into())
}
pub fn prune(root: &Path, keep: usize) -> Result<()> {
    if !root.exists() {
        return Ok(());
    }
    let mut paths = std::fs::read_dir(root)?
        .filter_map(|e| e.ok())
        .filter(|e| e.path().is_dir())
        .map(|e| e.path())
        .collect::<Vec<_>>();
    paths.sort();
    let remove = paths.len().saturating_sub(keep);
    for path in paths.into_iter().take(remove) {
        std::fs::remove_dir_all(path)?;
    }
    Ok(())
}

pub fn run_dir() -> Result<PathBuf> {
    let root = webjit_core::data_dir().join("runs");
    std::fs::create_dir_all(&root)?;
    prune(&root, 19)?;
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)?
        .as_nanos();
    let dir = root.join(format!("{stamp}-{}", std::process::id()));
    std::fs::create_dir_all(&dir)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o700))?;
    }
    Ok(dir)
}

fn option<'a>(args: &'a [String], name: &str) -> Option<&'a str> {
    args.windows(2)
        .find(|w| w[0] == name)
        .map(|w| w[1].as_str())
}
fn required<'a>(args: &'a [String], name: &str) -> Result<&'a str> {
    option(args, name).with_context(|| format!("missing {name}"))
}
pub async fn step(args: &[String], seconds: u64) -> Result<Value> {
    tokio::time::timeout(Duration::from_secs(seconds), dispatch(args))
        .await
        .context("JIT compiler timed out")?
}
async fn dispatch(args: &[String]) -> Result<Value> {
    let atlas = option(args, "--atlas")
        .map(PathBuf::from)
        .unwrap_or_else(webjit_core::atlas_dir);
    match args.first().map(String::as_str) {
        Some("ingest") => {
            webjit_jit::ingest::ingest(Path::new(args.get(1).context("missing recording")?), &atlas)
                .await
        }
        Some("explore") => {
            webjit_jit::explore::explore(
                args.get(1).context("missing origin")?,
                required(args, "--cdp")?,
                &atlas,
                option(args, "--goal").unwrap_or(""),
            )
            .await
        }
        Some("answer") => {
            if let Some(reason) = unavailable() {
                return Ok(json!({"accepted":false,"p":0,"error":reason}));
            }
            let site = required(args, "--site")?;
            let goal = required(args, "--goal")?;
            let audit = match option(args, "--audit") {
                Some(p) => PathBuf::from(p),
                None => run_dir()?.join("warm"),
            };
            webjit_jit::ingest::private_dir(&audit)?;
            let sdk = webjit_program::sdk::Sdk::load(&atlas, site)
                .map_err(anyhow::Error::msg)?
                .context("no compiled site API in atlas")?;
            let browser = webjit_cdp::Browser::connect(required(args, "--cdp")?).await?;
            let borrowed = option(args, "--session")
                .map(|s| crate::session::load(s).context("session not found"))
                .transpose()?;
            let target = if let Some(s) = &borrowed {
                anyhow::ensure!(
                    s.cdp == required(args, "--cdp")?,
                    "session belongs to another CDP endpoint"
                );
                s.target.clone()
            } else {
                webjit_jit::live::open_with_timeout(browser.new_target("about:blank", true)).await?
            };
            let work = async {
                let page = browser.attach(&target).await?;
                if borrowed.is_none() {
                    let root = url_origin(site)?;
                    if let Err(error) = webjit_jit::live::navigate(&page, &format!("{root}/")).await
                    {
                        let retry = sdk
                            .endpoints
                            .iter()
                            .flat_map(|e| e["examples"].as_array().into_iter().flatten())
                            .find(|q| {
                                q["resource_type"] == "Document"
                                    && q["method"] == "GET"
                                    && q["url"]
                                        .as_str()
                                        .is_some_and(|u| url_origin(u).is_ok_and(|o| o == root))
                            });
                        if let Some(q) = retry {
                            webjit_jit::live::navigate(&page, q["url"].as_str().unwrap()).await?
                        } else {
                            return Err(error);
                        }
                    }
                }
                let host = webjit_jit::site_host(site)?;
                let stored = webjit_jit::ingest::read_json(
                    &atlas.join(host).join("answerability.json"),
                    json!({}),
                )?;
                let runtime = webjit_jit::live::PageRuntime {
                    page,
                    sdk,
                    audit: audit.clone(),
                };
                webjit_jit::live::answer(
                    &runtime,
                    &runtime.sdk.endpoints,
                    stored["candidates"]
                        .as_array()
                        .map(Vec::as_slice)
                        .unwrap_or(&[]),
                    goal,
                    site,
                    option(args, "--timeout").unwrap_or("40").parse()?,
                    &audit,
                )
                .await
            }
            .await;
            if borrowed.is_none() {
                let _ = browser.close_target(&target).await;
            }
            let value = work?;
            if args.iter().any(|a| a == "--phrase") && value["accepted"] == true {
                webjit_jit::live::phrase_saved(&audit.join("result.json"), 30.).await
            } else {
                Ok(value)
            }
        }
        Some("phrase") => {
            webjit_jit::live::phrase_saved(
                Path::new(required(args, "--input")?),
                option(args, "--timeout").unwrap_or("30").parse()?,
            )
            .await
        }
        Some("compile") => {
            webjit_jit::ingest::compile_all(
                Path::new(args.get(1).context("missing recordings directory")?),
                &atlas,
                option(args, "--out").map(Path::new),
                option(args, "--host"),
            )
            .await
        }
        _ => anyhow::bail!("expected ingest, explore, answer, phrase, or compile"),
    }
}
fn url_origin(site: &str) -> Result<String> {
    webjit_jit::site_origin(site)
}
pub async fn finish(conn: &webjit_cdp::Connection) {
    if !webjit_core::jit_enabled() {
        return;
    }
    let result = async {
        let path = crate::session::persist_requests(conn).await?;
        let log = std::fs::File::create(path.with_file_name("ingest.log"))?;
        let mut command = tokio::process::Command::new(std::env::current_exe()?);
        command
            .arg("jit")
            .arg("ingest")
            .arg(&path)
            .arg("--atlas")
            .arg(webjit_core::atlas_dir())
            .arg("--remove-recording")
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(log);
        unsafe {
            command.pre_exec(|| {
                if libc::setsid() < 0 {
                    return Err(std::io::Error::last_os_error());
                }
                Ok(())
            });
        }
        command.spawn()?;
        Ok::<_, anyhow::Error>(())
    }
    .await;
    if let Err(error) = result {
        eprintln!("JIT skipped: {error}; task result is unchanged.");
    }
}
#[cfg(test)]
mod tests {
    #[test]
    fn retention() {
        let root =
            std::env::temp_dir().join(format!("jit-retention-{}", webjit_jit::ingest::stamp()));
        for i in 0..25 {
            std::fs::create_dir_all(root.join(format!("{i:02}"))).unwrap();
        }
        super::prune(&root, 20).unwrap();
        assert_eq!(std::fs::read_dir(&root).unwrap().count(), 20);
        assert!(!root.join("04").exists());
        std::fs::remove_dir_all(root).unwrap();
    }
}
