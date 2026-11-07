use crate::{privacy, types::snake, *};
use anyhow::{ensure, Context, Result};
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};

fn typ(raw: &str) -> Type {
    match raw {
        "str" | "string" => Type::Str,
        "int" | "integer" => Type::Int,
        "float" | "number" => Type::Float,
        "bool" | "boolean" => Type::Bool,
        "list" | "array" => Type::List,
        "dict" | "object" => Type::Object,
        "null" | "None" => Type::Null,
        _ => Type::Any,
    }
}
fn fields(schema: &Value) -> Vec<String> {
    let mut keys: Vec<_> = schema["properties"]
        .as_object()
        .into_iter()
        .flatten()
        .map(|(k, _)| k.clone())
        .collect();
    keys.sort();
    keys
}
fn scope(endpoint: &Value) -> Result<Scope> {
    if let Some(origin) = endpoint["origin"].as_str().filter(|s| !s.is_empty()) {
        return Ok(Scope::Host(webjit_core::url::site_key_for_url(
            &webjit_core::url::parse_http_url(origin)?,
        )?));
    }
    Ok(Scope::Platform(
        endpoint["platform"]
            .as_str()
            .context("endpoint needs an origin or platform; supply its atlas scope")?
            .into(),
    ))
}
fn base(
    kind: Kind,
    scope: Scope,
    name: String,
    returns: Returns,
    origin: Origin,
    summary: String,
    task: String,
) -> Function {
    let id = id(&(&scope, &origin));
    Function {
        id,
        name,
        named: false,
        evidence_linked: false,
        kind,
        scope,
        signature: Signature::default(),
        returns,
        docstring: Docstring { summary, task },
        sample: None,
        contract: Contract {
            pre_guards: BTreeMap::new(),
            post_effect: vec![],
            write_kinds: vec![],
            idempotency: Idempotency::ReadOnly,
            proven: true,
        },
        stats: Stats {
            created: now(),
            ..Stats::default()
        },
        origin,
        page_types: BTreeSet::new(),
        disabled_on_hosts: BTreeSet::new(),
        source_weight: 1.0,
        replay_blocked: None,
    }
}
/// Recorded endpoint JSON. Program fetches retain their task/resource compiler name.
pub fn from_endpoint(endpoint: &Value) -> Result<Function> {
    ensure!(
        endpoint.is_object(),
        "endpoint must be an object; recompile the recording"
    );
    let endpoint_id = endpoint["id"]
        .as_str()
        .filter(|s| !s.is_empty())
        .context("endpoint lacks id; recompile the recording")?;
    let schema = endpoint
        .get("response_schema")
        .filter(|v| v.is_object())
        .context("endpoint lacks response_schema; recompile the recording")?;
    let (path, row_schema) = webjit_jit::generate::endpoint_row_shape(endpoint);
    let op = endpoint["graphql"]["operationName"]
        .as_str()
        .or(endpoint["operation"].as_str())
        .filter(|op| !op.trim().is_empty());
    let keys = fields(&row_schema);
    let op = endpoint["program_fetch"]
        .as_bool()
        .filter(|b| *b)
        .and_then(|_| endpoint["function"].as_str())
        .or(op);
    let name = snake(&op.map(str::to_owned).unwrap_or_else(|| {
        format!(
            "get_{}",
            if keys.is_empty() {
                "value".into()
            } else {
                keys.iter().take(4).cloned().collect::<Vec<_>>().join("_")
            }
        )
    }));
    let task = endpoint["task"].as_str().unwrap_or_default().to_owned();
    let returns = if row_schema["type"] == "object" || !path.is_empty() || schema["type"] == "array"
    {
        Returns::Rows(row_schema.clone())
    } else {
        Returns::Scalar(typ(row_schema["type"].as_str().unwrap_or("any")))
    };
    let mut f = base(
        Kind::Api,
        scope(endpoint)?,
        name,
        returns,
        Origin::Endpoint {
            endpoint_id: endpoint_id.into(),
        },
        format!(
            "Read {}",
            if keys.is_empty() {
                "recorded data".into()
            } else {
                keys.join(", ")
            }
        ),
        task,
    );
    let params = endpoint["params"]
        .as_array()
        .context("endpoint params must be an array; recompile the recording")?;
    for p in params {
        let raw = p["python_name"]
            .as_str()
            .or(p["name"].as_str())
            .context("endpoint parameter lacks name; recompile the recording")?;
        let mut default = p.get("default").cloned();
        if let Some(v) = &mut default {
            privacy::scrub_named(raw, v);
        }
        f.signature.params.push(Param {
            name: snake(raw),
            r#type: typ(p["type"].as_str().unwrap_or("any")),
            default,
            slot: None,
        });
    }
    if let Some(sample) = endpoint["response_samples"]
        .as_array()
        .and_then(|a| a.first())
    {
        let row = path.iter().try_fold(sample, |v, k| v.get(k));
        f.sample = row
            .and_then(|v| {
                if let Value::Array(a) = v {
                    a.first()
                } else {
                    Some(v)
                }
            })
            .cloned();
    }
    if let Some(sample) = &mut f.sample {
        privacy::scrub(sample);
    }
    let method = endpoint["method"]
        .as_str()
        .context("endpoint lacks method; recompile the recording")?;
    let read = if endpoint["graphql"].is_null() {
        matches!(method.to_ascii_uppercase().as_str(), "GET" | "HEAD")
    } else {
        webjit_program::sdk_fetch::query_safe(&endpoint["graphql"])
    };
    if !read {
        f.contract.write_kinds.push(WriteKind::Fetch);
        f.contract.idempotency = Idempotency::Unknown;
        f.contract.proven = false;
    }
    f.contract.pre_guards.insert(
        "endpoint".into(),
        "live SDK authorization and response schema".into(),
    );
    f.validate()?;
    Ok(f)
}
/// Compile one passive provider record to zero or more live-read function descriptors.
/// Sitemaps remain discovery input and cannot become answer functions.
pub fn from_provider(record: &sources::Record) -> Result<Vec<Function>> {
    ensure!(
        record.source != sources::Source::Sitemap,
        "sitemaps describe routes; use hydration or JSON-LD for published functions"
    );
    let host =
        webjit_core::url::site_key_for_url(&webjit_core::url::parse_http_url(&record.page_url)?)?;
    let briefs = sources::compile(std::slice::from_ref(record), webjit_jit::schema::build);
    let mut out = vec![];
    for brief in briefs {
        let keys = fields(&brief.row_schema);
        let mut f = base(
            Kind::Published,
            Scope::Host(host.clone()),
            snake(&format!(
                "read_{}_{}",
                brief.name,
                keys.iter().take(3).cloned().collect::<Vec<_>>().join("_")
            )),
            Returns::Rows(brief.row_schema),
            Origin::Provider {
                provider: record.source,
                path: brief.record_paths.first().cloned().unwrap_or_default(),
                page_url: record.page_url.clone(),
            },
            format!("Read {} from {}", keys.join(", "), record.source.name()),
            String::new(),
        );
        f.sample = brief.rows.first().cloned();
        if let Some(v) = &mut f.sample {
            privacy::scrub(v);
        }
        if let Origin::Provider { page_url, .. } = &mut f.origin {
            let mut v = json!(page_url);
            privacy::scrub(&mut v);
            *page_url = v.as_str().unwrap().into();
        }
        f.stats.created = record.provenance.extracted_at;
        f.source_weight = brief.answer_weight;
        f.contract.pre_guards.insert(
            "provider".into(),
            "re-extract current page and validate row schema".into(),
        );
        f.validate()?;
        out.push(f);
    }
    Ok(out)
}
/// Evidence belongs to the runtime. `result` is a real successful result, never an invented example.
#[derive(Clone, Debug)]
pub struct ProgramEvidence {
    pub url: String,
    pub platform: Option<String>,
    pub proof: BTreeMap<String, String>,
    pub result: Option<Value>,
    pub page_types: BTreeSet<String>,
}
/// Programs remain host-local unless the caller explicitly promotes their scope after proof.
/// Slots supplied by the runtime denote whole literals or whole `{name}` string placeholders.
pub fn from_program(
    task: &str,
    source: &str,
    slots: Vec<Param>,
    write_kinds: &[WriteKind],
    evidence: &ProgramEvidence,
    effect_reports: &[Value],
) -> Result<Function> {
    ensure!(
        !task.trim().is_empty(),
        "program task is empty; supply its originating request"
    );
    let parsed = ruff_python_parser::parse_module(source)
        .context("invalid Python function body; repair the program")?;
    let host =
        webjit_core::url::site_key_for_url(&webjit_core::url::parse_http_url(&evidence.url)?)?;
    let mut proof = evidence.proof.clone();
    let effects = effect_reports
        .iter()
        .filter(|r| r["kind"] == "write_contract")
        .map(|r| r["report"].clone())
        .collect::<Vec<_>>();
    let fields = proof
        .iter()
        .filter(|(_, kind)| kind.as_str() == "read")
        .map(|(field, _)| field.as_str())
        .collect::<Vec<_>>();
    let name_task = task
        .split_whitespace()
        .filter(|word| {
            !word.contains("://")
                && !slots.iter().any(|p| {
                    p.slot
                        .as_ref()
                        .is_some_and(|s| s.literal.as_str() == Some(*word))
                })
        })
        .collect::<Vec<_>>()
        .join(" ");
    let raw_name = snake(&format!("{}_{}", name_task, fields.join("_")));
    let mut seen = BTreeSet::new();
    let name = raw_name
        .split('_')
        .filter(|word| seen.insert(*word))
        .collect::<Vec<_>>()
        .join("_");
    let mut summary = task.split_whitespace().collect::<Vec<_>>().join(" ");
    summary = summary.chars().take(180).collect();
    // Strip runtime metadata from field scoring, while preserving it in the origin.
    let proven = webjit_program::runtime_replay_eligible(&proof)
        && proof
            .iter()
            .all(|(k, v)| !k.is_empty() && matches!(v.as_str(), "guard" | "read"));
    proof.retain(|key, _| !key.starts_with("__webjit_"));
    let mut f = base(
        Kind::Program,
        Scope::Host(host),
        name,
        Returns::Scalar(Type::Any),
        Origin::Program {
            source: source.into(),
            evidence: json!({"proof":evidence.proof,"platform":evidence.platform}),
            effect_reports: effect_reports.to_vec(),
            registry: None,
        },
        summary,
        task.into(),
    );
    f.signature.params = slots;
    f.contract.pre_guards = proof;
    let mut writes: BTreeSet<_> = webjit_program::write_kinds(source, effect_reports)
        .into_iter()
        .chain(write_kinds.iter().copied())
        .collect();
    // Current runtime proof establishes effect classification, never caller-provided empty metadata.
    if !proven {
        writes.insert(WriteKind::Unknown);
    }
    f.contract.write_kinds = writes.into_iter().collect();
    f.contract.idempotency = if f.contract.write_kinds.is_empty() {
        Idempotency::ReadOnly
    } else if effects.is_empty() {
        Idempotency::Unknown
    } else {
        Idempotency::Guarded
    };
    f.contract.post_effect = effects;
    f.contract.proven = proven
        && !f.contract.write_kinds.contains(&WriteKind::Unknown)
        && (f.contract.write_kinds.is_empty()
            || (!f.contract.post_effect.is_empty()
                && f.contract.post_effect.iter().all(|effect| {
                    (effect["identity"].is_string()
                        || effect["identity"].is_object()
                        || effect["identity"].is_array())
                        && !effect["effect"].is_null()
                })));
    f.page_types = evidence.page_types.clone();
    if let Some(result) = evidence
        .result
        .as_ref()
        .filter(|v| !v.as_array().is_some_and(Vec::is_empty))
    {
        let row = result.as_array().and_then(|a| a.first()).unwrap_or(result);
        f.returns = if row.is_object() {
            Returns::Rows(webjit_jit::schema::build(std::slice::from_ref(row)))
        } else {
            Returns::Scalar(typ(webjit_jit::schema::infer(row)["type"]
                .as_str()
                .unwrap_or("any")))
        };
        f.sample = Some(row.clone());
        if let Some(v) = &mut f.sample {
            privacy::scrub(v);
        }
    }
    // Parse success above is deliberate even though execution/AST slot binding is runtime-owned.
    drop(parsed);
    f.stats.successes = 1;
    f.stats.last_success = Some(f.stats.created);
    f.validate()?;
    Ok(f)
}
