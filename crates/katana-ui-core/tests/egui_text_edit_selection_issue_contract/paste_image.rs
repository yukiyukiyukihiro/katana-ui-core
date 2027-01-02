use super::*;
use std::sync::Arc;

#[test]
fn paste_image_rejects_unfocused_and_readonly_surfaces_without_replay()
-> Result<(), Box<dyn std::error::Error>> {
    for (readonly, focused) in [(false, false), (false, true), (true, true)] {
        let context = egui::Context::default();
        let mut adapter = EguiTextSurfaceAdapter::new(PlatformTextRasterConfig::default());
        let mut surface = super::surface("seed");
        if readonly {
            let mut presentation = TextSurfacePresentation::from_props(surface.props());
            presentation.readonly = true;
            let _ = surface.synchronize_presentation(presentation);
        }
        if focused {
            let _ = surface.apply_action(TextSurfaceAction::SetFocus(true));
        }
        let _ = surface.apply_action(TextSurfaceAction::TextArea(TextAreaAction::Select(
            TextAreaSelection { start: 0, end: 4 },
        )));
        let _ = super::frame(&context, &mut adapter, &mut surface, Vec::new())?;
        let image = egui::ColorImage::from_rgba_unmultiplied([2, 1], &[0; 8]);
        let first = super::frame(
            &context,
            &mut adapter,
            &mut surface,
            vec![egui::Event::PasteImage(Arc::new(image))],
        )?;
        let second = super::frame(&context, &mut adapter, &mut surface, Vec::new())?;
        assert_eq!(surface.state().text_area.value, "seed");
        assert_eq!(
            (
                surface.state().text_area.selection.start,
                surface.state().text_area.selection.end
            ),
            (0, 4)
        );
        let requests = first
            .events
            .iter()
            .chain(second.events.iter())
            .filter(|event| {
                matches!(
                    event,
                    TextSurfaceEvent::ClipboardRequested {
                        operation: TextSurfaceClipboardOperation::Paste,
                        selection_start: 0,
                        selection_end: 4
                    }
                )
            })
            .count();
        assert_eq!(requests, usize::from(focused && !readonly));
    }
    Ok(())
}

#[test]
fn empty_text_paste_is_distinct_and_still_notifies_once() -> Result<(), Box<dyn std::error::Error>>
{
    let context = egui::Context::default();
    let mut adapter = EguiTextSurfaceAdapter::new(PlatformTextRasterConfig::default());
    let mut surface = super::surface("seed");
    let _ = surface.apply_action(TextSurfaceAction::SetFocus(true));
    let _ = surface.apply_action(TextSurfaceAction::TextArea(TextAreaAction::Select(
        TextAreaSelection { start: 0, end: 4 },
    )));
    let _ = super::frame(&context, &mut adapter, &mut surface, Vec::new())?;
    let output = super::frame(
        &context,
        &mut adapter,
        &mut surface,
        vec![egui::Event::Paste(String::new())],
    )?;
    assert_eq!(surface.state().text_area.value, "seed");
    assert_eq!(
        output
            .events
            .iter()
            .filter(|event| matches!(
                event,
                TextSurfaceEvent::ClipboardRequested {
                    operation: TextSurfaceClipboardOperation::Paste,
                    selection_start: 0,
                    selection_end: 4
                }
            ))
            .count(),
        1
    );
    Ok(())
}
