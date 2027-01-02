use super::EditorViewportProjectionLease;

const BACK_TO_TOP_WIDTH: f32 = 120.0;
const BACK_TO_TOP_HEIGHT: f32 = 28.0;
const BACK_TO_TOP_INSET: f32 = 8.0;
const ACCESSIBLE_SCROLL_STEP: f32 = 100.0;

#[derive(Clone, Default)]
struct ScrollState {
    identity: String,
    offset: f32,
    frame: Option<u64>,
    source: Option<super::EditorViewportInput>,
}

pub(super) struct PreviewScrollLayout {
    pub(super) destination: egui::Rect,
    pub(super) offset: f32,
    pub(super) source: Option<super::EditorViewportInput>,
    pub(super) back_to_top_visible: bool,
}

fn button_bounds(rect: egui::Rect) -> egui::Rect {
    egui::Rect::from_min_size(
        egui::pos2(
            (rect.right() - BACK_TO_TOP_WIDTH - BACK_TO_TOP_INSET).max(rect.left()),
            (rect.bottom() - BACK_TO_TOP_HEIGHT - BACK_TO_TOP_INSET).max(rect.top()),
        ),
        egui::vec2(
            BACK_TO_TOP_WIDTH.min(rect.width()),
            BACK_TO_TOP_HEIGHT.min(rect.height()),
        ),
    )
}

pub(super) fn scroll_id(ui: &egui::Ui) -> egui::Id {
    ui.make_persistent_id("kuc.generic-editor-preview-scroll")
}

pub(super) fn layout(
    ui: &mut egui::Ui,
    rect: egui::Rect,
    lease: &EditorViewportProjectionLease,
    identity: &str,
) -> Option<PreviewScrollLayout> {
    let threshold = lease.scroll_threshold?;
    let id = scroll_id(ui);
    let mut state = ui
        .ctx()
        .data_mut(|data| data.get_temp::<ScrollState>(id))
        .unwrap_or_default();
    if state.identity != identity {
        state = ScrollState {
            identity: identity.to_owned(),
            ..Default::default()
        };
    }
    let scale = (rect.width() / lease.preview.width as f32).min(1.0);
    let size = egui::vec2(lease.preview.width as f32, lease.preview.height as f32) * scale;
    let maximum = (size.y - rect.height()).max(0.0);
    resolve_scroll(ui, rect, id, lease, &mut state, maximum, threshold);
    let result = PreviewScrollLayout {
        destination: egui::Rect::from_min_size(
            egui::pos2(rect.center().x - size.x / 2.0, rect.top() - state.offset),
            size,
        ),
        offset: state.offset,
        source: state.source,
        back_to_top_visible: state.offset > threshold as f32,
    };
    ui.ctx().data_mut(|data| data.insert_temp(id, state));
    Some(result)
}

pub(super) fn paint_back_to_top(
    ui: &egui::Ui,
    rect: egui::Rect,
    scroll: &PreviewScrollLayout,
    painter: &mut super::navigation_paint::NavigationPainter,
    plan: &mut crate::egui::text_surface::TextSurfacePaintPlan,
    style: &super::types::TextCommandSurfaceStyle,
) -> Result<(), String> {
    if scroll.back_to_top_visible {
        let bounds = button_bounds(rect);
        super::navigation_paint::NavigationPainter::background(
            ui,
            plan,
            bounds,
            style.chrome_paint.action_rgba,
        );
        painter.centered_label(ui, plan, bounds, "先頭へ戻る", style)?;
    }
    Ok(())
}

#[cfg(test)]
#[path = "editor_preview_scroll_tests.rs"]
mod tests;

mod input;
pub(super) use input::register_back_to_top;
use input::{apply_scroll_input, back_to_top_requested};

fn resolve_scroll(
    ui: &mut egui::Ui,
    rect: egui::Rect,
    id: egui::Id,
    lease: &EditorViewportProjectionLease,
    state: &mut ScrollState,
    maximum: f32,
    threshold: u32,
) {
    let outline_captures_wheel =
        lease.controls.is_some() && super::preview_controls_state::blocks_preview_scroll(ui, rect);
    let frame = ui.ctx().cumulative_frame_nr();
    let fresh = state.frame != Some(frame);
    let request = lease.requested_scroll.take();
    if fresh {
        state.source = None;
        state.frame = Some(frame);
    }
    state.offset = state.offset.min(maximum);
    let before = state.offset;
    let accept = fresh && request.is_none();
    apply_scroll_input(ui, rect, id, state, maximum, outline_captures_wheel, accept);
    if let Some(offset) = request {
        state.offset = (offset as f32).min(maximum);
    }
    if state.offset > threshold as f32 && back_to_top_requested(ui, id) && accept {
        state.offset = 0.0;
    }
    if state.offset != before {
        state.source = Some(if request.is_some() {
            super::EditorViewportInput::Host
        } else {
            super::EditorViewportInput::User
        });
    }
}
