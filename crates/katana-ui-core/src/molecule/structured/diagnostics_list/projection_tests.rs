use super::*;

fn list(scope: &str, key: &str, display: &str) -> DiagnosticsList {
    DiagnosticsList::new("Issues")
        .option(DiagnosticsListOptions {
            group_by: DiagnosticsGroupBy::Location,
            ..Default::default()
        })
        .scope("base", "Base", "Base")
        .scope(scope, "Second", "Second")
        .item(
            DiagnosticItem::new(
                "x",
                DiagnosticSeverity::Error,
                "row",
                DiagnosticLocation::new(display, 1, 1).file_group_key(key),
            )
            .scope(scope),
        )
}

#[test]
fn diagnostics_projection_keeps_only_surviving_ids_without_copying_selection() {
    let mut old = list("other", "id", "Same");
    old.apply_action(DiagnosticsListAction::SelectScope(DiagnosticScopeKey::new(
        "other",
    )));
    old.apply_action(DiagnosticsListAction::Select(DiagnosticId::new("x")));
    old.apply_action(DiagnosticsListAction::CollapseVisibleGroups);
    let collapsed = old.state.collapsed_group_keys.clone();
    assert_eq!(collapsed.len(), 1);
    for (scope, key, label) in [
        ("other", "id", "Renamed"),
        ("other", "different", "Same"),
        ("new", "id", "Same"),
    ] {
        let mut next = list(scope, key, label);
        let initial = next.selected_scope().cloned();
        next.retain_projection_state(&old);
        assert_eq!(next.header_options(), (DiagnosticsGroupBy::Location, true));
        assert_eq!(
            next.selected_scope(),
            if scope == "other" {
                old.selected_scope()
            } else {
                initial.as_ref()
            }
        );
        assert_eq!(next.state.collapsed_group_keys == collapsed, key == "id");
        assert!(next.state.selected_id.is_none());
        let snapshot = next.render_snapshot();
        assert_eq!(
            snapshot.visible_items().count(),
            snapshot.visible.visible_ids.len()
        );
        if key == "different" {
            let mut restored = list("other", "id", "Same");
            restored.retain_projection_state(&next);
            assert!(restored.state.collapsed_group_keys.is_empty());
        }
    }
    let empty = DiagnosticsList::new("empty");
    old.retain_projection_state(&empty);
    assert_eq!(old.state.collapsed_group_keys, collapsed);
}
