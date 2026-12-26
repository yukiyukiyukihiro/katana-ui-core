use super::{StorybookUiOptionContract, semantic_setting_state};

#[test]
fn semantic_state_preserves_layout_and_live_component_effects() {
    for (page, setting, expected) in [
        (
            "progress-bar",
            "progress.percent",
            "progress_bar.percent=82",
        ),
        ("align-center", "axis", "align_center.axis=y"),
        ("dynamic-array-editor", "array.rows", "array.rows=3"),
        (
            "drag-and-drop",
            "drag.accept_policy",
            "drag.accept_policy=move",
        ),
    ] {
        let option = StorybookUiOptionContract::new(setting, "before", "after");
        assert_eq!(
            expected,
            semantic_setting_state(page, option),
            "{page}:{setting}"
        );
    }
}

#[test]
fn unknown_page_preserves_the_setting_name() {
    let option = StorybookUiOptionContract::new("custom.setting", "before", "after");
    assert_eq!("custom.setting", semantic_setting_state("unknown", option));
}
