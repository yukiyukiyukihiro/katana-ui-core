use super::{ACCESSIBLE_SCROLL_STEP, ScrollState, button_bounds};

fn wheel_delta(ui: &egui::Ui, rect: egui::Rect, captured_by_outline: bool) -> f32 {
    if !captured_by_outline && ui.is_enabled() && ui.rect_contains_pointer(rect) {
        ui.input(|input| {
            input
                .raw
                .events
                .iter()
                .filter_map(|event| match event {
                    egui::Event::MouseWheel { delta, unit, .. } => Some(
                        delta.y
                            * match unit {
                                egui::MouseWheelUnit::Point => 1.0,
                                egui::MouseWheelUnit::Line => ACCESSIBLE_SCROLL_STEP,
                                egui::MouseWheelUnit::Page => rect.height(),
                            },
                    ),
                    _ => None,
                })
                .sum::<f32>()
        })
    } else {
        0.0
    }
}
pub(super) fn apply_scroll_input(
    ui: &mut egui::Ui,
    rect: egui::Rect,
    id: egui::Id,
    state: &mut ScrollState,
    maximum: f32,
    outline_captures_wheel: bool,
    accept: bool,
) {
    let enabled = ui.is_enabled();
    let (scroll_down_requested, scroll_up_requested) = ui.input_mut(|input| {
        let mut scroll_down_requested = false;
        let mut scroll_up_requested = false;
        if enabled {
            input.consume_accesskit_action_requests(id, |request| {
                match request.action {
                    egui::accesskit::Action::ScrollDown => scroll_down_requested = true,
                    egui::accesskit::Action::ScrollUp => scroll_up_requested = true,
                    _ => return false,
                }
                true
            });
        }
        (scroll_down_requested, scroll_up_requested)
    });
    let response = ui.interact(rect, id, egui::Sense::hover());
    ui.ctx().accesskit_node_builder(response.id, |node| {
        node.set_role(egui::accesskit::Role::ScrollView);
        node.set_label("Preview scroll");
        if !enabled {
            node.set_disabled();
        } else if maximum > 0.0 {
            node.add_action(egui::accesskit::Action::ScrollDown);
            node.add_action(egui::accesskit::Action::ScrollUp);
        }
    });
    if !accept {
        return;
    }
    let delta = wheel_delta(ui, rect, outline_captures_wheel);
    state.offset = (state.offset - delta).clamp(0.0, maximum);
    if scroll_down_requested {
        state.offset = (state.offset + ACCESSIBLE_SCROLL_STEP).min(maximum);
    }
    if scroll_up_requested {
        state.offset = (state.offset - ACCESSIBLE_SCROLL_STEP).max(0.0);
    }
}
pub(in super::super) fn register_back_to_top(ui: &egui::Ui, rect: egui::Rect, id: egui::Id) {
    let button = ui.interact(
        button_bounds(rect),
        id.with("back-to-top"),
        egui::Sense::click(),
    );
    button.widget_info(|| {
        egui::WidgetInfo::labeled(egui::Role::Button, button.enabled(), "先頭へ戻る")
    });
}

pub(super) fn back_to_top_requested(ui: &egui::Ui, id: egui::Id) -> bool {
    /* WHY: 確定済みの入力で画像の表示位置を先に決め、ボタンの当たり判定は描画順に登録する。 */
    let Some(button) = ui.ctx().read_response(id.with("back-to-top")) else {
        return false;
    };
    let keyboard = ui.is_enabled()
        && button.has_focus()
        && ui.input_mut(|input| {
            input.consume_key(egui::Modifiers::NONE, egui::Key::Enter)
                || input.consume_key(egui::Modifiers::NONE, egui::Key::Space)
        });
    ui.is_enabled()
        && (button.clicked()
            || keyboard
            || ui.input(|input| {
                input.has_accesskit_action_request(button.id, egui::accesskit::Action::Click)
            }))
}
