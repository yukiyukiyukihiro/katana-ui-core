use minifb::{MouseButton, MouseMode, Window};
use std::env;
use std::fs::OpenOptions;
use std::path::Path;

use super::dedicated_dod_atom_progress_motion::{
    ProgressSegmentMotionSnapshot, progress_segment_motion_snapshot,
};
use super::render_context::ScenarioContext;
use super::runtime::StorybookMouseTraceRuntimeReport;
use super::window_interaction::StorybookWindowState;
mod writer;

const TRACE_PATH_ENV: &str = "KUC_STORYBOOK_MOUSE_TRACE";
const REPORT_POINTER_X: f32 = 12.25;
const REPORT_POINTER_Y: f32 = 34.75;
const REPORT_OPTIONAL_INDEX: usize = 3;
const REPORT_SEGMENT_X: usize = 4;
const REPORT_SEGMENT_WIDTH: usize = 8;
const REPORT_TRACK_WIDTH: usize = 12;

pub(super) trait MouseTraceWindow {
    fn mouse_pos(&self) -> Option<(f32, f32)>;
    fn size(&self) -> (usize, usize);
    fn left_down(&self) -> bool;
}

impl MouseTraceWindow for Window {
    fn mouse_pos(&self) -> Option<(f32, f32)> {
        self.get_unscaled_mouse_pos(MouseMode::Discard)
    }

    fn size(&self) -> (usize, usize) {
        self.get_size()
    }

    fn left_down(&self) -> bool {
        self.get_mouse_down(MouseButton::Left)
    }
}

pub(super) fn record(
    window: &dyn MouseTraceWindow,
    state: &StorybookWindowState,
    frame_index: usize,
) {
    let path = env::var(TRACE_PATH_ENV).ok();
    record_to_optional_path(window, state, frame_index, path.as_deref());
}

fn record_to_optional_path(
    window: &dyn MouseTraceWindow,
    state: &StorybookWindowState,
    frame_index: usize,
    path: Option<&str>,
) {
    let Some(path) = path else {
        return;
    };
    let mouse_pos = window.mouse_pos();
    let (width, height) = window.size();
    let left_down = window.left_down();
    let result = OpenOptions::new()
        .create(true)
        .append(true)
        .open(Path::new(path))
        .and_then(|mut file| {
            writer::append_trace_line(
                &mut file,
                state,
                frame_index,
                mouse_pos,
                width,
                height,
                left_down,
            )
        });
    if let Err(error) = result {
        eprintln!("failed to record mouse trace at {path}: {error}");
    }
}

fn progress_segment_snapshot(
    state: &StorybookWindowState,
    screen_state: &super::screen_state::StorybookScreenState,
) -> Option<ProgressSegmentMotionSnapshot> {
    progress_segment_motion_snapshot(ScenarioContext {
        selected_page: state.selected_page,
        selected_instance_id: state.selected_instance_id,
        preset_index: state.preset_index,
        preset_tab_scroll_x: state.preset_tab_scroll_x,
        tree_expansion: state.tree_expansion,
        scrollbar_visible: state.scrollbar_visible,
        panel_scroll: state.panel_scroll,
        screen_state,
        show_navigation_lines: state.show_navigation_lines,
        show_navigation_text_connectors: state.show_navigation_text_connectors,
    })
}

pub(super) fn runtime_report() -> StorybookMouseTraceRuntimeReport {
    let pointer_values_formatted =
        format_mouse_position(Some((REPORT_POINTER_X, REPORT_POINTER_Y)))
            == ("12.2".to_string(), "34.8".to_string())
            && format_mouse_position(None) == ("null".to_string(), "null".to_string());
    let optional_index_formatted = format_optional_index(Some(REPORT_OPTIONAL_INDEX)) == "3"
        && format_optional_index(None) == "null";
    let progress_segment_formatted = format_progress_segment(Some(ProgressSegmentMotionSnapshot {
        x: REPORT_SEGMENT_X,
        width: REPORT_SEGMENT_WIDTH,
        track_x: 0,
        track_width: REPORT_TRACK_WIDTH,
    })) == ("4".to_string(), "8".to_string())
        && format_progress_segment(None) == ("null".to_string(), "null".to_string());

    StorybookMouseTraceRuntimeReport {
        pointer_values_formatted,
        optional_index_formatted,
        progress_segment_formatted,
    }
}

fn format_mouse_position(mouse_pos: Option<(f32, f32)>) -> (String, String) {
    match mouse_pos {
        Some((x, y)) => (format!("{x:.1}"), format!("{y:.1}")),
        None => ("null".to_string(), "null".to_string()),
    }
}

fn format_optional_index(index: Option<usize>) -> String {
    match index {
        Some(index) => index.to_string(),
        None => "null".to_string(),
    }
}

fn format_progress_segment(segment: Option<ProgressSegmentMotionSnapshot>) -> (String, String) {
    match segment {
        Some(segment) => (segment.x.to_string(), segment.width.to_string()),
        None => ("null".to_string(), "null".to_string()),
    }
}

fn escape_json(value: &str) -> String {
    value
        .chars()
        .flat_map(|character| match character {
            '"' => "\\\"".chars().collect::<Vec<_>>(),
            '\\' => "\\\\".chars().collect::<Vec<_>>(),
            '\n' => "\\n".chars().collect::<Vec<_>>(),
            '\r' => "\\r".chars().collect::<Vec<_>>(),
            '\t' => "\\t".chars().collect::<Vec<_>>(),
            other => vec![other],
        })
        .collect()
}

#[cfg(test)]
#[path = "window_mouse_trace/tests.rs"]
mod tests;
