use crate::*;
use anyhow::{ensure, Result};
use std::collections::{BTreeMap, BTreeSet, HashMap};

pub type Ranked = (Function, f64, String);
/// Immutable retrieval index over durable functions, not stored task results.
/// Build/tokenization and disk reads are outside the ranking timing boundary.
pub struct Catalog {
    pub(crate) functions: Vec<Function>,
    platforms: BTreeMap<String, String>,
    postings: HashMap<String, Vec<(usize, f64)>>,
    lengths: Vec<f64>,
    average: f64,
    pub(crate) aliases: BTreeMap<String, String>,
    priors: Vec<f64>,
    time: u64,
}
pub(crate) fn tokens(text: &str) -> Vec<String> {
    let mut out = vec![];
    for word in text.split_whitespace().filter(|word| !word.contains("://")) {
        for part in word.split(|c: char| !c.is_alphanumeric()) {
            let mut s = part.to_lowercase();
            if s.len() < 2
                || "the a an and or of to on in for from with please http https www get show"
                    .split_whitespace()
                    .any(|stop| s == stop)
            {
                continue;
            }
            if s.len() > 4 && s.ends_with("ies") {
                s.truncate(s.len() - 3);
                s.push('y');
            } else if s.len() > 5 && s.ends_with("ing") {
                s.truncate(s.len() - 3);
            } else if (s.len() > 5 && s.ends_with("ed"))
                || (s.len() > 4 && (s.ends_with("ches") || s.ends_with("shes")))
            {
                s.truncate(s.len() - 2);
            } else if s.len() > 3 && s.ends_with('s') && !s.ends_with("ss") {
                s.pop();
            }
            out.push(s);
        }
    }
    out
}
fn schema_fields(schema: &serde_json::Value, out: &mut String) {
    if let Some(p) = schema["properties"].as_object() {
        for (k, v) in p {
            out.push(' ');
            out.push_str(k);
            schema_fields(v, out);
        }
    }
    if let Some(items) = schema.get("items") {
        schema_fields(items, out);
    }
}
impl Catalog {
    pub fn new(mut functions: Vec<Function>, platforms: BTreeMap<String, String>) -> Result<Self> {
        functions.sort_by(|a, b| b.named.cmp(&a.named).then_with(|| a.id.cmp(&b.id)));
        let mut ids = BTreeSet::new();
        for f in &functions {
            f.validate()?;
            crate::store::scope_key(&f.scope)?;
            ensure!(
                ids.insert(&f.id),
                "duplicate function identity; merge catalogs by scope and id"
            );
        }
        let mut postings: HashMap<String, Vec<(usize, f64)>> = HashMap::new();
        let mut lengths = vec![];
        let mut aliases = BTreeMap::new();
        let mut used = BTreeSet::new();
        for (i, f) in functions.iter().enumerate() {
            let mut fields = f
                .signature
                .params
                .iter()
                .map(|p| p.name.as_str())
                .collect::<Vec<_>>()
                .join(" ");
            if let Returns::Rows(schema) = &f.returns {
                schema_fields(schema, &mut fields);
            }
            let mut terms: BTreeMap<String, f64> = BTreeMap::new();
            for (text, weight) in [
                (&f.name, 3.0),
                (&f.docstring.summary, 1.0),
                (&f.docstring.task, 1.0),
                (&fields, 2.0),
            ] {
                for token in tokens(text) {
                    *terms.entry(token).or_default() += weight;
                }
            }
            lengths.push(terms.values().sum::<f64>().max(1.0));
            for (term, tf) in terms {
                postings.entry(term).or_default().push((i, tf));
            }
            let mut alias = f.name.clone();
            if !used.insert(alias.clone()) {
                let stem = f.name.chars().take(65).collect::<String>();
                alias = format!("{stem}_{}", &crate::id(&f.id)[..12]);
                while !used.insert(alias.clone()) {
                    alias.push('_');
                }
            }
            aliases.insert(f.id.clone(), alias);
        }
        let average = lengths.iter().sum::<f64>() / (functions.len().max(1) as f64);
        let mut catalog = Self {
            functions,
            platforms,
            postings,
            lengths,
            average,
            aliases,
            priors: vec![],
            time: now(),
        };
        catalog.rebuild_priors();
        Ok(catalog)
    }
    pub fn at_time(mut self, time: u64) -> Self {
        self.time = time;
        self.rebuild_priors();
        self
    }
    fn rebuild_priors(&mut self) {
        self.priors = self
            .functions
            .iter()
            .map(|f| {
                let success = (f.stats.successes as f64).ln_1p().min(8.0) * 2.0;
                let failure = (f.stats.failures as f64).ln_1p().min(8.0) * 4.0;
                let recent = f.stats.last_success.map_or(0.0, |t| {
                    4.0 / (1.0 + self.time.saturating_sub(t) as f64 / (30.0 * 86400.0))
                });
                success - failure
                    + recent
                    + 2.0 * f.source_weight
                    + if f.named { 200.0 } else { 0.0 }
            })
            .collect();
    }
    pub(crate) fn apply_source_weights(
        &mut self,
        weights: &sources::WeightSnapshot,
        url: &str,
    ) -> Result<()> {
        let host = webjit_core::url::site_key(url)?;
        let platform = self
            .platforms
            .get(&host)
            .map(String::as_str)
            .unwrap_or_default();
        for f in &mut self.functions {
            if let Origin::Provider { provider, .. } = &f.origin {
                f.source_weight *= weights.weight(*provider, &host, platform) / provider.prior();
            }
        }
        self.rebuild_priors();
        Ok(())
    }
    pub fn rank(&self, url: &str, task: &str, page_type: Option<&str>, k: usize) -> Vec<Ranked> {
        if k == 0 {
            return vec![];
        }
        let Ok(parsed) = webjit_core::url::parse_http_url(url) else {
            return vec![];
        };
        let Ok(host) = webjit_core::url::site_key_for_url(&parsed) else {
            return vec![];
        };
        let platform = self.platforms.get(&host);
        let known = self
            .functions
            .iter()
            .any(|f| matches!(&f.scope,Scope::Host(owner) if owner==&host))
            || platform.is_some();
        let wanted = tokens(task).into_iter().collect::<BTreeSet<_>>();
        let mut lexical = vec![0.0; self.functions.len()];
        let n = self.functions.len() as f64;
        for term in &wanted {
            if let Some(postings) = self.postings.get(term) {
                let df = postings.len() as f64;
                let idf = (1.0 + (n - df + 0.5) / (df + 0.5)).ln();
                for &(i, tf) in postings {
                    lexical[i] += idf * tf * 2.2
                        / (tf + 1.2 * (0.25 + 0.75 * self.lengths[i] / self.average));
                }
            }
        }
        let mut scored = vec![];
        for (i, f) in self.functions.iter().enumerate() {
            let tier = match &f.scope {
                Scope::Host(owner) if *owner == host => 2,
                Scope::Platform(owner) if platform == Some(owner) => 1,
                Scope::Platform(_) if !known && f.kind == Kind::Published => 0,
                _ => continue,
            };
            let page = if page_type.is_some_and(|p| f.page_types.contains(p)) {
                5.0
            } else {
                0.0
            };
            let disabled = if f.disabled_on_hosts.contains(&host) {
                2000.0
            } else {
                0.0
            };
            let score = tier as f64 * 500.0
                + 100.0 * lexical[i] / (10.0 + lexical[i])
                + self.priors[i]
                + page
                - disabled;
            scored.push((i, score, tier, page, disabled));
        }
        let cmp = |a: &(usize, f64, i32, f64, f64), b: &(usize, f64, i32, f64, f64)| {
            b.1.total_cmp(&a.1)
                .then(self.functions[a.0].id.cmp(&self.functions[b.0].id))
        };
        if scored.len() > k {
            scored.select_nth_unstable_by(k, cmp);
            scored.truncate(k);
        }
        scored.sort_by(cmp);
        scored.into_iter().map(|(i,score,tier,page,disabled)| {
            let f=&self.functions[i];
            let why=format!("scope={}; bm25={:.3}; successes={}; failures={}; recency={}; page={page}; source={:.3}; disabled={}",match tier {2=>"host",1=>"platform",_=>"published"},lexical[i],f.stats.successes,f.stats.failures,f.stats.last_success.map(|t|self.time.saturating_sub(t).to_string()).unwrap_or_else(||"never".into()),f.source_weight,disabled>0.0);
            (f.clone(),score,why)
        }).collect()
    }
    pub fn resolve(&self, name: &str) -> Option<&Function> {
        self.functions.iter().find(|f| f.id == name).or_else(|| {
            self.functions
                .iter()
                .find(|f| self.aliases.get(&f.id).is_some_and(|alias| alias == name))
        })
    }
    pub fn alias(&self, id: &str) -> &str {
        &self.aliases[id]
    }
    pub fn platform(&self, url: &str) -> Option<&str> {
        self.platforms
            .get(&webjit_core::url::site_key(url).ok()?)
            .map(String::as_str)
    }
    /// Query augments the current task; it cannot widen host/platform scope.
    pub fn more(&self, url: &str, task: &str, query: &str, k: usize) -> Vec<Ranked> {
        self.rank(url, &format!("{task} {query}"), None, k)
    }
}
