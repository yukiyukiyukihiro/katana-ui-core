use super::{
    TextLinkHitCollection, TextLinkLineContext, UiTreeHostActionHit, UiTreeHostActionHitCollector,
};
use crate::raster_host::ui_tree_canvas_text::{
    table_clip_y, table_scroll, text_clip_width, visit_table_lines,
};

impl UiTreeHostActionHitCollector<'_> {
    pub(in super::super) fn collect_table_hits(
        &self,
        context: TextLinkLineContext<'_>,
    ) -> Vec<UiTreeHostActionHit> {
        let mut hits = Vec::new();
        let y = context.logical_y.floor() as usize;
        let area = self.area;
        let clip_right = context.x + text_clip_width(context.node, area, context.x);
        let (top, bottom, skip) =
            if self.scroll_clip == super::super::super::ScrollHitClip::Document {
                (y, y + context.height, 0)
            } else {
                let clip = table_clip_y(area, y, context.height);
                (clip.start, clip.end, table_scroll(area))
            };
        visit_table_lines(
            context.renderers,
            context.node,
            area,
            context.x,
            y,
            context.metrics,
            |placed| {
                let line_y = top.max(placed.y.saturating_sub(skip));
                let end = bottom.min((placed.y + context.metrics.line_height).saturating_sub(skip));
                if line_y >= end || placed.line.spans.is_empty() {
                    return;
                }
                let start = hits.len();
                self.collect_line_hits(
                    TextLinkHitCollection {
                        line: &placed.line.spans,
                        source_indices: placed.line.indices.clone(),
                        line_x: placed.x as isize,
                        line_y,
                        line_height: end - line_y,
                        context,
                    },
                    &mut hits,
                );
                let right = clip_right.min(placed.x + placed.width);
                for hit in &mut hits[start..] {
                    hit.rect.width = hit.rect.width.min(right.saturating_sub(hit.rect.x));
                }
            },
        );
        hits.retain(|hit| hit.rect.width > 0);
        hits
    }
}
