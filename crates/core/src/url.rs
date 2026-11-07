//! HTTP identity shared by stores and transports. Prompt extraction stays with callers.
pub use ::url::Url;
use anyhow::{Context, Result};

/// Parse an absolute HTTP(S) URL with a host and no userinfo.
pub fn parse_http_url(raw: &str) -> Result<Url> {
    let url = Url::parse(raw).context("invalid URL; supply an absolute HTTP(S) URL")?;
    anyhow::ensure!(
        matches!(url.scheme(), "http" | "https") && url.host().is_some(),
        "URL must use HTTP(S) and have a host; supply an absolute HTTP(S) URL"
    );
    let authority = raw
        .split_once(':')
        .map(|(_, tail)| {
            tail.trim_start_matches(['/', '\\'])
                .split(['/', '\\', '?', '#'])
                .next()
                .unwrap_or_default()
        })
        .unwrap_or_default();
    anyhow::ensure!(
        url.username().is_empty() && url.password().is_none() && !authority.contains('@'),
        "URL userinfo is not allowed; remove credentials from the URL"
    );
    // Dot-only hosts are technically accepted by the URL parser, but cannot key a store.
    site_key_for_url(&url)?;
    Ok(url)
}

/// Canonical origin, including non-default port and IPv6 brackets; excludes path/query.
pub fn origin(raw: &str) -> Result<String> {
    Ok(parse_http_url(raw)?.origin().ascii_serialization())
}

/// Lowercase, IDNA-normalized host without `www.` or a trailing DNS dot; omits port.
/// IPv6 uses `ipv6_` plus its full hexadecimal address, safe as one filesystem component.
/// Userinfo is ignored for identity; this helper does not authorize a network request.
pub fn site_key(raw: &str) -> Result<String> {
    let url = Url::parse(raw).context("invalid URL; supply an absolute HTTP(S) URL")?;
    site_key_for_url(&url)
}

/// Normalize a parsed URL into a confined filesystem component.
pub fn site_key_for_url(url: &Url) -> Result<String> {
    anyhow::ensure!(
        matches!(url.scheme(), "http" | "https"),
        "URL must use HTTP(S); supply a valid HTTP(S) URL"
    );
    let key = match url.host() {
        Some(::url::Host::Ipv6(ip)) => return Ok(format!("ipv6_{:032x}", u128::from(ip))),
        Some(host) => host
            .to_string()
            .trim_end_matches('.')
            .trim_start_matches("www.")
            .to_lowercase(),
        None => anyhow::bail!("URL has no host; supply an absolute HTTP(S) URL"),
    };
    anyhow::ensure!(
        !key.is_empty()
            && !key.starts_with('.')
            && key.len() <= 253
            && key.chars().any(|c| c != '.')
            && key
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-')),
        "unsafe URL host; supply a valid DNS name or IP address"
    );
    Ok(key)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn canonical_http_identity_and_confinement() {
        assert_eq!(
            origin("HTTPS://Example.COM:443/a?q=1#x").unwrap(),
            "https://example.com"
        );
        assert_eq!(origin("http://[::1]:8080/a").unwrap(), "http://[::1]:8080");
        assert_eq!(
            site_key("https://example.com?q=@home").unwrap(),
            "example.com"
        );
        assert_eq!(
            site_key("https://www.Example.com./a").unwrap(),
            "example.com"
        );
        assert_eq!(site_key("https://bücher.de/").unwrap(), "xn--bcher-kva.de");
        assert_eq!(
            site_key("http://[::1]:8080").unwrap(),
            "ipv6_00000000000000000000000000000001"
        );
        for raw in ["https://user:secret@example.com", "https://@example.com"] {
            assert_eq!(site_key(raw).unwrap(), "example.com");
            assert!(parse_http_url(raw).is_err());
        }
        for raw in [
            "file:///tmp/a",
            "https://../",
            "https://./",
            "https://.../",
            "https://.quarantine/",
            "../escape",
            "https://",
            "https://foo_bar/",
        ] {
            assert!(site_key(raw).is_err(), "{raw}");
        }
    }
}
