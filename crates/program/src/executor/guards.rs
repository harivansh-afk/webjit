//! Runtime guards.
use super::*;
impl Executor {
    pub(super) fn count_evidence(&mut self, answer: &str) -> Result<(), String> {
        let count = regex::Regex::new(
            r"(?i)^(?:\d+)$|\b(?:no|none|zero)\b|\b\d+\s+(?:results?|products?|items?|records?|programs?|dates?)\b",
        )
        .unwrap();
        let range = regex::Regex::new(r"(?i)\b(?:through|until|between|all|every|entire|complete)\b|\bfrom\b.+\bto\b|\d\s*[-–]\s*\d").unwrap().is_match(answer);
        if !count.is_match(answer) && !range {
            return Ok(());
        }
        // A later read supersedes only the same scope. An unrelated heading
        // cannot turn a truncated availability response into a complete range.
        for (i, observation) in self.evidence_log.iter().enumerate() {
            if observation["completeness"]["complete"] != false
                || matches!(observation["kind"].as_str(), Some("brief" | "navigate"))
            {
                // Navigation readiness is diagnostic, not count evidence. A later
                // complete read can establish content after a budgeted navigation.
                continue;
            }
            let superseded = self.evidence_log[i + 1..].iter().any(|later| {
                later["completeness"]["complete"] == true
                    && later["target"] == observation["target"]
                    && later["kind"] == observation["kind"]
            });
            if !superseded {
                return Err(format!("incomplete {}: absence, counts and ranges require complete evidence for {}; retrieve the remainder or narrow the claim to observed content", observation["completeness"]["reason"].as_str().unwrap_or("evidence"), observation["target"]));
            }
        }
        if let Some(observation) = self
            .evidence_log
            .iter()
            .rev()
            .find(|o| o["kind"] == "brief" && o["completeness"]["complete"] == false)
        {
            // A subsequent complete read supersedes the brief's limited scope.
            let last = self.evidence_log.iter().rposition(|o| {
                matches!(
                    o["kind"].as_str(),
                    Some("read" | "read_all" | "read_lines" | "table" | "read_re")
                )
            });
            let brief = self
                .evidence_log
                .iter()
                .rposition(|o| o == observation)
                .unwrap();
            if last.is_none_or(|last| last < brief) {
                return Err("incomplete brief: a bounded overview cannot prove absence, a count or a range; use read/read_all".into());
            }
        }
        if self.tree.is_some() {
            self.incomplete_tree("count", "document")?;
        }
        // A complete subtree/page is not a complete site inventory.
        if regex::Regex::new(r"(?i)\b(?:entire|whole)\s+(?:site|website)\b|\bsite[- ]wide\b")
            .unwrap()
            .is_match(answer)
            && self.evidence_log.iter().any(|o| {
                matches!(
                    o["kind"].as_str(),
                    Some("read" | "read_all" | "table" | "read_lines")
                )
            })
        {
            self.record_observation("count", "site", "", Some("scoped_read"));
            return Err("incomplete scoped_read: a DOM read covers only its page/subtree, not the entire site; retrieve a complete site inventory or narrow the claim".into());
        }
        let Some(tree) = &self.tree else {
            return Ok(());
        };
        let text = tree.root.prose();
        let more_items = tree.root.walk().find(|n| {
            matches!(n.role.as_str(), "button" | "link")
                && !n.states.iter().any(|s| s == "disabled")
                && normalize(&n.name).contains("load more")
        });
        let pages = regex::Regex::new(r"(?i)page\s+(\d+)\s+of\s+(\d+)").unwrap();
        let missing_page = pages.captures(&text).and_then(|c| {
            let total = c[2].parse::<usize>().unwrap_or(0);
            (1..=total).find(|page| {
                !self.collection_pages.contains(&format!(
                    "{}#{page}",
                    tree.url.split('?').next().unwrap_or(&tree.url)
                ))
            })
        });
        let unnumbered_next = pages
            .captures(&text)
            .is_none()
            .then(|| {
                tree.root.walk().find(|n| {
                    matches!(n.role.as_str(), "button" | "link")
                        && matches!(
                            normalize(&n.name).as_str(),
                            "next" | "next page" | "continue"
                        )
                        && !n.states.iter().any(|s| s == "disabled")
                })
            })
            .flatten();
        let next = more_items.or(unnumbered_next).or_else(|| {
            missing_page.and_then(|page| {
                tree.root.walk().find(|n| {
                    matches!(n.role.as_str(), "button" | "link")
                        && (normalize(&n.name) == format!("page {page}")
                            || matches!(
                                normalize(&n.name).as_str(),
                                "next" | "next page" | "continue"
                            ))
                        && !n.states.iter().any(|s| s == "disabled")
                })
            })
        });
        let continuation = next.map(|n| serde_json::json!({"command":["click",format!("{} {}", n.role, webjit_core::quote(&n.name))]}));
        // Collection summaries may advertise omitted rows without a next button.
        // Keep this lexical and conservative; it is not a general language parser.
        let totals = regex::Regex::new(r"(?i)\b(?:showing\s+\d+\s+(?:of|out of)\s+)?(\d+)\s+(?:results?|records?|items?|products?|résultats?|ergebnisse|resultados)\b").unwrap();
        let visible = tree
            .root
            .walk()
            .filter(|n| n.role == "listitem" || n.role == "row")
            .count();
        let omitted = totals
            .captures_iter(&text)
            .any(|c| c[1].parse::<usize>().is_ok_and(|total| total > visible));
        let reason = if more_items.is_some() || omitted {
            Some("more_items")
        } else if missing_page.is_some() || unnumbered_next.is_some() {
            Some("more_pages")
        } else {
            None
        };
        if let Some(reason) = reason {
            self.record_observation("count", "document", &text, Some(reason));
            if let Some(continuation) = continuation {
                self.evidence_log.last_mut().unwrap()["completeness"]["continuation"] =
                    continuation;
            }
            return Err(format!(
                "incomplete {reason}: retrieve the remaining records before claiming a total"
            ));
        }
        Ok(())
    }

    pub(super) async fn check(&mut self, stmt: &Stmt) -> Result<(), String> {
        self.rendered_tree("expect", &format!("{stmt:?}"))?;
        let Stmt::Expect {
            url,
            text,
            target,
            absent,
        } = stmt
        else {
            unreachable!()
        };
        if let Some(pattern) = url {
            let s = self.surface.clone();
            let url = self.env(s.url()).await?;
            // Python ignores absent for URL guards.
            if !crate::glob::matches(pattern, &url) {
                return Err(format!(
                    "AssertionError: expect failed: url {} does not match {}",
                    repr(&url),
                    repr(pattern)
                ));
            }
        }
        let tree = self.tree.as_ref().unwrap();
        if let Some(text) = text {
            let present = normalize(&tree.root.text()).contains(&normalize(text));
            if present == *absent {
                return Err(format!(
                    "AssertionError: expect failed: text {} {}",
                    repr(text),
                    if present { "present" } else { "absent" }
                ));
            }
        }
        if let Some(target) = target {
            let resolved = self.resolve_action(tree, target);
            let present = resolved.is_ok();
            if present == *absent {
                return Err(format!(
                    "AssertionError: expect failed: target {} {} {}{}",
                    target.role,
                    repr(&target.name),
                    if present { "present" } else { "absent" },
                    resolved.err().map(|e| format!("; {e}")).unwrap_or_default()
                ));
            }
        }
        Ok(())
    }

    pub(super) async fn wait_pending_target(&mut self, target: &Target) -> Result<(), String> {
        self.observe().await?;
        let deadline = Instant::now() + webjit_cdp::budget::scaled(self.expect_wait);
        while self
            .resolve_write(self.tree.as_ref().unwrap(), target)
            .is_err()
            && self
                .tree
                .as_ref()
                .unwrap()
                .root
                .states
                .iter()
                .any(|s| matches!(s.as_str(), "pending_render" | "busy"))
            && Instant::now() < deadline
        {
            let surface = self.surface.clone();
            let _ = tokio::time::timeout_at(deadline.into(), surface.settle()).await;
            self.tree = Some(self.env(self.surface.clone().fresh_tree()).await?);
            if self
                .resolve_write(self.tree.as_ref().unwrap(), target)
                .is_ok()
            {
                break;
            }
            let left = deadline.saturating_duration_since(Instant::now());
            self.env(self.surface.clone().wait_for_change(left)).await?;
        }
        Ok(())
    }
}
