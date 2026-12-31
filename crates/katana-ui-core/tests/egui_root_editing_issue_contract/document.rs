use super::*;
use katana_ui_core::atom::{TextAreaNewlineKey, TextAreaSubmitKey};

pub(super) fn assert_final_edit(events: &[TextSurfaceEvent], value: &str, caret: usize) {
    let edits: Vec<_> = events
        .iter()
        .filter(|event| {
            matches!(
                event,
                TextSurfaceEvent::TextArea(TextAreaEvent::Change(_) | TextAreaEvent::Submit(_))
                    | TextSurfaceEvent::SelectionChanged { .. }
                    | TextSurfaceEvent::KeyValidationFailed { .. }
            )
        })
        .collect();
    assert_eq!(
        edits,
        [
            &TextSurfaceEvent::TextArea(TextAreaEvent::Change(value.to_owned())),
            &TextSurfaceEvent::SelectionChanged {
                selection_start: caret,
                selection_end: caret
            },
        ]
    );
}

#[test]
fn home_then_forward_delete_reports_the_unchanged_selection_after_change() {
    let mut fixture = Fixture::new("seed", (0, 4));
    let home = fixture.frame(key(egui::Key::Home));
    assert!(home.contains(&TextSurfaceEvent::SelectionChanged {
        selection_start: 0,
        selection_end: 0,
    }));
    let deleted = fixture.frame_with_discard(key(egui::Key::Delete));
    assert_final_edit(&deleted, "eed", 0);
    assert!(fixture.frame(Vec::new()).is_empty());
}

#[test]
fn replacement_and_ime_commit_report_the_final_utf8_range_once() {
    for ime in [false, true] {
        let mut fixture = Fixture::new("日旧", (3, 6));
        let input = if ime {
            let started = fixture.frame(vec![preedit("しん")]);
            assert!(changed_values(&started).is_empty());
            egui::Event::Ime(egui::ImeEvent::Commit("新".into()))
        } else {
            egui::Event::Text("新".into())
        };
        let edits = fixture.frame_with_discard(vec![input]);
        assert_final_edit(&edits, "日新", "日新".len());
        assert!(fixture.frame(Vec::new()).is_empty());
    }
}

fn document(value: &str) -> EguiTextCommandSurfacePresentation {
    let area = TextArea::new("Document")
        .value(value)
        .submit_key(TextAreaSubmitKey::Disabled)
        .newline_key(TextAreaNewlineKey::EnterOrShiftEnter);
    let props = TextSurfaceProps::new(area, Vec::new(), TextSurfaceViewport::new(0, 0, 1280, 720));
    let mut projection = presentation("document", value, (0, value.len()));
    projection.text.input_policy = TextSurfacePresentation::from_props(&props).input_policy;
    projection
}

fn enter(shift: bool) -> Vec<egui::Event> {
    let modifiers = egui::Modifiers {
        shift,
        ..egui::Modifiers::NONE
    };
    let mut events = vec![egui::Event::ModifiersChanged(modifiers)];
    events.extend([true, false].map(|pressed| egui::Event::Key {
        key: egui::Key::Enter,
        physical_key: Some(egui::Key::Enter),
        pressed,
        repeat: false,
        modifiers,
    }));
    events
}

#[test]
fn both_document_newlines_survive_retention_and_reprojection() {
    for shift in [false, true] {
        let mut fixture = Fixture::from_presentation(document("seed"));
        assert_final_edit(&fixture.frame(enter(shift)), "\n", 1);
        assert!(fixture.frame(Vec::new()).is_empty());
        fixture
            .root
            .synchronize_with_lease(lease(2, document("更新"), fixture.events.clone()))
            .expect("synchronize document");
        fixture.frame(Vec::new());
        assert_final_edit(&fixture.frame_with_discard(enter(!shift)), "\n", 1);
        assert!(fixture.frame(Vec::new()).is_empty());
    }
}

#[test]
fn readonly_document_blocks_both_newlines_without_submitting() {
    let mut initial = document("seed");
    initial.text.readonly = true;
    let mut fixture = Fixture::from_presentation(initial);
    for shift in [false, true] {
        let events = fixture.frame(enter(shift));
        assert!(!events.iter().any(|event| matches!(
            event,
            TextSurfaceEvent::TextArea(TextAreaEvent::Change(_) | TextAreaEvent::Submit(_))
                | TextSurfaceEvent::SelectionChanged { .. }
                | TextSurfaceEvent::KeyValidationFailed { .. }
        )));
        assert_eq!(fixture.last_value.as_deref(), Some("seed"));
    }
}
