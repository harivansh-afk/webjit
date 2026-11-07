//! Runtime navigation.
use super::*;
impl Executor {
    /// Enable the goal-run URL policy; standalone program execution remains unrestricted.
    pub fn with_navigation_policy(mut self, goal_url: Option<&str>) -> Self {
        let mut policy = NavigationPolicy::default();
        if let Some(url) = goal_url.and_then(|value| address(value, "")) {
            let _ = policy.remember(&url, &self.host_budget);
        }
        self.navigation_policy = Some(Arc::new(std::sync::Mutex::new(policy)));
        self
    }

    /// Observed addresses for the host's continuation of this task.
    pub fn navigation_urls(&self) -> Vec<String> {
        let Some(policy) = &self.navigation_policy else {
            return vec![];
        };
        let policy = policy.lock().unwrap();
        let mut urls: Vec<_> = policy.seen.iter().cloned().collect();
        urls.extend(policy.hosts.iter().map(|host| format!("https://{host}/")));
        urls.sort();
        urls.dedup();
        urls
    }

    pub fn remember_navigation_urls(&self, urls: &[String]) {
        for url in urls {
            if self.host_budget.check().is_err() {
                break;
            }
            if self
                .host_budget
                .charge(url.len().saturating_add(128))
                .is_err()
            {
                break;
            }
            self.remember_hrefs(&format!("link -> {url}"), "");
        }
    }

    pub(super) fn remember_hrefs(&self, text: &str, base: &str) {
        let Some(policy) = &self.navigation_policy else {
            return;
        };
        let mut policy = policy.lock().unwrap();
        if let Some(url) = address(base, "") {
            if policy.remember(&url, &self.host_budget).is_err() {
                return;
            }
        }
        // Plain page prose and JSON reads can expose addresses without a link arrow.
        static URLS: std::sync::LazyLock<regex::Regex> =
            std::sync::LazyLock::new(|| regex::Regex::new(r#"https?://[^\s<>"']+"#).unwrap());
        for found in URLS.find_iter(text) {
            if let Some(url) = address(found.as_str().trim_end_matches([')', ',', ';', '.']), base)
            {
                if policy.remember(&url, &self.host_budget).is_err() {
                    return;
                }
            }
        }
        for line in text.lines() {
            if let Some((_, href)) = line.split_once(" -> ") {
                if let Some(url) = href
                    .split_whitespace()
                    .next()
                    .and_then(|h| address(h, base))
                {
                    if policy.remember(&url, &self.host_budget).is_err() {
                        return;
                    }
                }
            }
        }
    }

    pub(super) fn allow_navigation(&self, value: &str, base: &str) -> Result<(), String> {
        let Some(policy) = &self.navigation_policy else {
            return Ok(());
        };
        let policy = policy.lock().unwrap();
        let domain = |host: &str| {
            if host.parse::<std::net::IpAddr>().is_ok() {
                host.to_owned()
            } else {
                psl::domain_str(host).unwrap_or(host).to_owned()
            }
        };
        let url = address(value, base);
        if let Some(url) = &url {
            if policy.seen.contains(url.as_str())
                || url.host_str().is_some_and(|host| {
                    policy
                        .hosts
                        .iter()
                        .any(|allowed| domain(host) == domain(allowed))
                })
                || address(base, "").is_some_and(|base| base == *url)
            {
                return Ok(());
            }
        }
        let rule = if url.is_none() {
            "only valid HTTP(S) URLs are allowed"
        } else {
            "cross-site URL was not observed in a read/brief and its registrable domain is not allowed; never guess cross-site URLs"
        };
        Err(format!(
            "navigate to {value} not allowed: {rule}; allowed hosts: {}",
            policy.hosts.iter().cloned().collect::<Vec<_>>().join(", ")
        ))
    }

    pub(super) async fn check_landing(&mut self) -> Result<(), String> {
        self.observe().await?;
        let s = self.surface.clone();
        let status = self.env(s.document_status()).await?;
        let tree = self.tree.as_ref().unwrap();
        let main = tree
            .root
            .walk()
            .find(|n| n.role == "main")
            .unwrap_or(&tree.root);
        let heading = main
            .walk()
            .find(|n| n.role == "heading")
            .map(|n| n.name.as_str())
            .unwrap_or("");
        let error = [tree.title.as_str(), heading].iter().any(|text| {
            let text = text.to_lowercase();
            ["not found", "404", "page not found", "no longer available"]
                .iter()
                .any(|s| text.contains(s))
        });
        if error || status.is_some_and(|s| (400..600).contains(&s)) {
            return Err(format!(
                "landed on an error page ({}); go back and use the site's own navigation",
                tree.title
            ));
        }
        Ok(())
    }
}

impl NavigationPolicy {
    pub(super) fn remember(&mut self, url: &url::Url, budget: &HostBudget) -> Result<(), String> {
        let new_url = !self.seen.contains(url.as_str());
        let host = url.host_str().filter(|host| !self.hosts.contains(*host));
        let bytes = if new_url {
            url.as_str().len().saturating_add(128)
        } else {
            0
        } + host.map_or(0, |host| host.len().saturating_add(128));
        if self.bytes.saturating_add(bytes) > budget::REF_HISTORY_BYTES
            || (new_url && self.seen.len() >= budget::REF_LIMIT)
        {
            budget.charge(usize::MAX)?;
        }
        budget.charge(bytes)?;
        if let Some(host) = host {
            self.hosts.insert(host.to_owned());
        }
        if new_url {
            self.seen.insert(url.to_string());
        }
        self.bytes = self.bytes.saturating_add(bytes);
        Ok(())
    }
}
