//! Passive page records and discovery routes. No model, replay grants, or answer claims.
mod compile;
mod page;
mod sitemap;
mod weights;

pub use compile::{brief_section, compile, ingest, FunctionBrief, RowField};
pub use page::{decode_report, decode_snapshot, Hydration, JsonLd};
pub use sitemap::{parse_sitemap, robots_sitemaps, url_template, Sitemap, SitemapDocument};
pub use weights::{credit, rank, Weights};

use anyhow::{Context, Result};
use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use webjit_cdp::Page;

/// Pass `webjit_jit::schema::build` here. Injection avoids a sources -> jit -> sources cycle.
pub type SchemaInference = fn(&[Value]) -> Value;

pub const MAX_BYTES: usize = 1024 * 1024;
pub const MAX_RECORDS: usize = 64;
pub const MAX_FUNCTIONS: usize = 128;
pub const MAX_ROWS: usize = 1000;

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
pub enum Source {
    Hydration,
    JsonLd,
    Sitemap,
}
impl Source {
    pub fn name(self) -> &'static str {
        match self {
            Self::Hydration => "hydration",
            Self::JsonLd => "json_ld",
            Self::Sitemap => "sitemap",
        }
    }
    pub fn prior(self) -> f64 {
        match self {
            Self::Hydration => 1.0,
            Self::JsonLd => 0.9,
            Self::Sitemap => 0.5,
        }
    }
    pub fn answer_weight(self) -> f64 {
        if self == Self::Sitemap {
            0.0
        } else {
            self.prior()
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CostClass {
    PageRead,
    BoundedGet,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Provenance {
    pub source: Source,
    pub host: String,
    pub platform: String,
    /// Unix seconds; extraction time, never a publication/freshness assertion.
    pub extracted_at: u64,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Record {
    pub source: Source,
    /// JSON pointer within the named global/script, or a sitemap document URL.
    pub path: String,
    pub value: Value,
    /// UTF-8 serialized value bytes, not compressed transfer bytes.
    pub bytes: usize,
    pub provenance: Provenance,
    pub page_url: String,
}
impl Record {
    pub fn new(
        source: Source,
        page_url: &str,
        platform: &str,
        path: String,
        value: Value,
    ) -> Result<Self> {
        let url = http_url(page_url)?;
        let bytes = serde_json::to_vec(&value)?.len();
        anyhow::ensure!(
            bytes <= MAX_BYTES,
            "{} record exceeds 1 MiB; request a smaller page payload",
            source.name()
        );
        Ok(Self {
            source,
            path,
            value,
            bytes,
            provenance: Provenance {
                source,
                host: url
                    .host_str()
                    .context("page URL has no host; navigate to an HTTP page")?
                    .into(),
                platform: platform.into(),
                extracted_at: now(),
            },
            page_url: url.to_string(),
        })
    }
}
pub(crate) fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}
pub(crate) fn http_url(raw: &str) -> Result<url::Url> {
    let u = url::Url::parse(raw).context("invalid page URL; navigate to an HTTP(S) page")?;
    anyhow::ensure!(
        matches!(u.scheme(), "http" | "https")
            && u.host_str().is_some()
            && u.username().is_empty()
            && u.password().is_none(),
        "source URL must be HTTP(S) without credentials; navigate to a public page"
    );
    Ok(u)
}
#[async_trait]
pub trait Provider: Send + Sync {
    fn name(&self) -> Source;
    fn cost_class(&self) -> CostClass;
    async fn extract(&self, page: &Page) -> Result<Vec<Record>>;
    async fn extract_report(&self, page: &Page) -> Result<Collection> {
        Ok(Collection {
            records: self.extract(page).await?,
            ..Collection::default()
        })
    }
}

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct Collection {
    pub records: Vec<Record>,
    pub functions: Vec<FunctionBrief>,
    /// Failures and caps mean incomplete collection, never absence of data.
    pub diagnostics: Vec<String>,
}
/// Best-effort independent providers. Sitemaps require explicit opt-in because they fetch.
pub async fn collect(page: &Page, discovery: bool, infer: SchemaInference) -> Collection {
    let mut result = Collection::default();
    let mut providers: Vec<Box<dyn Provider>> = vec![Box::new(Hydration), Box::new(JsonLd)];
    if discovery {
        providers.push(Box::new(Sitemap));
    }
    for provider in providers {
        match tokio::time::timeout(Duration::from_secs(15), provider.extract_report(page)).await {
            Ok(Ok(report)) => {
                result.records.extend(report.records);
                result.diagnostics.extend(report.diagnostics);
            }
            Ok(Err(e)) => result
                .diagnostics
                .push(format!("{}: {e:#}", provider.name().name())),
            Err(_) => result.diagnostics.push(format!(
                "{} collection timed out; retry on the loaded page",
                provider.name().name()
            )),
        }
    }
    result.functions = compile(&result.records, infer);
    result
}
