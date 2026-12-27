use super::*;

#[test]
fn legacy_option_fallbacks_and_remaining_variants_are_total() {
    let mut props = UiProps::new("legacy", "legacy-options".into());
    props.theme_id = "theme".to_string();
    assert_eq!("theme", option_value("unknown", &props));
    assert_eq!(
        "changed",
        props_with_option(&props, "unknown", "changed").theme_id
    );
    assert_eq!(
        UiAnimationState::Idle,
        props_with_option(&props, "loading.animation_state", "unknown")
            .loading_indicator
            .animation_state
    );
    assert_eq!(
        UiVariant::Plain,
        props_with_option(&props, "variant", "unknown").variant
    );
    assert_eq!(
        UiTone::Neutral,
        props_with_option(&props, "tone", "unknown").tone
    );

    assert_eq!("0", changed_usize("1"));
    assert_eq!("64", changed_u8("1"));
    assert_eq!(
        "configured",
        alternate_text("other", "configured", "replacement")
    );
    assert_eq!(UiSize::Large, size("large"));
    assert_eq!(UiSize::XLarge, size("x-large"));
    assert_eq!(UiSize::Medium, size("medium"));
    assert_eq!(UiSize::Medium, size("unknown"));

    let placement = props_with_option(&props, "context_menu.placement", "AboveEnd");
    assert_eq!(
        katana_ui_core::render_model::UiContextMenuPlacement::AboveEnd,
        placement.context_menu.placement_used
    );
}

#[test]
fn typed_options_round_trip_their_serialized_variants() {
    let mut props = UiProps::new("legacy", "legacy-options".into());
    props.context_menu.items.clear();
    let empty = props_with_option(&props, "context_menu.item_kind", "Radio");
    assert!(empty.context_menu.items.is_empty());
    for (name, value, expected) in [
        ("loading.animation_state", "Running", "Running"),
        ("chip.variant", "Text", "Text"),
        ("chip.variant", "Icon", "Icon"),
        ("chip.variant", "IconText", "IconText"),
        ("chip.tone", "Accent", "Accent"),
        ("chip.tone", "Success", "Success"),
        ("chip.tone", "Warning", "Warning"),
        ("chip.size", "x-small", "XSmall"),
        ("context_menu.placement", "AboveStart", "AboveStart"),
        ("context_menu.placement", "LeftStart", "LeftStart"),
        ("context_menu.placement", "RightStart", "RightStart"),
        ("context_menu.placement", "BelowEnd", "BelowEnd"),
    ] {
        let next = props_with_option(&props, name, value);
        assert_eq!(option_value(name, &next), expected, "{name}");
    }
}

#[test]
fn legacy_value_resolution_changes_each_supported_value_type() {
    let configured = [
        ("bool", "true", "false"),
        ("usize", "0", "1"),
        ("u8", "64", "80"),
        ("ThemeId", "dark", "light"),
        ("UiVariant", "Icon", "Outline"),
        ("UiTone", "Danger", "Success"),
        ("AnimationState", "Paused", "Running"),
        ("TriggerSize", "large", "small"),
        ("Ratio", "0.64", "0.42"),
        ("DiffMode", "Split", "Inline"),
    ];
    for (value_type, before, replacement) in configured {
        assert_eq!(
            replacement,
            super::resolved_after_value("option", value_type, before, before)
        );
    }
    assert_eq!(
        "configured",
        super::resolved_after_value("option", "bool", "configured", "before")
    );
    assert_eq!(
        "configured-override",
        super::resolved_after_value("option", "unknown", "configured", "configured")
    );
}
