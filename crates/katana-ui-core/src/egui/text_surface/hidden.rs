use super::{
    EguiTextSurfaceAdapter, EguiTextSurfaceError, EguiTextSurfaceFrameRecord,
    EguiTextSurfaceOutput, TextSurfaceArtifactFrame, TextSurfacePaintPlan,
};
use crate::render_model::UiRect;
use crate::text_raster::PlatformTextRaster;
use crate::text_surface::{TextSurface, TextSurfaceLayout};

impl EguiTextSurfaceAdapter {
    pub(crate) fn synchronize_mount_focus(
        &mut self,
        ui: &egui::Ui,
        surface: &TextSurface,
        visible: bool,
    ) {
        if ui.is_sizing_pass() {
            return;
        }
        let text = &surface.state().text_area;
        let id = ui.make_persistent_id("kuc.editor.suspended-focus");
        if !visible {
            ui.ctx()
                .data_mut(|data| data.insert_temp(id, text.focused.then(|| text.state_id.clone())));
            return;
        }
        let suspended = ui
            .ctx()
            .data_mut(|data| data.remove_temp::<Option<crate::render_model::UiStateId>>(id))
            .flatten();
        if text.focused
            && suspended.as_ref() == Some(&text.state_id)
            && ui.is_enabled()
            && ui.ctx().memory(|m| m.focused().is_none())
            && !ui.input(|i| i.pointer.any_pressed())
        {
            /* WHY: egui は未描画ウィジェットからフォーカスを外す。別の入力先へ移動した場合は奪わない。 */
            self.request_focus_for_next_frame(true);
        }
    }

    /* WHY: 非表示時は本文をレイアウトせず、入力・履歴・IME・制御要求を消費しない。 */
    pub(crate) fn unmounted_output(
        &self,
        surface: &TextSurface,
    ) -> Result<EguiTextSurfaceOutput, EguiTextSurfaceError> {
        let empty = UiRect::new(0, 0, 0, 0);
        let layout = TextSurfaceLayout::new("unmounted", empty);
        let record = EguiTextSurfaceFrameRecord {
            frame: surface.frame_with_bounds(&layout, empty, empty),
            raster_identity: String::new(),
            hit_target: String::new(),
            layers: Vec::new(),
            texture_bounds: empty,
            placeholder_texture_bounds: None,
            placeholder_raster_identity: None,
            scroll_request: None,
            focus_request: None,
        };
        let plan = TextSurfacePaintPlan {
            surface_bounds: empty,
            viewport_bounds: empty,
            operations: Vec::new(),
        };
        let artifact = TextSurfaceArtifactFrame::new(record.clone(), plan, Vec::new())?;
        Ok(EguiTextSurfaceOutput {
            record,
            artifact,
            events: Vec::new(),
            context_target: None,
            raster: PlatformTextRaster {
                text: String::new(),
                width: 0,
                height: 0,
                rgba_pixels: Vec::new(),
                grapheme_bounds: Vec::new(),
                report: self.rasterizer.report(false),
            },
        })
    }
}
