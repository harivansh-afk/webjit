//! Static JavaScript API discovery. Candidates are private until live verification.
mod fetch;
mod parse;
mod verify;

pub use fetch::{fetch_bundles, Bundle, FetchReport, Limits, Script};
pub use parse::analyse;
pub use verify::{verify, Report, Verified};

use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Location {
    pub script: String,
    /// UTF-8 byte offsets, end exclusive. Kept instead of repeatedly scanning minified lines.
    pub start: u32,
    pub end: u32,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Candidate {
    pub method: String,
    pub url_template: String,
    pub params: Vec<String>,
    pub source: Location,
    pub confidence: f32,
    pub kind: String,
    pub graphql: Value,
    pub status: String,
    pub reason: String,
}

pub(crate) fn digest(text: &str) -> String {
    use sha2::{Digest, Sha256};
    format!("{:x}", Sha256::digest(text.as_bytes()))
}

pub(crate) fn slots(text: &str) -> Vec<String> {
    static RE: std::sync::LazyLock<regex::Regex> =
        std::sync::LazyLock::new(|| regex::Regex::new(r"\{([A-Za-z_][A-Za-z0-9_]*)\}").unwrap());
    RE.captures_iter(text)
        .map(|c| c[1].to_owned())
        .collect::<std::collections::BTreeSet<_>>()
        .into_iter()
        .collect()
}

/// Discovery has the same public-read authority as explore, even on a logged-in page.
/// Keep process transport, URL policy, UA and language; omit session credentials/cookie effects.
struct PublicSession<'a, S>(&'a S);
impl<S: webjit_cdp::transport::Session> webjit_cdp::transport::Session for PublicSession<'_, S> {
    async fn command(&self, method: &str, params: Value) -> Result<Value, String> {
        match method {
            "Network.getCookies" => Ok(serde_json::json!({"cookies":[]})),
            "Network.setCookie" => Ok(serde_json::json!({"success":false})),
            _ => self.0.command(method, params).await,
        }
    }
    fn headers(&self, _: &str, _: &str, _: &str) -> Value {
        serde_json::json!({})
    }
}
