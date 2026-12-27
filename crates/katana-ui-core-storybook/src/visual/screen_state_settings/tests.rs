use super::{format_setting_action, format_setting_event};

#[test]
fn setting_actions_cover_common_and_namespaced_contracts() {
    for (option, expected) in [
        (
            "text_area.horizontal_scrollbar_visible",
            "settings_text_area_horizontal_scrollbar_visible",
        ),
        ("toolbar.action_a11y", "settings_toolbar_action_a11y"),
        ("active_panel", "settings_active_panel"),
        ("active_tab_id", "settings_active_tab_id"),
        ("breadcrumb.current", "settings_breadcrumb_option"),
        ("tabs.active", "settings_tabs_option"),
        ("window_control.position", "settings_window_control_option"),
    ] {
        assert_eq!(expected, format_setting_action(option), "{option}");
    }
}

#[test]
fn setting_events_follow_the_contract_group_for_each_state_family() {
    for (page, expected) in [
        ("button", "button_settings_changed"),
        ("tabs", "tabs_settings_changed"),
        ("spinner", "atom_settings_changed"),
        ("selection-list", "selection_settings_changed"),
        ("modal-overlay", "overlay_settings_changed"),
        ("breadcrumb", "surface_settings_changed"),
        ("startup-state-panel", "runtime_settings_changed"),
        ("diagnostics-list", "molecule_settings_changed"),
        ("split-pane", "layout_settings_changed"),
    ] {
        assert_eq!(expected, format_setting_event(page), "{page}");
    }
}

#[test]
fn unknown_page_and_namespace_use_component_fallbacks() {
    assert_eq!(
        "component_settings_changed",
        format_setting_event("unknown")
    );
    assert_eq!(
        "settings_option_changed",
        format_setting_action("unknown.option")
    );
}

#[test]
fn specific_actions_take_precedence_over_namespace_defaults() {
    for name in [
        "action",
        "button",
        "color",
        "drag",
        "interaction",
        "text_area",
        "array",
        "tabs",
    ] {
        assert_eq!(
            format_setting_action(&format!("{name}.custom")),
            format!("settings_{name}_option")
        );
    }
    assert_eq!(
        format_setting_action("color_swatch.selected_color"),
        "settings_color_value"
    );
    assert_eq!(
        format_setting_action("layout.align"),
        "settings_layout_align"
    );
}

#[test]
fn common_settings_keep_their_action_identifiers() {
    for name in [
        "action",
        "alignment",
        "checked",
        "focus",
        "gap",
        "horizontal_scroll",
        "placement",
        "scrollbar_visibility",
        "size",
        "status",
        "trigger",
        "variant",
        "vertical_scroll",
        "viewport",
        "visible",
        "width",
        "z-index",
        "tab-index",
        "label",
        "line",
        "nested_state",
        "node_marker",
        "open",
        "overflow",
        "select",
        "selected",
        "severity",
        "tone",
        "border",
        "axis",
        "children",
        "context_menu",
        "density",
        "dismiss",
        "duration",
        "focusable",
        "height",
    ] {
        assert_eq!(
            format_setting_action(name),
            format!("settings_{}", name.replace('-', "_"))
        );
    }
}

#[test]
fn breadcrumb_setting_updates_selection_and_revision() {
    use crate::visual::screen_state::StorybookScreenState;
    use crate::visual::storybook_ui_option_contract::StorybookUiOptionContract;
    let mut state = StorybookScreenState::default();
    for (index, after) in ["0", "1", "2"].into_iter().enumerate() {
        let revision = state.settings_revision;
        let option = StorybookUiOptionContract::new("interaction.selected_index", "2", after);
        assert!(state.apply_breadcrumb_contract_setting(option));
        assert_eq!(state.breadcrumb_selected_index, index);
        assert_eq!(state.settings_revision, revision + 1);
    }
}
