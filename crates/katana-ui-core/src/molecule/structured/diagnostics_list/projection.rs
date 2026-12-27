#[cfg(any(test, feature = "egui"))]
use super::DiagnosticsListRenderSnapshot;
use super::{
    DiagnosticItem, DiagnosticsListOptions, DiagnosticsListPlanner, DiagnosticsListState,
    DiagnosticsVisibleSnapshot,
};
use std::collections::BTreeSet;

impl DiagnosticsListState {
    pub(super) fn visible_snapshot(
        &self,
        items: &[DiagnosticItem],
        options: &DiagnosticsListOptions,
    ) -> DiagnosticsVisibleSnapshot {
        let mut snapshot = DiagnosticsListPlanner::snapshot_for_scope(
            items,
            options,
            self.selected_scope_key.as_ref(),
        );
        let hidden = snapshot
            .groups
            .iter()
            .filter(|group| self.collapsed_group_keys.contains(&group.id))
            .flat_map(|group| group.item_ids.iter())
            .collect::<BTreeSet<_>>();
        snapshot.visible_ids.retain(|id| !hidden.contains(id));
        snapshot
    }

    pub(super) fn visible_items<'a>(
        &self,
        items: &'a [DiagnosticItem],
        options: &DiagnosticsListOptions,
    ) -> Vec<&'a DiagnosticItem> {
        let ids = self.visible_snapshot(items, options).visible_ids;
        ids.iter()
            .filter_map(|id| items.iter().find(|item| &item.id == id))
            .collect()
    }
}

#[cfg(any(test, feature = "egui"))]
impl DiagnosticsListRenderSnapshot {
    pub(crate) fn visible_items(&self) -> impl Iterator<Item = (usize, &DiagnosticItem)> {
        self.visible
            .visible_ids
            .iter()
            .enumerate()
            .filter_map(|(index, id)| {
                self.items
                    .iter()
                    .find(|item| &item.id == id)
                    .map(|item| (index, item))
            })
    }
}

#[cfg(any(test, feature = "egui"))]
impl super::DiagnosticsList {
    pub(crate) fn header_options(&self) -> (super::DiagnosticsGroupBy, bool) {
        (self.options.group_by, !self.scopes.is_empty())
    }

    pub(crate) fn selected_scope(&self) -> Option<&super::DiagnosticScopeKey> {
        self.state.selected_scope_key.as_ref()
    }

    pub(crate) fn retain_projection_state(&mut self, previous: &Self) {
        if let Some(key) = &previous.state.selected_scope_key
            && self.scopes.iter().any(|scope| scope.key == *key)
        {
            self.state.selected_scope_key = Some(key.clone());
        }
        /* WHY: 一時的に別の範囲に隠れているグループも、一覧から消えるまでは保持する。 */
        if previous.state.collapsed_group_keys.is_empty() {
            return;
        }
        self.state.collapsed_group_keys = self
            .items
            .iter()
            .map(|item| super::planner::item_group_id(item, self.options.group_by))
            .filter(|id| previous.state.collapsed_group_keys.contains(id))
            .collect();
    }
}
