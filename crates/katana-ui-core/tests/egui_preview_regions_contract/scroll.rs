use super::*;
use katana_ui_core::render_model::UiImageSurfaceProps;

fn scrolling(log: &Log, offset: u32) -> View {
    let item = PreviewRegion::new(
        "anchor",
        egui::Rect::from_min_size(pos2(4., 200.), vec2(20., 40.)),
        "anchor",
        "",
    )
    .action(NavigationTarget::new("current"));
    let lease =
        PreviewRegionsProjectionLease::new(vec2(400., 1000.), vec![item], Port(log.clone()));
    View::new(UiImageSurfaceProps::new("scroll", 400, 1000, vec![255; 1600000]).unwrap())
        .with_scrollable_preview(100)
        .with_preview_scroll_offset(offset)
        .with_regions(lease)
}
#[test]
fn host_scroll_then_user_wheel_moves_clipped_region_without_repeating_or_echoing() {
    let ctx = egui::Context::default();
    let log = Log::default();
    let size = vec2(406., 200.);
    let mut r = root(scrolling(&log, 105));
    let (f, out) = run(&ctx, &mut r, size, vec![], true);
    let s = f.editor_viewport();
    assert_eq!(s.preview_scroll_y, Some(105.));
    assert_eq!(s.preview_scroll_change, Some(EditorViewportInput::Host));
    let b = node(&out, "anchor").1.bounds().unwrap();
    assert_eq!((b.x0, b.y0, b.x1, b.y1), (208., 0., 218., 15.));
    run(&ctx, &mut r, size, click(pos2(210., 12.)), true)
        .0
        .forward_events_once(&mut Forwarder::default())
        .unwrap();
    assert_eq!(log.take(), ["current"]);
    let wheel = Event::MouseWheel {
        unit: egui::MouseWheelUnit::Point,
        phase: egui::TouchPhase::Move,
        source: egui::MouseWheelSource::Wheel,
        delta: vec2(0., -10.),
        modifiers: egui::Modifiers::NONE,
    };
    let (f, out) = run(&ctx, &mut r, size, vec![wheel], true);
    let s = f.editor_viewport();
    assert_eq!(s.preview_scroll_y, Some(115.));
    assert_eq!(s.preview_scroll_change, Some(EditorViewportInput::User));
    assert_eq!(s.document_scroll_change, None);
    assert_eq!(node(&out, "anchor").1.bounds().unwrap().y1, 5.);
    run(&ctx, &mut r, size, click(pos2(210., 12.)), true)
        .0
        .forward_events_once(&mut Forwarder::default())
        .unwrap();
    assert!(log.borrow().is_empty());
    r.synchronize_with_lease(lease(2, scrolling(&log, 115)))
        .unwrap();
    let s = run(&ctx, &mut r, size, vec![], false).0.editor_viewport();
    assert_eq!(s.preview_scroll_y, Some(115.));
    assert_eq!(s.preview_scroll_change, None);
    r.synchronize_with_lease(lease(3, scrolling(&log, 2000)))
        .unwrap();
    let (f, out) = run(&ctx, &mut r, size, vec![], false);
    assert_eq!(f.editor_viewport().preview_scroll_y, Some(300.));
    assert!(
        out.platform_output
            .accesskit_update
            .unwrap()
            .nodes
            .iter()
            .all(|(_, n)| n.label() != Some("anchor"))
    );
}

#[test]
fn invalid_coordinates_expose_no_interactive_target() {
    let ctx = egui::Context::default();
    for dim in [0., f32::NAN, 100.] {
        let invalid = PreviewRegion::new("invalid", egui::Rect::EVERYTHING, "bad", "bad")
            .action(NavigationTarget::new("bad"));
        let regions = PreviewRegionsProjectionLease::new(
            vec2(dim, 100.),
            vec![invalid],
            Port(Log::default()),
        );
        let mut r = root(view().with_regions(regions));
        let (_, out) = run(&ctx, &mut r, vec2(700., 350.), vec![], false);
        assert!(
            out.platform_output
                .accesskit_update
                .unwrap()
                .nodes
                .iter()
                .all(|(_, n)| n.label() != Some("bad"))
        );
    }
}

#[test]
fn scrolled_region_tracks_reversed_axes_and_rejects_previous_generation() {
    use EditorSplitAxis::{Horizontal, Vertical};
    let ctx = egui::Context::default();
    let log = Log::default();
    let mut r = root(view());
    let mut revision = 1;
    let mut previous = None;
    for (axis, preview_first) in [
        (Horizontal, false),
        (Vertical, true),
        (Vertical, false),
        (Horizontal, true),
    ] {
        revision += 1;
        let size = if axis == Vertical {
            vec2(200., 406.)
        } else {
            vec2(406., 200.)
        };
        let v = scrolling(&log, 105).with_layout(EditorViewportLayoutMode::Split {
            axis,
            preview_first,
        });
        r.synchronize_with_lease(lease(revision, v)).unwrap();
        let (f, out) = run(&ctx, &mut r, size, vec![], false);
        let preview = f.editor_viewport().preview.unwrap();
        let (id, child) = node(&out, "anchor");
        let b = child.bounds().unwrap();
        let visible = egui::Rect::from_min_size(preview.min + vec2(2., 0.), vec2(10., 15.));
        assert_eq!(pos2(b.x0 as f32, b.y0 as f32), visible.min);
        assert_eq!(pos2(b.x1 as f32, b.y1 as f32), visible.max);
        assert!(out.shapes.iter().any(|shape| shape.clip_rect == preview));
        let mut dispatch = |events| {
            let (frame, _) = run(&ctx, &mut r, size, events, true);
            assert!(log.borrow().is_empty());
            frame
                .forward_events_once(&mut Forwarder::default())
                .unwrap();
            assert!(
                frame
                    .forward_events_once(&mut Forwarder::default())
                    .is_err()
            );
            log.take()
        };
        assert_eq!(dispatch(click(visible.center())), ["current"]);
        assert_eq!(dispatch(vec![request(id, Action::Click)]), ["current"]);
        assert!(dispatch(click(visible.center() - vec2(0., 12.))).is_empty());
        if let Some(old) = previous.replace(id) {
            assert_ne!(old, id);
            assert!(dispatch(vec![request(old, Action::Click)]).is_empty());
        }
    }
}

#[test]
fn line_page_and_unrelated_accessibility_inputs_use_the_visible_pane() {
    let ctx = egui::Context::default();
    let size = vec2(406., 200.);
    let mut r = root(scrolling(&Log::default(), 0));
    let (_, out) = run(&ctx, &mut r, size, vec![], false);
    let id = node(&out, "Preview scroll").0;
    let (ignored, _) = run(&ctx, &mut r, size, vec![request(id, Action::Click)], false);
    assert_eq!(ignored.preview_scroll_offset(), Some(0.));
    for (unit, expected) in [
        (egui::MouseWheelUnit::Line, 100.),
        (egui::MouseWheelUnit::Page, 300.),
    ] {
        let wheel = Event::MouseWheel {
            unit,
            phase: egui::TouchPhase::Move,
            source: egui::MouseWheelSource::Wheel,
            delta: vec2(0., -1.),
            modifiers: egui::Modifiers::NONE,
        };
        let (f, _) = run(
            &ctx,
            &mut r,
            size,
            vec![Event::PointerMoved(pos2(210., 12.)), wheel],
            false,
        );
        assert_eq!(f.preview_scroll_offset(), Some(expected));
    }
    let mut short = root(view().with_scrollable_preview(50));
    let (_, out) = run(&ctx, &mut short, size, vec![], false);
    assert!(
        !node(&out, "Preview scroll")
            .1
            .supports_action(Action::ScrollDown)
    );
}
