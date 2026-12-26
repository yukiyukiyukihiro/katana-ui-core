use super::super::window_interaction::StorybookWindowState;
use super::{escape_json, format_mouse_position, format_optional_index};
use std::io::Write;

pub(super) fn append_trace_line(
    file: &mut std::fs::File,
    state: &StorybookWindowState,
    frame_index: usize,
    mouse_pos: Option<(f32, f32)>,
    width: usize,
    height: usize,
    left_down: bool,
) -> std::io::Result<()> {
    let (x, y) = format_mouse_position(mouse_pos);
    let screen_state = &state.screen_state;
    let text_selection_active =
        state.text_selection_start.is_some() && state.text_selection_end.is_some();
    let checkbox_hovered_index = format_optional_index(screen_state.checkbox_hovered_index());
    let progress_segment = super::progress_segment_snapshot(state, screen_state);
    let (progress_segment_x, progress_segment_width) =
        super::format_progress_segment(progress_segment);
    let line = format!(
        "{{\"frame\":{frame_index},\"page\":\"{}\",\"preset_index\":{},\"x\":{x},\"y\":{y},\"left_down\":{left_down},\"width\":{width},\"height\":{height},\"action_count\":{},\"settings_revision\":{},\"last_action\":\"{}\",\"last_event\":\"{}\",\"state_label\":\"{}\",\"last_setting\":\"{}\",\"last_setting_value\":\"{}\",\"text_selection_active\":{text_selection_active},\"clipboard_text_len\":{},\"progress_percent\":{},\"progress_segment_x\":{progress_segment_x},\"progress_segment_width\":{progress_segment_width},\"checkbox_0_checked\":{},\"checkbox_1_checked\":{},\"checkbox_focused_index\":{},\"checkbox_hovered_index\":{checkbox_hovered_index}}}",
        escape_json(state.selected_page),
        state.preset_index,
        screen_state.action_count,
        screen_state.settings_revision,
        escape_json(screen_state.last_action),
        escape_json(screen_state.last_event),
        escape_json(screen_state.state_label),
        escape_json(screen_state.last_setting),
        escape_json(screen_state.last_setting_value),
        state.clipboard_text.chars().count(),
        screen_state.progress_percent(),
        screen_state.is_checkbox_checked_at(0),
        screen_state.is_checkbox_checked_at(1),
        screen_state.checkbox_focused_index(),
    );
    writeln!(file, "{line}")
}
