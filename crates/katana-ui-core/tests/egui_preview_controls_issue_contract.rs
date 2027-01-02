#![cfg(feature = "egui")]
use egui::{
    Event, PointerButton, Pos2,
    accesskit::{Action, NodeId},
};
use katana_ui_core::egui::text_command_surface::*;
use std::{cell::RefCell, rc::Rc};

#[path = "egui_preview_controls_issue_contract/fixtures.rs"]
mod fixtures;
#[path = "egui_editor_layout_contract/forward.rs"]
mod forward;
use fixtures::*;

#[test]
fn explicit_close_resets_pin_but_suppresses_until_reentry() {
    for delay in [0, 250] {
        for accessible in [false, true] {
            let mut f = Panel::new(delay, None);
            let initial = f.run(0, vec![]);
            let (id, p) = target(&initial, "A");
            let activate = || {
                if accessible {
                    vec![access(id, Action::Click)]
                } else {
                    click(p)
                }
            };
            f.run(10, vec![Event::PointerMoved(p)]);
            assert!(has(&f.run(310, vec![]), "child A"));
            f.run(320, activate());
            f.run(340, vec![Event::PointerGone]);
            assert!(has(&f.run(850, vec![]), "child A"));
            f.run(860, vec![Event::PointerMoved(p)]);
            assert!(!has(&f.run(870, activate()), "child A"));
            assert!(!has(&f.run(1200, vec![]), "child A"));
            f.run(1210, vec![Event::PointerGone]);
            let back = f.run(1220, vec![Event::PointerMoved(p)]);
            assert_eq!(has(&back, "child A"), delay == 0);
            let open = f.run(1520, vec![]);
            let (child, _) = target(&open, "child A");
            assert!(f.log.borrow().is_empty());
            f.run(1540, vec![access(child, Action::Click)]);
            assert_eq!(&*f.log.borrow(), &["child A"]);
        }
    }
}

#[test]
fn adjacent_switch_keeps_previous_until_deadline_and_cancels_stale_targets() {
    let mut f = Panel::new(0, Some(250));
    let out = f.run(0, vec![]);
    let hover = |label| vec![Event::PointerMoved(target(&out, label).1)];
    assert!(has(&f.run(10, hover("A")), "child A"));
    assert!(has(&f.run(100, hover("B")), "child A"));
    assert!(has(&f.run(349, vec![]), "child A"));
    assert!(has(&f.run(350, vec![]), "child B"));
    assert!(has(&f.run(351, vec![]), "child B"));
    f.run(400, hover("A"));
    f.run(480, hover("B"));
    f.run(560, hover("C"));
    assert!(has(&f.run(809, vec![]), "child B"));
    assert!(has(&f.run(810, vec![]), "child C"));
    f.run(820, hover("A"));
    f.run(830, vec![Event::PointerGone]);
    assert!(!has(&f.run(1200, vec![]), "child A"));
    f.run(1300, hover("A"));
    f.run(1310, hover("B"));
    f.reproject();
    assert!(!has(&f.run(1600, vec![]), "child B"));
    assert!(f.log.borrow().is_empty());
}

#[test]
fn disabled_slot_retains_geometry_without_pointer_keyboard_or_accesskit_action() {
    let mut f = Panel::new(0, Some(250));
    let out = f.run(0, vec![]);
    let (id, p) = target(&out, "B");
    f.run(10, click(p));
    f.reproject();
    let disabled = f.run(20, vec![]);
    assert!(!has(&disabled, "child B"));
    let (new_id, new_p) = target(&disabled, "B");
    assert_ne!(id, new_id);
    assert_eq!(p, new_p);
    let n = &disabled
        .platform_output
        .accesskit_update
        .as_ref()
        .unwrap()
        .nodes
        .iter()
        .find(|(i, _)| *i == new_id)
        .unwrap()
        .1;
    assert!(n.is_disabled());
    assert!(!n.supports_action(Action::Click));
    for (i, e) in [
        click(p),
        vec![access(id, Action::Click)],
        vec![access(new_id, Action::Click)],
        vec![access(new_id, Action::Focus)],
        vec![key(egui::Key::Enter)],
    ]
    .into_iter()
    .enumerate()
    {
        assert!(!has(&f.run(50 + i * 100, e), "child B"));
    }
    assert!(f.log.borrow().is_empty());
    let (run, _) = target(&disabled, "run");
    f.run(600, vec![access(run, Action::Click)]);
    assert_eq!(&*f.log.borrow(), &["run"]);
}

#[test]
fn escape_and_outside_release_hover_without_dispatch() {
    for delay in [0, 250] {
        let mut f = Panel::new(delay, None);
        let out = f.run(0, vec![]);
        let (_, p) = target(&out, "A");
        f.run(10, vec![Event::PointerMoved(p)]);
        assert!(has(&f.run(310, vec![]), "child A"));
        f.run(320, vec![key(egui::Key::Escape)]);
        assert!(!has(&f.run(630, vec![]), "child A"));
        f.run(640, vec![Event::PointerGone]);
        f.run(650, vec![Event::PointerMoved(p)]);
        assert!(has(&f.run(950, vec![]), "child A"));
        f.run(960, click(p));
        f.run(970, click(egui::pos2(890., 590.)));
        assert!(!has(&f.run(1300, vec![]), "child A"));
        assert!(f.log.borrow().is_empty());
    }
}

#[test]
fn reopened_panel_retains_a_until_adjacent_deadline_and_drops_disabled_pending_b() {
    for disable in [false, true] {
        let mut f = Panel::new(0, Some(250));
        let first = f.run(0, vec![]);
        let (_, a) = target(&first, "A");
        let (_, b) = target(&first, "B");
        f.run(10, vec![Event::PointerMoved(a)]);
        f.run(20, click(a));
        assert!(has(&f.run(30, vec![Event::PointerGone]), "child A"));
        assert!(!has(&f.run(40, click(a)), "child A"));
        f.run(50, vec![Event::PointerGone]);
        assert!(has(&f.run(60, vec![Event::PointerMoved(a)]), "child A"));
        let at_zero = f.run(100, vec![Event::PointerMoved(b)]);
        assert!(has(&at_zero, "child A"));
        assert!(!has(&at_zero, "child B"));
        let pending = f.run(330, vec![]);
        assert!(has(&pending, "child A"));
        assert!(!has(&pending, "child B"));
        if disable {
            f.reproject();
        }
        let last = f.run(365, vec![]);
        assert_eq!(has(&last, "child B"), !disable);
        assert!(!has(&last, "child A"));
        assert!(f.log.borrow().is_empty());
    }
}
