use super::{
    ASCII_CELL_CHAR_WIDTH, SpanTextRenderers, TABLE_BORDER_WIDTH, TABLE_CELL_PADDING,
    TableTextAlignment, UiNode, UiTreeCanvasTableLayout, UiTreeRenderArea, UiTreeTextMetrics,
    WIDE_CELL_CHAR_WIDTH, build_layout, cell_lines::CellLine,
};

pub(in crate::raster_host) struct PlacedLine<'a> {
    pub(in crate::raster_host) line: &'a CellLine,
    pub(in crate::raster_host) x: usize,
    pub(in crate::raster_host) y: usize,
    pub(in crate::raster_host) width: usize,
    pub(super) id: u64,
    pub(super) row: usize,
}

pub(in crate::raster_host) fn visit_table_lines(
    renderers: SpanTextRenderers<'_>,
    node: &UiNode,
    area: UiTreeRenderArea,
    x: usize,
    y: usize,
    metrics: UiTreeTextMetrics,
    visit: impl FnMut(PlacedLine<'_>),
) {
    let layout = build_layout(renderers, node, x, area, metrics);
    for_each_line(&layout, x, y, metrics, visit);
}

pub(super) fn for_each_line(
    layout: &UiTreeCanvasTableLayout,
    x: usize,
    mut y: usize,
    metrics: UiTreeTextMetrics,
    mut visit: impl FnMut(PlacedLine<'_>),
) {
    let mut id = 0;
    for (row_index, row) in layout.rows.iter().enumerate() {
        let count = row.lines.iter().map(Vec::len).max().unwrap_or(1);
        let offset = text_start_offset(metrics.line_height, row.height, count);
        for (column, lines) in row.lines.iter().enumerate() {
            let mut top = y + offset + metrics.top_margin;
            let right = (x + layout.column_x_offset(column + 1)).saturating_sub(TABLE_BORDER_WIDTH);
            for line in lines {
                let left = cell_text_x(line.width, x, layout, column);
                visit(PlacedLine {
                    line,
                    x: left,
                    y: top,
                    width: right.saturating_sub(left),
                    id,
                    row: row_index,
                });
                top += metrics.line_height;
                id += 1;
            }
        }
        y += row.height;
    }
}

pub(super) fn cell_text_x(
    line_width: usize,
    table_x: usize,
    layout: &UiTreeCanvasTableLayout,
    column_index: usize,
) -> usize {
    let column_width = layout.column_width(column_index);
    let column_x = table_x.saturating_add(layout.column_x_offset(column_index));
    let content_width = column_width.saturating_sub(TABLE_CELL_PADDING.saturating_mul(2));
    let text_width = line_width.min(content_width);
    let left = column_x.saturating_add(TABLE_CELL_PADDING);
    match layout.alignment(column_index) {
        TableTextAlignment::Center => {
            left.saturating_add(content_width.saturating_sub(text_width) / 2)
        }
        TableTextAlignment::Right => left.saturating_add(content_width.saturating_sub(text_width)),
        TableTextAlignment::Left => left,
    }
}

pub(super) fn estimated_cell_text_width(text: &str) -> usize {
    text.chars()
        .map(|character| {
            if character.is_ascii() {
                ASCII_CELL_CHAR_WIDTH
            } else {
                WIDE_CELL_CHAR_WIDTH
            }
        })
        .sum()
}

fn text_start_offset(line_height: usize, row_height: usize, lines: usize) -> usize {
    let line_height = line_height.saturating_mul(lines.max(1));
    row_height.saturating_sub(line_height) / 2
}

/* WHY: 親が原点に織り込んだ分を除く。負の論理原点は usize で保持できない。 */
pub(in crate::raster_host) fn table_scroll(area: UiTreeRenderArea) -> usize {
    (area.scroll_y.round() as usize).saturating_sub(area.y)
}

pub(in crate::raster_host) fn table_clip_y(
    area: UiTreeRenderArea,
    y: usize,
    height: usize,
) -> std::ops::Range<usize> {
    let skip = table_scroll(area);
    let top = area.y.max(y.saturating_sub(skip));
    let bottom = area
        .y
        .saturating_add(area.height)
        .min(y.saturating_add(height).saturating_sub(skip));
    top..bottom
}
