use crate::*;
use anyhow::Result;
use std::collections::{BTreeSet, VecDeque};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Path {
    pub page_types: Vec<String>,
    pub labels: Vec<String>,
    pub actions: Vec<Action>,
    pub destination_fields: Vec<String>,
    pub data_calls: Vec<DataCall>,
    pub score: f64,
    pub evidence: Vec<String>,
}
fn tokens(s: &str) -> BTreeSet<String> {
    s.to_lowercase()
        .split(|c: char| !c.is_alphanumeric())
        .filter(|s| {
            s.len() > 1
                && !matches!(
                    *s,
                    "the"
                        | "about"
                        | "and"
                        | "its"
                        | "https"
                        | "http"
                        | "www"
                        | "to"
                        | "of"
                        | "on"
                        | "with"
                        | "for"
                        | "from"
                )
        })
        .map(str::to_owned)
        .collect()
}
impl Store {
    /// At most four actions, 2,048 explored paths and eight distinct destinations.
    /// Scores are lexical priorities, not probabilities or evidence of current contents.
    pub fn route(&self, scope: &str, from_page_type: &str, goal_terms: &str) -> Result<Vec<Path>> {
        let mut g = self.load(scope)?;
        let host = scope;
        let identities: serde_json::Value =
            crate::store::read(&self.atlas.join(scope).join("platform.json"))?;
        let known: BTreeSet<_> = identities
            .as_object()
            .into_iter()
            .flat_map(|m| m.values())
            .filter(|v| v["conflicted"] != true)
            .filter_map(|v| v["id"].as_str())
            .collect();
        let platform = g
            .platform
            .clone()
            .or_else(|| (known.len() == 1).then(|| (*known.first().unwrap()).to_string()))
            .unwrap_or_else(|| scope.into());
        if platform != scope {
            let shared = self.load(&platform)?;
            for (id, p) in shared.pages {
                g.pages.entry(id).or_insert(p);
            }
            for edge in shared.edges {
                if !g
                    .edges
                    .iter()
                    .any(|e| e.from == edge.from && e.to == edge.to && e.action == edge.action)
                {
                    g.edges.push(edge);
                }
            }
        }
        let Some(start) = g.pages.get(from_page_type) else {
            return Ok(Vec::new());
        };
        let mut wanted = tokens(goal_terms);
        if wanted.contains("find") {
            wanted.insert("search".into());
        }
        if wanted.contains("read") {
            wanted.insert("paragraph".into());
        }
        let weights = sources::Weights::open(&self.atlas);
        let mut queue = VecDeque::from([Path {
            page_types: vec![from_page_type.into()],
            labels: vec![start.page_type.label.clone()],
            actions: Vec::new(),
            destination_fields: start.page_type.fields.clone(),
            data_calls: start.calls.clone(),
            score: 0.0,
            evidence: Vec::new(),
        }]);
        let mut out = Vec::new();
        let mut visited = 0;
        while let Some(path) = queue.pop_front() {
            visited += 1;
            if visited > 2048 {
                break;
            }
            let id = path.page_types.last().unwrap();
            if path.actions.len() >= 4 {
                continue;
            }
            let mut edges: Vec<_> = g
                .edges
                .iter()
                .filter(|e| &e.from == id && !path.page_types.contains(&e.to))
                .collect();
            edges.sort_by(|a, b| a.to.cmp(&b.to).then(a.action.cmp(&b.action)));
            for e in edges {
                let Some(dest) = g.pages.get(&e.to) else {
                    continue;
                };
                let mut next = path.clone();
                next.page_types.push(e.to.clone());
                next.labels.push(dest.page_type.label.clone());
                next.actions.extend(e.action.setup.clone());
                let mut action = e.action.clone();
                action.setup.clear();
                next.actions.push(action);
                next.evidence.push(e.evidence.clone());
                if next.actions.len() > 4 {
                    continue;
                }
                next.destination_fields = dest
                    .page_type
                    .fields
                    .iter()
                    .cloned()
                    .chain(dest.calls.iter().flat_map(|c| c.fields.clone()))
                    .collect::<BTreeSet<_>>()
                    .into_iter()
                    .collect();
                next.data_calls = dest.calls.clone();
                let label = tokens(
                    if dest.page_type.label == "search results" && wanted.contains("paragraph") {
                        "results"
                    } else if dest.page_type.label == "article" {
                        "article page read paragraph"
                    } else {
                        &dest.page_type.label
                    },
                );
                let mut score = wanted.intersection(&label).count() as f64 * 4.0;
                for term in &wanted {
                    // AX fields are observed through the typed tree. Provider fields
                    // use exactly the source store's host/platform priors and decay.
                    let base = dest
                        .page_type
                        .fields
                        .iter()
                        .any(|f| tokens(f).contains(term));
                    let mut best: f64 = if base { 1.0 } else { 0.0 };
                    for c in &dest.calls {
                        let fields = tokens(&c.fields.join(" "));
                        let identity = tokens(&format!("{} {}", c.function, c.template));
                        if fields.contains(term)
                            || (!matches!(term.as_str(), "page" | "read" | "find" | "first")
                                && identity.contains(term))
                        {
                            let w = if let Some(s) = c.source {
                                weights.weight(s, host, &platform)?
                            } else {
                                1.0
                            };
                            best = best.max(w);
                        }
                    }
                    score += 4.0 * best;
                }
                let through_search = next.labels.iter().any(|l| l == "search results");
                if through_search && wanted.contains("search") {
                    score += 3.0;
                }
                if score > 0.0 {
                    next.score = score / (1.0 + 0.15 * next.actions.len() as f64);
                    out.push(next.clone());
                }
                queue.push_back(next);
            }
        }
        out.sort_by(|a, b| {
            b.score
                .total_cmp(&a.score)
                .then(a.actions.len().cmp(&b.actions.len()))
                .then(a.page_types.cmp(&b.page_types))
                .then(a.actions.cmp(&b.actions))
        });
        let mut destinations = BTreeSet::new();
        out.retain(|p| destinations.insert(p.page_types.last().unwrap().clone()));
        out.truncate(8);
        Ok(out)
    }
    pub fn brief_section(&self, raw: &str, goal: &str, max_chars: usize) -> Result<String> {
        let u = url::Url::parse(raw)?;
        let host = u.host_str().unwrap_or("");
        let platform = self.platform(raw, &[])?;
        let local = self.load(host)?;
        let shared = if let Some(p) = &platform {
            self.load(p)?
        } else {
            Graph::default()
        };
        let template = url_template(raw, platform.as_deref());
        let start = local
            .pages
            .values()
            .chain(shared.pages.values())
            .filter(|p| p.page_type.url_template == template)
            .max_by_key(|p| (p.last_seen, p.count));
        let Some(start) = start else {
            return Ok(String::new());
        };
        self.brief_from(host, &start.page_type.id, goal, max_chars)
    }

    /// Render suggestions from the observed structural type, without URL ambiguity.
    pub fn brief_from(
        &self,
        scope: &str,
        from: &str,
        goal: &str,
        max_chars: usize,
    ) -> Result<String> {
        let routes = self.route(scope, from, goal)?;
        let mut out = String::new();
        // One full-strength token match survives the four-action length penalty.
        // A search-waypoint bonus alone is insufficient.
        for p in routes.into_iter().filter(|p| p.score >= 2.5).take(2) {
            let line = format!(
                "route: {} via {}; fields: {}",
                p.labels.join(" -> "),
                p.actions
                    .iter()
                    .map(Action::display)
                    .collect::<Vec<_>>()
                    .join("; "),
                p.destination_fields.join(", ")
            );
            if out.chars().count() + line.chars().count() + usize::from(!out.is_empty()) > max_chars
            {
                continue;
            }
            if !out.is_empty() {
                out.push('\n');
            }
            out.push_str(&line);
        }
        Ok(out)
    }
}
pub fn route(platform_or_host: &str, from_page_type: &str, goal_terms: &str) -> Result<Vec<Path>> {
    Store::open(webjit_core::atlas_dir()).route(platform_or_host, from_page_type, goal_terms)
}
pub fn brief_section(url: &str, goal: &str, max_chars: usize) -> Result<String> {
    Store::open(webjit_core::atlas_dir()).brief_section(url, goal, max_chars)
}
