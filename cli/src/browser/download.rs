//! Installer trust boundary: HTTPS authenticates the chosen publisher; local
//! files are explicitly trusted input. A manifest-provided SHA-256 checks asset
//! integrity against that manifest, not independent publisher authenticity.
//! CfT supplies no independent digest: its metadata and archive rely on HTTPS.
use anyhow::{bail, Context, Result};
use std::{
    fs,
    io::{Read, Write},
    path::{Path, PathBuf},
    time::Duration,
};

pub(crate) const MANIFEST_BYTES: u64 = 1024 * 1024;
pub(crate) const DOWNLOAD_BYTES: u64 = 512 * 1024 * 1024;
const EXPANDED_BYTES: u64 = 2 * 1024 * 1024 * 1024;
const ARCHIVE_ENTRIES: usize = 50_000;

pub(crate) fn local(raw: &str) -> Result<Option<PathBuf>> {
    let url =
        reqwest::Url::parse(raw).context("Invalid download location; use https:// or file://")?;
    anyhow::ensure!(url.username().is_empty() && url.password().is_none(), "Download URLs must not contain credentials; use an HTTPS or local file URL without userinfo");
    match url.scheme() {
        "https" => Ok(None),
        "file" => Ok(Some(url.to_file_path().map_err(|_| {
            anyhow::anyhow!("Invalid file URL; use a local absolute file:// path")
        })?)),
        _ => bail!(
            "Unsupported download scheme {}; use https:// or file://",
            url.scheme()
        ),
    }
}

pub(crate) fn client() -> Result<reqwest::Client> {
    Ok(reqwest::Client::builder()
        .connect_timeout(Duration::from_secs(20))
        .timeout(Duration::from_secs(600))
        .https_only(true)
        .redirect(reqwest::redirect::Policy::custom(|attempt| {
            if attempt.url().scheme() != "https" {
                attempt.error(
                    "Browser download redirect must remain HTTPS; use a trusted HTTPS manifest",
                )
            } else if attempt.previous().len() >= 10 {
                attempt.error("Too many browser download redirects; check the manifest URL")
            } else {
                attempt.follow()
            }
        }))
        .build()?)
}

pub(crate) fn check_size(size: u64, limit: u64) -> Result<()> {
    anyhow::ensure!(size <= limit, "Browser download exceeds {limit} bytes; use a smaller trusted release or install Chrome/Chromium and set WEBJIT_CHROMIUM");
    Ok(())
}

pub(crate) async fn read(http: &reqwest::Client, url: &str, limit: u64) -> Result<Vec<u8>> {
    let mut bytes = Vec::new();
    if let Some(path) = local(url)? {
        let file = fs::File::open(&path).with_context(|| {
            format!(
                "Cannot read {}; check the file:// path and retry",
                path.display()
            )
        })?;
        check_size(file.metadata()?.len(), limit)?;
        file.take(limit + 1).read_to_end(&mut bytes)?;
        check_size(bytes.len() as u64, limit)?;
    } else {
        let mut response = http.get(url).send().await?.error_for_status()?;
        if let Some(size) = response.content_length() {
            check_size(size, limit)?;
        }
        while let Some(chunk) = response.chunk().await? {
            check_size(
                (bytes.len() as u64).saturating_add(chunk.len() as u64),
                limit,
            )?;
            bytes.extend_from_slice(&chunk);
        }
    }
    Ok(bytes)
}

/// Stream large assets to disk, bounding both declared and actual length.
pub(crate) async fn transfer(http: &reqwest::Client, url: &str, file: &mut fs::File) -> Result<()> {
    if let Some(path) = local(url)? {
        let input = fs::File::open(&path).with_context(|| {
            format!(
                "Cannot read {}; check the asset path and retry browser install",
                path.display()
            )
        })?;
        check_size(input.metadata()?.len(), DOWNLOAD_BYTES)?;
        let size = std::io::copy(&mut input.take(DOWNLOAD_BYTES + 1), file)?;
        check_size(size, DOWNLOAD_BYTES)?;
    } else {
        let mut response = http.get(url).send().await?.error_for_status()?;
        if let Some(size) = response.content_length() {
            check_size(size, DOWNLOAD_BYTES)?;
        }
        let mut size = 0u64;
        while let Some(chunk) = response.chunk().await? {
            size = size.saturating_add(chunk.len() as u64);
            check_size(size, DOWNLOAD_BYTES)?;
            file.write_all(&chunk)?;
        }
    }
    file.sync_all()?;
    Ok(())
}

pub(crate) fn extract(archive: &Path, root: &Path) -> Result<()> {
    use std::os::unix::fs::PermissionsExt;
    let mut zip = zip::ZipArchive::new(fs::File::open(archive)?)?;
    anyhow::ensure!(
        zip.len() <= ARCHIVE_ENTRIES,
        "Browser archive has too many entries; use a trusted release and retry browser install"
    );
    // Preflight every entry before expanding anything, including advertised total size.
    let mut total = 0u64;
    for i in 0..zip.len() {
        let entry = zip.by_index(i)?;
        anyhow::ensure!(
            entry.enclosed_name().is_some(),
            "Unsafe browser archive path; use a trusted release and retry browser install"
        );

        total = total.saturating_add(entry.size());
        check_size(total, EXPANDED_BYTES)?;
    }
    let mut actual = 0u64;
    let mut links = Vec::new();
    for i in 0..zip.len() {
        let mut entry = zip.by_index(i)?;
        let path = root.join(
            entry
                .enclosed_name()
                .context("Invalid browser archive path")?,
        );
        if entry.is_dir() {
            fs::create_dir_all(path)?;
            continue;
        }
        fs::create_dir_all(path.parent().context("Archive entry has no parent")?)?;
        if entry
            .unix_mode()
            .is_some_and(|mode| mode & 0o170000 == 0o120000)
        {
            let mut target = String::new();
            (&mut entry).take(4097).read_to_string(&mut target)?;
            anyhow::ensure!(
                target.len() <= 4096 && !Path::new(&target).is_absolute(),
                "Unsafe browser archive link; use a trusted release and retry browser install"
            );
            links.push((path, target));
            continue;
        }
        let mut file = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path)?;
        let copied = std::io::copy(
            &mut (&mut entry).take(EXPANDED_BYTES.saturating_sub(actual) + 1),
            &mut file,
        )?;
        actual = actual.saturating_add(copied);
        check_size(actual, EXPANDED_BYTES)?;
        if let Some(mode) = entry.unix_mode() {
            fs::set_permissions(&path, fs::Permissions::from_mode(mode & 0o777))?;
        }
    }
    // macOS app bundles contain framework links. Create them after files so an
    // archive cannot redirect extraction, then resolve every target within root.
    for (path, target) in &links {
        std::os::unix::fs::symlink(target, path)?;
    }
    let confined = root.canonicalize()?;
    for (path, _) in links {
        let target = path.canonicalize().context(
            "Invalid browser archive link; use a trusted release and retry browser install",
        )?;
        anyhow::ensure!(target.starts_with(&confined), "Browser archive link escapes installation; use a trusted release and retry browser install");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn schemes_are_explicit_and_limits_fail_with_next_steps() {
        assert!(local("https://example.invalid/browser").unwrap().is_none());
        assert!(local("file:///tmp/browser").unwrap().is_some());
        for url in [
            "http://example.invalid/browser",
            "ftp://example.invalid/browser",
            "https://user:password@example.invalid/browser",
        ] {
            assert!(local(url).is_err(), "{url}");
        }
        assert!(check_size(DOWNLOAD_BYTES + 1, DOWNLOAD_BYTES)
            .unwrap_err()
            .to_string()
            .contains("WEBJIT_CHROMIUM"));
    }
    #[tokio::test]
    async fn oversized_local_manifest_is_rejected_before_read() {
        let file = tempfile::NamedTempFile::new().unwrap();
        file.as_file().set_len(MANIFEST_BYTES + 1).unwrap();
        let url = reqwest::Url::from_file_path(file.path()).unwrap();
        assert!(read(&client().unwrap(), url.as_str(), MANIFEST_BYTES)
            .await
            .is_err());
    }
    #[test]
    fn macos_framework_links_stay_confined_and_expansion_is_bounded() {
        for (target, valid) in [("Versions/A", true), ("../../outside", false)] {
            let root = tempfile::tempdir().unwrap();
            let archive = root.path().join("input.zip");
            let mut zip = zip::ZipWriter::new(fs::File::create(&archive).unwrap());
            zip.start_file(
                "Framework/Versions/A/binary",
                zip::write::SimpleFileOptions::default().unix_permissions(0o755),
            )
            .unwrap();
            zip.write_all(b"fake Chrome framework").unwrap();
            zip.add_symlink(
                "Framework/Current",
                target,
                zip::write::SimpleFileOptions::default(),
            )
            .unwrap();
            zip.finish().unwrap();
            let output = root.path().join("output");
            assert_eq!(extract(&archive, &output).is_ok(), valid);
            if valid {
                assert_eq!(
                    fs::read(output.join("Framework/Current/binary")).unwrap(),
                    b"fake Chrome framework"
                );
            }
        }
        let root = tempfile::tempdir().unwrap();
        let archive = root.path().join("large.zip");
        let mut zip = zip::ZipWriter::new(fs::File::create(&archive).unwrap());
        zip.start_file("large", zip::write::SimpleFileOptions::default())
            .unwrap();
        zip.finish().unwrap();
        let mut bytes = fs::read(&archive).unwrap();
        let central = bytes.windows(4).position(|b| b == b"PK\x01\x02").unwrap();
        bytes[central + 24..central + 28]
            .copy_from_slice(&((EXPANDED_BYTES + 1) as u32).to_le_bytes());
        fs::write(&archive, bytes).unwrap();
        let error = extract(&archive, &root.path().join("output"))
            .unwrap_err()
            .to_string();
        assert!(error.contains("exceeds"), "{error}");
        assert!(!root.path().join("output").exists());
    }

    #[test]
    fn unsafe_zip_paths_are_rejected() {
        for name in ["../escape", "/escape"] {
            let root = tempfile::tempdir().unwrap();
            let archive = root.path().join("input.zip");
            let mut zip = zip::ZipWriter::new(fs::File::create(&archive).unwrap());
            zip.start_file(name, zip::write::SimpleFileOptions::default())
                .unwrap();
            zip.write_all(b"bad").unwrap();
            zip.finish().unwrap();
            assert!(extract(&archive, &root.path().join("output")).is_err());
            assert!(!root.path().join("output").exists());
        }
    }
}
