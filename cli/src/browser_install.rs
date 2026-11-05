//! Verified patched-browser releases. The source manifest is explicit and portable.
use anyhow::{bail, Context, Result};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeMap,
    fs,
    io::{Read, Write},
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
    time::Duration,
};

pub const CHROMIUM_VERSION: &str = include_str!("../../chromium/version");
#[derive(Debug, Deserialize)]
pub struct Manifest {
    pub chromium: String,
    pub assets: BTreeMap<String, Asset>,
}
#[derive(Debug, Deserialize)]
pub struct Asset {
    pub url: String,
    pub sha256: String,
    pub kind: String,
    #[serde(default)]
    pub args: Vec<String>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Installed {
    pub chromium: String,
    pub kind: String,
    pub args: Vec<String>,
    pub path: PathBuf,
    pub sha256: String,
}
pub fn installed() -> Option<Installed> {
    let record: Installed = serde_json::from_slice(
        &fs::read(webjit_core::data_dir().join("browser/installed.json")).ok()?,
    )
    .ok()?;
    matches!(record.kind.as_str(), "appimage" | "executable").then_some(record)
}
pub fn platform() -> String {
    format!(
        "{}-{}",
        std::env::consts::ARCH,
        if cfg!(target_os = "macos") {
            "darwin"
        } else {
            std::env::consts::OS
        }
    )
}
fn local(url: &str) -> Result<Option<PathBuf>> {
    let url = reqwest::Url::parse(url)
        .context("manifest and asset locations must be https:// URLs or file:// URLs")?;
    match url.scheme() {
        "file" => Ok(Some(
            url.to_file_path()
                .map_err(|_| anyhow::anyhow!("invalid file URL"))?,
        )),
        "https" | "http" => Ok(None),
        _ => bail!("unsupported download scheme; use https:// or file://"),
    }
}
fn validate(manifest: &Manifest, asset: &Asset) -> Result<()> {
    anyhow::ensure!(
        !manifest.chromium.is_empty()
            && manifest
                .chromium
                .split('.')
                .all(|s| !s.is_empty() && s.bytes().all(|c| c.is_ascii_digit())),
        "invalid Chromium version in manifest"
    );
    anyhow::ensure!(
        asset.sha256.len() == 64 && asset.sha256.bytes().all(|c| c.is_ascii_hexdigit()),
        "manifest sha256 must contain 64 hexadecimal characters"
    );
    anyhow::ensure!(
        matches!(asset.kind.as_str(), "appimage" | "executable"),
        "unsupported patched browser kind: {}",
        asset.kind
    );
    anyhow::ensure!(
        asset.kind != "appimage" || cfg!(target_os = "linux"),
        "AppImage assets require Linux"
    );
    Ok(())
}
async fn manifest(http: &reqwest::Client, url: &str) -> Result<Manifest> {
    match local(url)? {
        Some(path) => Ok(serde_json::from_slice(&fs::read(path)?)?),
        None => Ok(http
            .get(url)
            .send()
            .await?
            .error_for_status()?
            .json()
            .await?),
    }
}

pub async fn install(override_url: Option<&str>) -> Result<Option<Installed>> {
    let url = override_url.map(str::to_owned).unwrap_or_else(|| {
        format!(
            "https://github.com/harivansh-afk/webjit/releases/download/chromium-{}/manifest.json",
            CHROMIUM_VERSION.trim()
        )
    });
    let http = reqwest::Client::builder()
        .connect_timeout(Duration::from_secs(20))
        .timeout(Duration::from_secs(900))
        .build()?;
    let manifest = match tokio::time::timeout(Duration::from_secs(30), manifest(&http, &url)).await
    {
        Ok(Ok(m)) => m,
        error if override_url.is_none() => {
            let _ = error;
            eprintln!(
                "webjit: patched release manifest unavailable; falling back to Chrome for Testing"
            );
            return Ok(None);
        }
        Ok(Err(e)) => return Err(e.context("cannot read patched browser manifest")),
        Err(_) => bail!("patched browser manifest timed out; retry browser install"),
    };
    let Some(asset) = manifest.assets.get(&platform()) else {
        eprintln!(
            "webjit: patched release has no {} asset; falling back to Chrome for Testing",
            platform()
        );
        return Ok(None);
    };
    validate(&manifest, asset)?;
    let root = webjit_core::data_dir().join("browser");
    install_asset(&http, &manifest, asset, &root)
        .await
        .map(Some)
}

async fn install_asset(
    http: &reqwest::Client,
    manifest: &Manifest,
    asset: &Asset,
    root: &Path,
) -> Result<Installed> {
    let destination = root.join(&manifest.chromium);
    fs::create_dir_all(&destination)?;
    let path = destination.join(if asset.kind == "appimage" {
        "webjit-chromium.AppImage"
    } else {
        "webjit-chromium"
    });
    let temporary = destination.join("download.tmp");
    eprintln!(
        "webjit: downloading patched Chromium {} ({}) from {}",
        manifest.chromium,
        platform(),
        asset.url
    );
    let transfer: Result<()> = async {
        let mut file = fs::File::create(&temporary)?;
        let mut hash = Sha256::new();
        let mut size = 0u64;
        if let Some(source) = local(&asset.url)? {
            let mut input = fs::File::open(source)?;
            let mut buffer = vec![0; 1024 * 1024];
            loop {
                let n = input.read(&mut buffer)?;
                if n == 0 {
                    break;
                }
                file.write_all(&buffer[..n])?;
                hash.update(&buffer[..n]);
                size += n as u64;
            }
        } else {
            let mut response = http.get(&asset.url).send().await?.error_for_status()?;
            while let Some(chunk) = response.chunk().await? {
                file.write_all(&chunk)?;
                hash.update(&chunk);
                size += chunk.len() as u64;
            }
        }
        let actual = format!("{:x}", hash.finalize());
        anyhow::ensure!(
            actual.eq_ignore_ascii_case(&asset.sha256),
            "browser checksum mismatch: expected {}, received {}; previous installation preserved",
            asset.sha256,
            actual
        );
        file.sync_all()?;
        fs::set_permissions(&temporary, fs::Permissions::from_mode(0o755))?;
        fs::rename(&temporary, &path)?;
        eprintln!(
            "webjit: verified sha256; installed {} MiB",
            size / (1024 * 1024)
        );
        Ok(())
    }
    .await;
    if transfer.is_err() {
        let _ = fs::remove_file(&temporary);
    }
    transfer?;
    let record = Installed {
        chromium: manifest.chromium.clone(),
        kind: asset.kind.clone(),
        args: asset.args.clone(),
        path,
        sha256: asset.sha256.clone(),
    };
    fs::write(
        root.join("installed.json.tmp"),
        serde_json::to_vec_pretty(&record)?,
    )?;
    fs::rename(root.join("installed.json.tmp"), root.join("installed.json"))?;
    Ok(record)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[tokio::test]
    async fn local_asset_is_verified_and_failed_replacement_preserves_installation() {
        let root =
            std::env::temp_dir().join(format!("webjit-browser-install-{}", std::process::id()));
        fs::create_dir_all(&root).unwrap();
        let source = root.join("source");
        fs::write(&source, b"#!/bin/sh\nexit 0\n").unwrap();
        let bytes = fs::read(&source).unwrap();
        let mut asset = Asset {
            url: reqwest::Url::from_file_path(&source).unwrap().into(),
            sha256: format!("{:x}", Sha256::digest(&bytes)),
            kind: "executable".into(),
            args: vec!["--no-sandbox".into()],
        };
        let manifest = Manifest {
            chromium: "1.2.3.4".into(),
            assets: BTreeMap::new(),
        };
        validate(&manifest, &asset).unwrap();
        let installed = install_asset(
            &reqwest::Client::new(),
            &manifest,
            &asset,
            &root.join("browser"),
        )
        .await
        .unwrap();
        assert_eq!(installed.args, ["--no-sandbox"]);
        assert!(fs::metadata(&installed.path).unwrap().permissions().mode() & 0o111 != 0);
        asset.sha256 = "0".repeat(64);
        assert!(install_asset(
            &reqwest::Client::new(),
            &manifest,
            &asset,
            &root.join("browser")
        )
        .await
        .unwrap_err()
        .to_string()
        .contains("checksum mismatch"));
        assert_eq!(fs::read(installed.path).unwrap(), bytes);
        assert!(!root.join("browser/1.2.3.4/download.tmp").exists());
        fs::remove_dir_all(root).unwrap();
    }
}
