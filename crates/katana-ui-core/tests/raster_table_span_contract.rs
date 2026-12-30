#![cfg(feature = "raster-host")]

use katana_ui_core::raster_host::{Canvas, UiTreeCanvasRenderer, UiTreeRenderArea};
use katana_ui_core::render_model::{
    UiNode, UiNodeKind, UiTextProps, UiTextSpan, UiTextSpanStyle, UiTextWrapMode,
};
use katana_ui_core::theme::ThemeSnapshot;

const LINK: &str = "https://example.test/table-target";

#[test]
fn table_link_after_spacer_scrolls_its_clip_with_its_pixels() {
    use katana_ui_core::render_model::UiDimension;
    let renderer = UiTreeCanvasRenderer::new(ThemeSnapshot::dark());
    let mut link = UiTextSpan::plain("Link");
    link.link_target = LINK.into();
    link.style.highlight = true;
    let table = UiNode::new(UiNodeKind::Text, "| Link |").text(UiTextProps {
        role: "table".into(),
        spans: vec![UiTextSpan::plain("| "), link, UiTextSpan::plain(" |")],
        ..UiTextProps::default()
    });
    let root = UiNode::new(UiNodeKind::Column, "")
        .child(UiNode::new(UiNodeKind::Spacer, "").height(UiDimension::Px(120)))
        .child(table);
    let original = UiTreeRenderArea {
        height: 260,
        ..area(320, 0.0)
    };
    let hits = renderer.document_host_action_hit_rects(&root, original);
    assert_eq!(hits.len(), 1);
    assert!(hits[0].rect.y >= 120);
    for scale in [1, 2] {
        let reference = render(&renderer, &root, original, scale as f32);
        for delta in [30, 120, hits[0].rect.y + 2] {
            let scrolled = UiTreeRenderArea {
                scroll_y: delta as f32,
                ..original
            };
            let projected = renderer.viewport_host_action_hit_rects(&root, scrolled);
            assert_eq!(renderer.host_action_hit_rects(&root, scrolled), projected);
            assert_eq!(projected.len(), 1);
            let (x, y) = projected[0].center_point();
            let action = renderer.host_action_hit_at(&root, scrolled, x, y);
            assert_eq!(
                action.as_ref().map(|h| h.action.payload.as_str()),
                Some(LINK)
            );
            let frame = render(&renderer, &root, scrolled, scale as f32);
            let offset = delta * scale * reference.width();
            let expected = &reference.pixels()[offset..];
            assert!(
                expected == &frame.pixels()[..expected.len()],
                "delta={delta}, scale={scale}"
            );
        }
    }
}

#[test]
fn table_span_styles_change_only_the_target_cell_at_all_public_viewports() {
    let renderer = UiTreeCanvasRenderer::new(ThemeSnapshot::dark());
    for width in [320, 900] {
        for scale in [1, 2] {
            let area = area(width, 0.0);
            let frame = |highlight, current_highlight, inline_code| {
                render(
                    &renderer,
                    &table_node(UiTextSpanStyle {
                        highlight,
                        current_highlight,
                        inline_code,
                        ..UiTextSpanStyle::default()
                    }),
                    area,
                    scale as f32,
                )
            };
            let plain = frame(false, false, false);
            let marked = frame(true, false, false);
            let current = frame(true, true, false);
            let code = frame(false, false, true);
            let hits =
                renderer.host_action_hit_rects(&table_node(UiTextSpanStyle::default()), area);
            assert_eq!(hits.len(), 1);
            let rect = hits[0].rect;
            for (left, right) in [(&plain, &marked), (&marked, &current), (&plain, &code)] {
                let changes = changed_pixels(left, right, scale);
                assert!(!changes.is_empty());
                assert!(changes.iter().all(|&(x, y)| x > width / 2
                    && x < width - 1
                    && y >= rect.y
                    && y < rect.y + rect.height));
            }
        }
    }
}

#[test]
fn table_link_hit_is_on_the_drawn_span_and_rejects_adjacent_cells() {
    let renderer = UiTreeCanvasRenderer::new(ThemeSnapshot::dark());
    for width in [320, 900] {
        let mut origin = None;
        for scroll_y in [0, 18, 90] {
            let area = area(width, scroll_y as f32);
            let style = UiTextSpanStyle {
                current_highlight: true,
                inline_code: true,
                ..UiTextSpanStyle::default()
            };
            let root = table_node(style);
            let colored = table_node(UiTextSpanStyle {
                color_rgba: [255, 0, 0, 255],
                ..style
            });
            let hits = renderer.host_action_hit_rects(&root, area);
            assert_eq!(hits.len(), 1);
            let hit = &hits[0];
            assert_eq!(hit.action.payload, LINK);
            let original = *origin.get_or_insert(hit.rect.y);
            assert_eq!(hit.rect.y, original.saturating_sub(scroll_y));
            assert_eq!(renderer.viewport_host_action_hit_rects(&root, area), hits);
            for scale in [1, 2] {
                let canvas = render(&renderer, &root, area, scale as f32);
                let red = render(&renderer, &colored, area, scale as f32);
                let glyphs = changed_pixels(&canvas, &red, scale);
                assert!(!glyphs.is_empty());
                assert!(
                    glyphs
                        .iter()
                        .all(|&(x, y)| hit.contains_point(x as f32, y as f32)),
                    "glyphs outside {hit:?}, scale={scale}"
                );
                let (x, y) = glyphs[glyphs.len() / 2];
                let action = renderer.host_action_hit_at(&root, area, x as f32, y as f32);
                assert_eq!(
                    action.as_ref().map(|h| h.action.payload.as_str()),
                    Some(LINK)
                );
            }
            for (x, y) in [
                (43., 68.),
                (54., hit.rect.y as f32 + 1.),
                ((hit.rect.x + hit.rect.width) as f32, hit.rect.y as f32),
            ] {
                assert!(renderer.host_action_hit_at(&root, area, x, y).is_none());
            }
        }
    }
}

fn table_node(target_style: UiTextSpanStyle) -> UiNode {
    let prefix = "| Left | Right |\n| --- | --- |\n| A | ";
    let suffix = " |\n| B | neighbour |";
    UiNode::new(UiNodeKind::Text, format!("{prefix}TARGET{suffix}")).text(UiTextProps {
        role: "table".into(),
        wrap: UiTextWrapMode::Wrap,
        spans: vec![
            UiTextSpan::plain(prefix),
            UiTextSpan {
                text: "TARGET".into(),
                style: target_style,
                link_target: LINK.into(),
            },
            UiTextSpan::plain(suffix),
        ],
        ..UiTextProps::default()
    })
}

fn area(width: usize, scroll_y: f32) -> UiTreeRenderArea {
    UiTreeRenderArea {
        x: 0,
        y: 0,
        width,
        height: 140,
        scroll_y,
    }
}

fn render(
    renderer: &UiTreeCanvasRenderer,
    root: &UiNode,
    area: UiTreeRenderArea,
    scale: f32,
) -> Canvas {
    let mut canvas = Canvas::new_scaled(area.width, area.height, scale, 0);
    renderer.render(&mut canvas, root, area);
    canvas
}

fn changed_pixels(left: &Canvas, right: &Canvas, scale: usize) -> Vec<(usize, usize)> {
    left.pixels()
        .iter()
        .zip(right.pixels())
        .enumerate()
        .filter(|(_, (a, b))| a != b)
        .map(|(n, _)| (n % left.width() / scale, n / left.width() / scale))
        .collect()
}
