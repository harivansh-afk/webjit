//! Physical table extraction, merged through the core table contract.
use anyhow::{Context, Result};
use serde_json::{json, Value};
use webjit_cdp::Page;
/// Extract complete physical table rows without losing spans to AX flattening.
pub async fn table(page: &Page, backend: u64) -> Result<Value> {
    let resolved = page
        .cmd("DOM.resolveNode", json!({"backendNodeId":backend}))
        .await?;
    let oid = resolved["object"]["objectId"]
        .as_str()
        .context("table target detached; find it again")?;
    let result = page
        .cmd(
            "Runtime.callFunctionOn",
            json!({"objectId":oid,
        "functionDeclaration":include_str!("table.js"),"returnByValue":true}),
        )
        .await;
    let _ = page
        .cmd("Runtime.releaseObject", json!({"objectId":oid}))
        .await;
    let result = result?;
    if let Some(error) = result.get("exceptionDetails") {
        anyhow::bail!(
            "table extraction failed: {}; select a single table/grid container",
            error["exception"]["description"]
                .as_str()
                .unwrap_or("invalid table")
        );
    }
    webjit_core::table::merge(&result["result"]["value"]).map_err(anyhow::Error::msg)
}
