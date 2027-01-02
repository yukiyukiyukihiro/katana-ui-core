use crate::molecule::{
    CollapsiblePanel, CollapsiblePanelAction, CollapsiblePanelWidth, HoverCard, HoverCardAction,
    PanelMode,
};
use std::collections::{BTreeMap, BTreeSet};
use std::time::Duration;

#[path = "preview_controls_state/hover.rs"]
mod hover;
const PANEL_MIN_WIDTH: u16 = 160;
const PANEL_MAX_WIDTH: u16 = 300;
pub(super) const PANEL_WIDTH: u16 = 240;
pub(super) const PANEL_STRIP_HEIGHT: f32 = 30.0;
pub(super) fn panel_bounds(bounds: egui::Rect) -> egui::Rect {
    egui::Rect::from_min_max(
        egui::pos2(
            bounds.left(),
            bounds.top() + PANEL_STRIP_HEIGHT.min(bounds.height()),
        ),
        egui::pos2(
            (bounds.left() + f32::from(PANEL_WIDTH)).min(bounds.right()),
            bounds.bottom(),
        ),
    )
}
pub(super) fn blocks_preview_scroll(ui: &egui::Ui, bounds: egui::Rect) -> bool {
    let id = ui.make_persistent_id("kuc.preview.controls.state");
    ui.ctx()
        .data_mut(|data| data.get_temp::<PreviewPanelState>(id))
        .is_some_and(|state| {
            state.open_key.is_some() && ui.rect_contains_pointer(panel_bounds(bounds))
        })
}
#[derive(Clone)]
pub(super) struct PreviewPanelState {
    pub(super) panel: CollapsiblePanel,
    pub(super) hover: HoverCard,
    pub(super) open_key: Option<String>,
    pub(super) hovered_key: Option<String>,
    pub(super) suppressed: Option<String>,
    pub(super) expanded: BTreeSet<Vec<String>>,
    pub(super) selected: Option<super::NavigationTarget>,
    pub(super) outline_scroll_identity: Option<u64>,
    outline_scroll_offsets: BTreeMap<String, f32>,
    pub(super) pending_hover_deadline: Option<Duration>,
}
impl Default for PreviewPanelState {
    fn default() -> Self {
        Self {
            panel: CollapsiblePanel::new(
                "preview outline",
                CollapsiblePanelWidth::new(
                    PANEL_MIN_WIDTH,
                    PANEL_MAX_WIDTH,
                    PANEL_WIDTH,
                    PANEL_WIDTH,
                    None::<String>,
                ),
            )
            .mode(PanelMode::Collapsed)
            .pinned(false)
            .expand_on_hover(true),
            hover: HoverCard::new("preview outline"),
            open_key: None,
            hovered_key: None,
            suppressed: None,
            expanded: BTreeSet::new(),
            selected: None,
            outline_scroll_identity: None,
            outline_scroll_offsets: BTreeMap::new(),
            pending_hover_deadline: None,
        }
    }
}
impl PreviewPanelState {
    pub(super) fn reproject(&mut self, identity: u64) {
        /* WHY: モーダル背面の描画対象を保持し、旧投影の固定・抑止・保留中の入力だけを引き継がない。 */
        *self = Self {
            open_key: self.open_key.take(),
            outline_scroll_identity: Some(identity),
            ..Self::default()
        };
    }
    pub(super) fn outline_scroll_offset(&mut self, identity: u64, operation: &str) -> f32 {
        self.retain_outline_identity(identity);
        self.outline_scroll_offsets
            .get(operation)
            .copied()
            .unwrap_or_default()
    }

    pub(super) fn set_outline_scroll_offset(
        &mut self,
        identity: u64,
        operation: &str,
        offset: f32,
    ) {
        self.retain_outline_identity(identity);
        self.outline_scroll_offsets
            .insert(operation.to_owned(), offset.max(0.0));
    }

    fn retain_outline_identity(&mut self, identity: u64) {
        if self.outline_scroll_identity != Some(identity) {
            self.outline_scroll_identity = Some(identity);
            self.outline_scroll_offsets.clear();
        }
    }

    pub(super) fn open(&mut self, key: String, pinned: bool) {
        self.pending_hover_deadline = None;
        self.open_key = Some(key);
        self.panel
            .apply_action(CollapsiblePanelAction::SetMode(PanelMode::Expanded));
        self.panel.apply_action(if pinned {
            CollapsiblePanelAction::Pin
        } else {
            CollapsiblePanelAction::Unpin
        });
    }
    pub(super) fn close(&mut self) {
        self.suppressed.clone_from(&self.hovered_key);
        self.pending_hover_deadline = None;
        self.open_key = None;
        self.panel
            .apply_action(CollapsiblePanelAction::SetMode(PanelMode::Collapsed));
        self.panel.apply_action(CollapsiblePanelAction::Unpin);
        self.hover
            .apply_hover_card_action(HoverCardAction::AnchorPointerLeft);
    }
    pub(super) fn hover(
        &mut self,
        hovered: Option<String>,
        inside_panel: bool,
        time: f64,
        initial_delay: u16,
        adjacent_delay: Option<u16>,
    ) -> Option<Duration> {
        hover::update(
            self,
            hovered,
            inside_panel,
            time,
            initial_delay,
            adjacent_delay,
        )
    }
}
