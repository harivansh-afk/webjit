use anyhow::{Context, Result};
use reqwest::Url;
use rusqlite::{Connection, OpenFlags};
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
    time::Duration,
};

const CHROME_EPOCH: i64 = 11_644_473_600;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Site {
    pub domain: String,
    pub root: String,
    pub path: Option<String>,
    pub visits: u64,
    pub last_seen: u64,
}

pub fn duration(raw: &str) -> Result<Duration, String> {
    let (number, unit) = raw.split_at(raw.find(|c: char| !c.is_ascii_digit()).unwrap_or(raw.len()));
    let n = number
        .parse::<u64>()
        .map_err(|_| "use a positive duration such as 12s, 10m or 90d")?;
    let factor = match unit {
        "s" | "" => 1,
        "m" => 60,
        "h" => 3600,
        "d" => 86400,
        _ => return Err("duration unit must be s, m, h or d".into()),
    };
    n.checked_mul(factor)
        .filter(|s| *s > 0 && *s <= 10 * 365 * 86400)
        .map(Duration::from_secs)
        .ok_or_else(|| "duration must be positive and at most ten years".into())
}

pub fn denied(host: &str, deny: &[String]) -> bool {
    deny.iter()
        .any(|d| host == d || host.ends_with(&format!(".{d}")))
}

/// Apply to history, redirects and every intercepted HTTP request. IP literals,
/// local names, credentials and operation-like URLs are deliberately excluded.
pub fn safe_url(raw: &str, deny: &[String]) -> Option<Url> {
    let mut u = Url::parse(raw).ok()?;
    if !matches!(u.scheme(), "https" | "http") || !u.username().is_empty() || u.password().is_some()
    {
        return None;
    }
    let host = u.host_str()?.trim_end_matches('.').to_ascii_lowercase();
    if host.parse::<std::net::IpAddr>().is_ok()
        || host.starts_with('[')
        || !host.contains('.')
        || denied(&host, deny)
        || [
            "localhost",
            "local",
            "internal",
            "lan",
            "home",
            "home.arpa",
            "localdomain",
            "intranet",
            "corp",
            "test",
            "invalid",
        ]
        .iter()
        .any(|s| host == *s || host.ends_with(&format!(".{s}")))
        || psl::domain_str(&host).is_none()
    {
        return None;
    }
    let decoded = percent_decode(&format!(
        "{}{}?{}#{}",
        host,
        u.path(),
        u.query().unwrap_or_default(),
        u.fragment().unwrap_or_default()
    ));
    if [
        "login",
        "log-in",
        "signin",
        "sign-in",
        "sign_in",
        "oauth",
        "checkout",
        "account",
        "logout",
        "log-out",
        "signout",
        "sign-out",
        "authorize",
        "access_token",
        "password",
        "session=",
        "token=",
        "sso",
    ]
    .iter()
    .any(|w| decoded.contains(w))
    {
        return None;
    }
    if !webjit_jit::explore::safe_link(u.as_str(), "", &u.origin().ascii_serialization()) {
        return None;
    }
    u.set_fragment(None);
    Some(u)
}
fn percent_decode(raw: &str) -> String {
    let mut out = Vec::new();
    let mut it = raw.as_bytes().iter().copied();
    while let Some(c) = it.next() {
        if c == b'%' {
            let Some(a) = it.next() else { break };
            let Some(b) = it.next() else { break };
            let Some(n) = (a as char)
                .to_digit(16)
                .zip((b as char).to_digit(16))
                .map(|(a, b)| (a * 16 + b) as u8)
            else {
                return "login".into();
            };
            out.push(n);
        } else {
            out.push(c);
        }
    }
    String::from_utf8_lossy(&out).to_ascii_lowercase()
}

/// Use each browser's selected default profile from Local State, falling back to
/// Default. Explicit paths can name a profile directory or the History file.
pub fn profiles(home: &Path, config: &Path, mac: bool) -> Vec<PathBuf> {
    let base = if mac {
        home.join("Library/Application Support")
    } else {
        config.to_owned()
    };
    let names = if mac {
        [
            "Google/Chrome",
            "Chromium",
            "BraveSoftware/Brave-Browser",
            "Microsoft Edge",
        ]
    } else {
        [
            "google-chrome",
            "chromium",
            "BraveSoftware/Brave-Browser",
            "microsoft-edge",
        ]
    };
    names
        .iter()
        .filter_map(|name| {
            let root = base.join(name);
            let state: serde_json::Value = std::fs::read(root.join("Local State"))
                .ok()
                .and_then(|b| serde_json::from_slice(&b).ok())
                .unwrap_or_default();
            let selected = state["profile"]["last_used"]
                .as_str()
                .filter(|s| !s.is_empty() && !s.contains(['/', '\\']) && *s != "." && *s != "..")
                .unwrap_or("Default");
            let path = root.join(selected).join("History");
            path.is_file().then_some(path)
        })
        .collect()
}

pub fn read(
    paths: &[PathBuf],
    since: Duration,
    limit: usize,
    deny: &[String],
    now: u64,
) -> Result<Vec<Site>> {
    // Aggregate first across profiles/URLs, then choose the busiest host and path
    // per PSL registrable domain. Private PSL suffixes keep unrelated tenants apart.
    type Paths = BTreeMap<String, (u64, u64)>;
    let mut domains: BTreeMap<String, BTreeMap<String, Paths>> = BTreeMap::new();
    let cutoff = (now.saturating_sub(since.as_secs()) as i64 + CHROME_EPOCH) * 1_000_000;
    for path in paths {
        let file = if path.is_dir() {
            path.join("History")
        } else {
            path.clone()
        };
        // Include the WAL: copying just History silently loses recent visits in
        // running Chrome. SQLite reconstructs its own shm beside the private copy.
        let temp = tempfile::tempdir()?;
        let copy = temp.path().join("History");
        std::fs::copy(&file, &copy).with_context(|| {
            format!(
                "Cannot copy {}; pass --profile with a readable Chrome profile",
                file.display()
            )
        })?;
        let wal = file.with_file_name("History-wal");
        if wal.exists() {
            std::fs::copy(wal, temp.path().join("History-wal"))?;
        }
        let db = Connection::open_with_flags(copy, OpenFlags::SQLITE_OPEN_READ_WRITE)?;
        let mut stmt = db.prepare("SELECT u.url, COUNT(*), MAX(v.visit_time) FROM urls u JOIN visits v ON v.url=u.id WHERE v.visit_time >= ?1 GROUP BY u.id")
            .context("History schema is not Chromium history; pass a Chrome/Chromium/Brave/Edge profile")?;
        let rows = stmt.query_map([cutoff], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, i64>(1)?.max(0) as u64,
                row.get::<_, i64>(2)?,
            ))
        })?;
        for row in rows {
            let (raw, count, last) = row?;
            let Some(url) = safe_url(&raw, deny) else {
                continue;
            };
            let host = url.host_str().unwrap().trim_end_matches('.');
            let Some(domain) = psl::domain_str(host) else {
                continue;
            };
            let origin = url.origin().ascii_serialization();
            let entry = domains
                .entry(domain.into())
                .or_default()
                .entry(origin)
                .or_default()
                .entry(url.to_string())
                .or_default();
            entry.0 = entry.0.saturating_add(count);
            entry.1 = entry.1.max((last / 1_000_000 - CHROME_EPOCH).max(0) as u64);
        }
    }
    let mut ranked = Vec::new();
    for (domain, hosts) in domains {
        let visits = hosts.values().flat_map(|p| p.values()).map(|v| v.0).sum();
        let last_seen = hosts
            .values()
            .flat_map(|p| p.values())
            .map(|v| v.1)
            .max()
            .unwrap_or(0);
        let (origin, paths) = hosts
            .into_iter()
            .max_by(|(a, pa), (b, pb)| {
                pa.values()
                    .map(|v| v.0)
                    .sum::<u64>()
                    .cmp(&pb.values().map(|v| v.0).sum())
                    .then_with(|| b.cmp(a))
            })
            .unwrap();
        let (path, _) = paths
            .into_iter()
            .max_by(|(a, va), (b, vb)| va.cmp(vb).then_with(|| b.cmp(a)))
            .unwrap();
        let root = format!("{origin}/");
        ranked.push(Site {
            domain,
            path: (path != root).then_some(path),
            root,
            visits,
            last_seen,
        });
    }
    // A 30-day half-weight: repeated recent use beats a stale high lifetime count.
    let score = |s: &Site| {
        s.visits as f64 / (1.0 + now.saturating_sub(s.last_seen) as f64 / (30.0 * 86400.0))
    };
    ranked.sort_by(|a, b| {
        score(b)
            .total_cmp(&score(a))
            .then_with(|| b.last_seen.cmp(&a.last_seen))
            .then_with(|| a.domain.cmp(&b.domain))
    });
    ranked.truncate(limit);
    Ok(ranked)
}
