#![cfg(feature = "egui")]

#[path = "egui_editor_layout_contract/support.rs"]
mod support;
use egui::{
    Event, Pos2,
    accesskit::{Action, NodeId},
    pos2, vec2,
};
use katana_ui_core::egui::text_command_surface::*;
use std::{cell::RefCell, rc::Rc};
use support::*;

#[path = "egui_preview_regions_contract/overlay.rs"]
mod overlay;
#[path = "egui_preview_regions_contract/panel.rs"]
mod panel;
#[path = "egui_preview_regions_contract/scroll.rs"]
mod scroll;
type Log = Rc<RefCell<Vec<String>>>;
struct Port(Log);
impl NavigationActionPort for Port {
    fn activate(&mut self, target: NavigationTarget) -> Result<(), NavigationPortError> {
        self.0.borrow_mut().push(target.as_str().to_owned());
        Ok(())
    }
}

fn projected(log: &Log, generation: u64) -> View {
    let region = |name: &str, x: f32| {
        PreviewRegion::new(
            name,
            egui::Rect::from_min_size(pos2(x, 25.), vec2(30., 25.)),
            name,
            name,
        )
        .action(NavigationTarget::new(name))
    };
    let regions = vec![
        region("item", 10.)
            .checked(true)
            .state("yes")
            .context_action(NavigationTarget::new("menu")),
        region("top", 35.),
        region("next", 65.),
        region("disabled", -15.).enabled(false),
        region("off", 110.),
        PreviewRegion::new(
            "context-only",
            egui::Rect::from_min_size(pos2(20., 80.), vec2(15., 10.)),
            "menu",
            "menu",
        )
        .context_action(NavigationTarget::new("menu")),
    ];
    view()
        .with_layout(EditorViewportLayoutMode::PreviewOnly)
        .with_regions(
            PreviewRegionsProjectionLease::new(vec2(100., 100.), regions, Port(log.clone()))
                .with_generation(generation),
        )
}
fn request(target_node: NodeId, action: Action) -> Event {
    Event::AccessKitActionRequest(egui::accesskit::ActionRequest {
        target_node,
        action,
        target_tree: egui::accesskit::TreeId::ROOT,
        data: None,
    })
}
fn click(pos: Pos2) -> Vec<Event> {
    vec![
        Event::PointerMoved(pos),
        pointer(pos, true),
        pointer(pos, false),
    ]
}
fn frame(ctx: &egui::Context, r: &mut Root, events: Vec<Event>) -> Frame {
    run(ctx, r, vec2(400., 200.), events, true).0
}

#[test]
fn clipped_hit_and_accessibility_follow_the_same_scaled_image() {
    let ctx = egui::Context::default();
    let log = Log::default();
    let mut r = root(projected(&log, 1));
    let (_, out) = run(&ctx, &mut r, vec2(400., 200.), vec![], false);
    let (id, item) = node(&out, "item (yes)");
    let b = item.bounds().unwrap();
    assert_eq!((b.x0, b.y0, b.x1, b.y1), (40., 50., 160., 100.));
    assert_eq!(item.role(), egui::accesskit::Role::CheckBox);
    assert!(item.supports_action(Action::ShowContextMenu));
    assert!(!node(&out, "menu").1.supports_action(Action::Click));
    let (disabled, n) = node(&out, "disabled");
    assert!(n.is_disabled());
    assert_eq!(n.bounds().unwrap().x0, 0.);
    assert!(
        out.platform_output
            .accesskit_update
            .unwrap()
            .nodes
            .iter()
            .all(|(_, n)| n.label() != Some("off"))
    );
    for events in [
        click(pos2(10., 80.)),
        click(pos2(100., 120.)),
        vec![request(disabled, Action::Click)],
        vec![key(egui::Key::Enter)],
    ] {
        frame(&ctx, &mut r, events)
            .forward_events_once(&mut Forwarder::default())
            .unwrap();
    }
    assert!(log.borrow().is_empty());
    for (events, target) in [
        (click(pos2(80., 80.)), "item"),
        (click(pos2(150., 80.)), "top"),
        (click(pos2(270., 80.)), "next"),
        (vec![request(id, Action::Click)], "item"),
        (vec![request(id, Action::ShowContextMenu)], "menu"),
    ] {
        let f = frame(&ctx, &mut r, events);
        assert!(log.borrow().is_empty());
        f.forward_events_once(&mut Forwarder::default()).unwrap();
        assert!(f.forward_events_once(&mut Forwarder::default()).is_err());
        assert_eq!(&*log.borrow(), &[target]);
        log.borrow_mut().clear();
    }
}

#[test]
fn only_current_focused_region_accepts_keyboard_or_completed_gesture() {
    let ctx = egui::Context::default();
    let log = Log::default();
    let mut r = root(projected(&log, 1));
    let (_, out) = run(&ctx, &mut r, vec2(400., 200.), vec![], false);
    let id = node(&out, "item (yes)").0;
    frame(&ctx, &mut r, vec![request(id, Action::Focus)]);
    frame(&ctx, &mut r, vec![key(egui::Key::Enter)])
        .forward_events_once(&mut Forwarder::default())
        .unwrap();
    assert_eq!(log.take(), ["item"]);
    let p = pos2(80., 80.);
    frame(&ctx, &mut r, vec![Event::PointerMoved(p), pointer(p, true)]);
    let outside = pos2(80., 150.);
    frame(
        &ctx,
        &mut r,
        vec![Event::PointerMoved(outside), pointer(outside, false)],
    )
    .forward_events_once(&mut Forwarder::default())
    .unwrap();
    let stale = frame(&ctx, &mut r, vec![request(id, Action::Click)]);
    r.synchronize_with_lease(lease(2, projected(&log, 2)))
        .unwrap();
    assert!(
        stale
            .forward_events_once(&mut Forwarder::default())
            .is_err()
    );
    frame(&ctx, &mut r, vec![request(id, Action::Click)])
        .forward_events_once(&mut Forwarder::default())
        .unwrap();
    r.synchronize_with_lease(lease(3, view())).unwrap();
    frame(&ctx, &mut r, click(p))
        .forward_events_once(&mut Forwarder::default())
        .unwrap();
    assert!(log.borrow().is_empty());
}
