//! Patched releases: HTTPS/file manifests are explicitly trusted publishers.
//! SHA-256 verifies bytes against that manifest, not independent authenticity.
use crate::browser::{download, files};
use anyhow::{bail, Context, Result};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeMap,
    fs,
    io::{Read, Seek, SeekFrom},
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
    time::Duration,
};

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
    download::local(&asset.url)?;
    Ok(())
}
async fn manifest(http: &reqwest::Client, url: &str) -> Result<Manifest> {
    let bytes = download::read(http, url, download::MANIFEST_BYTES).await?;
    serde_json::from_slice(&bytes)
        .context("Invalid browser manifest JSON; check the manifest and retry browser install")
}

pub async fn install(override_url: Option<&str>) -> Result<Option<Installed>> {
    let Some(url) = override_url else {
        return Ok(None);
    };
    let http = download::client()?;
    let manifest = match tokio::time::timeout(Duration::from_secs(30), manifest(&http, url)).await {
        Ok(Ok(m)) => m,
        Ok(Err(e)) => return Err(e.context("Cannot read patched browser manifest; check its HTTPS/file URL and retry `webjit browser install --manifest URL`")),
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
        .context("Cannot install patched browser; check the manifest/asset URL and retry `webjit browser install --manifest URL`")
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
    let mut temporary = tempfile::NamedTempFile::new_in(&destination)?;
    eprintln!(
        "webjit: downloading patched Chromium {} ({}) from {}",
        manifest.chromium,
        platform(),
        asset.url
    );
    download::transfer(http, &asset.url, temporary.as_file_mut()).await?;
    temporary.as_file_mut().seek(SeekFrom::Start(0))?;
    let mut hash = Sha256::new();
    let mut buffer = [0; 64 * 1024];
    loop {
        let n = temporary.read(&mut buffer)?;
        if n == 0 {
            break;
        }
        hash.update(&buffer[..n]);
    }
    let actual = format!("{:x}", hash.finalize());
    anyhow::ensure!(actual.eq_ignore_ascii_case(&asset.sha256),
        "browser checksum mismatch: expected {}, received {}; previous installation preserved; check the trusted manifest and retry browser install",
        asset.sha256, actual);
    temporary
        .as_file()
        .set_permissions(fs::Permissions::from_mode(0o755))?;
    temporary.persist(&path).map_err(|e| e.error)?;
    eprintln!(
        "webjit: verified SHA-256 against the supplied manifest; installed {}",
        path.display()
    );
    let record = Installed {
        chromium: manifest.chromium.clone(),
        kind: asset.kind.clone(),
        args: asset.args.clone(),
        path,
        sha256: asset.sha256.clone(),
    };
    files::write_atomic(
        &root.join("installed.json"),
        &serde_json::to_vec_pretty(&record)?,
    )?;
    Ok(record)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[tokio::test]
    async fn default_install_skips_patched_manifest() {
        assert!(install(None).await.unwrap().is_none());
    }

    #[tokio::test]
    async fn plaintext_manifests_and_assets_fail_before_publication() {
        let error = install(Some("http://127.0.0.1:1/manifest.json"))
            .await
            .unwrap_err();
        assert!(format!("{error:#}").contains("use https:// or file://"));
        let root = tempfile::tempdir().unwrap();
        let manifest = Manifest {
            chromium: "1.2.3.4".into(),
            assets: BTreeMap::new(),
        };
        let asset = Asset {
            url: "http://127.0.0.1:1/browser".into(),
            sha256: "0".repeat(64),
            kind: "executable".into(),
            args: vec![],
        };
        assert!(validate(&manifest, &asset).is_err());
        assert!(
            install_asset(&download::client().unwrap(), &manifest, &asset, root.path())
                .await
                .is_err()
        );
        assert!(!root.path().join("installed.json").exists());
        assert_eq!(
            fs::read_dir(root.path().join("1.2.3.4")).unwrap().count(),
            0
        );
    }

    #[tokio::test]
    async fn local_asset_is_verified_and_failed_replacement_preserves_installation() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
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
