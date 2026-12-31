use katana_ui_core::{
    atom::{
        TextArea, TextAreaEvent, TextAreaKeyChord, TextAreaNewlineKey, TextAreaSubmitKey,
        TextAreaValidationError,
    },
    render_model::UiTextSpan,
    text_surface::{TextSurfacePresentation, TextSurfaceProps, TextSurfaceViewport},
};

#[test]
fn legacy_controlled_presentation_without_input_policy_keeps_default_enter_behavior()
-> Result<(), Box<dyn std::error::Error>> {
    let props = TextSurfaceProps::new(
        TextArea::new("legacy").value("body"),
        Vec::<UiTextSpan>::new(),
        TextSurfaceViewport::new(0, 0, 320, 180),
    );
    let presentation = TextSurfacePresentation::from_props(&props);
    let mut wire = serde_json::to_value(&presentation)?;
    wire.as_object_mut()
        .ok_or("presentation object missing")?
        .remove("input_policy");
    let decoded: TextSurfacePresentation = serde_json::from_value(wire)?;
    assert_eq!(decoded.input_policy.submit_key, TextAreaSubmitKey::Enter);
    assert_eq!(
        decoded.input_policy.newline_key,
        TextAreaNewlineKey::ShiftEnter
    );
    assert_eq!(decoded.value, presentation.value);
    Ok(())
}

#[test]
fn enter_or_shift_enter_inserts_newline_for_both_chords() -> Result<(), TextAreaValidationError> {
    let mut text_area = TextArea::new("both")
        .submit_key(TextAreaSubmitKey::Disabled)
        .newline_key(TextAreaNewlineKey::EnterOrShiftEnter);

    for chord in [TextAreaKeyChord::enter(), TextAreaKeyChord::shift_enter()] {
        let outcome = text_area.handle_key(chord)?;
        assert!(outcome.handled);
        assert!(outcome.events.contains(&TextAreaEvent::InsertNewline));
    }
    assert_eq!("\n\n", text_area.state().value);
    Ok(())
}

#[test]
fn enter_or_shift_enter_conflicts_with_enter_submit_but_coexists_with_mod_enter()
-> Result<(), TextAreaValidationError> {
    let conflict = TextArea::new("conflict")
        .submit_key(TextAreaSubmitKey::Enter)
        .newline_key(TextAreaNewlineKey::EnterOrShiftEnter);
    assert_eq!(
        Err(TextAreaValidationError::ConflictingKeyBindings),
        conflict.validate()
    );

    let mut mod_enter = TextArea::new("mod")
        .submit_key(TextAreaSubmitKey::ModEnter)
        .newline_key(TextAreaNewlineKey::EnterOrShiftEnter);
    let submitted = mod_enter.handle_key(TextAreaKeyChord::mod_enter())?;
    assert!(
        submitted
            .events
            .contains(&TextAreaEvent::Submit(String::new()))
    );
    let unbound = mod_enter.handle_key(TextAreaKeyChord {
        key: katana_ui_core::atom::TextAreaKey::Enter,
        shift: true,
        primary_modifier: true,
    })?;
    assert!(!unbound.handled);
    Ok(())
}

#[test]
fn single_newline_keys_ignore_the_other_chord() -> Result<(), TextAreaValidationError> {
    for newline_key in [TextAreaNewlineKey::Enter, TextAreaNewlineKey::ShiftEnter] {
        let mut text_area = TextArea::new("single")
            .submit_key(TextAreaSubmitKey::Disabled)
            .newline_key(newline_key);
        let opposite = if newline_key == TextAreaNewlineKey::Enter {
            TextAreaKeyChord::shift_enter()
        } else {
            TextAreaKeyChord::enter()
        };
        assert!(!text_area.handle_key(opposite)?.handled);
        assert_eq!("", text_area.state().value);
    }
    Ok(())
}

#[test]
fn enter_or_shift_enter_survives_controlled_presentation_serde_round_trip()
-> Result<(), Box<dyn std::error::Error>> {
    let props = TextSurfaceProps::new(
        TextArea::new("both")
            .submit_key(TextAreaSubmitKey::Disabled)
            .newline_key(TextAreaNewlineKey::EnterOrShiftEnter),
        Vec::<UiTextSpan>::new(),
        TextSurfaceViewport::new(0, 0, 320, 180),
    );
    let presentation = TextSurfacePresentation::from_props(&props);
    let decoded: TextSurfacePresentation =
        serde_json::from_value(serde_json::to_value(&presentation)?)?;
    assert_eq!(
        decoded.input_policy.newline_key,
        TextAreaNewlineKey::EnterOrShiftEnter
    );
    Ok(())
}
