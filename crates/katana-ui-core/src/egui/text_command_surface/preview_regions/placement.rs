use super::super::editor_preview_scroll::{register_back_to_top, scroll_id};
use super::{NavigationSubmission, PreviewRegionsProjectionLease, input};

#[derive(Debug)]
pub(in super::super) struct ImageInput {
    pub(in super::super) bounds: egui::Rect,
    destination: egui::Rect,
    scroll_id: egui::Id,
    enabled: bool,
}

impl ImageInput {
    pub(in super::super) fn new(
        ui: &egui::Ui,
        bounds: egui::Rect,
        destination: egui::Rect,
    ) -> Self {
        Self {
            bounds,
            destination,
            scroll_id: scroll_id(ui),
            enabled: ui.is_enabled(),
        }
    }

    /* WHY: 同じフレームで開いたパネルが隠す範囲は画像のポインター・キー・支援技術の対象外にする。 */
    pub(in super::super) fn register(
        &self,
        ui: &mut egui::Ui,
        regions: Option<&PreviewRegionsProjectionLease>,
        clip: egui::Rect,
        back_to_top_visible: bool,
    ) -> Vec<NavigationSubmission> {
        if !self.enabled {
            ui.disable();
        }
        ui.set_clip_rect(ui.clip_rect().intersect(clip));
        let submissions = regions
            .map(|regions| input::show(ui, regions, self.destination, clip))
            .unwrap_or_default();
        if back_to_top_visible {
            register_back_to_top(ui, self.bounds, self.scroll_id);
        }
        submissions
    }
}
