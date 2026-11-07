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
        self.route_with_snapshot(scope, from_page_type, goal_terms, || {
            sources::Weights::open(&self.atlas).snapshot()
        })
    }
    fn route_with_snapshot(
        &self,
        scope: &str,
        from_page_type: &str,
        goal_terms: &str,
        load_weights: impl FnOnce() -> Result<sources::WeightSnapshot>,
    ) -> Result<Vec<Path>> {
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
        let weights = load_weights()?;
        let mut adjacency: BTreeMap<&str, Vec<&Transition>> = BTreeMap::new();
        for edge in &g.edges {
            adjacency.entry(&edge.from).or_default().push(edge);
        }
        for edges in adjacency.values_mut() {
            edges.sort_by(|a, b| a.to.cmp(&b.to).then(a.action.cmp(&b.action)));
        }
        // Tokenize and score each destination once, independent of the BFS paths
        // that reach it. Priors are immutable throughout this retrieval.
        let features: BTreeMap<_, _> = g
            .pages
            .iter()
            .map(|(id, dest)| {
                let calls: Vec<_> = dest
                    .calls
                    .iter()
                    .filter(|c| c.source != Some(sources::Source::Sitemap))
                    .collect();
                let fields: Vec<_> = dest
                    .page_type
                    .fields
                    .iter()
                    .cloned()
                    .chain(calls.iter().flat_map(|c| c.fields.clone()))
                    .collect::<BTreeSet<_>>()
                    .into_iter()
                    .collect();
                let label = tokens(
                    if dest.page_type.label == "search results" && wanted.contains("paragraph") {
                        "results"
                    } else if dest.page_type.label == "article" {
                        "article page read paragraph"
                    } else {
                        &dest.page_type.label
                    },
                );
                let ax_fields = tokens(&dest.page_type.fields.join(" "));
                let call_features: Vec<_> = calls
                    .iter()
                    .map(|c| {
                        (
                            tokens(&c.fields.join(" ")),
                            tokens(&format!("{} {}", c.function, c.template)),
                            c.source
                                .map(|s| weights.weight(s, host, &platform))
                                .unwrap_or(1.0),
                        )
                    })
                    .collect();
                let mut score = wanted.intersection(&label).count() as f64 * 4.0;
                for term in &wanted {
                    let mut best: f64 = if ax_fields.contains(term) { 1.0 } else { 0.0 };
                    for (fields, identity, weight) in &call_features {
                        if fields.contains(term)
                            || (!matches!(term.as_str(), "page" | "read" | "find" | "first")
                                && identity.contains(term))
                        {
                            best = best.max(*weight);
                        }
                    }
                    score += 4.0 * best;
                }
                (id, (fields, score))
            })
            .collect();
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
            for e in adjacency
                .get(id.as_str())
                .into_iter()
                .flatten()
                .filter(|e| !path.page_types.contains(&e.to))
            {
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
                let (fields, score) = &features[&e.to];
                next.destination_fields = fields.clone();
                next.data_calls = dest
                    .calls
                    .iter()
                    .filter(|c| c.source != Some(sources::Source::Sitemap))
                    .cloned()
                    .collect();
                let mut score = *score;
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

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn loaded_branching_traversal_reads_one_weight_snapshot() {
        let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../.local/graph-retrieval-tests")
            .join(std::process::id().to_string());
        std::fs::create_dir_all(root.join("test.example")).unwrap();
        let mut graph = Graph::default();
        let tree = crate::tree_from_html("https://test.example/", "<main></main>");
        for i in 0..12 {
            let mut page = page_type(&tree, None);
            page.id = format!("page{i}");
            page.label = "products".into();
            graph.pages.insert(
                page.id.clone(),
                Page {
                    page_type: page,
                    calls: vec![DataCall {
                        function: "hydration.products".into(),
                        method: "snapshot".into(),
                        template: "/".into(),
                        fields: vec!["price".into(), "name".into()],
                        source: Some(sources::Source::Hydration),
                    }],
                    count: 1,
                    last_seen: now(),
                },
            );
            if i > 0 {
                for j in 0..i {
                    graph.edges.push(Transition {
                        from: format!("page{j}"),
                        to: format!("page{i}"),
                        action: Action::from_report(&serde_json::json!({"kind":"navigate"}))
                            .unwrap(),
                        url_template: "/".into(),
                        count: 1,
                        last_seen: now(),
                        evidence: "effect".into(),
                    });
                }
            }
        }
        std::fs::write(
            root.join("test.example/graph.json"),
            serde_json::to_vec(&graph).unwrap(),
        )
        .unwrap();
        let store = Store::open(&root);
        let reads = std::cell::Cell::new(0);
        let paths = store
            .route_with_snapshot("test.example", "page0", "products price name", || {
                reads.set(reads.get() + 1);
                let snapshot = sources::Weights::open(&root).snapshot()?;
                // Any later disk-backed weight lookup would fail. All branches must
                // retain the same successfully loaded priors throughout this route.
                std::fs::write(root.join("source-weights.json"), "broken")?;
                Ok(snapshot)
            })
            .unwrap();
        assert_eq!(reads.get(), 1);
        assert_eq!(paths.len(), 8);
        assert!(paths.iter().all(|p| p.score.is_finite() && p.score > 0.0));
        std::fs::remove_dir_all(root).unwrap();
    }
}
