#![cfg(feature = "raster-host")]

use katana_ui_core::{
    atom::Text,
    raster_host::{Canvas, UiTreeCanvasRenderer, UiTreeInteractionSurface, UiTreeRenderArea},
    render_model::{UiNode, UiNodeKind, UiScrollAreaProps, UiTextSpan},
    theme::ThemeSnapshot,
};

const LONG: &str = "Column-TARGET-long-link-一二三四五六七八九十";
const URL: &str = "https://example.test/same";

fn table(align: &str, marked: bool) -> UiNode {
    let prefix = format!("| L | M | R |\r\n| --- | --- | {align} |\r\n| ");
    let mut first = UiTextSpan::plain("L");
    first.link_target = URL.into();
    let mut link = UiTextSpan::plain(LONG);
    link.link_target = URL.into();
    link.style.highlight = marked;
    let suffix = " |";
    Text::new(format!("{prefix}L | | {LONG}{suffix}"))
        .text_role("table")
        .text_spans(vec![
            UiTextSpan::plain(prefix),
            first,
            UiTextSpan::plain(" | | "),
            UiTextSpan::plain(""),
            link,
            UiTextSpan::plain(suffix),
        ])
        .into()
}

fn viewport() -> UiTreeRenderArea {
    UiTreeRenderArea {
        x: 0,
        y: 0,
        width: 300,
        height: 540,
        scroll_y: 0.0,
    }
}

#[test]
fn table_links_keep_independent_targets_across_empty_and_plain_spans() {
    let renderer = UiTreeCanvasRenderer::new(ThemeSnapshot::dark());
    let mut one = UiTextSpan::plain("one");
    one.link_target = URL.into();
    let mut two = UiTextSpan::plain("two");
    two.link_target = "https://example.test/second".into();
    let root: UiNode = Text::new("| one / two |")
        .text_role("table")
        .text_spans(vec![
            UiTextSpan::plain("| "),
            one,
            UiTextSpan::plain(""),
            UiTextSpan::plain(" / "),
            two.clone(),
            UiTextSpan::plain(" |"),
        ])
        .into();
    let hits = renderer.host_action_hit_rects(&root, viewport());
    assert_eq!(hits.len(), 2);
    assert_eq!(hits[0].action.payload, URL);
    assert_eq!(hits[1].action.payload, two.link_target);
    assert_eq!(hits[0].rect.y, hits[1].rect.y);
    let gap = hits[0].rect.x + hits[0].rect.width;
    assert!(gap < hits[1].rect.x);
    assert!(
        renderer
            .host_action_hit_at(&root, viewport(), gap as f32, hits[0].rect.y as f32)
            .is_none()
    );
}

#[test]
fn wrapped_lines_keep_source_identity_and_exclusive_visible_targets() {
    let renderer = UiTreeCanvasRenderer::new(ThemeSnapshot::dark());
    let mut last_x = Vec::new();
    for align in ["---", ":---:", "---:"] {
        let root = table(align, true);
        let area = viewport();
        let hits = renderer.host_action_hit_rects(&root, area);
        let surface = UiTreeInteractionSurface::from_hits(hits.clone());
        assert_eq!(hits.iter().filter(|h| h.action.label == "L").count(), 1);
        let right: Vec<_> = hits.iter().filter(|h| h.action.label == LONG).collect();
        assert!(right.len() >= 2);
        last_x.push(right[right.len() - 1].rect.x);
        let paint = |marked| {
            let mut canvas = Canvas::new_scaled(area.width, area.height, 2.0, 0);
            renderer.render(&mut canvas, &table(align, marked), area);
            canvas
        };
        let plain = paint(false);
        let marked = paint(true);
        for hit in right {
            let (x, y) = hit.center_point();
            assert_eq!(surface.hits_at(x, y).count(), 1);
            assert_eq!(hit.action.payload, URL);
            assert!(hit.rect.x > 100);
            assert!(
                plain
                    .pixels()
                    .iter()
                    .zip(marked.pixels())
                    .enumerate()
                    .any(|(i, (a, b))| {
                        a != b
                            && hit.contains_point(
                                (i % plain.width() / 2) as f32,
                                (i / plain.width() / 2) as f32,
                            )
                    })
            );
        }
    }
    assert!(
        last_x[0] <= last_x[1] && last_x[1] < last_x[2],
        "{last_x:?}"
    );
}

#[test]
fn scroll_area_crops_paint_and_action_to_the_same_row() {
    let renderer = UiTreeCanvasRenderer::new(ThemeSnapshot::dark());
    let area = viewport();
    let document = table("---", true);
    let hits = renderer.document_host_action_hit_rects(&document, area);
    let links: Vec<_> = hits.iter().filter(|h| h.action.label == LONG).collect();
    assert!(links.len() > 1);
    let origin = links[1].rect.y;
    let clipped = UiTreeRenderArea {
        height: links[1].rect.height,
        ..area
    };
    let scrolled = |marked| {
        UiNode::new(UiNodeKind::ScrollArea, "")
            .scroll_area(UiScrollAreaProps {
                viewport_width: area.width as u32,
                viewport_height: clipped.height as u32,
                content_width: area.width as u32,
                content_height: area.height as u32,
                offset_y: origin as u32,
                ..UiScrollAreaProps::default()
            })
            .child(table("---", marked))
    };
    let visible = renderer.host_action_hit_rects(&scrolled(true), clipped);
    assert_eq!(visible.len(), 1);
    assert_eq!(visible[0].rect.y, 0);
    assert_eq!(visible[0].action.label, LONG);
    assert_eq!(visible[0].rect.x, links[1].rect.x);
    for scale in [1, 2] {
        let draw = |marked| {
            let mut canvas = Canvas::new_scaled(area.width, clipped.height, scale as f32, 0);
            renderer.render(&mut canvas, &scrolled(marked), clipped);
            canvas
        };
        let before = draw(false);
        let after = draw(true);
        let mut count = 0;
        for (i, (a, b)) in before.pixels().iter().zip(after.pixels()).enumerate() {
            if a != b {
                count += 1;
                assert!(visible[0].contains_point(
                    (i % before.width() / scale) as f32,
                    (i / before.width() / scale) as f32
                ));
            }
        }
        assert!(count > 0);
    }
    let hidden = UiTreeRenderArea {
        scroll_y: area.height as f32,
        ..area
    };
    assert!(renderer.host_action_hit_rects(&document, hidden).is_empty());
}
