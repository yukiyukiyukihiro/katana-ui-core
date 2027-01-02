use super::*;
use katana_ui_core::render_model::UiImageSurfaceProps;

#[test]
fn back_to_top_button_owns_pointer_over_a_scrolled_region() {
    check_back_to_top(false);
}

#[test]
fn back_to_top_button_owns_space_over_a_scrolled_region() {
    check_back_to_top(true);
}

fn check_back_to_top(keyboard: bool) {
    let ctx = egui::Context::default();
    let log = Log::default();
    let region = PreviewRegion::new(
        "under",
        egui::Rect::from_min_size(pos2(320., 270.), vec2(30., 16.)),
        "under",
        "under",
    )
    .action(NavigationTarget::new("under"));
    let lease =
        PreviewRegionsProjectionLease::new(vec2(400., 500.), vec![region], Port(log.clone()));
    let size = vec2(400., 200.);
    let mut r = root(
        View::new(UiImageSurfaceProps::new("scroll", 400, 500, vec![255; 800000]).unwrap())
            .with_layout(EditorViewportLayoutMode::PreviewOnly)
            .with_scrollable_preview(50)
            .with_preview_scroll_offset(100)
            .with_regions(lease),
    );
    let (f, out) = run(&ctx, &mut r, size, vec![], false);
    assert_eq!(f.preview_scroll_offset(), Some(100.));
    let button = node(&out, "先頭へ戻る").1.bounds().unwrap();
    assert!(button.x0 < 335. && button.x1 > 335. && button.y0 < 178. && button.y1 > 178.);
    let events = if keyboard {
        let id = node(&out, "先頭へ戻る").0;
        run(&ctx, &mut r, size, vec![request(id, Action::Focus)], false);
        vec![key(egui::Key::Space)]
    } else {
        click(pos2(335., 178.))
    };
    let (f, _) = run(&ctx, &mut r, size, events, true);
    f.forward_events_once(&mut Forwarder::default()).unwrap();
    assert!(log.take().is_empty());
    assert_eq!(f.preview_scroll_offset(), Some(0.));
}

#[test]
fn only_a_visible_disabled_toolbar_occludes_the_image() {
    for show in [true, false] {
        let ctx = egui::Context::default();
        let log = Log::default();
        let region = PreviewRegion::new(
            "under",
            egui::Rect::from_min_size(pos2(0., 0.), vec2(100., 40.)),
            "under",
            "under",
        )
        .action(NavigationTarget::new("under"));
        let controls = PreviewControlsProjectionLease::new(
            vec![PreviewOperation::new("bar", "bar", "bar").enabled(false)],
            Port(log.clone()),
        )
        .show_disabled_operations(show);
        let regions =
            PreviewRegionsProjectionLease::new(vec2(100., 100.), vec![region], Port(log.clone()));
        let mut r = root(
            view()
                .with_layout(EditorViewportLayoutMode::PreviewOnly)
                .with_controls(controls)
                .with_regions(regions),
        );
        let size = vec2(400., 200.);
        let (_, out) = run(&ctx, &mut r, size, vec![], false);
        let bounds = node(&out, "under").1.bounds().unwrap();
        for y in [15., 50.] {
            let (f, _) = run(&ctx, &mut r, size, click(pos2(120., y)), true);
            f.forward_events_once(&mut Forwarder::default()).unwrap();
            if show && y == 15. {
                assert!(log.take().is_empty());
            } else {
                assert_eq!(log.take(), ["under"]);
            }
        }
        assert_eq!(bounds.y0, if show { 30. } else { 0. });
    }
}
