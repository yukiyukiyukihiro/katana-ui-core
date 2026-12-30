#![cfg(feature = "raster-host")]

use katana_ui_core::molecule::{
    CloseableTab as Tab, CloseableTabClosePresentation as Label, CloseableTabPart as Part,
    CloseableTabPointer::{Leave, Move, Press, Release},
    CloseableTabStrip as Bar, CloseableTabStripEvent as Event, CloseableTabSurface as Surface,
    CloseableTabViewport as View,
};
use katana_ui_core::raster_host::{Canvas, UiTreeCanvasRenderer, UiTreeRenderArea};
use katana_ui_core::theme::ThemeSnapshot;

#[test]
fn painted_trailing_controls_match_public_hit_regions_and_deliver_once() {
    let renderer = UiTreeCanvasRenderer::new(ThemeSnapshot::dark());
    for (scale, width, scroll_x) in [(1, 280, 0), (1, 158, 32), (2, 280, 0), (2, 158, 32)] {
        let mut bar = Bar::new("Tabs")
            .tab(Tab::new("a", "A").pinned(true))
            .tab(Tab::new("b", "B"))
            .tab(Tab::new("c", "C").dirty(true))
            .active_tab_id("c");
        let mut surface = Surface::new(Label::new("P", "Pin", "Unpin A"));
        let view = View {
            width,
            height: 34,
            default_width: 96,
            trailing_width: 32,
            measured: &[],
            scroll_x,
        };
        let area = UiTreeRenderArea {
            x: 4,
            y: 6,
            width: width.into(),
            height: 34,
            scroll_y: 0.0,
        };
        let paint = |ui: &Surface, strip: &Bar| {
            let mut canvas = Canvas::new_scaled(300, 50, scale as f32, 0);
            renderer.render(&mut canvas, &ui.node(strip, view), area);
            canvas.pixels().to_vec()
        };
        let initial = paint(&surface, &bar);
        let x = 110.0 - scroll_x as f32;
        surface.input(&mut bar, view, Move(x, 14.0));
        let hovered = paint(&surface, &bar);
        let node = surface.node(&bar, view);
        let hits = renderer.host_action_hit_rects(&node, area);
        let targets = surface.targets(&bar, view);
        assert_eq!(hits.len(), targets.len());
        for target in &targets {
            let matching = hits
                .iter()
                .filter(|h| h.action.target == *target.node.id())
                .collect::<Vec<_>>();
            assert_eq!(matching.len(), 1);
            let rect = matching[0].rect;
            assert_eq!(rect.x, area.x + usize::from(target.left));
            assert_eq!(rect.y, area.y);
            assert_eq!(rect.width, usize::from(target.width));
            assert_eq!(rect.height, usize::from(target.height));
            if target.part == Part::Unpin {
                assert!(initial.iter().enumerate().any(|(index, &pixel)| {
                    pixel != 0
                        && rect.contains_point(
                            (index % (300 * scale) / scale) as f32,
                            (index / (300 * scale) / scale) as f32,
                        )
                }));
            }
        }
        let close = &targets[3];
        assert_eq!(close.part, Part::Close);
        let cx = f32::from(close.left) + f32::from(close.width) / 2.0;
        assert!(
            hovered
                .iter()
                .zip(&initial)
                .enumerate()
                .any(|(index, (a, b))| {
                    let px = (index % (300 * scale) / scale) as f32;
                    let py = (index / (300 * scale) / scale) as f32;
                    a != b && close.contains(px - area.x as f32, py - area.y as f32)
                })
        );
        surface.input(&mut bar, view, Move(cx, 14.0));
        assert_eq!(hovered, paint(&surface, &bar));
        surface.input(&mut bar, view, Leave);
        assert_eq!(initial, paint(&surface, &bar));
        assert!(
            renderer
                .host_action_hit_rects(&surface.node(&bar, view), area)
                .iter()
                .all(|h| h.action.action_id != "ui.tab.close")
        );
        surface.input(&mut bar, view, Move(cx, 14.0));
        surface.input(&mut bar, view, Press(cx, 14.0));
        assert_eq!(
            surface.input(&mut bar, view, Release(cx, 14.0)),
            [Event::TabClosed { tab_id: "b".into() }]
        );
        assert_eq!(bar.state().active_tab_id, Some("c".into()));
        let ux = f32::from(targets[1].left) + 12.0;
        surface.input(&mut bar, view, Press(ux, 14.0));
        assert_eq!(
            surface.input(&mut bar, view, Release(ux, 14.0)),
            [Event::TabPinChanged {
                tab_id: "a".into(),
                pinned: false
            }]
        );
        assert_eq!(bar.event_log().len(), 2);
        assert_eq!(bar.state().active_tab_id, Some("c".into()));
    }
}
