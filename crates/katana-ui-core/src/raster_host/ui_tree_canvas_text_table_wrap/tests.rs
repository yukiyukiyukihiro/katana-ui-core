use super::{
    ASCII_CELL_CHAR_WIDTH, CellSource, TABLE_ROW_MIN_HEIGHT, WIDE_CELL_CHAR_WIDTH,
    build_row_layout, estimated_cell_char_width, wrap_cell,
};
use crate::raster_host::ui_tree_canvas_text_metrics::UiTreeTextMetrics;

const METRICS: UiTreeTextMetrics = UiTreeTextMetrics {
    font_size: 12.0,
    line_height: 19,
    line_box_height: 19.0,
    top_margin: 0,
    baseline_from_line_box_top: None,
    background_height: 19,
    highlight_height: 19,
    underline_offset: 14,
    strikethrough_offset: 8,
    raster_vertical_scale: 1.0,
};

fn plain_row(label: &str, width: usize) -> super::TableLayoutRow {
    use crate::raster_host::{TextRenderer, ui_tree_canvas_text_line_width::SpanTextRenderers};
    use crate::render_model::{UiNode, UiNodeKind};
    let node = UiNode::new(UiNodeKind::Text, label);
    let text = TextRenderer::load(&crate::facade::UiCoreFacade::default(), "body");
    let source = CellSource::new(&node, SpanTextRenderers::new(&text, &text), METRICS);
    build_row_layout(&[&node.props().label], &[width], &source)
}

#[test]
fn table_row_layout_keeps_min_height() {
    let row = plain_row("Header", 1200);
    assert_eq!(TABLE_ROW_MIN_HEIGHT, row.height);
}

#[test]
fn table_row_layout_keeps_fitting_ascii_cell_on_one_line() {
    let row = plain_row("Full support", 241);
    assert_eq!(row.lines[0].len(), 1);
    assert_eq!("Full support", row.lines[0][0].label);
}

#[test]
fn table_cell_wrap_handles_empty_and_wide_text() {
    assert_eq!(vec![String::new()], wrap_cell("", 0));
    assert_eq!(WIDE_CELL_CHAR_WIDTH, estimated_cell_char_width('界'));
    assert_eq!(ASCII_CELL_CHAR_WIDTH, estimated_cell_char_width('a'));
}
