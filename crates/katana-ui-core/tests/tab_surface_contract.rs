use katana_ui_core::molecule::{
    CloseableTab as Tab, CloseableTabClosePresentation as Label, CloseableTabPart as Part,
    CloseableTabPointer::{Leave, Move, Press, Release},
    CloseableTabStrip as Bar, CloseableTabStripEvent as Event, CloseableTabSurface as Surface,
    CloseableTabViewport as View, MeasuredCloseableTab,
};

fn setup() -> (Bar, Surface, View<'static>) {
    let bar = Bar::new("Tabs")
        .stable_state_id("tabs")
        .tab(Tab::new("a", "A").pinned(true))
        .tab(
            Tab::new("b", "B")
                .tooltip("path")
                .close_presentation(Label::new("X", "tip", "close B")),
        )
        .tab(Tab::new("c", "C").dirty(true))
        .tab(Tab::new("d", "D").closeable(false))
        .active_tab_id("c");
    let view = View {
        width: 400,
        height: 32,
        scroll_x: 0,
        default_width: 100,
        trailing_width: 28,
        measured: &[],
    };
    (bar, Surface::new(Label::new("P", "pin", "unpin A")), view)
}

#[test]
fn hover_does_not_leave_a_hidden_close_or_an_invisible_body() {
    let (mut bar, mut ui, view) = setup();
    ui.input(&mut bar, view, Move(192.0, 4.0));
    ui.input(&mut bar, view, Leave);
    ui.input(&mut bar, view, Press(192.0, 4.0));
    assert!(ui.input(&mut bar, view, Release(192.0, 4.0)).is_empty());
    let edge = View {
        scroll_x: 180,
        width: 20,
        ..view
    };
    ui.input(&mut bar, edge, Move(5.0, 4.0));
    let targets = ui.targets(&bar, edge);
    assert_eq!(targets.len(), 1);
    assert_eq!(targets[0].part, Part::Close);
    assert_eq!((targets[0].left, targets[0].width), (0, 20));
    assert_eq!(targets[0].tab_id.as_str(), "b");
}

#[test]
fn hover_owns_the_whole_tab_and_only_visible_controls_can_activate() {
    let (mut bar, mut ui, view) = setup();
    let initial = ui.targets(&bar, view);
    assert_eq!(initial.len(), 5);
    assert_eq!(initial[1].part, Part::Unpin);
    assert_eq!(initial[1].node.props().accessibility_label, "unpin A");
    assert_eq!(initial[2].tooltip.as_deref(), Some("path"));
    for x in [104.0, 172.0, 199.5] {
        assert!(ui.input(&mut bar, view, Move(x, 10.0)).is_empty());
        let targets = ui.targets(&bar, view);
        assert_eq!(targets.iter().filter(|t| t.contains(x, 10.0)).count(), 1);
        let close = &targets[3];
        assert_eq!(close.part, Part::Close);
        assert_eq!(close.node.props().label, "X");
        assert_eq!(close.node.props().accessibility_label, "close B");
        assert_eq!(close.tooltip.as_deref(), Some("tip"));
        assert_eq!(close.node.id(), ui.node(&bar, view).children()[3].id());
    }
    ui.input(&mut bar, view, Leave);
    assert_eq!(ui.targets(&bar, view), initial);
    for x in [399.0, 400.0] {
        ui.input(&mut bar, view, Move(x, 1.0));
        assert_eq!(ui.targets(&bar, view), initial);
    }
    ui.input(&mut bar, view, Move(222.0, 3.0));
    ui.input(&mut bar, view, Press(285.0, 3.0));
    assert_eq!(
        ui.input(&mut bar, view, Release(285.0, 3.0)),
        [Event::TabCloseRequested { tab_id: "c".into() }]
    );
    assert!(ui.input(&mut bar, view, Release(285.0, 3.0)).is_empty());
}

#[test]
fn capture_follows_identity_across_resize_scroll_and_clip() {
    let (mut bar, mut ui, view) = setup();
    let widths = [
        MeasuredCloseableTab::new("a", 80),
        MeasuredCloseableTab::new("b", 130),
    ];
    let narrow = View {
        width: 153,
        scroll_x: 50,
        measured: &widths,
        ..view
    };
    ui.input(&mut bar, view, Move(180.0, 3.0));
    let id = ui.targets(&bar, view)[3].node.id().clone();
    ui.input(&mut bar, view, Press(180.0, 3.0));
    ui.input(&mut bar, narrow, Move(139.0, 3.0));
    let targets = ui.targets(&bar, narrow);
    assert_eq!(targets[3].node.id(), &id);
    assert_eq!((targets[3].left, targets[3].width), (132, 21));
    assert!(ui.input(&mut bar, narrow, Release(153.0, 3.0)).is_empty());
    ui.input(&mut bar, view, Move(180.0, 3.0));
    ui.input(&mut bar, view, Press(180.0, 3.0));
    assert_eq!(
        ui.input(&mut bar, narrow, Release(139.0, 3.0)),
        [Event::TabClosed { tab_id: "b".into() }]
    );
    assert_eq!(
        bar.state().active_tab_id.as_ref().map(|id| id.as_str()),
        Some("c")
    );
    assert!(
        ui.targets(
            &bar,
            View {
                scroll_x: 1000,
                ..view
            }
        )
        .is_empty()
    );
    assert!(ui.targets(&bar, View { height: 0, ..view }).is_empty());
}

#[test]
fn leaving_or_changing_target_cancels_and_unpin_does_not_select() {
    let (mut bar, mut ui, view) = setup();
    for input in [
        Press(85.0, 12.0),
        Leave,
        Release(85.0, 12.0),
        Press(85.0, 12.0),
        Release(12.0, 12.0),
        Press(85.0, 12.0),
    ] {
        assert!(ui.input(&mut bar, view, input).is_empty());
    }
    assert_eq!(
        ui.input(&mut bar, view, Release(85.0, 12.0)),
        [Event::TabPinChanged {
            tab_id: "a".into(),
            pinned: false
        }]
    );
    assert_eq!(
        bar.state().active_tab_id.as_ref().map(|id| id.as_str()),
        Some("c")
    );
    ui.input(&mut bar, view, Press(120.0, 12.0));
    assert_eq!(
        ui.input(&mut bar, view, Release(120.0, 12.0)),
        [Event::TabSelected { tab_id: "b".into() }]
    );
    assert_eq!(ui.targets(&bar, view)[2].part, Part::Close);
    assert_eq!(bar.event_log().len(), 2);
}
