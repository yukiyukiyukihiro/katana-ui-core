use super::{
    Canvas, TABLE_BORDER_WIDTH, UiTreeCanvasPalette, UiTreeCanvasTableLayout,
    UiTreeTextLineContext, UiTreeTextLines, geometry::PlacedLine,
};
use crate::raster_host::CanvasBlitRequest;

fn row_fill(index: usize, palette: UiTreeCanvasPalette) -> u32 {
    if index == 0 {
        palette.table_header_background
    } else if index.is_multiple_of(2) {
        palette.table_even_row_background
    } else {
        palette.table_background
    }
}

pub(super) fn draw_row_background(
    canvas: &mut Canvas,
    x: usize,
    y: usize,
    width: usize,
    height: usize,
    index: usize,
    palette: UiTreeCanvasPalette,
) {
    canvas.fill_rect(x, y, width, height, row_fill(index, palette));
}

fn paint_text(
    canvas: &mut Canvas,
    context: UiTreeTextLineContext<'_>,
    placed: &PlacedLine<'_>,
    x: usize,
    y: usize,
) {
    if placed.line.spans.is_empty() {
        context.renderer.draw(
            canvas,
            &placed.line.label,
            x,
            y,
            context.metrics.font_size,
            context.palette.text,
        );
    } else {
        UiTreeTextLines::draw_rich_line_at(
            canvas,
            context,
            &placed.line.spans,
            x as isize,
            y as f32,
            placed.id,
        );
    }
}

pub(super) fn draw_cell_line(
    canvas: &mut Canvas,
    context: UiTreeTextLineContext<'_>,
    placed: PlacedLine<'_>,
    skip: usize,
) {
    let height = context.metrics.line_height;
    let source_y = skip.saturating_sub(placed.y);
    let top = placed.y.saturating_sub(skip);
    let width = placed
        .width
        .min(canvas.logical_width().saturating_sub(placed.x));
    if source_y >= height || top >= canvas.logical_height() || width == 0 {
        return;
    }
    if source_y == 0 {
        canvas.with_clip(placed.x, top, width, height, &mut |canvas| {
            paint_text(canvas, context, &placed, placed.x, top)
        });
        return;
    }
    /* WHY: 上端で欠ける一行だけを切り出し、表全体の高さに比例する一時画像を作らない。 */
    let mut line = Canvas::new_scaled_with_raster_scale(
        width,
        height,
        canvas.scale_factor(),
        canvas.raster_scale_factor(),
        row_fill(placed.row, context.palette),
    );
    paint_text(&mut line, context, &placed, 0, 0);
    canvas.blit_canvas(
        &line,
        CanvasBlitRequest {
            dest_x: placed.x,
            dest_y: 0,
            width,
            height: height - source_y,
            source_y: line.to_physical_y(source_y),
        },
    );
}

pub(super) fn draw_grid_lines(
    canvas: &mut Canvas,
    x: usize,
    y: usize,
    layout: &UiTreeCanvasTableLayout,
    skip: usize,
    border_color: u32,
) {
    let top = y.saturating_sub(skip);
    let height = (y + layout.total_height()).saturating_sub(skip) - top;
    if layout.table_width == 0 || height == 0 || layout.column_count == 0 {
        return;
    }
    let right = x.saturating_add(layout.table_width).saturating_sub(1);
    for column in 0..=layout.column_count {
        let line_x = x.saturating_add(layout.column_x_offset(column));
        canvas.fill_rect(
            line_x.min(right),
            top,
            TABLE_BORDER_WIDTH,
            height,
            border_color,
        );
    }
    let mut boundary_y = y;
    for row in &layout.rows {
        boundary_y = boundary_y.saturating_add(row.height);
        if boundary_y > skip {
            canvas.fill_rect(
                x,
                boundary_y - skip - TABLE_BORDER_WIDTH,
                layout.table_width,
                TABLE_BORDER_WIDTH,
                border_color,
            );
        }
    }
    if y >= skip {
        canvas.fill_rect(x, top, layout.table_width, TABLE_BORDER_WIDTH, border_color);
    }
}
