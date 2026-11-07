use crate::WriteKind;
use anyhow::{ensure, Result};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};

pub const FORMAT_VERSION: u32 = 1;
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    Api,
    Published,
    Program,
}
impl Kind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Api => "api",
            Self::Published => "published",
            Self::Program => "program",
        }
    }
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
pub enum Scope {
    Host(String),
    Platform(String),
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Type {
    Any,
    Null,
    Bool,
    Int,
    Float,
    Str,
    List,
    Object,
}
impl Type {
    pub fn accepts(&self, value: &Value) -> bool {
        match self {
            Self::Any => true,
            Self::Null => value.is_null(),
            Self::Bool => value.is_boolean(),
            Self::Int => value.as_i64().is_some() || value.as_u64().is_some(),
            Self::Float => value.is_number(),
            Self::Str => value.is_string(),
            Self::List => value.is_array(),
            Self::Object => value.is_object(),
        }
    }
    pub fn python(&self) -> &'static str {
        match self {
            Self::Any => "object",
            Self::Object => "dict",
            Self::Null => "None",
            Self::Bool => "bool",
            Self::Int => "int",
            Self::Float => "float",
            Self::Str => "str",
            Self::List => "list",
        }
    }
}
/// A slot binds a whole Python literal, never a textual code substitution.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Slot {
    pub literal: Value,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Param {
    pub name: String,
    pub r#type: Type,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "explicit_default"
    )]
    pub default: Option<Value>,
    pub slot: Option<Slot>,
}
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct Signature {
    pub params: Vec<Param>,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum Returns {
    Rows(Value),
    Scalar(Type),
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Docstring {
    pub summary: String,
    pub task: String,
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Idempotency {
    ReadOnly,
    Guarded,
    Unknown,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Contract {
    pub pre_guards: BTreeMap<String, String>,
    pub post_effect: Vec<Value>,
    pub write_kinds: Vec<WriteKind>,
    pub idempotency: Idempotency,
    /// Absence/old proof is preserved during migration, never promoted to proof.
    pub proven: bool,
}
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct Stats {
    pub successes: u64,
    pub failures: u64,
    pub last_success: Option<u64>,
    pub created: u64,
    pub uses: u64,
    /// Used for LRU including failed calls; last_success cannot represent that.
    pub last_used: Option<u64>,
    #[serde(default)]
    pub tier: Option<String>,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Origin {
    Endpoint {
        endpoint_id: String,
    },
    Provider {
        provider: sources::Source,
        path: String,
        page_url: String,
    },
    Program {
        source: String,
        evidence: Value,
        effect_reports: Vec<Value>,
        registry: Option<Value>,
    },
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Function {
    pub id: String,
    pub name: String,
    /// Explicit agent name; otherwise this descriptor is a candidate.
    #[serde(default)]
    pub named: bool,
    /// Endpoint/provider rows contributed to a grounded answer.
    #[serde(default)]
    pub evidence_linked: bool,
    pub kind: Kind,
    pub scope: Scope,
    pub signature: Signature,
    pub returns: Returns,
    pub docstring: Docstring,
    pub sample: Option<Value>,
    pub contract: Contract,
    pub stats: Stats,
    pub origin: Origin,
    pub page_types: BTreeSet<String>,
    pub disabled_on_hosts: BTreeSet<String>,
    pub source_weight: f64,
    /// Why this program must not replay: a target that has no structural
    /// selector on a fresh document. Shown with the function; a fresh save clears it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub replay_blocked: Option<String>,
}
impl Function {
    pub fn validate(&self) -> Result<()> {
        ensure!(
            !self.id.is_empty()
                && self.id.len() <= 128
                && self
                    .id
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b == b'_'),
            "invalid function id; re-ingest the original function"
        );
        ensure!(
            identifier(&self.name),
            "invalid function name; use semantic snake_case"
        );
        ensure!(
            self.source_weight.is_finite() && (0.0..=4.0).contains(&self.source_weight),
            "invalid source weight; re-ingest the function"
        );
        ensure!(
            !self.docstring.summary.contains(['\n', '\r']),
            "multiline function summary; use one line"
        );
        let mut names = BTreeSet::new();
        for p in &self.signature.params {
            ensure!(
                identifier(&p.name) && names.insert(&p.name),
                "invalid or duplicate parameter; use unique snake_case names"
            );
            ensure!(
                p.default.as_ref().is_none_or(|v| p.r#type.accepts(v)),
                "parameter default has wrong type; re-ingest the function"
            );
        }
        ensure!(
            matches!(
                (&self.kind, &self.origin),
                (Kind::Api, Origin::Endpoint { .. })
                    | (Kind::Published, Origin::Provider { .. })
                    | (Kind::Program, Origin::Program { .. })
            ),
            "function kind and origin disagree; re-ingest the function"
        );
        Ok(())
    }
    /// Validate types/defaults and scope before handing authority to the runtime.
    pub fn bind(
        &self,
        host: &str,
        supplied: &BTreeMap<String, Value>,
    ) -> Result<BTreeMap<String, Value>> {
        ensure!(
            !self.disabled_on_hosts.contains(host),
            "function disabled on {host}; inspect the page and write a fresh program"
        );
        if let Scope::Host(owner) = &self.scope {
            ensure!(
                owner == host,
                "function belongs to {owner}; select a function for {host}"
            );
        }
        ensure!(
            self.contract.proven,
            "function lacks current contract evidence; run a fresh program"
        );
        if let Some(reason) = &self.replay_blocked {
            anyhow::bail!(
                "program is not replayable: {reason}; look at the page and save a fresh program"
            );
        }
        ensure!(
            supplied
                .keys()
                .all(|key| self.signature.params.iter().any(|p| p.name == *key)),
            "unknown function parameter; inspect the function signature"
        );
        self.signature
            .params
            .iter()
            .map(|p| {
                let value = supplied
                    .get(&p.name)
                    .or(p.default.as_ref())
                    .ok_or_else(|| {
                        anyhow::anyhow!("missing parameter {}; supply it by name", p.name)
                    })?;
                ensure!(
                    p.r#type.accepts(value),
                    "wrong type for {}; use {}",
                    p.name,
                    p.r#type.python()
                );
                Ok((p.name.clone(), value.clone()))
            })
            .collect()
    }
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Document {
    pub format_version: u32,
    pub functions: Vec<Function>,
}
impl Default for Document {
    fn default() -> Self {
        Self {
            format_version: FORMAT_VERSION,
            functions: vec![],
        }
    }
}

/// Implemented by the runtime. Each dispatch MUST enforce pre-guards, grounding,
/// current scope/authorization, post-effects, and no retry after a write dispatch.
/// Program slots bind whole AST literals and execute inside the caller's budget.
/// Provider calls re-extract the live payload; saved samples are never results.
pub trait Runtime {
    type Output;
    fn api(&mut self, function: &Function, args: &BTreeMap<String, Value>) -> Result<Self::Output>;
    fn provider(
        &mut self,
        function: &Function,
        args: &BTreeMap<String, Value>,
    ) -> Result<Self::Output>;
    fn program(
        &mut self,
        function: &Function,
        args: &BTreeMap<String, Value>,
    ) -> Result<Self::Output>;
}
/// The runtime supplies its current trusted platform; a model cannot assert one.
pub fn dispatch<O>(
    runtime: &mut impl Runtime<Output = O>,
    function: &Function,
    url: &str,
    platform: Option<&str>,
    args: &BTreeMap<String, Value>,
) -> Result<O> {
    function.validate()?;
    let host = webjit_core::url::site_key_for_url(&webjit_core::url::parse_http_url(url)?)?;
    if let Scope::Platform(owner) = &function.scope {
        // Unidentified hosts may inspect published functions, but must prove scope before dispatch.
        ensure!(
            platform == Some(owner),
            "function platform is unverified; observe the current page before calling it"
        );
    }
    let bound = function.bind(&host, args)?;
    match function.kind {
        Kind::Api => runtime.api(function, &bound),
        Kind::Published => runtime.provider(function, &bound),
        Kind::Program => runtime.program(function, &bound),
    }
}

pub fn identifier(s: &str) -> bool {
    !s.is_empty() && s.len() <= 96 && s.as_bytes()[0].is_ascii_lowercase()
        && s.bytes().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'_')
        && !"and as assert async await break class continue def del elif else except finally for from global if import in is lambda nonlocal not or pass raise return try while with yield self site functions".split_whitespace().any(|w| s == w)
}
pub(crate) fn snake(raw: &str) -> String {
    let mut out = String::new();
    let mut upper = false;
    for c in raw.chars() {
        if c.is_ascii_alphanumeric() {
            if c.is_ascii_uppercase() && !upper && !out.is_empty() && !out.ends_with('_') {
                out.push('_');
            }
            out.push(c.to_ascii_lowercase());
            upper = c.is_ascii_uppercase();
        } else {
            if !out.ends_with('_') {
                out.push('_');
            }
            upper = false;
        }
    }
    let mut out = out.trim_matches('_').chars().take(80).collect::<String>();
    if !identifier(&out) {
        out = format!("get_{out}");
    }
    out
}

fn explicit_default<'de, D: serde::Deserializer<'de>>(
    deserializer: D,
) -> std::result::Result<Option<Value>, D::Error> {
    Value::deserialize(deserializer).map(Some)
}
