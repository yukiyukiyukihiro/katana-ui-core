mod atoms;
mod containers;
mod controls;
mod layout;
mod navigation;

use crate::requirements::Requirements;
use katana_ui_core::render_model::{UiNode, UiStateId, UiTree};
use std::collections::BTreeSet;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoryExample {
    pub page: &'static str,
    pub tree: UiTree,
    pub minimum_nodes: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoryCatalogReport {
    pub stories: usize,
    pub validated: usize,
    pub state_conflicts: usize,
    pub structure_failures: usize,
    pub missing_required_pages: usize,
    pub nodes: usize,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct StoryCatalog;

impl StoryCatalog {
    #[must_use]
    pub fn examples(self) -> Vec<StoryExample> {
        let mut examples = Vec::new();
        examples.extend(Self::atom_examples());
        examples.extend(Self::containers());
        examples.extend(Self::commands());
        examples.extend(Self::editors());
        examples.extend(Self::overlays());
        examples.extend(Self::selection());
        examples.extend(Self::navigation());
        examples.extend(Self::layout_examples());
        examples
    }

    #[must_use]
    pub fn verify(self) -> StoryCatalogReport {
        let examples = self.examples();
        self.verify_examples(&examples)
    }

    #[must_use]
    pub fn verify_examples(self, examples: &[StoryExample]) -> StoryCatalogReport {
        let state_conflicts = examples
            .iter()
            .filter(|it| Self::has_state_conflict(&it.tree))
            .count();
        let structure_failures = examples
            .iter()
            .filter(|it| Self::node_count(it.tree.root()) < it.minimum_nodes)
            .count();
        let present: BTreeSet<&str> = examples.iter().map(|it| it.page).collect();
        let missing_required_pages = Requirements::required_pages()
            .iter()
            .filter(|it| !present.contains(**it))
            .count();
        StoryCatalogReport {
            stories: examples.len(),
            validated: examples.len() - state_conflicts - structure_failures,
            state_conflicts,
            structure_failures,
            missing_required_pages,
            nodes: examples
                .iter()
                .map(|it| Self::node_count(it.tree.root()))
                .sum(),
        }
    }

    fn story(page: &'static str, root: impl Into<UiNode>) -> StoryExample {
        StoryExample {
            page,
            tree: UiTree::new(root),
            minimum_nodes: Requirements::minimum_nodes_for(page),
        }
    }

    fn has_state_conflict(tree: &UiTree) -> bool {
        let mut ids = Vec::new();
        Self::collect_state_ids(tree.root(), &mut ids);
        let unique: BTreeSet<&str> = ids.iter().map(UiStateId::as_str).collect();
        unique.len() != ids.len()
    }

    fn collect_state_ids(node: &UiNode, ids: &mut Vec<UiStateId>) {
        ids.push(node.props().state_id.clone());
        for child in node.children() {
            Self::collect_state_ids(child, ids);
        }
    }

    fn node_count(node: &UiNode) -> usize {
        1 + node.children().iter().map(Self::node_count).sum::<usize>()
    }
}

impl StoryCatalogReport {
    #[must_use]
    pub fn summary(&self) -> String {
        format!(
            "stories={} validated={} state_conflicts={} structure_failures={} missing_required_pages={} nodes={}",
            self.stories,
            self.validated,
            self.state_conflicts,
            self.structure_failures,
            self.missing_required_pages,
            self.nodes
        )
    }
}

#[cfg(test)]
mod tests {
    use super::StoryCatalog;
    use crate::requirements::Requirements;
    use katana_ui_core::render_model::UiNodeKind;
    use std::collections::BTreeSet;

    #[test]
    fn catalog_covers_required_legacy_and_core_targets() {
        let examples = StoryCatalog.examples();
        let pages: BTreeSet<&str> = examples.iter().map(|it| it.page).collect();
        assert!(
            Requirements::required_pages()
                .iter()
                .all(|it| pages.contains(*it))
        );
        assert!(
            examples
                .iter()
                .any(|it| it.tree.root().kind() == UiNodeKind::CodeDiff)
        );
        assert!(
            examples
                .iter()
                .any(|it| it.tree.root().kind() == UiNodeKind::Grid)
        );
    }

    #[test]
    fn core_catalog_validates_every_story_without_shared_state() {
        let report = StoryCatalog.verify();
        assert_eq!(report.stories, report.validated);
        assert_eq!(0, report.state_conflicts);
        assert_eq!(0, report.structure_failures);
        assert_eq!(0, report.missing_required_pages);
    }
}
