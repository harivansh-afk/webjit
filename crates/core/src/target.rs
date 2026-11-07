//! Matching tiers and candidate identities, reusable for one immutable tree generation.
use crate::{normalize, quote, Node, Ref, SurfaceError, Target, Tree};
use std::collections::HashMap;

fn typo_distance(a: &str, b: &str) -> usize {
    if b.is_empty() {
        return 3;
    }
    let a: Vec<_> = a.chars().take(120).collect();
    let b: Vec<_> = b.chars().take(120).collect();
    if a.len().abs_diff(b.len()) > 2 {
        return 3;
    }
    let mut row: Vec<_> = (0..=b.len()).collect();
    for (i, ca) in a.iter().enumerate() {
        let mut diagonal = row[0];
        row[0] = i + 1;
        for (j, cb) in b.iter().enumerate() {
            let previous = row[j + 1];
            row[j + 1] = (row[j] + 1)
                .min(previous + 1)
                .min(diagonal + usize::from(ca != cb));
            diagonal = previous;
        }
    }
    row[b.len()].min(3)
}

fn name_tier(name: &str, want: &str) -> usize {
    if want.is_empty() {
        3
    } else if name == want {
        0
    } else if name.contains(want) {
        1
    } else if !name.is_empty() && want.contains(name) {
        2
    } else {
        4
    }
}

/// Roles that can substitute only with the same accessible name.
pub fn compatible_role(a: &str, b: &str) -> bool {
    let a = a.to_lowercase();
    let b = b.to_lowercase();
    let heading = |s: &str| s == "heading" || matches!(s, "h1" | "h2" | "h3" | "h4" | "h5" | "h6");
    a == b
        || (heading(&a) && heading(&b))
        || [
            &["textbox", "searchbox", "combobox"][..],
            &["button", "link"][..],
        ]
        .iter()
        .any(|group| group.contains(&a.as_str()) && group.contains(&b.as_str()))
}

/// Ignore typography only, never words or digits, when repairing a label.
fn label_key(s: &str) -> String {
    s.chars()
        .filter(|c| c.is_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect()
}

fn without_suffix(s: &str) -> String {
    let mut end = s.len();
    // A suffix must contain digits and only price/count punctuation and units.
    // Keep names such as "Option 2" intact: bare numbers are not a count suffix.
    for (i, ch) in s.char_indices().rev() {
        if ch.is_ascii_digit() || ch.is_whitespace() || "()[]$€£¥.,:+-/".contains(ch) {
            end = i;
        } else {
            break;
        }
    }
    let suffix = &s[end..];
    if suffix.chars().any(|c| c.is_ascii_digit()) && suffix.chars().any(|c| "()[]$€£¥".contains(c))
    {
        label_key(s[..end].trim_end())
    } else {
        label_key(s)
    }
}

struct Candidate<'a> {
    node: &'a Node,
    role: String,
    name: String,
    key: String,
    without_suffix: String,
    landmark: bool,
}
/// Borrowed index: build once per tree generation, then resolve/canonicalize many targets.
/// It cannot outlive or observe mutations of its tree. Existing free functions remain wrappers.
pub struct TargetIndex<'a> {
    candidates: Vec<Candidate<'a>>,
    by_ref: HashMap<Ref, usize>,
    canonical: HashMap<Ref, Target>,
}
impl<'a> TargetIndex<'a> {
    pub fn new(tree: &'a Tree) -> Self {
        let mut candidates = Vec::new();
        let mut stack = vec![(&tree.root, false)];
        while let Some((node, inherited)) = stack.pop() {
            let landmark = inherited
                || matches!(
                    node.role.as_str(),
                    "dialog" | "alertdialog" | "main" | "form"
                );
            stack.extend(node.children.iter().rev().map(|c| (c, landmark)));
            candidates.push(Candidate {
                node,
                role: node.role.to_lowercase(),
                name: normalize(&node.name),
                key: label_key(&node.name),
                without_suffix: without_suffix(&node.name),
                landmark,
            });
        }
        let mut by_ref = HashMap::new();
        let mut canonical = HashMap::new();
        let mut groups = HashMap::<(String, String), usize>::new();
        for (i, c) in candidates.iter().enumerate() {
            by_ref.insert(c.node.r#ref, i);
            let index = groups
                .entry((c.node.role.clone(), c.name.clone()))
                .or_default();
            canonical.insert(
                c.node.r#ref,
                Target {
                    role: c.node.role.clone(),
                    name: c.node.name.clone(),
                    index: *index,
                    r#ref: None,
                    path: Vec::new(),
                },
            );
            *index += 1;
        }
        Self {
            candidates,
            by_ref,
            canonical,
        }
    }
    pub fn canonical(&self, r: Ref) -> Option<Target> {
        self.canonical.get(&r).cloned()
    }
    /// Resolve a target on a tree: exact name, then substring, then role only; `index` picks
    /// among matches. A ref that is no longer in the tree is an error, never the root.
    pub fn resolve(&self, t: &Target) -> Result<&'a Node, SurfaceError> {
        if let Some(r) = t.r#ref {
            return self
                .by_ref
                .get(&r)
                .map(|&i| self.candidates[i].node)
                .ok_or_else(|| SurfaceError::Lookup(format!("ref e{r} is no longer on the page")));
        }
        if !t.path.is_empty() {
            return self.resolve_path(t);
        }
        let role = t.role.trim().to_lowercase();
        let want = normalize(&t.name);
        let nodes = &self.candidates;
        let role_ok = |n: &Candidate<'_>| role.is_empty() || n.role == role;
        let tiers: [Vec<&Node>; 4] = std::array::from_fn(|tier| {
            nodes
                .iter()
                .filter(|n| {
                    role_ok(n)
                        && !(want.is_empty() && role.is_empty())
                        && name_tier(&n.name, &want) == tier
                })
                .map(|c| c.node)
                .collect()
        });
        let hints = || {
            let mut candidates: Vec<_> = nodes
                .iter()
                .filter(|n| role_ok(n) && !n.name.is_empty())
                .collect();
            candidates.sort_by_cached_key(|n| {
                (
                    name_tier(&n.name, &want),
                    std::cmp::Reverse(
                        n.name
                            .split_whitespace()
                            .filter(|w| want.contains(w))
                            .count(),
                    ),
                    typo_distance(&n.name, &want),
                    !n.landmark,
                )
            });
            let mut names = Vec::new();
            for node in candidates {
                let name = quote(&node.node.name);
                if !names.contains(&name) {
                    names.push(name);
                }
                if names.len() == 5 {
                    break;
                }
            }
            format!(
                "; {} on page: {}",
                if role.is_empty() { "names" } else { &role },
                if names.is_empty() {
                    "(none)".into()
                } else {
                    names.join(", ")
                }
            )
        };
        // Cross-role recovery must keep an exact, nonempty label. Never choose an
        // arbitrary control merely because it belongs to a related role group.
        if !want.is_empty() && tiers[0].is_empty() {
            let matches: Vec<_> = nodes
                .iter()
                .filter(|n| compatible_role(&role, &n.role) && n.name == want)
                .map(|c| c.node)
                .collect();
            if let Some(node) = matches.get(t.index) {
                return Ok(node);
            }
        }
        for matches in tiers.iter() {
            if !matches.is_empty() {
                return matches.get(t.index).copied().ok_or_else(|| {
                    SurfaceError::Lookup(format!(
                        "only {} matches for {} {:?}{}",
                        matches.len(),
                        t.role,
                        t.name,
                        hints()
                    ))
                });
            }
        }
        Err(SurfaceError::Lookup(format!(
            "{} {:?}{}",
            if t.role.is_empty() { "any" } else { &t.role },
            t.name,
            hints()
        )))
    }

    /// Writes accept an exact selector, or a single candidate at the first matching
    /// repair tier. Ambiguity at a stronger tier must never fall through to a weaker one.
    /// The boolean marks a repair so callers can expose it in effects and saved programs.
    pub fn resolve_write(&self, t: &Target) -> Result<(&'a Node, bool), SurfaceError> {
        if t.r#ref.is_some() || !t.path.is_empty() {
            return self.resolve(t).map(|node| (node, false));
        }
        let role = t.role.trim().to_lowercase();
        let nodes: Vec<_> = self
            .candidates
            .iter()
            .filter(|n| role.is_empty() || n.role == role)
            .collect();
        let exact: Vec<_> = nodes
            .iter()
            .copied()
            .filter(|n| t.name.is_empty() || n.node.name == t.name)
            .collect();
        if !exact.is_empty() {
            return exact
                .get(t.index)
                .copied()
                .map(|n| (n.node, false))
                .ok_or_else(|| self.lookup_error(t, "index out of range"));
        }
        if t.index > 0 {
            return Err(self.lookup_error(t, "indexed target has no exact match"));
        }
        let want = label_key(&t.name);
        let suffix = without_suffix(&t.name);
        let tiers: [Vec<_>; 4] = [
            nodes
                .iter()
                .copied()
                .filter(|n| !want.is_empty() && n.key == want)
                .collect(),
            nodes
                .iter()
                .copied()
                .filter(|n| {
                    let name = n.key.as_str();
                    !want.is_empty()
                        && !name.is_empty()
                        && (name.contains(&want) || want.contains(name))
                })
                .collect(),
            nodes
                .iter()
                .copied()
                .filter(|n| {
                    let key = n.without_suffix.as_str();
                    !key.is_empty() && key == suffix
                })
                .collect(),
            // A named role is required for the weakest repair; never choose the only
            // node on a page for an arbitrary unqualified string.
            if role.is_empty() {
                vec![]
            } else {
                nodes.clone()
            },
        ];
        // Preserve the resolver's exact compatible-role matches before any weaker
        // repair. A lone unrelated button must not beat a link with the requested label.
        if tiers[0].is_empty() {
            let aliases: Vec<_> = self
                .candidates
                .iter()
                .filter(|n| !want.is_empty() && compatible_role(&role, &n.role) && n.key == want)
                .collect();
            match aliases.as_slice() {
                [node] => return Ok((node.node, true)),
                [] => (),
                _ => return Err(self.lookup_error(t, "ambiguous; use an exact role/name")),
            }
        }
        for candidates in tiers {
            match candidates.as_slice() {
                [] => continue,
                [node] => return Ok((node.node, true)),
                _ => return Err(self.lookup_error(t, "ambiguous; use an exact name or @index")),
            }
        }
        Err(self.lookup_error(t, "missing"))
    }

    /// Ranked, bounded candidates shared by validation and goal-sized deopt context.
    pub fn suggestions(&self, t: &Target, limit: usize) -> Vec<&'a Node> {
        let want = normalize(&t.name);
        let key = label_key(&t.name);
        let mut nodes: Vec<_> = self
            .candidates
            .iter()
            .filter(|n| {
                (t.role.is_empty() || compatible_role(&t.role, &n.role)) && !n.node.name.is_empty()
            })
            .collect();
        nodes.sort_by_cached_key(|n| {
            (
                usize::from(n.key != key),
                name_tier(&n.name, &want),
                std::cmp::Reverse(
                    n.name
                        .split_whitespace()
                        .filter(|w| want.contains(w))
                        .count(),
                ),
                typo_distance(&n.name, &want),
                n.node.r#ref,
            )
        });
        nodes.into_iter().take(limit).map(|c| c.node).collect()
    }

    fn lookup_error(&self, t: &Target, reason: &str) -> SurfaceError {
        let closest = self
            .suggestions(t, 3)
            .iter()
            .map(|n| {
                let name: String = n.name.chars().take(100).collect();
                format!("{} {} (e{})", n.role, quote(&name), n.r#ref)
            })
            .collect::<Vec<_>>()
            .join(", ");
        SurfaceError::Lookup(format!(
            "{} {} ({reason}); closest: {}",
            t.role,
            quote(&t.name),
            if closest.is_empty() {
                "(none)"
            } else {
                &closest
            }
        ))
    }
}
impl<'a> TargetIndex<'a> {
    /// Walk a structural path: the anchor resolves as an ordinary target, then
    /// each step picks the k-th direct child with that role. A missing step is
    /// a lookup failure, never the nearest node.
    fn resolve_path(&self, t: &Target) -> Result<&'a Node, SurfaceError> {
        let anchor = Target {
            path: Vec::new(),
            ..t.clone()
        };
        let mut node = self.resolve(&anchor).map_err(|e| {
            SurfaceError::Lookup(format!("structural target {}: anchor {e}", t.text()))
        })?;
        for (role, nth) in &t.path {
            let want = role.to_lowercase();
            let matches: Vec<_> = node
                .children
                .iter()
                .filter(|c| c.role.to_lowercase() == want)
                .collect();
            node = matches.get(nth.saturating_sub(1)).copied().ok_or_else(|| {
                SurfaceError::Lookup(format!(
                    "structural target {}: {} {} has {} {role} children, step wants {nth}; inspect the page and save a fresh program",
                    t.text(),
                    node.role,
                    quote(&node.name),
                    matches.len()
                ))
            })?;
        }
        Ok(node)
    }
}

const LANDMARKS: &[&str] = &[
    "main",
    "navigation",
    "region",
    "complementary",
    "banner",
    "contentinfo",
    "form",
    "search",
    "dialog",
    "alertdialog",
    "article",
    "section",
    "table",
    "grid",
    "tablist",
    "menu",
    "toolbar",
    "feed",
    "tree",
];

/// A selector for ref `r` that survives a fresh document. The accessible name is
/// used only when it is a label: for a read, `read_text` is what the node
/// returned, and a name that appears in it is the value itself, so the node is
/// addressed by structure from the nearest landmark instead. The returned
/// error names the ref that cannot be rewritten and why.
pub fn stable_target(tree: &Tree, r: Ref, read_text: Option<&str>) -> Result<Target, String> {
    let mut chain = Vec::new();
    fn find<'a>(node: &'a Node, r: Ref, chain: &mut Vec<&'a Node>) -> bool {
        chain.push(node);
        if node.r#ref == r {
            return true;
        }
        for child in &node.children {
            if find(child, r, chain) {
                return true;
            }
        }
        chain.pop();
        false
    }
    if !find(&tree.root, r, &mut chain) {
        return Err(format!(
            "ref e{r} is not in the page overview; address it with find(css) or a role/name target"
        ));
    }
    let node = *chain.last().unwrap();
    let index = TargetIndex::new(tree);
    // Index k is the k-th resolver match, which is not always the k-th
    // same-name node: an unnamed role query matches every node of that role.
    let identity = |node: &Node| -> Option<Target> {
        let base = Target {
            role: node.role.clone(),
            name: node.name.clone(),
            ..Default::default()
        };
        (0..index.candidates.len())
            .find_map(|k| {
                let t = Target {
                    index: k,
                    ..base.clone()
                };
                match index.resolve(&t) {
                    Ok(found) if std::ptr::eq(found, node) => Some(t),
                    Ok(_) => None,
                    Err(_) => Some(Target {
                        index: usize::MAX,
                        ..base.clone()
                    }),
                }
            })
            .filter(|t| t.index != usize::MAX)
    };
    // The root's name is the page title, which changes with counters and
    // notifications; its bare role is the only stable form.
    if chain.len() == 1 {
        return Ok(Target {
            role: node.role.clone(),
            ..Default::default()
        });
    }
    let label = !node.name.trim().is_empty()
        && read_text.is_none_or(|text| !normalize(text).contains(&normalize(&node.name)));
    if label {
        if let Some(target) = identity(node) {
            return Ok(target);
        }
    }
    // Anchor at the nearest landmark that is named or unique for its role, or
    // the root; everything below it is addressed by role and sibling position.
    let mut anchor_at = 0;
    for (depth, ancestor) in chain.iter().enumerate().rev().skip(1) {
        let role = ancestor.role.to_lowercase();
        if depth == 0 {
            anchor_at = 0;
            break;
        }
        if LANDMARKS.contains(&role.as_str())
            && (!ancestor.name.trim().is_empty()
                || tree
                    .root
                    .walk()
                    .filter(|n| n.role.to_lowercase() == role)
                    .count()
                    == 1)
        {
            anchor_at = depth;
            break;
        }
    }
    let anchor = chain[anchor_at];
    let anchored = if anchor_at == 0 {
        Some(Target {
            role: anchor.role.clone(),
            ..Default::default()
        })
    } else {
        identity(anchor)
    };
    let Some(mut target) = anchored else {
        return Err(format!(
            "ref e{r}: landmark {} {} is ambiguous on the page; read a uniquely named region instead",
            anchor.role,
            quote(&anchor.name)
        ));
    };
    for pair in chain[anchor_at..].windows(2) {
        let (parent, child) = (pair[0], pair[1]);
        let nth = parent
            .children
            .iter()
            .filter(|c| c.role.eq_ignore_ascii_case(&child.role))
            .position(|c| std::ptr::eq(c, child))
            .unwrap()
            + 1;
        target.path.push((child.role.clone(), nth));
    }
    Ok(target)
}

pub fn resolve<'a>(tree: &'a Tree, t: &Target) -> Result<&'a Node, SurfaceError> {
    TargetIndex::new(tree).resolve(t)
}
pub fn resolve_write<'a>(tree: &'a Tree, t: &Target) -> Result<(&'a Node, bool), SurfaceError> {
    TargetIndex::new(tree).resolve_write(t)
}
pub fn target_suggestions<'a>(tree: &'a Tree, t: &Target, limit: usize) -> Vec<&'a Node> {
    TargetIndex::new(tree).suggestions(t, limit)
}
/// A role/name/index identity that can replace a backend ref on a fresh tree.
pub fn canonical(tree: &Tree, r: Ref) -> Option<Target> {
    TargetIndex::new(tree).canonical(r)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn one_generation_reuses_identities_and_preserves_tier_ambiguity() {
        let tree = Tree {
            root: Node {
                role: "main".into(),
                children: vec![
                    Node {
                        r#ref: 1,
                        role: "button".into(),
                        name: "Pay now".into(),
                        ..Default::default()
                    },
                    Node {
                        r#ref: 2,
                        role: "button".into(),
                        name: "Pay now".into(),
                        ..Default::default()
                    },
                    Node {
                        r#ref: 3,
                        role: "link".into(),
                        name: "Account".into(),
                        ..Default::default()
                    },
                ],
                ..Default::default()
            },
            ..Default::default()
        };
        let index = TargetIndex::new(&tree);
        assert_eq!(index.canonical(2).unwrap().index, 1);
        for r in [1, 2, 3] {
            let target = index.canonical(r).unwrap();
            assert_eq!(index.resolve(&target).unwrap().r#ref, r);
            assert_eq!(index.resolve_write(&target).unwrap().0.r#ref, r);
        }
        let repair = Target {
            role: "button".into(),
            name: "PAY NOW!".into(),
            ..Default::default()
        };
        assert!(index
            .resolve_write(&repair)
            .unwrap_err()
            .to_string()
            .contains("ambiguous"));
        let alias = Target {
            role: "button".into(),
            name: "Account".into(),
            ..Default::default()
        };
        assert_eq!(index.resolve_write(&alias).unwrap().0.r#ref, 3);
        assert_eq!(index.suggestions(&repair, 1)[0].r#ref, 1);
        assert!(index.canonical(99).is_none());
    }

    fn tags_page(date: &str, base: Ref) -> Tree {
        let node = |r: Ref, role: &str, name: &str, children: Vec<Node>| Node {
            r#ref: base + r,
            role: role.into(),
            name: name.into(),
            children,
            ..Default::default()
        };
        Tree {
            url: "https://tags.test/".into(),
            root: node(
                1,
                "document",
                "Tags · Site",
                vec![
                    node(
                        2,
                        "navigation",
                        "Repository",
                        vec![node(3, "link", "Code", vec![])],
                    ),
                    node(
                        10,
                        "region",
                        "Tags results",
                        vec![
                            node(11, "heading", "1.99.1", vec![]),
                            node(
                                12,
                                "list",
                                "",
                                vec![node(
                                    13,
                                    "listitem",
                                    "",
                                    vec![node(14, "generic", date, vec![])],
                                )],
                            ),
                            node(15, "heading", "1.99.0", vec![]),
                            node(16, "button", "Collapse", vec![]),
                            node(17, "generic", "", vec![]),
                        ],
                    ),
                ],
            ),
            ..Default::default()
        }
    }

    #[test]
    fn stable_targets_use_labels_or_landmark_paths_and_never_the_read_value() {
        let tree = tags_page("Oct 15, 2026", 0);
        let second = stable_target(&tree, 15, Some("1.99.0")).unwrap();
        assert_eq!(
            second.text(),
            r#"region "Tags results" > heading:nth-of-type(2)"#
        );
        let date = stable_target(&tree, 14, Some("Oct 15, 2026")).unwrap();
        assert_eq!(
            date.text(),
            r#"region "Tags results" > list:nth-of-type(1) > listitem:nth-of-type(1) > generic:nth-of-type(1)"#
        );
        assert!(!date.text().contains("Oct"));
        let click = stable_target(&tree, 16, None).unwrap();
        assert_eq!(click.text(), r#"button "Collapse""#);
        let labelled = stable_target(&tree, 10, Some("1.99.1 Oct 15, 2026 1.99.0")).unwrap();
        assert_eq!(labelled.text(), r#"region "Tags results""#);
        let rooted = stable_target(&tree, 3, Some("Code")).unwrap();
        assert_eq!(
            rooted.text(),
            r#"navigation "Repository" > link:nth-of-type(1)"#
        );
        let unnamed = stable_target(&tree, 17, Some("")).unwrap();
        assert_eq!(
            unnamed.text(),
            r#"region "Tags results" > generic:nth-of-type(1)"#
        );
        assert!(stable_target(&tree, 99, None).unwrap_err().contains("e99"));
        // The same selectors resolve on a renumbered document with a new date.
        let live = tags_page("Nov 1, 2026", 100);
        assert_eq!(resolve(&live, &second).unwrap().r#ref, 115);
        assert_eq!(resolve(&live, &date).unwrap().name, "Nov 1, 2026");
        assert_eq!(resolve(&live, &click).unwrap().r#ref, 116);
        let error = resolve(
            &live,
            &Target {
                path: vec![("heading".into(), 3)],
                ..labelled.clone()
            },
        )
        .unwrap_err()
        .to_string();
        assert!(error.contains("has 2 heading children"), "{error}");
    }
}
