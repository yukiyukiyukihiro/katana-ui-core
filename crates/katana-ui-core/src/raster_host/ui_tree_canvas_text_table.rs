use super::text_lines::{UiTreeTextLineContext, UiTreeTextLines};
use crate::raster_host::ui_tree_canvas_text_line_width::SpanTextRenderers;
#[path = "ui_tree_canvas_text_table/cell_lines.rs"]
mod cell_lines;
#[path = "ui_tree_canvas_text_table/geometry.rs"]
mod geometry;
use crate::raster_host::canvas::Canvas;
use crate::raster_host::text::TextRenderer;
use crate::raster_host::ui_tree_canvas_palette::UiTreeCanvasPalette;
use crate::raster_host::ui_tree_canvas_text_metrics::UiTreeTextMetrics;
use crate::raster_host::ui_tree_canvas_types::UiTreeRenderArea;
#[cfg(test)]
use geometry::cell_text_x;
pub(in crate::raster_host) use geometry::{table_clip_y, table_scroll, visit_table_lines};
#[path = "ui_tree_canvas_text_table/paint.rs"]
mod paint;
use geometry::{estimated_cell_text_width, for_each_line};
use katana_ui_core::render_model::UiNode;
use paint::{draw_cell_line, draw_grid_lines, draw_row_background};

const TABLE_BORDER_WIDTH: usize = 1;
const TABLE_CELL_PADDING: usize = 16;
const ASCII_CELL_CHAR_WIDTH: usize = 12;
const WIDE_CELL_CHAR_WIDTH: usize = 22;

#[path = "ui_tree_canvas_text_table_layout.rs"]
mod ui_tree_canvas_text_table_layout;
#[path = "ui_tree_canvas_text_table_types.rs"]
mod ui_tree_canvas_text_table_types;
#[path = "ui_tree_canvas_text_table_wrap.rs"]
mod ui_tree_canvas_text_table_wrap;
use ui_tree_canvas_text_table_layout::build_layout;
use ui_tree_canvas_text_table_types::{TableTextAlignment, UiTreeCanvasTableLayout};

pub(super) struct UiTreeTextTable;

#[derive(Clone, Copy)]
pub(super) struct UiTreeTextTableContext<'a> {
    pub(super) code_renderer: &'a TextRenderer,
    pub(super) renderer: &'a TextRenderer,
    pub(super) node: &'a UiNode,
    pub(super) area: UiTreeRenderArea,
    pub(super) palette: UiTreeCanvasPalette,
    pub(super) metrics: UiTreeTextMetrics,
}

impl UiTreeTextTable {
    pub(super) fn content_height(
        renderers: SpanTextRenderers<'_>,
        node: &UiNode,
        x: usize,
        area: UiTreeRenderArea,
        metrics: UiTreeTextMetrics,
    ) -> usize {
        build_layout(renderers, node, x, area, metrics)
            .total_height()
            .max(metrics.line_height)
    }

    pub(super) fn draw(
        canvas: &mut Canvas,
        context: UiTreeTextTableContext<'_>,
        x: usize,
        y: usize,
    ) {
        let layout = build_layout(
            SpanTextRenderers::new(context.renderer, context.code_renderer),
            context.node,
            x,
            context.area,
            context.metrics,
        );
        if layout.rows.is_empty() {
            return;
        }
        let skip = table_scroll(context.area);
        let mut row_y = y;
        for (index, row) in layout.rows.iter().enumerate() {
            let top = row_y.saturating_sub(skip);
            row_y = row_y.saturating_add(row.height);
            draw_row_background(
                canvas,
                x,
                top,
                layout.table_width,
                row_y.saturating_sub(skip) - top,
                index,
                context.palette,
            );
        }
        let line_context = UiTreeTextLineContext {
            renderer: context.renderer,
            code_renderer: context.code_renderer,
            node: context.node,
            area: context.area,
            palette: context.palette,
            metrics: context.metrics,
        };
        for_each_line(&layout, x, y, context.metrics, |placed| {
            draw_cell_line(canvas, line_context, placed, skip);
        });
        draw_grid_lines(canvas, x, y, &layout, skip, context.palette.muted_border);
    }
}

#[cfg(test)]
#[path = "ui_tree_canvas_text_table/tests.rs"]
mod tests;
