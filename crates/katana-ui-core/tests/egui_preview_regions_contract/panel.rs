use super::*;

fn combined(log: Log) -> View {
    let outline = PreviewOperation::new("outline", "Outline", "Outline").outline(vec![]);
    let controls = PreviewControlsProjectionLease::new(vec![outline], Port(log.clone()));
    let region = |x, width, name: &str| {
        PreviewRegion::new(
            name,
            egui::Rect::from_min_size(pos2(x, 80.), vec2(width, 70.)),
            name,
            name,
        )
        .action(NavigationTarget::new(name))
    };
    let regions = PreviewRegionsProjectionLease::new(
        vec2(400., 200.),
        vec![region(10., 100., "covered"), region(190., 100., "partial")],
        Port(log),
    );
    view()
        .with_layout(EditorViewportLayoutMode::PreviewOnly)
        .with_controls(controls)
        .with_regions(regions)
}

#[test]
fn empty_outline_blocks_covered_targets_and_clips_crossing_targets_until_closed() {
    let ctx = egui::Context::default();
    let log = Log::default();
    let mut r = root(combined(log.clone()));
    let size = vec2(400., 200.);
    let (_, first) = run(&ctx, &mut r, size, vec![], false);
    let id = node(&first, "covered").0;
    let anchor = node(&first, "Outline").0;
    let (_, opened) = run(
        &ctx,
        &mut r,
        size,
        vec![request(anchor, Action::Click)],
        false,
    );
    node(&opened, "固定解除");
    for events in [
        click(pos2(70., 120.)),
        click(pos2(220., 120.)),
        vec![request(id, Action::Click)],
    ] {
        frame(&ctx, &mut r, events)
            .forward_events_once(&mut Forwarder::default())
            .unwrap();
        assert!(log.take().is_empty());
    }
    assert!(
        !opened
            .platform_output
            .accesskit_update
            .as_ref()
            .unwrap()
            .nodes
            .iter()
            .any(|(_, n)| n.label() == Some("covered"))
    );
    let b = node(&opened, "partial").1.bounds().unwrap();
    assert_eq!((b.x0, b.x1), (240., 290.));
    frame(&ctx, &mut r, click(pos2(270., 120.)))
        .forward_events_once(&mut Forwarder::default())
        .unwrap();
    assert_eq!(log.take(), ["partial"]);
    let (_, closed) = run(&ctx, &mut r, size, vec![], false);
    assert_eq!(node(&closed, "partial").1.bounds().unwrap().x0, 190.);
    node(&closed, "covered");
    frame(&ctx, &mut r, click(pos2(70., 120.)))
        .forward_events_once(&mut Forwarder::default())
        .unwrap();
    assert_eq!(log.take(), ["covered"]);
}
