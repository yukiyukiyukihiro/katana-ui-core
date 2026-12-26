use super::{
    Canvas, Text, ThemeSnapshot, UiNode, UiTreeCanvasPalette, UiTreeRenderArea, UiTreeTextMetrics,
    UiTreeTextRoleRenderer,
};

#[test]
fn table_leaves_the_background_to_the_cell_renderer() {
    let palette = UiTreeCanvasPalette::from_theme(&ThemeSnapshot::dark());
    let area = UiTreeRenderArea {
        x: 0,
        y: 0,
        width: 160,
        height: 64,
        scroll_y: 0.0,
    };
    for (role, paints) in [("table", false), ("media-error", true)] {
        let node: UiNode = Text::new(" ").text_role(role).into();
        let mut canvas = Canvas::new(area.width, area.height, palette.background);
        let metrics = UiTreeTextMetrics::for_node(&node);
        UiTreeTextRoleRenderer::draw_background(&mut canvas, &node, 8, 4, area, palette, metrics);
        assert_eq!(
            paints,
            canvas.non_background_pixels(palette.background) > 0,
            "{role}"
        );
    }
}
