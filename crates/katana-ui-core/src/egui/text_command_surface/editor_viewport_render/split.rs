use super::super::{EditorSplitAxis, EditorViewportInput, EditorViewportLayoutMode};
use super::{
    EditorViewportLayout, EditorViewportProjectionLease, SPLIT_HANDLE_WIDTH,
    clamp_split_ratio_percent,
};

pub(in super::super) fn layout(
    ui: &mut egui::Ui,
    body: egui::Rect,
    lease: &mut EditorViewportProjectionLease,
) -> EditorViewportLayout {
    let EditorViewportLayoutMode::Split {
        axis,
        preview_first,
    } = lease.mode
    else {
        return EditorViewportLayout {
            document: body,
            preview: body,
            handle: None,
            input: None,
        };
    };
    let vertical = axis == EditorSplitAxis::Vertical;
    let dim = usize::from(vertical);
    let available = (body.size()[dim] - SPLIT_HANDLE_WIDTH).max(0.0);
    let id = ui.make_persistent_id(("kuc.generic-editor-split", axis, preview_first));
    let input = resize(ui, id, lease, vertical, preview_first, available);
    let document_extent = available * f32::from(lease.split_ratio_percent) / 100.0;
    let first_extent = if preview_first {
        available - document_extent
    } else {
        document_extent
    };
    let mut first = body;
    let mut second = body;
    first.max[dim] = body.min[dim] + first_extent;
    second.min[dim] = (first.max[dim] + SPLIT_HANDLE_WIDTH).min(body.max[dim]);
    let mut handle = body;
    handle.min[dim] = first.max[dim];
    handle.max[dim] = second.min[dim];
    paint_handle(ui, handle, id);
    let (document, preview) = if preview_first {
        (second, first)
    } else {
        (first, second)
    };
    EditorViewportLayout {
        document,
        preview,
        handle: Some(handle),
        input,
    }
}

fn paint_handle(ui: &egui::Ui, handle: egui::Rect, id: egui::Id) {
    let response = ui.interact(handle, id, egui::Sense::click_and_drag());
    response.widget_info(|| {
        egui::WidgetInfo::labeled(egui::Role::Slider, ui.is_enabled(), "Editor split")
    });
    if response.drag_started() || response.clicked() {
        response.request_focus();
    }
    ui.painter()
        .rect_filled(handle, 0.0, ui.visuals().widgets.inactive.bg_fill);
}
fn resize_key(ui: &egui::Ui, vertical: bool) -> i32 {
    let (less, more) = if vertical {
        (egui::Key::ArrowUp, egui::Key::ArrowDown)
    } else {
        (egui::Key::ArrowLeft, egui::Key::ArrowRight)
    };
    ui.input_mut(|input| {
        i32::from(input.consume_key(egui::Modifiers::NONE, more))
            - i32::from(input.consume_key(egui::Modifiers::NONE, less))
    })
}

fn resize(
    ui: &egui::Ui,
    id: egui::Id,
    lease: &mut EditorViewportProjectionLease,
    vertical: bool,
    preview_first: bool,
    available: f32,
) -> Option<EditorViewportInput> {
    let dim = usize::from(vertical);
    let before = lease.split_ratio_percent;
    let sign = if preview_first { -1 } else { 1 };
    /* WHY: 直前のハンドルが得た入力を先に解決し、新しい位置で描画・ヒット・支援技術を一致させる。 */
    let frame = ui.ctx().cumulative_frame_nr();
    let stamp = id.with("updated");
    let already = ui.ctx().data(|data| data.get_temp::<u64>(stamp)) == Some(frame);
    if ui.is_enabled()
        && !already
        && let Some(response) = ui.ctx().read_response(id)
    {
        let (base, delta) = if let Some(motion) = response.total_drag_delta() {
            /* WHY: 1%未満の移動を各フレームで切り捨てず、押下位置からの累積で求める。 */
            let start = id.with("drag-start");
            let initial = ui.ctx().data_mut(|data| {
                if response.drag_started() {
                    data.insert_temp(start, before);
                }
                data.get_temp::<u8>(start).unwrap_or(before)
            });
            (
                initial,
                (motion[dim] * 100.0 / available.max(1.0))
                    .clamp(-100.0, 100.0)
                    .round() as i32,
            )
        } else if response.has_focus() {
            (before, resize_key(ui, vertical))
        } else {
            (before, 0)
        };
        lease.split_ratio_percent = clamp_split_ratio_percent(i32::from(base) + sign * delta);
    }
    let changed = before != lease.split_ratio_percent;
    if changed {
        ui.ctx().data_mut(|data| data.insert_temp(stamp, frame));
    }

    (changed || already).then_some(EditorViewportInput::User)
}
