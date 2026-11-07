//! Opt-in viewport capture, shared by CLI, program execution and MCP.
use crate::surface::ChromeSurface;
use anyhow::{Context, Result};
use base64::Engine;
use serde_json::{json, Value};
use std::sync::{
    atomic::{AtomicU32, Ordering},
    Arc,
};

pub struct Shot {
    pub data: String,
    pub bytes: Vec<u8>,
    pub width: u32,
    pub height: u32,
    pub url: String,
}

/// Automatic captures have a private, manifest-scoped retention policy. Paths
/// chosen with --out never enter this manifest and are never garbage-collected.
pub fn save(shot: &Shot, explicit: Option<&str>) -> Result<std::path::PathBuf> {
    save_at(
        shot,
        explicit.map(std::path::Path::new),
        &webjit_core::data_dir().join("screenshots"),
    )
}
fn retention_lock(root: &std::path::Path) -> Result<std::fs::File> {
    use std::os::{fd::AsRawFd, unix::fs::OpenOptionsExt};
    crate::ops::private_dir(root)?;
    let lock = std::fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .mode(0o600)
        .open(root.join("retention.lock"))?;
    anyhow::ensure!(
        unsafe { libc::flock(lock.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) } == 0,
        "Screenshot retention is busy at {}; retry screenshot",
        root.display()
    );
    Ok(lock)
}
fn save_at(
    shot: &Shot,
    explicit: Option<&std::path::Path>,
    root: &std::path::Path,
) -> Result<std::path::PathBuf> {
    if let Some(path) = explicit {
        let parent = path
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or_else(|| std::path::Path::new("."));
        std::fs::create_dir_all(parent).with_context(|| {
            format!(
                "Cannot create screenshot directory {}; check permissions and retry screenshot",
                parent.display()
            )
        })?;
        let in_managed_root = parent
            .canonicalize()
            .ok()
            .zip(root.canonicalize().ok())
            .is_some_and(|(a, b)| a == b);
        let _lock = if in_managed_root {
            let lock = retention_lock(root)?;
            let index = root.join("managed.json");
            let mut entries: Vec<(String, u64)> =
                crate::ops::read_json(&index)?.unwrap_or_default();
            let before = entries.len();
            entries.retain(|(name, _)| Some(std::ffi::OsStr::new(name)) != path.file_name());
            // Opting into an explicit path revokes automatic deletion before
            // replacing its contents, including a formerly managed capture.
            if entries.len() != before {
                crate::ops::write_private(&index, &serde_json::to_vec(&entries)?)?;
            }
            Some(lock)
        } else {
            None
        };
        crate::ops::write_private(path, &shot.bytes)?;
        return Ok(path.to_owned());
    }
    save_managed(root, shot)
}
fn save_managed(root: &std::path::Path, shot: &Shot) -> Result<std::path::PathBuf> {
    let _lock = retention_lock(root)?;
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)?
        .as_secs();
    let index = root.join("managed.json");
    let mut entries: Vec<(String, u64)> = crate::ops::read_json(&index)?.unwrap_or_default();
    anyhow::ensure!(
        entries
            .iter()
            .all(|(name, _)| name.starts_with("webjit-screenshot-")
                && name.ends_with(".jpg")
                && !name.contains(['/', '\\'])),
        "Invalid screenshot manifest {}; preserve it, then repair or remove it",
        index.display()
    );
    let mut total = shot.bytes.len() as u64;
    let mut kept = Vec::new();
    entries.sort_by_key(|(_, time)| std::cmp::Reverse(*time));
    for (name, time) in entries {
        let path = root.join(&name);
        let meta = match path.symlink_metadata() {
            Ok(meta) => meta,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => continue,
            Err(e) => return Err(e.into()),
        };
        if !meta.is_file() {
            continue;
        }
        if now.saturating_sub(time) > 7 * 86400
            || kept.len() >= 99
            || total.saturating_add(meta.len()) > 64 * 1024 * 1024
        {
            std::fs::remove_file(&path).with_context(|| {
                format!(
                    "Cannot prune {}; check permissions and retry screenshot",
                    path.display()
                )
            })?;
        } else {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600))?;
            total += meta.len();
            kept.push((name, time));
        }
    }
    anyhow::ensure!(
        shot.bytes.len() <= 64 * 1024 * 1024,
        "Screenshot exceeds 64 MiB; reduce viewport and retry"
    );
    let name = format!(
        "webjit-screenshot-{}-{}.jpg",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)?
            .as_nanos()
    );
    let path = root.join(&name);
    crate::ops::write_private(&path, &shot.bytes)?;
    kept.push((name, now));
    if let Err(error) = crate::ops::write_private(&index, &serde_json::to_vec(&kept)?) {
        std::fs::remove_file(&path).with_context(||format!("Screenshot manifest publication failed ({error:#}) and {} could not be removed; remove this untracked capture before retrying",path.display()))?;
        return Err(error);
    }
    Ok(path)
}

pub fn disabled() -> bool {
    std::env::var("WEBJIT_NO_SCREENSHOT").as_deref() == Ok("1")
}

pub type Captures = Arc<AtomicU32>;

pub fn callback(surface: Arc<ChromeSurface>, captures: Captures) -> webjit_program::Capture {
    Arc::new(move || {
        let surface = surface.clone();
        let captures = captures.clone();
        Box::pin(async move {
            if !disabled() {
                capture(&surface).await.map_err(|e| e.to_string())?;
                captures.fetch_add(1, Ordering::Relaxed);
            }
            Ok(())
        })
    })
}

// Reused from self-check: capture the visual viewport, bounded to 1280 physical pixels.
fn screenshot_params(x: f64, y: f64, width: f64, height: f64, density: f64) -> Value {
    json!({"format":"jpeg", "quality":60, "captureBeyondViewport":false,
        "clip":{"x":x,"y":y,"width":width,"height":height,"scale":(1280.0 / (width * density)).min(1.0)}})
}

pub async fn capture(surface: &ChromeSurface) -> Result<Shot> {
    let (metrics, meta) = tokio::try_join!(
        surface.page.cmd("Page.getLayoutMetrics", json!({})),
        surface
            .page
            .eval("({density:devicePixelRatio,url:location.href})"),
    )?;
    let viewport = &metrics["cssVisualViewport"];
    let width = viewport["clientWidth"].as_f64().context("viewport width")?;
    let height = viewport["clientHeight"]
        .as_f64()
        .context("viewport height")?;
    let density = meta["density"]
        .as_f64()
        .filter(|v| v.is_finite() && *v > 0.0)
        .unwrap_or(1.0);
    let image = surface
        .page
        .cmd(
            "Page.captureScreenshot",
            screenshot_params(
                viewport["pageX"].as_f64().unwrap_or(0.0),
                viewport["pageY"].as_f64().unwrap_or(0.0),
                width,
                height,
                density,
            ),
        )
        .await?;
    let data = image["data"].as_str().context("screenshot data")?;
    anyhow::ensure!(
        data.len() <= 16 * 1024 * 1024,
        "Screenshot exceeds 16 MiB; reduce viewport and retry"
    );
    let bytes = base64::engine::general_purpose::STANDARD.decode(data)?;
    // Read actual JPEG dimensions, including Chrome's device scale rounding.
    let (width, height) = jpeg_size(&bytes).context("JPEG dimensions")?;
    Ok(Shot {
        data: data.to_owned(),
        bytes,
        width,
        height,
        url: meta["url"].as_str().unwrap_or_default().to_owned(),
    })
}

fn jpeg_size(bytes: &[u8]) -> Option<(u32, u32)> {
    if bytes.get(..2)? != [0xff, 0xd8] {
        return None;
    }
    let mut i = 2;
    while i + 4 <= bytes.len() {
        if bytes[i] != 0xff {
            return None;
        }
        let marker = bytes[i + 1];
        let len = u16::from_be_bytes([bytes[i + 2], bytes[i + 3]]) as usize;
        if len < 2 || i + 2 + len > bytes.len() {
            return None;
        }
        if matches!(marker, 0xc0..=0xc3 | 0xc5..=0xc7 | 0xc9..=0xcb | 0xcd..=0xcf) {
            let b = bytes.get(i + 5..i + 9)?;
            return Some((
                u16::from_be_bytes([b[2], b[3]]) as u32,
                u16::from_be_bytes([b[0], b[1]]) as u32,
            ));
        }
        i += 2 + len;
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn viewport_scaling() {
        let p = screenshot_params(10.0, 900.0, 2560.0, 1440.0, 1.0);
        assert_eq!(p["clip"]["scale"], 0.5);
        assert_eq!(p["clip"]["y"], 900.0);
        assert_eq!(
            screenshot_params(0.0, 0.0, 800.0, 600.0, 2.0)["clip"]["scale"],
            0.8
        );
    }
}

#[cfg(test)]
mod retention_tests {
    use super::*;
    #[test]
    fn managed_age_rotation_preserves_explicit_files_even_in_same_directory() {
        use std::os::unix::fs::PermissionsExt;
        let root = tempfile::tempdir().unwrap();
        let shot = Shot {
            data: String::new(),
            bytes: vec![1, 2, 3],
            width: 1,
            height: 1,
            url: String::new(),
        };
        let explicit = root.path().join("webjit-screenshot-explicit.jpg");
        save(&shot, Some(explicit.to_str().unwrap())).unwrap();
        let converted = save_managed(root.path(), &shot).unwrap();
        let alias = root
            .path()
            .join("newdir/..")
            .join(converted.file_name().unwrap());
        save_at(&shot, Some(&alias), root.path()).unwrap();
        let entries: Vec<(String, u64)> = crate::ops::read_json(&root.path().join("managed.json"))
            .unwrap()
            .unwrap();
        assert!(!entries
            .iter()
            .any(|(name, _)| Some(std::ffi::OsStr::new(name)) == converted.file_name()));
        let old = "webjit-screenshot-old.jpg";
        std::fs::write(root.path().join(old), b"old").unwrap();
        crate::ops::write_private(
            &root.path().join("managed.json"),
            &serde_json::to_vec(&vec![(old, 0u64)]).unwrap(),
        )
        .unwrap();
        let path = save_managed(root.path(), &shot).unwrap();
        assert!(!root.path().join(old).exists());
        assert!(explicit.exists());
        assert!(converted.exists());
        assert_eq!(path.metadata().unwrap().permissions().mode() & 0o777, 0o600);
        assert_eq!(
            root.path().metadata().unwrap().permissions().mode() & 0o777,
            0o700
        );
    }
}
