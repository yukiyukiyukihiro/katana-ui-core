use super::*;
use katana_ui_core::egui::text_command_surface::{
    EditorViewportLayoutMode, EditorViewportProjectionLease,
};
use katana_ui_core::render_model::UiImageSurfaceProps;
use katana_ui_core::text_surface::{TextSurfaceClipboardOperation, TextSurfaceHistoryOperation};

#[test]
fn controlled_document_scroll_marks_only_the_host_request() {
    use katana_ui_core::text_surface::{
        TextSurfaceScrollAlignment, TextSurfaceScrollRequest, TextSurfaceScrollRequestToken,
        TextSurfaceScrollTarget,
    };
    let mut doc = presentation("document-a", &"line\n".repeat(90), (0, 0));
    doc.text.scroll_request = Some(TextSurfaceScrollRequest::new(
        TextSurfaceScrollRequestToken::new("sync"),
        TextSurfaceScrollTarget::LogicalRow { logical_row: 60 },
        TextSurfaceScrollAlignment::End,
    ));
    let mut root = EguiTextCommandSurfaceRootFactory::new()
        .retain_with_lease(lease(1, doc, Default::default()))
        .unwrap();
    let context = egui::Context::default();
    let mut frame = || {
        let mut snapshot = None;
        let mut output = context.run_ui(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(800., 240.),
                )),
                ..Default::default()
            },
            |ui| snapshot = Some(root.show(ui).unwrap().editor_viewport()),
        );
        output.textures_delta.clear();
        snapshot.unwrap()
    };
    let initial = frame();
    assert_eq!(
        initial.document_scroll_change,
        Some(katana_ui_core::egui::text_command_surface::EditorViewportInput::Host)
    );
    assert!(initial.document_scroll_y.unwrap() > 0);
    assert_eq!(frame().document_scroll_change, None);
}

fn image() -> egui::Event {
    let image =
        egui::ColorImage::from_rgba_unmultiplied([2, 1], &[0, 0, 0, 255, 255, 255, 255, 255]);
    egui::Event::PasteImage(std::sync::Arc::new(image))
}

#[test]
fn image_requests_selected_range_once_per_confirmed_input() {
    let mut f = Fixture::new("seed", (0, 4));
    for (rev, input) in [
        (2, image()),
        (3, egui::Event::Paste(String::new())),
        (4, egui::Event::Paste("body".into())),
    ] {
        let events = f.frame_with_discard(vec![input]);
        assert_eq!(
            events,
            [TextSurfaceEvent::ClipboardRequested {
                operation: TextSurfaceClipboardOperation::Paste,
                selection_start: 0,
                selection_end: 4,
            }]
        );
        assert_eq!(f.last_value.as_deref(), Some("seed"));
        assert_eq!(f.last_selection, Some((0, 4)));
        f.root
            .synchronize_with_lease(lease(
                rev,
                presentation("document-a", "seed", (0, 4)),
                f.events.clone(),
            ))
            .unwrap();
        assert!(f.frame(Vec::new()).is_empty());
    }
}

fn history(pressed: bool) -> egui::Event {
    egui::Event::Key {
        key: egui::Key::Z,
        physical_key: Some(egui::Key::Z),
        pressed,
        repeat: false,
        modifiers: egui::Modifiers::COMMAND,
    }
}

#[test]
fn hidden_document_preserves_the_selection_and_rejects_input_until_remounted() {
    let mut f = Fixture::new("seed", (1, 3));
    let baseline = f.frame(vec![history(true), history(false)]);
    assert!(
        baseline.contains(&TextSurfaceEvent::HistoryRequested(
            TextSurfaceHistoryOperation::Undo
        )),
        "baseline {baseline:?}"
    );
    for (revision, mode) in [
        (2, EditorViewportLayoutMode::PreviewOnly),
        (3, EditorViewportLayoutMode::DocumentOnly),
    ] {
        let viewport = EditorViewportProjectionLease::new(
            UiImageSurfaceProps::new("preview", 1, 1, vec![255; 4]).unwrap(),
        )
        .with_layout(mode);
        let projection = lease(
            revision,
            presentation("document-a", "seed", (1, 3)),
            f.events.clone(),
        )
        .with_editor_viewport(viewport);
        f.root.synchronize_with_lease(projection).unwrap();
        if revision == 2 {
            assert!(
                f.frame(vec![
                    image(),
                    history(true),
                    history(false),
                    egui::Event::Text("bad".into())
                ])
                .is_empty()
            );
        }
    }
    f.frame(vec![]);
    assert_eq!(f.last_value.as_deref(), Some("seed"));
    assert_eq!(f.last_selection, Some((1, 3)));
    let events = f.frame(vec![history(true), history(false)]);
    assert!(
        events.contains(&TextSurfaceEvent::HistoryRequested(
            TextSurfaceHistoryOperation::Undo
        )),
        "{events:?}"
    );
}
