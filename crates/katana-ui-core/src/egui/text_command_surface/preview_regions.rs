use super::navigation_projection::{
    NavigationActionPort, NavigationPort, NavigationSubmission, NavigationTarget,
};
use std::{cell::Cell, rc::Rc};

/// プレビュー画像内のホスト所有操作領域。座標は元画像のピクセル座標で指定する。
pub struct PreviewRegion {
    key: String,
    image_bounds: egui::Rect,
    label: String,
    accessibility_label: String,
    state: Option<String>,
    checked: Option<bool>,
    enabled: bool,
    target: Option<NavigationTarget>,
    context_target: Option<NavigationTarget>,
}

impl PreviewRegion {
    #[must_use]
    pub fn new(
        key: impl Into<String>,
        image_bounds: egui::Rect,
        label: impl Into<String>,
        accessibility_label: impl Into<String>,
    ) -> Self {
        Self {
            key: key.into(),
            image_bounds,
            label: label.into(),
            accessibility_label: accessibility_label.into(),
            state: None,
            checked: None,
            enabled: true,
            target: None,
            context_target: None,
        }
    }

    #[must_use]
    pub fn state(mut self, state: impl Into<String>) -> Self {
        self.state = Some(state.into());
        self
    }

    #[must_use]
    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = Some(checked);
        self
    }

    #[must_use]
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    #[must_use]
    pub fn action(mut self, target: NavigationTarget) -> Self {
        self.target = Some(target);
        self
    }

    #[must_use]
    pub fn context_action(mut self, target: NavigationTarget) -> Self {
        self.context_target = Some(target);
        self
    }
}

/// プレビュー画像の操作領域投影。文書の意味と宛先はホストが所有する。
pub struct PreviewRegionsProjectionLease {
    identity: u64,
    generation: u64,
    pub(super) image_size: egui::Vec2,
    pub(super) regions: Vec<PreviewRegion>,
    pub(super) port: NavigationPort,
    active: Rc<Cell<bool>>,
}

impl PreviewRegionsProjectionLease {
    #[must_use]
    pub fn new(
        image_size: egui::Vec2,
        regions: Vec<PreviewRegion>,
        port: impl NavigationActionPort + 'static,
    ) -> Self {
        let active = Rc::new(Cell::new(true));
        Self {
            identity: super::navigation_projection::next_projection_identity(),
            generation: 0,
            image_size,
            regions,
            port: NavigationPort::new(&active, port),
            active,
        }
    }
    /// 同じキーを再利用しても投影を越えて入力を引き継がない。
    #[must_use]
    pub fn with_generation(mut self, generation: u64) -> Self {
        self.generation = generation;
        self
    }
}

impl Drop for PreviewRegionsProjectionLease {
    fn drop(&mut self) {
        self.active.set(false);
    }
}

mod input;
mod placement;
pub(super) use placement::ImageInput;
