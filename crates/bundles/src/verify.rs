use crate::{fetch::directory, slots, Candidate};
use anyhow::{ensure, Context, Result};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{
    collections::BTreeMap,
    path::Path,
    time::{Duration, Instant},
};
use url::Url;
use webjit_cdp::transport::{self, Session};
use webjit_functions::Function;
use webjit_jit::{label, schema, ssr, template};

#[derive(Debug, Serialize, Deserialize)]
pub struct Verified {
    pub candidate: Candidate,
    /// Execution metadata is kept with the descriptor: Function origins hold only an ID.
    pub endpoint: Value,
    pub function: Function,
}
#[derive(Debug, Default, Serialize, Deserialize)]
pub struct Report {
    pub candidates: Vec<Candidate>,
    pub verified: Vec<Verified>,
}

fn guard(url: &str, method: &str, body: &Value, origin: &str) -> Result<bool, String> {
    let parsed = Url::parse(url).map_err(|e| e.to_string())?;
    if !webjit_jit::explore::safe_link(url, "", origin) {
        return Err("write, authentication, telemetry or foreign-origin URL; candidate retained without replay".into());
    }
    if !body.is_null() {
        if !template::gql_safe(body)
            || label::denied(&body.to_string())
            || !matches!(method, "GET" | "POST")
        {
            return Err("GraphQL is not a proven read-only query; candidate retained".into());
        }
    } else {
        if method != "GET" {
            return Err("only GET or a proven GraphQL query may replay; candidate retained".into());
        }
        let graph = template::gql(&json!({"url":url}));
        if !graph.is_null() && (!template::gql_safe(&graph) || label::denied(&graph.to_string())) {
            return Err("URL contains an unproven GraphQL operation; candidate retained".into());
        }
    }
    if parsed.username() != "" || parsed.password().is_some() {
        return Err("URL credentials are refused; candidate retained".into());
    }
    Ok(false)
}

/// Verify at most `max_requests` candidates, within 45 seconds, without guessing slot values.
/// `bindings` must contain concrete caller-observed values; missing values never cause probes.
/// Only `Report.verified` is eligible for publication. Both states persist privately in the atlas.
pub async fn verify(
    session: &impl Session,
    page: &str,
    candidates: Vec<Candidate>,
    bindings: &BTreeMap<String, String>,
    atlas: &Path,
    max_requests: usize,
) -> Result<Report> {
    ensure!(
        candidates.len() <= 4096 && max_requests <= 128,
        "verification exceeds hard limits; use at most 4096 candidates and 128 requests"
    );
    let session = crate::PublicSession(session);
    let base = webjit_core::url::parse_http_url(page)?;
    let origin = base.origin().ascii_serialization();
    let mut report = Report::default();
    let mut dispatched = 0;
    let started = Instant::now();
    for mut candidate in candidates {
        // Never accept caller-supplied promotion state as proof.
        candidate.status = "candidate".into();
        let work = async {
            let mut concrete = candidate.url_template.clone();
            for name in slots(&concrete) {
                let value = bindings.get(&name).with_context(|| {
                    format!("unresolved slot {name}; supply a value observed on this page")
                })?;
                let encoded: String =
                    url::form_urlencoded::byte_serialize(value.as_bytes()).collect();
                concrete = concrete.replace(&format!("{{{name}}}"), &encoded);
            }
            ensure!(
                !concrete.contains(['{', '}']),
                "unresolved URL expression; retain the candidate"
            );
            let url = base.join(&concrete)?;
            let mut graph = candidate.graphql.clone();
            if !graph.is_null() {
                if let Some(vars) = graph.get_mut("variables") {
                    bind_json(vars, bindings)?;
                }
                ensure!(template::gql_safe(&graph),"GraphQL document is absent, ambiguous, a write or has an unproven persisted hash");
                // Variable references without a concrete value cannot be trialled.
                for name in &candidate.params {
                    if slots(&candidate.url_template).contains(name) {
                        continue;
                    }
                    ensure!(
                        !graph["variables"][name].is_null(),
                        "unresolved GraphQL variable {name}; supply an observed binding"
                    );
                }
            }
            guard(url.as_str(), &candidate.method, &graph, &origin).map_err(anyhow::Error::msg)?;
            ensure!(
                dispatched < max_requests && started.elapsed() < Duration::from_secs(45),
                "verification request/time budget exhausted; candidate retained"
            );
            dispatched += 1;
            let response = tokio::time::timeout(
                Duration::from_secs(6),
                transport::execute(
                    &session,
                    url.as_str(),
                    &candidate.method,
                    graph.clone(),
                    json!({}),
                    |u, m, b| guard(u, m, b, &origin),
                    vec![origin.clone()],
                    json!({"page_origin":origin,"mode":"same-origin","timeout_ms":5000}),
                ),
            )
            .await
            .context("verification timed out; candidate retained")?
            .map_err(anyhow::Error::msg)?;
            ensure!(
                (200..300).contains(&response["status"].as_u64().unwrap_or(0)),
                "verification HTTP {}; candidate retained",
                response["status"]
            );
            ensure!(
                response["truncated"] != true && response["encoding_errors"] != true,
                "incomplete or undecodable response; candidate retained"
            );
            let mime = response["content_type"].as_str().unwrap_or("");
            let format = if mime.contains("html") {
                "html-lift"
            } else {
                "json"
            };
            ensure!(
                mime.contains("json") || mime.contains("html"),
                "response is neither JSON nor HTML; candidate retained"
            );
            let sample = if format == "html-lift" {
                ssr::lift_html(
                    response["body"]
                        .as_str()
                        .context("HTML response is not text")?,
                    url.as_str(),
                )?
            } else {
                response["body"].clone()
            };
            // A GraphQL transport success containing errors is not successful proof.
            ensure!(
                graph.is_null()
                    || sample
                        .get("errors")
                        .is_none_or(|v| v.is_null() || v.as_array().is_some_and(Vec::is_empty)),
                "GraphQL response contains errors; candidate retained"
            );
            let schema = schema::build(std::slice::from_ref(&sample));
            let template = candidate
                .url_template
                .strip_prefix(&origin)
                .unwrap_or(&candidate.url_template);
            let params = candidate
                .params
                .iter()
                .map(|p| {
                    let location = if graph["variables"].get(p).is_some() {
                        "body"
                    } else if template
                        .split_once('?')
                        .is_some_and(|(_, q)| q.contains(&format!("{{{p}}}")))
                    {
                        "query"
                    } else {
                        "path"
                    };
                    let typ = if location == "body" {
                        template::value_type(&graph["variables"][p])
                    } else {
                        "str"
                    };
                    json!({"name":p,"type":typ,"location":location,"required":true})
                })
                .collect::<Vec<_>>();
            let mut operation = graph.clone();
            if let Some(o) = operation.as_object_mut() {
                o.remove("variables");
            }
            let endpoint = json!({"id":format!("b_{}",&crate::digest(&format!("{} {origin}{template} {operation}",candidate.method))[..24]),"origin":origin,"page_origin":origin,"observed_origins":[origin],"method":candidate.method,"template":template,"params":params,"graphql":graph,"body":if graph.is_null(){Value::Null}else{json!(graph.to_string())},"response_schema":schema,"response_format":format,"response_samples":[sample],"examples":[{"url":url.as_str(),"method":candidate.method}],"safe":true,"data":true});
            ensure!(
                label::replay_reason(&endpoint).is_none(),
                "{}; candidate retained",
                label::replay_reason(&endpoint).unwrap_or("no rows")
            );
            let function = webjit_functions::from_endpoint(&endpoint)?;
            Ok::<_, anyhow::Error>((endpoint, function))
        };
        match work.await {
            Ok((endpoint, function)) => {
                candidate.status = "verified".into();
                candidate.reason = "live read-only response has compiler-inferred rows".into();
                report.verified.push(Verified {
                    candidate,
                    endpoint,
                    function,
                });
            }
            Err(e) => {
                candidate.reason = format!("{e:#}");
                report.candidates.push(candidate);
            }
        }
    }
    let dir = directory(atlas, page)?;
    webjit_core::storage::write_private_atomic(
        &dir.join("discovery.json"),
        &serde_json::to_vec_pretty(&report)?,
    )?;
    Ok(report)
}

fn bind_json(value: &mut Value, bindings: &BTreeMap<String, String>) -> Result<()> {
    match value {
        Value::String(s) => {
            let names = slots(s);
            for name in names {
                let v = bindings.get(&name).with_context(|| {
                    format!("unresolved GraphQL slot {name}; supply an observed binding")
                })?;
                *s = s.replace(&format!("{{{name}}}"), v);
            }
        }
        Value::Array(a) => {
            for v in a {
                bind_json(v, bindings)?;
            }
        }
        Value::Object(o) => {
            for v in o.values_mut() {
                bind_json(v, bindings)?;
            }
        }
        _ => {}
    }
    Ok(())
}
