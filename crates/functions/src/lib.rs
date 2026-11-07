//! Named, typed site functions. Retrieval is deterministic; the host model chooses calls.
//! This crate neither executes programs nor makes network or model calls.
mod adapters;
mod binding;
mod privacy;
mod replay;
pub use binding::{bind_program, first_navigation_url, goal_slots};
pub use replay::{bind_proof, goal_url, origin_key, BoundProgram};
mod rank;
mod render;
mod store;
mod types;

pub use adapters::{from_endpoint, from_program, from_provider, ProgramEvidence};
pub use rank::{Catalog, Ranked};
pub use store::{ImportReport, Limits, Store};
pub use types::*;
pub use webjit_program::WriteKind;

use std::time::{SystemTime, UNIX_EPOCH};
pub(crate) fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}
pub(crate) fn id(value: &impl serde::Serialize) -> String {
    use sha2::{Digest, Sha256};
    let mut value = serde_json::to_value(value).expect("serializable function identity");
    value.sort_all_objects();
    format!("{:x}", Sha256::digest(value.to_string()))[..24].to_owned()
}
