//! Resolve collection reads once per snapshot, retaining the core matching tiers.
//! Private until slice 2 supplies a shared core match-set API.
use super::*;
impl Executor {
    pub(super) fn read_all_values(&self, target: &Target) -> Result<Vec<String>, String> {
        let tree = self.tree.as_ref().unwrap();
        let first_target = Target {
            index: 0,
            ..target.clone()
        };
        let first = self
            .resolve_read_target(tree, &first_target)
            .map_err(surface_error)?;
        if target.r#ref.is_some() || !target.path.is_empty() {
            return self.collection_values(&[first]);
        }
        let role = target.role.trim().to_lowercase();
        let want = normalize(&target.name);
        let tier = |name: &str| {
            let name = normalize(name);
            if want.is_empty() {
                3
            } else if name == want {
                0
            } else if name.contains(&want) {
                1
            } else if !name.is_empty() && want.contains(&name) {
                2
            } else {
                4
            }
        };
        let selected = tier(&first.name);
        let compatible = !role.is_empty() && first.role.to_lowercase() != role;
        let values: Vec<_> = tree
            .root
            .walk()
            .filter(|node| {
                if compatible {
                    webjit_core::compatible_role(&role, &node.role) && normalize(&node.name) == want
                } else {
                    (role.is_empty() || node.role.to_lowercase() == role)
                        && tier(&node.name) == selected
                        && selected < 4
                }
            })
            .collect();
        // Missing landmarks and unique typography repairs resolve to one node.
        if values.is_empty() {
            self.collection_values(&[first])
        } else {
            self.collection_values(&values)
        }
    }
    fn collection_values(&self, nodes: &[&webjit_core::Node]) -> Result<Vec<String>, String> {
        // Reserve before constructing repeated subtree text and its representations.
        let bytes = nodes
            .iter()
            .flat_map(|node| node.walk())
            .fold(0usize, |n, node| {
                n.saturating_add(node.name.len())
                    .saturating_add(node.value.as_ref().map_or(0, String::len))
                    .saturating_add(node.href.as_ref().map_or(0, String::len))
                    .saturating_add(64)
            });
        self.host_budget.charge(bytes.saturating_mul(8))?;
        Ok(nodes.iter().map(|node| node.text()).collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn collection_matches_the_previous_indexed_resolver() {
        let mut tree = Tree::default();
        tree.root.role = "document".into();
        tree.root.children = [
            (1, "paragraph", "Entry"),
            (2, "paragraph", "Entry extra"),
            (3, "paragraph", "Entry"),
            (4, "link", "Open"),
            (5, "button", "Open"),
            (6, "h1", "Title"),
            (7, "heading", "Title"),
            (8, "textbox", "E-mail"),
        ]
        .into_iter()
        .map(|(id, role, name)| webjit_core::Node {
            r#ref: id,
            role: role.into(),
            name: name.into(),
            ..Default::default()
        })
        .collect();
        struct Unused;
        #[async_trait::async_trait]
        impl Surface for Unused {
            async fn tree(&self) -> Result<Tree, SurfaceError> {
                unreachable!()
            }
            async fn brief(&self, _: usize) -> Result<String, SurfaceError> {
                unreachable!()
            }
            async fn url(&self) -> Result<String, SurfaceError> {
                unreachable!()
            }
            async fn settle(&self) -> Result<bool, SurfaceError> {
                unreachable!()
            }
            async fn navigate(&self, _: &str) -> Result<(), SurfaceError> {
                unreachable!()
            }
            async fn click(&self, _: u64) -> Result<Effect, SurfaceError> {
                unreachable!()
            }
            async fn fill(&self, _: u64, _: &str, _: bool) -> Result<Effect, SurfaceError> {
                unreachable!()
            }
            async fn select(&self, _: u64, _: &str) -> Result<Effect, SurfaceError> {
                unreachable!()
            }
            async fn key(&self, _: &str) -> Result<Effect, SurfaceError> {
                unreachable!()
            }
            async fn scroll(&self, _: i64) -> Result<(), SurfaceError> {
                unreachable!()
            }
        }
        let mut exec = Executor::new(Arc::new(Unused));
        exec.tree = Some(tree.clone());
        for raw in [
            "paragraph Entry",
            "paragraph",
            "paragraph extra",
            "link Open",
            "button Open",
            "h2 Title",
            "heading Title",
            "main",
            "textbox Email",
            "e1",
        ] {
            let target = crate::parse_target(raw).unwrap();
            let mut expected = Vec::new();
            for index in 0..tree.root.walk().count() {
                if index > 0 && target.r#ref.is_some() {
                    break;
                }
                let indexed = Target {
                    index,
                    ..target.clone()
                };
                match exec.resolve_read_target(&tree, &indexed) {
                    Ok(node) => expected.push(node.text()),
                    Err(_) => break,
                }
            }
            assert_eq!(exec.read_all_values(&target).unwrap(), expected, "{raw}");
        }
    }
}
