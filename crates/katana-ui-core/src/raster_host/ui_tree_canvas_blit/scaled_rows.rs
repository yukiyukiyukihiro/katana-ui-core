use super::super::{Canvas, CanvasBlitRequest};

impl Canvas {
    pub(super) fn blit_scaled_canvas_row(
        &mut self,
        source: &Canvas,
        request: CanvasBlitRequest,
        logical_y: usize,
        source_y: usize,
    ) {
        let dest_top = self.to_physical_y(request.dest_y.saturating_add(logical_y));
        let dest_bottom = self.to_physical_y(request.dest_y.saturating_add(logical_y + 1));
        for logical_x in 0..request.width {
            let source_x = source.to_physical_x(logical_x);
            if source_x >= source.width() {
                break;
            }
            let color = source.pixels()[source_y * source.width() + source_x];
            let dest_left = self.to_physical_x(request.dest_x.saturating_add(logical_x));
            let dest_right = self.to_physical_x(request.dest_x.saturating_add(logical_x + 1));
            for dest_y in dest_top..dest_bottom {
                for dest_x in dest_left..dest_right {
                    self.set_physical(dest_x, dest_y, color);
                }
            }
        }
    }
}
