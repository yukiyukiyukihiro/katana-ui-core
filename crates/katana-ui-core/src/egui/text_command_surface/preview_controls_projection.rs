use super::navigation_paint::NavigationPainter;
use super::navigation_projection::{
    NavigationActionPort, NavigationEntry, NavigationPort, NavigationTarget,
};
use std::{cell::Cell, rc::Rc};

const DEFAULT_HOVER_DELAY_MS: u16 = 300;

/// プレビューに投影する操作。既定では無効な操作を省略する。
#[derive(Clone)]
pub struct PreviewOperation {
    pub(super) key: String,
    pub(super) label: String,
    pub(super) icon: String,
    pub(super) accessibility_label: String,
    pub(super) enabled: bool,
    pub(super) target: Option<NavigationTarget>,
    pub(super) outline: Vec<NavigationEntry>,
}
impl PreviewOperation {
    #[must_use]
    pub fn new(
        key: impl Into<String>,
        label: impl Into<String>,
        accessibility_label: impl Into<String>,
    ) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            accessibility_label: accessibility_label.into(),
            icon: String::new(),
            enabled: true,
            target: None,
            outline: Vec::new(),
        }
    }
    #[must_use]
    pub fn icon(mut self, icon: impl Into<String>) -> Self {
        self.icon = icon.into();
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
    pub fn outline(mut self, entries: Vec<NavigationEntry>) -> Self {
        self.outline = entries;
        self
    }
}

/// 非wireの操作列・アウトライン投影。操作の意味と副作用はhost portが所有する。
pub struct PreviewControlsProjectionLease {
    pub(super) identity: u64,
    pub(super) operations: Vec<PreviewOperation>,
    pub(super) port: NavigationPort,
    pub(super) painter: NavigationPainter,
    pub(super) hover_delay_ms: u16,
    pub(super) adjacent_hover_delay_ms: Option<u16>,
    pub(super) show_disabled_operations: bool,
    pub(super) current: Option<NavigationTarget>,
    active: Rc<Cell<bool>>,
}
impl PreviewControlsProjectionLease {
    pub(super) fn visible_operations(&self) -> impl Iterator<Item = &PreviewOperation> {
        self.operations
            .iter()
            .filter(|operation| operation.enabled || self.show_disabled_operations)
    }

    #[must_use]
    pub fn new(
        operations: Vec<PreviewOperation>,
        port: impl NavigationActionPort + 'static,
    ) -> Self {
        let active = Rc::new(Cell::new(true));
        Self {
            identity: super::navigation_projection::next_projection_identity(),
            operations,
            port: NavigationPort::new(&active, port),
            active,
            painter: NavigationPainter::new(),
            hover_delay_ms: DEFAULT_HOVER_DELAY_MS,
            adjacent_hover_delay_ms: None,
            show_disabled_operations: false,
            current: None,
        }
    }
    #[must_use]
    pub fn hover_delay_ms(mut self, delay: u16) -> Self {
        self.hover_delay_ms = delay;
        self
    }
    #[must_use]
    /// 隣接する操作へ移動したとき、指定時間は元のパネルを残す。未指定なら初回と同じ遅延で開く。
    pub fn adjacent_hover_delay_ms(mut self, delay: u16) -> Self {
        self.adjacent_hover_delay_ms = Some(delay);
        self
    }
    #[must_use]
    /// 無効な操作も同じ幅で表示し、支援技術へ無効状態を渡す。
    pub fn show_disabled_operations(mut self, show: bool) -> Self {
        self.show_disabled_operations = show;
        self
    }
    #[must_use]
    pub fn current_target(mut self, current: NavigationTarget) -> Self {
        self.current = Some(current);
        self
    }
}
impl Drop for PreviewControlsProjectionLease {
    fn drop(&mut self) {
        self.active.set(false);
    }
}
