//! Guarded task matching and slot-bound proof for the unified store.
use crate::*;
use anyhow::{Context, Result};
use serde_json::Value;
use std::collections::BTreeMap;

pub struct BoundProgram {
    pub function: Function,
    pub program: String,
    pub proof: BTreeMap<String, String>,
}
impl BoundProgram {
    pub fn http_plan(&self) -> Option<webjit_program::http_replay::Plan> {
        if self
            .function
            .contract
            .write_kinds
            .iter()
            .any(|k| *k != WriteKind::Navigate)
        {
            return None;
        }
        webjit_program::http_replay::plan(&self.program)
    }
}
pub fn bind_proof(
    f: &Function,
    args: &BTreeMap<String, Value>,
) -> Result<BTreeMap<String, String>> {
    let Origin::Program { evidence, .. } = &f.origin else {
        anyhow::bail!("not a program function")
    };
    let mut proof: BTreeMap<String, String> =
        serde_json::from_value(evidence.get("proof").unwrap_or(evidence).clone())?;
    let replacements = f
        .signature
        .params
        .iter()
        .filter_map(|p| {
            let old = p.default.as_ref()?.as_str()?;
            let new = args.get(&p.name)?.as_str()?;
            (old != new).then(|| (old.to_owned(), new.to_owned()))
        })
        .collect();
    let keys: Vec<_> = proof
        .keys()
        .filter(|k| k.starts_with("__webjit_write_contracts:"))
        .cloned()
        .collect();
    for key in keys {
        let mut contracts: Value =
            serde_json::from_str(key.strip_prefix("__webjit_write_contracts:").unwrap())?;
        bind_contract_value(&mut contracts, &replacements);
        let kind = proof.remove(&key).unwrap();
        proof.insert(format!("__webjit_write_contracts:{contracts}"), kind);
    }
    Ok(proof)
}
impl Function {
    pub fn bind_program(&self, args: &BTreeMap<String, Value>) -> Result<BoundProgram> {
        let Scope::Host(host) = &self.scope else {
            anyhow::bail!("program needs host scope")
        };
        let args = self.bind(host, args)?;
        Ok(BoundProgram {
            function: self.clone(),
            program: bind_program(self, &args)?,
            proof: bind_proof(self, &args)?,
        })
    }
    pub fn search_sites(&self) -> Vec<String> {
        let Origin::Program { evidence, .. } = &self.origin else {
            return vec![];
        };
        evidence["proof"]
            .as_object()
            .into_iter()
            .flatten()
            .filter_map(|(k, _)| k.strip_prefix("__webjit_search:").map(str::to_owned))
            .collect()
    }
}
fn squash(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}
pub fn goal_url(goal: &str) -> Option<&str> {
    goal.split_whitespace().find(|word| {
        word.to_ascii_lowercase().starts_with("https://")
            || word.to_ascii_lowercase().starts_with("http://")
    })
}
pub fn origin_key(goal: &str) -> Option<String> {
    let raw = goal_url(goal)?;
    let url = webjit_core::url::parse_http_url(raw).ok()?;
    Some(goal.replacen(raw, &format!("{}/", url.origin().ascii_serialization()), 1))
}
impl Store {
    /// Match the complete task template on the same host. Only current proven
    /// programs participate; failed/disabled entries cannot silently replay.
    pub fn find_program(&self, goal: &str) -> Result<Option<BoundProgram>> {
        let Some(url) = goal_url(goal) else {
            return Ok(None);
        };
        let host = webjit_core::url::site_key(url)?;
        let mut functions = self.load(&Scope::Host(host.clone()))?.functions;
        functions.sort_by(|a, b| {
            b.named
                .cmp(&a.named)
                .then_with(|| b.docstring.task.len().cmp(&a.docstring.task.len()))
                .then_with(|| a.id.cmp(&b.id))
        });
        for f in functions {
            if f.kind != Kind::Program
                || !f.contract.proven
                || f.replay_blocked.is_some()
                || f.disabled_on_hosts.contains(&host)
                || f.stats.failures > f.stats.successes.saturating_add(2)
            {
                continue;
            }
            let mut template = squash(&f.docstring.task);
            // Replace only one complete goal input per slot, as in registry's
            // task template. Escape all remaining text before compiling.
            let mut params = f
                .signature
                .params
                .iter()
                .filter(|p| p.slot.is_some())
                .collect::<Vec<_>>();
            params.sort_by_key(|p| {
                std::cmp::Reverse(
                    p.default
                        .as_ref()
                        .map(Value::to_string)
                        .unwrap_or_default()
                        .len(),
                )
            });
            for p in &params {
                if let Some(value) = &p.default {
                    let value = value
                        .as_str()
                        .map(str::to_owned)
                        .unwrap_or_else(|| value.to_string());
                    let re = regex::RegexBuilder::new(&regex::escape(&value))
                        .case_insensitive(true)
                        .build()?;
                    if let Some(m) = re.find(&template) {
                        template.replace_range(m.range(), &format!("{{{}}}", p.name));
                    }
                }
            }
            let mut pattern = regex::escape(&template);
            for p in &params {
                pattern = pattern.replace(
                    &regex::escape(&format!("{{{}}}", p.name)),
                    &format!("(?P<{}>.+?)", p.name),
                );
            }
            let re = regex::RegexBuilder::new(&format!("^{pattern}$"))
                .case_insensitive(true)
                .build()
                .context("invalid task template")?;
            let normalized = squash(goal);
            let Some(captures) = re.captures(&normalized) else {
                continue;
            };
            let mut args = BTreeMap::new();
            for p in &params {
                if let Some(m) = captures.name(&p.name) {
                    let value = if p.r#type == Type::Str {
                        Value::String(m.as_str().into())
                    } else {
                        serde_json::from_str(m.as_str())?
                    };
                    args.insert(p.name.clone(), value);
                }
            }
            let bound = f.bind_program(&args)?;
            if webjit_program::runtime_replay_eligible(&bound.proof) {
                return Ok(Some(bound));
            }
        }
        Ok(None)
    }
}
fn bind_contract_value(value: &mut serde_json::Value, replacements: &BTreeMap<String, String>) {
    use serde_json::Value;
    match value {
        Value::String(text) => {
            if let Some(replacement) = replacements.get(text) {
                *text = replacement.clone();
            } else if let Ok(mut url) = webjit_core::url::Url::parse(text) {
                if !matches!(url.scheme(), "http" | "https") {
                    return;
                }
                let encode = |s: &str| {
                    let mut url = webjit_core::url::Url::parse("https://slot.invalid/").unwrap();
                    url.path_segments_mut().unwrap().push(s);
                    url.path().trim_start_matches('/').to_owned()
                };
                let segments: BTreeMap<_, _> = replacements
                    .iter()
                    .map(|(a, b)| (encode(a), encode(b)))
                    .collect();
                let path = url
                    .path()
                    .split('/')
                    .map(|part| segments.get(part).map(String::as_str).unwrap_or(part))
                    .collect::<Vec<_>>()
                    .join("/");
                url.set_path(&path);
                if url
                    .query_pairs()
                    .any(|(_, value)| replacements.contains_key(value.as_ref()))
                {
                    let pairs: Vec<_> = url
                        .query_pairs()
                        .map(|(k, v)| {
                            (
                                k.into_owned(),
                                replacements
                                    .get(v.as_ref())
                                    .cloned()
                                    .unwrap_or_else(|| v.into_owned()),
                            )
                        })
                        .collect();
                    url.query_pairs_mut().clear().extend_pairs(pairs);
                }
                *text = url.into();
            }
        }
        Value::Array(values) => {
            for value in values {
                bind_contract_value(value, replacements);
            }
        }
        Value::Object(values) => {
            for value in values.values_mut() {
                bind_contract_value(value, replacements);
            }
        }
        _ => (),
    }
}
