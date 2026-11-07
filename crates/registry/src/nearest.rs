use super::*;
use std::collections::BTreeSet;

/// Host plus optional trusted atlas platform and current URL path.
#[derive(Clone, Debug)]
pub struct Site {
    pub host: String,
    pub platform: Option<String>,
    pub path: String,
}

impl Site {
    pub fn from_goal(goal: &str) -> Self {
        let raw = goal_url(goal).unwrap_or(goal);
        Self::from(raw)
    }
}

impl From<&str> for Site {
    fn from(raw: &str) -> Self {
        let absolute = if raw.contains("://") {
            raw.to_owned()
        } else {
            format!("https://{raw}")
        };
        let parsed = parse_site_url(&absolute);
        let platform = parsed
            .as_ref()
            .and_then(|u| {
                webjit_program::sdk::Sdk::from_user_dir(u.as_str())
                    .ok()
                    .flatten()
            })
            .and_then(|sdk| {
                sdk.endpoints
                    .iter()
                    .find_map(|e| e["platform"].as_str().map(str::to_owned))
            });
        Self {
            host: parsed
                .as_ref()
                .and_then(|u| webjit_core::url::site_key_for_url(u).ok())
                .unwrap_or_default(),
            platform,
            path: parsed.map(|u| u.path().to_owned()).unwrap_or_default(),
        }
    }
}

// Identity may come from a task containing userinfo. Never pass those credentials
// to the SDK loader; transport callers use core's strict parse_http_url instead.
fn parse_site_url(raw: &str) -> Option<webjit_core::url::Url> {
    let mut url = webjit_core::url::Url::parse(raw).ok()?;
    webjit_core::url::site_key_for_url(&url).ok()?;
    url.set_username("").ok()?;
    url.set_password(None).ok()?;
    Some(url)
}

#[derive(Clone, Debug, Serialize)]
pub struct Nearest {
    pub id: String,
    pub capability: Capability,
}

fn tokens(text: &str) -> BTreeSet<String> {
    text.to_lowercase()
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty() && !matches!(*w, "https" | "http" | "www" | "p1" | "p2"))
        .map(str::to_owned)
        .collect()
}

pub fn id(path: &std::path::Path) -> String {
    path.file_stem()
        .unwrap_or_default()
        .to_string_lossy()
        .rsplit('-')
        .next()
        .unwrap_or_default()
        .to_string()
}

// Contracts retain structured identities so explicitly bound slots can be checked
// against the new request. Only complete literals and URL path/query components
// are substituted; origins, partial matches and unrelated fields stay unchanged.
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

pub(crate) fn bind_capability(
    cap: &Capability,
    values: &BTreeMap<String, String>,
) -> Result<Capability> {
    let mut capability = cap.clone();
    let replacements = cap
        .params
        .iter()
        .filter_map(|(key, old)| {
            values
                .get(key)
                .filter(|new| *new != old)
                .map(|new| (old.clone(), new.clone()))
        })
        .collect::<BTreeMap<_, _>>();
    if !replacements.is_empty() {
        if let Some(proof) = &mut capability.proof_summary {
            let keys: Vec<_> = proof
                .keys()
                .filter(|key| key.starts_with("__webjit_write_contracts:"))
                .cloned()
                .collect();
            for key in keys {
                let mut contracts: serde_json::Value =
                    serde_json::from_str(key.strip_prefix("__webjit_write_contracts:").unwrap())?;
                bind_contract_value(&mut contracts, &replacements);
                let kind = proof.remove(&key).unwrap();
                proof.insert(format!("__webjit_write_contracts:{contracts}"), kind);
            }
        }
    }
    Ok(capability)
}

impl Registry {
    /// Site-local suggestions, with same-platform hosts as a fallback. Never executes code.
    /// Identity, shared task tokens, path prefix, success rate, recency, then id break ties.
    pub fn nearest(&self, site: impl Into<Site>, task: &str, k: usize) -> Vec<Nearest> {
        let mut site = site.into();
        let task_site = Site::from_goal(task);
        if task_site.host == site.host && task_site.path != "/" {
            site.path = task_site.path;
        }
        let wanted = tokens(task);
        if k == 0 || site.host.is_empty() {
            return Vec::new();
        }
        let snapshot = match self.snapshot(None) {
            Ok(snapshot) => snapshot,
            Err(e) => {
                eprintln!("registry: {e:#}");
                return Vec::new();
            }
        };
        for d in &snapshot.status.diagnostics {
            eprintln!("registry {}: {}", d.path.display(), d.message);
        }
        let parents: BTreeMap<_, _> = snapshot
            .entries
            .iter()
            .map(|e| (id(&e.path), &e.cap))
            .collect();
        // Resolve each missing platform at most once per host in this request.
        let mut platforms = BTreeMap::new();
        let mut ranked = snapshot
            .entries
            .iter()
            .filter_map(|entry| {
                let path = &entry.path;
                let cap = &entry.cap;
                if !cap.replay_eligible() || cap.fail > cap.ok.saturating_add(2) {
                    return None;
                }
                let same_host = cap.site == site.host;
                // The first visit may publish its atlas only after storing this program.
                let platform = cap.platform.clone().or_else(|| {
                    site.platform.as_ref()?;
                    platforms
                        .entry(cap.site.clone())
                        .or_insert_with(|| Site::from_goal(&cap.goal_template).platform)
                        .clone()
                });
                let same_platform = site.platform.is_some() && site.platform == platform;
                if !same_host && !same_platform {
                    return None;
                }
                let parent = cap
                    .base
                    .as_ref()
                    .and_then(|base| parents.get(base))
                    .filter(|p| p.replay_eligible() && p.site == cap.site);
                let mut terms = tokens(&cap.goal_template);
                if let Some(parent) = parent {
                    terms.extend(tokens(&parent.goal_template));
                }
                let shared = terms.intersection(&wanted).count();
                let cap_path = cap
                    .goal_template
                    .split_whitespace()
                    .find_map(parse_site_url)
                    .map(|u| u.path().to_owned())
                    .unwrap_or_default();
                let prefix = site
                    .path
                    .split('/')
                    .filter(|s| !s.is_empty())
                    .zip(cap_path.split('/').filter(|s| !s.is_empty()))
                    .take_while(|(a, b)| a == b)
                    .count();
                let ok = u64::from(cap.ok) + parent.map_or(0, |p| u64::from(p.ok));
                let fail = u64::from(cap.fail) + parent.map_or(0, |p| u64::from(p.fail));
                let rate = (ok * 1000) / (ok + fail).max(1);
                let recent = cap
                    .created
                    .strip_prefix("unix:")
                    .and_then(|v| v.parse::<u64>().ok())
                    .unwrap_or(0);
                let score = (same_host, same_platform, shared, prefix, rate, recent);
                Some((score, (path, cap, platform)))
            })
            .collect::<Vec<_>>();
        ranked.sort_by(|a, b| b.0.cmp(&a.0).then(id(a.1 .0).cmp(&id(b.1 .0))));
        ranked
            .into_iter()
            .take(k)
            .map(|(_, (path, cap, platform))| {
                let mut capability = cap.clone();
                capability.platform = platform;
                Nearest {
                    id: id(path),
                    capability,
                }
            })
            .collect()
    }

    /// Bind only complete Python string literals; argument values never become code.
    /// Omitted slots retain their stored examples; unknown slots and ambiguous ids fail closed.
    pub fn bind(&self, wanted: &str, args: &BTreeMap<String, String>) -> Result<Bound> {
        let snapshot = self.snapshot(None)?;
        let matches = snapshot
            .by_id
            .get(wanted)
            .context("unknown capability id; run registry nearest or list")?;
        anyhow::ensure!(
            matches.len() == 1,
            "ambiguous capability id; remove the colliding entry"
        );
        let entry = &snapshot.entries[matches[0]];
        let cap = &entry.cap;
        anyhow::ensure!(
            cap.replay_eligible(),
            "capability lacks current grounding proof; run a fresh program"
        );
        anyhow::ensure!(
            args.keys().all(|key| cap.params.contains_key(key)),
            "unknown slot; use the slots shown by registry nearest"
        );
        let mut values = cap.params.clone();
        values.extend(args.clone());
        let program = rewrite_python_strings(&cap.program, |value| {
            value
                .strip_prefix('{')
                .and_then(|v| v.strip_suffix('}'))
                .and_then(|key| values.get(key))
                .cloned()
                .unwrap_or_else(|| value.to_string())
        });
        let capability = bind_capability(cap, &values)?;
        Ok(Bound {
            capability,
            args: values,
            program,
            path: entry.path.clone(),
        })
    }

    pub fn brief_section(&self, site: impl Into<Site>, task: &str) -> Option<String> {
        let nearest = self.nearest(site, task, 2);
        if nearest.is_empty() {
            return None;
        }
        let mut lines = vec!["reuse:".to_string()];
        for item in nearest {
            let c = item.capability;
            let slots = c
                .params
                .iter()
                .map(|(k, v)| format!("{k}={}", clip(&serde_json::to_string(v).unwrap(), 18)))
                .collect::<Vec<_>>()
                .join(",");
            let summary = c
                .program
                .lines()
                .filter_map(|l| {
                    l.trim()
                        .split_once('(')
                        .map(|(name, _)| name.trim().rsplit('=').next().unwrap_or(name).trim())
                })
                .filter(|s| !s.is_empty())
                .take(3)
                .collect::<Vec<_>>()
                .join("→");
            lines.push(format!(
                "{} {} [{}] {} ok={}{}",
                item.id,
                clip(&c.goal_template, 44),
                clip(&slots, 32),
                clip(&summary, 24),
                c.ok,
                if !c.search_sites().is_empty() {
                    format!(
                        " [writes: {}; search: {}]",
                        if c.writes.is_empty() {
                            "none".into()
                        } else {
                            c.write_label()
                        },
                        c.search_sites().join(", ")
                    )
                } else if c.writes.is_empty() {
                    String::new()
                } else {
                    format!(" [writes: {}]", c.write_label())
                }
            ));
        }
        Some(lines.join("\n"))
    }
}

fn clip(text: &str, max: usize) -> String {
    let flat = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if flat.chars().count() <= max {
        flat
    } else {
        flat.chars()
            .take(max.saturating_sub(1))
            .chain(std::iter::once('…'))
            .collect()
    }
}

/// Brief owner: append this after the page's SDK/data sections, when a task is available.
pub fn brief_section(site: impl Into<Site>, task: &str) -> Option<String> {
    Registry::open(Registry::default_root()).brief_section(site, task)
}

impl webjit_program::ReuseRegistry for Registry {
    fn resolve(
        &self,
        wanted: &str,
        args: &BTreeMap<String, String>,
    ) -> std::result::Result<webjit_program::ReuseProgram, String> {
        let bound = self.bind(wanted, args).map_err(|e| e.to_string())?;
        Ok(webjit_program::ReuseProgram {
            proof: bound.capability.proof_summary.unwrap_or_default(),
            source: bound.program,
            site: bound.capability.site,
        })
    }
    fn record(&self, wanted: &str, success: bool) {
        match self.bind(wanted, &BTreeMap::new()) {
            Ok(bound) => self.record(&bound.path, success),
            Err(e) => eprintln!("registry cannot record capability {wanted}: {e:#}"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn registry(name: &str) -> Registry {
        let root =
            std::env::temp_dir().join(format!("webjit-nearest-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        Registry::open(root)
    }

    fn store(reg: &Registry, goal: &str, platform: Option<&str>) -> PathBuf {
        let path = reg
            .store(
                goal,
                "fill('textbox Search', 'Dune')\ndone(read('main'))",
                &BTreeMap::from([("answer".into(), "read".into())]),
            )
            .unwrap();
        let mut cap: Capability =
            serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
        cap.platform = platform.map(str::to_owned);
        std::fs::write(&path, serde_json::to_string(&cap).unwrap()).unwrap();
        path
    }

    #[test]
    fn ranks_site_tokens_platform_path_rate_and_recency_deterministically() {
        let reg = registry("ranking");
        let same = store(
            &reg,
            "https://books.test/catalog Read Dune price",
            Some("shopify"),
        );
        store(
            &reg,
            "https://books.test/catalog Read Dune author",
            Some("shopify"),
        );
        store(
            &reg,
            "https://other.test/catalog Read Dune price stock currency",
            Some("shopify"),
        );
        store(
            &reg,
            "https://unrelated.test/ Read Dune price stock currency",
            None,
        );
        let site = Site {
            host: "books.test".into(),
            path: "/catalog/new".into(),
            platform: Some("shopify".into()),
        };
        let result = reg.nearest(site.clone(), "Read Dune price stock currency", 10);
        assert_eq!(result.len(), 3);
        assert_eq!(result[0].id, id(&same));
        assert_eq!(result[2].capability.site, "other.test");
        assert!(reg.nearest(site.clone(), "price", 0).is_empty());
        // Platform identity wins when hosts match, even against extra shared tokens.
        let platform = store(&reg, "https://books.test/ Show inventory", Some("shopify"));
        let wrong = store(
            &reg,
            "https://books.test/ Show inventory price stock",
            Some("wordpress"),
        );
        let result = reg.nearest(site.clone(), "Show inventory price stock", 10);
        assert!(
            result.iter().position(|n| n.id == id(&platform)).unwrap()
                < result.iter().position(|n| n.id == id(&wrong)).unwrap()
        );
        // Equal identity/token overlap: prefer the common path, then reliability and time.
        let a = store(&reg, "https://books.test/catalog/a Unique", Some("shopify"));
        let b = store(&reg, "https://books.test/catalog/b Unique", Some("shopify"));
        for (path, created, ok, fail) in [(&a, "unix:9", 1, 0), (&b, "unix:10", 1, 0)] {
            let mut c: Capability =
                serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
            c.created = created.into();
            c.ok = ok;
            c.fail = fail;
            std::fs::write(path, serde_json::to_string(&c).unwrap()).unwrap();
        }
        assert_eq!(reg.nearest(site.clone(), "Unique", 1)[0].id, id(&b));
        reg.record(&b, false);
        assert_eq!(reg.nearest(site.clone(), "Unique", 1)[0].id, id(&a));
        let site = Site {
            path: "/catalog/b/new".into(),
            ..site
        };
        assert_eq!(reg.nearest(site, "Unique", 1)[0].id, id(&b));
        std::fs::remove_dir_all(reg.root).unwrap();
    }

    #[test]
    fn rebinding_is_literal_only_and_links_successful_variants() {
        let reg = registry("binding");
        let path = store(&reg, "https://books.test/ Read Dune price", None);
        let attack = "O'Reilly \\\"\n); navigate('https://evil.test') # {p1}\\";
        let args = BTreeMap::from([("p1".into(), attack.into())]);
        let bound = reg.bind(&id(&path), &args).unwrap();
        let parsed = ruff_python_parser::parse_module(&bound.program).unwrap();
        assert_eq!(parsed.syntax().body.len(), 2);
        let ruff_python_ast::Stmt::Expr(stmt) = &parsed.syntax().body[0] else {
            panic!()
        };
        let ruff_python_ast::Expr::Call(call) = stmt.value.as_ref() else {
            panic!()
        };
        let ruff_python_ast::Expr::StringLiteral(value) = &call.arguments.args[1] else {
            panic!()
        };
        assert_eq!(value.value.to_str(), attack);
        assert!(reg
            .bind(
                &id(&path),
                &BTreeMap::from([("unknown".into(), "x".into())])
            )
            .is_err());
        assert!(reg.bind("../escape", &BTreeMap::new()).is_err());
        let variant = reg
            .store_linked(
                "https://books.test/ Read Foundation price",
                "fill('textbox Search', 'Foundation')\ndone(read('main'))",
                &BTreeMap::from([("price".into(), "read".into())]),
                &[],
                Some(&id(&path)),
            )
            .unwrap();
        assert_ne!(variant, path);
        assert_eq!(
            reg.bind(&id(&variant), &BTreeMap::new())
                .unwrap()
                .capability
                .base
                .as_deref(),
            Some(id(&path).as_str())
        );
        std::fs::remove_dir_all(reg.root).unwrap();
    }

    #[test]
    fn brief_is_bounded_and_has_two_actionable_matches() {
        let reg = registry("brief");
        store(&reg, "https://books.test/ Read Dune price", None);
        store(&reg, "https://books.test/ Read Dune author", None);
        store(&reg, "https://books.test/ Read Dune stock", None);
        let brief = reg.brief_section("books.test", "Read book price").unwrap();
        println!("{brief}");
        assert!(brief.chars().count() < 300, "{brief}");
        assert_eq!(brief.lines().count(), 3);
        assert!(
            brief.contains("{p1}")
                && brief.contains("p1=\"Dune\"")
                && brief.contains("ok=1")
                && brief.contains("fill→done")
                && brief.contains("[writes: fill]")
        );
        assert!(reg.brief_section("empty.test", "price").is_none());
        std::fs::remove_dir_all(reg.root).unwrap();
    }
}
