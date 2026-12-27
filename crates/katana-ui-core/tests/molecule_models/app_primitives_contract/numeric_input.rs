use super::*;
use katana_ui_core::interaction::UiActionResult;

fn assert_rejected(result: &UiActionResult) {
    assert!(result.handled);
    assert_eq!(result.before, result.after);
    assert_eq!(result.callback_log.len(), 1);
    let log = &result.callback_log[0];
    assert_eq!(log.target, result.target);
    assert_eq!(log.before, log.after);
    assert!(log.action.starts_with("set_value_rejected: "));
    assert!(!log.action.contains("private-input"));
}

#[test]
fn invalid_width_never_publishes_a_width_change() {
    let mut sidebar = CollapsibleSidebar::new(
        "Tools",
        ResizableWidth {
            min: 100,
            max: 300,
            current: 200,
            persist_id: "tools".into(),
        },
    );
    let id = sidebar.state_id().clone();
    for invalid in ["", "-1", "private-input", "65536"] {
        assert!(
            sidebar
                .apply_action(&UiAction::set_value(id.clone(), "270"))
                .handled
        );
        let result = sidebar.apply_action(&UiAction::set_value(id.clone(), invalid));
        assert_rejected(&result);
        assert_eq!(sidebar.width(), 270);
        assert_eq!(sidebar.last_event(), &SidebarEvent::None);
    }
}

#[test]
fn invalid_offset_never_publishes_a_scroll() {
    let mut list = VirtualizedList::new(
        "Rows",
        VirtualizationConfig {
            enabled: true,
            total_count: 200,
            viewport_offset: 0,
            viewport_height: 120,
            overscan: 1,
            row_height_provider: RowHeightProvider::Fixed { height: 30 },
            keep_focused_in_window: false,
            focused_index: None,
        },
    );
    let id = list.state_id().clone();
    for invalid in ["", "-1", "private-input", "4294967296"] {
        assert!(
            list.apply_action(&UiAction::set_value(id.clone(), "360"))
                .handled
        );
        let range = list.visible_range();
        let result = list.apply_action(&UiAction::set_value(id.clone(), invalid));
        assert_rejected(&result);
        assert_eq!(list.visible_range(), range);
        assert_eq!(list.last_event(), &VirtualizedEvent::None);
    }
}
