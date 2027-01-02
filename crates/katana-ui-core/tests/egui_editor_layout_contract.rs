#![cfg(feature = "egui")]

#[path = "egui_editor_layout_contract/support.rs"]
mod support;
use egui::{Event, Key, vec2};
use katana_ui_core::egui::text_command_surface::{
    EditorSplitAxis::*, EditorViewportInput::*, EditorViewportLayoutMode::*,
};
use support::*;

#[test]
fn both_axes_orders_and_limits_partition_the_editor_at_each_size() {
    let ctx = egui::Context::default();
    let mut r = root(view());
    let mut revision = 1;
    for invalid in [0, 9, 91, 100] {
        assert!(view().with_split_ratio_percent(invalid).is_err());
    }
    for size in [vec2(1000., 700.), vec2(700., 1000.), vec2(1200., 720.)] {
        for (axis, preview_first) in [
            (Horizontal, false),
            (Horizontal, true),
            (Vertical, false),
            (Vertical, true),
        ] {
            let d = usize::from(axis == Vertical);
            for ratio in [10, 35, 50, 90] {
                revision += 1;
                let v = view()
                    .with_layout(Split {
                        axis,
                        preview_first,
                    })
                    .with_split_ratio_percent(ratio)
                    .unwrap();
                r.synchronize_with_lease(lease(revision, v)).unwrap();
                let (f, out) = run(&ctx, &mut r, size, vec![], false);
                check_partition(&f, &out, size, d, ratio, preview_first);
            }
        }
    }
}
fn check_partition(
    f: &Frame,
    out: &egui::FullOutput,
    size: egui::Vec2,
    d: usize,
    ratio: u8,
    preview_first: bool,
) {
    let s = f.editor_viewport();
    let (doc, handle, preview) = (s.document.unwrap(), s.handle.unwrap(), s.preview.unwrap());
    assert_eq!(s.document_ratio_percent, Some(ratio));
    assert_eq!(s.split_change, None);
    let (a, b) = if preview_first {
        (preview, doc)
    } else {
        (doc, preview)
    };
    assert_eq!(a.min, egui::Pos2::ZERO);
    assert_eq!(b.max.to_vec2(), size);
    assert_eq!(a.max[d], handle.min[d]);
    assert_eq!(handle.max[d], b.min[d]);
    assert_eq!(handle.size()[d], 6.);
    assert!((doc.size()[d] - (size[d] - 6.) * f32::from(ratio) / 100.).abs() < 0.001);
    for (name, rect) in [("Editor split", handle), ("Preview", preview)] {
        let n = node(out, name).1.bounds().unwrap();
        for (actual, expected) in [
            (n.x0, rect.left()),
            (n.x1, rect.right()),
            (n.y0, rect.top()),
            (n.y1, rect.bottom()),
        ] {
            assert!((actual as f32 - expected).abs() <= 1.);
        }
    }
    assert!(out.shapes.iter().any(|shape| shape.clip_rect == preview));
}

#[test]
fn reversed_vertical_drag_and_keyboard_resize_once_across_discard() {
    let ctx = egui::Context::default();
    let mut r = root(view().with_layout(Split {
        axis: Vertical,
        preview_first: true,
    }));
    let size = vec2(800., 606.);
    let mut frame = |events, discard| run(&ctx, &mut r, size, events, discard).0.editor_viewport();
    let p = frame(vec![], false).handle.unwrap().center();
    frame(vec![Event::PointerMoved(p), pointer(p, true)], false);
    let end = p + vec2(0., 60.);
    let drag = frame(vec![Event::PointerMoved(end)], true);
    assert_eq!(drag.document_ratio_percent, Some(40));
    assert_eq!(drag.split_change, Some(User));
    assert_eq!(drag.handle.unwrap().center(), end);
    for dy in [1., 2., 3., 4., 5., 6.] {
        frame(vec![Event::PointerMoved(end + vec2(0., dy))], false);
    }
    assert_eq!(
        frame(vec![Event::PointerMoved(end + vec2(0., 6.))], false).document_ratio_percent,
        Some(39)
    );
    frame(vec![pointer(end + vec2(0., 6.), false)], false);
    let changed = frame(vec![key(Key::ArrowUp)], true);
    assert_eq!(changed.document_ratio_percent, Some(40));
    assert_eq!(changed.split_change, Some(User));
    assert_eq!(frame(vec![], false).split_change, None);
}

#[test]
fn preview_only_never_edits_document_and_document_only_hides_image() {
    let ctx = egui::Context::default();
    let mut r = root(view().with_layout(PreviewOnly));
    let size = vec2(700., 1000.);
    let (f, out) = run(
        &ctx,
        &mut r,
        size,
        vec![Event::Text("discard".into())],
        false,
    );
    let s = f.editor_viewport();
    assert_eq!(s.document, None);
    assert_eq!(s.preview.unwrap().size(), size);
    assert_eq!(s.handle, None);
    assert!(
        out.platform_output
            .accesskit_update
            .unwrap()
            .nodes
            .iter()
            .all(|(_, n)| n.role() != egui::accesskit::Role::MultilineTextInput)
    );
    let mut forward = Forwarder::default();
    f.forward_events_once(&mut forward).unwrap();
    assert!(forward.0.is_empty());
    r.synchronize_with_lease(lease(2, view().with_layout(DocumentOnly)))
        .unwrap();
    let (f, out) = run(&ctx, &mut r, size, vec![], false);
    let s = f.editor_viewport();
    assert_eq!(s.document.unwrap().size(), size);
    assert_eq!((s.preview, s.handle), (None, None));
    assert!(
        out.platform_output
            .accesskit_update
            .unwrap()
            .nodes
            .iter()
            .all(|(_, n)| n.label() != Some("Preview"))
    );
}
