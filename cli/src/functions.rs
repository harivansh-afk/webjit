//! One catalog and dispatch adapter shared by MCP run and Python site methods.
use anyhow::{Context, Result};
use serde_json::{json, Value};
use std::{collections::BTreeMap, sync::Arc};
use webjit_functions::{Catalog, Function, Origin, Scope, Store};
use webjit_program::{FunctionBody, FunctionLibrary, FunctionPlan, WriteKind};

pub fn store() -> Result<Store> {
    let root = webjit_core::atlas_dir();
    let store = Store::open(&root);
    let legacy = webjit_core::data_dir().join("registry");
    let marker = root.join(".registry-import.json");
    if legacy.is_dir() && !marker.exists() {
        let report = store.import_registry(&legacy)?;
        let readback = store
            .all()?
            .iter()
            .filter(|f| {
                matches!(
                    &f.origin,
                    Origin::Program {
                        registry: Some(_),
                        ..
                    }
                )
            })
            .count();
        anyhow::ensure!(
            readback >= report.imported,
            "registry import read-back is incomplete; preserve the original registry and retry"
        );
        webjit_core::storage::create_private_dir(&root)?;
        webjit_core::storage::write_private_atomic(
            &marker,
            &serde_json::to_vec(
                &json!({"imported":report.imported,"unproven":report.unproven,"readback":readback}),
            )?,
        )?;
        eprintln!(
            "Imported {} stored programs ({} unproven); originals retained",
            report.imported, report.unproven
        );
    }
    Ok(store)
}
pub fn library() -> Arc<dyn FunctionLibrary> {
    Arc::new(Library)
}
struct Library;
fn catalog(url: &str) -> Result<Catalog> {
    if !url.starts_with("http://") && !url.starts_with("https://") {
        return Catalog::new(vec![], BTreeMap::new());
    }
    store()?.catalog(url)
}
impl FunctionLibrary for Library {
    fn prelude(&self, url: &str, task: &str) -> Result<String, String> {
        catalog(url)
            .map(|c| c.prelude_for(url, task, None, 5000))
            .map_err(|e| e.to_string())
    }
    fn search(&self, url: &str, task: &str, query: &str, k: usize) -> Result<Value, String> {
        catalog(url)
            .map(|c| c.descriptions(url, task, query, k))
            .map_err(|e| e.to_string())
    }
    fn resolve(
        &self,
        url: &str,
        task: &str,
        name: &str,
        args: &BTreeMap<String, Value>,
    ) -> Result<FunctionPlan, String> {
        let resolve = || -> Result<FunctionPlan> {
            let catalog = catalog(url)?;
            let function = catalog
                .resolve(name)
                .context("unknown function; use functions(site, query) or look at its site")?;
            authorize_task(task, &function.contract.write_kinds)?;
            webjit_functions::dispatch(
                &mut Planner { url },
                function,
                url,
                catalog.platform(url),
                args,
            )
        };
        resolve().map_err(|e| e.to_string())
    }
    fn record(&self, url: &str, id: &str, success: bool, tier: Option<&str>) -> Result<(), String> {
        let record = || -> Result<()> {
            let catalog = catalog(url)?;
            let function = catalog
                .resolve(id)
                .context("called function disappeared; reload the catalog")?;
            let store = store()?;
            store.record(&function.scope, id, success, now())?;
            if let Some(tier) = tier {
                store.remember_tier(&function.scope, id, tier)?;
            }
            Ok(())
        };
        record().map_err(|e| format!("function statistics not saved: {e}; check atlas permissions"))
    }
}
struct Planner<'a> {
    url: &'a str,
}
impl webjit_functions::Runtime for Planner<'_> {
    type Output = FunctionPlan;
    fn api(&mut self, function: &Function, args: &BTreeMap<String, Value>) -> Result<FunctionPlan> {
        let Origin::Endpoint { endpoint_id } = &function.origin else {
            unreachable!()
        };
        let sdk = webjit_program::sdk::Sdk::from_user_dir(self.url)
            .map_err(anyhow::Error::msg)?
            .context("endpoint recording missing; look at the site and record a fresh program")?;
        let endpoint = sdk
            .endpoint(endpoint_id)
            .map_err(anyhow::Error::msg)?
            .clone();
        Ok(plan(
            function,
            FunctionBody::Endpoint {
                endpoint,
                args: args.clone(),
                tier: function.stats.tier.clone(),
            },
        ))
    }
    fn provider(
        &mut self,
        function: &Function,
        _: &BTreeMap<String, Value>,
    ) -> Result<FunctionPlan> {
        let Origin::Provider {
            path,
            page_url,
            provider,
        } = &function.origin
        else {
            unreachable!()
        };
        anyhow::ensure!(
            reqwest::Url::parse(page_url)?.origin() == reqwest::Url::parse(self.url)?.origin(),
            "published function belongs to another origin; look at its page first"
        );
        let schema = match &function.returns {
            webjit_functions::Returns::Rows(s) => s.clone(),
            _ => json!({}),
        };
        Ok(plan(
            function,
            FunctionBody::Provider {
                expression: sources::live_expression(*provider, Some(path)),
                schema,
            },
        ))
    }
    fn program(
        &mut self,
        function: &Function,
        args: &BTreeMap<String, Value>,
    ) -> Result<FunctionPlan> {
        let Origin::Program { .. } = &function.origin else {
            unreachable!()
        };
        if let Origin::Program { source, .. } = &function.origin {
            if let Some(start) = webjit_functions::first_navigation_url(source) {
                anyhow::ensure!(reqwest::Url::parse(&start)?.origin() == reqwest::Url::parse(self.url)?.origin(), "saved program starts on another origin; look at its recorded site or save a fresh program");
            }
        }
        let proof = webjit_functions::bind_proof(function, args)?;
        Ok(plan(
            function,
            FunctionBody::Program {
                source: webjit_functions::bind_program(function, args)?,
                proof,
            },
        ))
    }
}
fn plan(f: &Function, body: FunctionBody) -> FunctionPlan {
    FunctionPlan {
        id: f.id.clone(),
        name: f.name.clone(),
        writes: f.contract.write_kinds.clone(),
        body,
    }
}
pub fn now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}
fn authorize_task(task: &str, kinds: &[WriteKind]) -> Result<()> {
    if kinds.is_empty() {
        return Ok(());
    }
    let task = task.to_lowercase().replace("don't", "do not");
    let words = task
        .split(|c: char| !c.is_alphanumeric())
        .collect::<Vec<_>>();
    let requested =
        |verbs: &[&str]| {
            words.iter().enumerate().any(|(i, w)| {
                verbs.contains(w)
                    && !words[..i].iter().rev().take(5).any(|previous| {
                        ["not", "never", "without", "avoid", "no"].contains(previous)
                    })
            })
        };
    anyhow::ensure!(
        !task.trim().is_empty(),
        "saved write requires the user's task; first look(url, task) with the requested write"
    );
    let external = kinds.iter().any(|k| {
        matches!(
            k,
            WriteKind::Submit
                | WriteKind::Fetch
                | WriteKind::Mutation
                | WriteKind::Navigate
                | WriteKind::Unknown
        )
    });
    if external {
        anyhow::ensure!(!task.contains("read only") && !task.contains("read-only") && requested(&["submit","send","post","publish","delete","remove","create","update","save","buy","purchase","book","upload","commit","add","reply"]), "task does not request this write; ask for the user's requested action and pass it to look first");
    } else {
        anyhow::ensure!(requested(&["fill","type","enter","select","choose","search","filter","check","uncheck","toggle","click","press","submit","send","post","update","save"]), "task does not request this control change; pass the user's requested action to look first");
    }
    Ok(())
}
/// Compile recordings, retaining unused endpoints as candidates. Only actual
/// data dependencies of a grounded answer promote endpoints to the look hint.
pub fn ingest(url: &str, records: &[Value], used: &[String]) -> Result<()> {
    let root = webjit_core::atlas_dir();
    webjit_jit::inline_functions_at(&root, records, url);
    let store = store()?;
    if let Some(sdk) = webjit_program::sdk::Sdk::load(&root, url).map_err(anyhow::Error::msg)? {
        for endpoint in sdk.endpoints.iter().filter(|e| e["generated"] == true) {
            let mut function = if let Some(platform) = endpoint["platform"].as_str().filter(|_| {
                endpoint["id"]
                    .as_str()
                    .is_some_and(|id| id.starts_with("p_"))
            }) {
                // Shared compiler metadata has already passed platform publication.
                // Adapt the public shape, never publish a live host's sample or grants.
                let shared: Value = webjit_core::storage::read_json_bounded(
                    &root
                        .join(".platforms")
                        .join(platform)
                        .join("endpoints.json"),
                    8 * 1024 * 1024,
                )?
                .context("platform endpoint metadata missing; look at the site and recompile")?;
                let entries = shared
                    .as_array()
                    .or_else(|| shared["endpoints"].as_array())
                    .context("invalid platform metadata; recompile the platform")?;
                let raw = entries
                    .iter()
                    .find(|e| e["id"] == endpoint["id"])
                    .context("platform endpoint disappeared; look again")?;
                webjit_functions::from_endpoint(raw)?
            } else {
                let mut function = webjit_functions::from_endpoint(endpoint)?;
                // API origin may differ; the observed page owns host-local retrieval.
                function.scope = Scope::Host(webjit_core::url::site_key(url)?);
                function
            };
            function.evidence_linked = used.iter().any(|url| {
                sdk.authorize(
                    endpoint["id"].as_str().unwrap_or_default(),
                    url,
                    endpoint["method"].as_str().unwrap_or_default(),
                )
                .is_ok()
            });
            store.upsert(function)?;
        }
    }
    Ok(())
}
pub fn named_id(function: &Function, name: &str) -> String {
    use sha2::{Digest, Sha256};
    format!(
        "{:x}",
        Sha256::digest(json!([function.scope, name]).to_string())
    )[..24]
        .into()
}
pub fn list(site: Option<&str>, query: Option<&str>) -> Result<Value> {
    let store = store()?;
    if let Some(site) = site {
        let url = if site.contains("://") {
            site.to_string()
        } else {
            format!("https://{site}/")
        };
        return Ok(store
            .catalog(&url)?
            .descriptions(&url, "", query.unwrap_or_default(), 5000));
    }
    let functions = store.all()?;
    let mut out = Vec::new();
    let mut hosts = functions
        .iter()
        .filter_map(|f| match &f.scope {
            Scope::Host(h) => Some(h.clone()),
            _ => None,
        })
        .collect::<Vec<_>>();
    hosts.sort();
    hosts.dedup();
    for host in hosts {
        out.extend(
            store
                .catalog(&format!("https://{host}/"))?
                .descriptions(
                    &format!("https://{host}/"),
                    "",
                    query.unwrap_or_default(),
                    5000,
                )
                .as_array()
                .unwrap()
                .clone(),
        );
    }
    for f in functions
        .into_iter()
        .filter(|f| matches!(f.scope, Scope::Platform(_)))
    {
        if out.iter().any(|v| v["id"] == f.id) {
            continue;
        }
        let Scope::Platform(platform) = &f.scope else {
            unreachable!()
        };
        let catalog = Catalog::new(
            vec![f.clone()],
            BTreeMap::from([("inventory.invalid".into(), platform.clone())]),
        )?;
        out.extend(
            catalog
                .descriptions(
                    "https://inventory.invalid/",
                    "",
                    query.unwrap_or_default(),
                    5000,
                )
                .as_array()
                .unwrap()
                .clone(),
        );
    }
    out.sort_by(|a, b| {
        b["score"]
            .as_f64()
            .unwrap_or(0.0)
            .total_cmp(&a["score"].as_f64().unwrap_or(0.0))
            .then_with(|| a["id"].as_str().cmp(&b["id"].as_str()))
    });
    let mut seen = std::collections::BTreeSet::new();
    out.retain(|f| seen.insert(f["id"].to_string()));
    Ok(json!(out))
}

/// A name can bootstrap a fresh session only when its owning function is unique.
/// An existing site wins; duplicate cross-site names require an explicit look.
pub fn landing(current: &str, name: &str, task: &str) -> Result<Option<String>> {
    let store = store()?;
    if let Ok(catalog) = store.catalog(current) {
        if catalog.resolve(name).is_some() {
            return Ok(None);
        }
    }
    let all = store.all()?;
    let matches = all
        .iter()
        .filter(|f| f.name == name || f.id == name)
        .collect::<Vec<_>>();
    anyhow::ensure!(matches.len() == 1, "function name is unknown or ambiguous across sites; use functions(site, query), then look at the selected site");
    let f = matches[0];
    anyhow::ensure!(
        f.contract.proven,
        "function lacks current proof; look at its site and save a fresh program"
    );
    authorize_task(task, &f.contract.write_kinds)?;
    let url = match &f.origin {
        Origin::Program { source, .. } => webjit_functions::first_navigation_url(source)
            .or_else(|| webjit_program::http_replay::first_fetch_url(source))
            .context("function lacks a start URL; look at its site first")?,
        Origin::Provider { page_url, .. } => page_url.clone(),
        Origin::Endpoint { endpoint_id } => {
            let Scope::Host(host) = &f.scope else {
                anyhow::bail!("platform function needs a current site; use look first")
            };
            let value: Value = webjit_core::storage::read_json_bounded(
                &webjit_core::atlas_dir().join(host).join("endpoints.json"),
                8 * 1024 * 1024,
            )?
            .context("endpoint recording missing; look at its site first")?;
            let endpoints = value
                .as_array()
                .or_else(|| value["endpoints"].as_array())
                .context("invalid endpoint recording; recompile it")?;
            let endpoint = endpoints
                .iter()
                .find(|e| e["id"] == *endpoint_id)
                .context("endpoint recording missing; look at its site first")?;
            endpoint["page_origin"]
                .as_str()
                .or(endpoint["origin"].as_str())
                .context("endpoint lacks a start origin; look at its site first")?
                .to_owned()
        }
    };
    let parsed = webjit_core::url::parse_http_url(&url)?;
    if let Scope::Host(host) = &f.scope {
        anyhow::ensure!(
            &webjit_core::url::site_key_for_url(&parsed)? == host,
            "function start URL changed ownership; look at its site and repair it"
        );
    }
    Ok(Some(url))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn saved_writes_need_positive_task_intent() {
        for task in [
            "Read only; do not send the form",
            "Do not send this message",
            "Don't post a comment",
            "Inspect without submitting",
            "Read the account",
        ] {
            assert!(
                authorize_task(task, &[WriteKind::Submit]).is_err(),
                "{task}"
            );
        }
        assert!(authorize_task("Submit the requested form", &[WriteKind::Submit]).is_ok());
        assert!(authorize_task("Search for Rust, read only", &[WriteKind::Fill]).is_ok());
    }
}
