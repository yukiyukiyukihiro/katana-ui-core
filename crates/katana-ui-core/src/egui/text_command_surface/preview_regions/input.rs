use super::{NavigationSubmission, NavigationTarget, PreviewRegion, PreviewRegionsProjectionLease};
pub(in super::super) fn show(
    ui: &mut egui::Ui,
    regions: &PreviewRegionsProjectionLease,
    destination: egui::Rect,
    clip: egui::Rect,
) -> Vec<NavigationSubmission> {
    if !regions.image_size.is_finite() || regions.image_size.min_elem() <= 0.0 {
        return Vec::new();
    }
    let source = egui::Rect::from_min_size(egui::Pos2::ZERO, regions.image_size);
    let transform = egui::emath::RectTransform::from_to(source, destination);
    let visible_clip = destination.intersect(clip).intersect(ui.clip_rect());
    let mut submissions = Vec::new();
    for (index, region) in regions.regions.iter().enumerate() {
        if !region.image_bounds.is_finite() {
            continue;
        }
        let enabled = ui.is_enabled()
            && region.enabled
            && (region.target.is_some() || region.context_target.is_some());
        let hit_bounds = transform
            .transform_rect(region.image_bounds)
            .intersect(visible_clip);
        if !hit_bounds.is_positive() {
            continue;
        }
        let id = ui.make_persistent_id((
            "kuc.preview.region",
            regions.identity,
            regions.generation,
            index,
            &region.key,
        ));
        let response = ui.interact(
            hit_bounds,
            id,
            if enabled {
                egui::Sense::click()
            } else {
                egui::Sense::hover()
            },
        );
        publish(ui, region, &response, enabled);
        if !enabled {
            continue;
        }
        let target = activation(ui, region, &response);
        if let Some(target) = target {
            submissions.push(regions.port.submit(target.clone()));
        }
    }
    submissions
}

fn publish(ui: &egui::Ui, region: &PreviewRegion, response: &egui::Response, enabled: bool) {
    let id = response.id;
    let accessible_name = if region.accessibility_label.is_empty() {
        &region.label
    } else {
        &region.accessibility_label
    };
    let label = region.state.as_deref().map_or_else(
        || accessible_name.clone(),
        |state| format!("{accessible_name} ({state})"),
    );
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, enabled, &label));
    ui.ctx().accesskit_node_builder(id, |node| {
        node.set_role(egui::accesskit::Role::Button);
        node.set_label(&label);
        if let Some(value) = region.checked {
            node.set_role(egui::accesskit::Role::CheckBox);
            node.set_toggled(value.into());
        }
        if enabled && region.context_target.is_some() {
            node.add_action(egui::accesskit::Action::ShowContextMenu);
        }
        if region.target.is_none() {
            node.remove_action(egui::accesskit::Action::Click);
        }
        if !enabled {
            node.set_disabled();
        }
    });
}
fn activation<'a>(
    ui: &egui::Ui,
    region: &'a PreviewRegion,
    response: &egui::Response,
) -> Option<&'a NavigationTarget> {
    let keyboard = response.has_focus()
        && ui.input_mut(|input| {
            input.consume_key(egui::Modifiers::NONE, egui::Key::Enter)
                || input.consume_key(egui::Modifiers::NONE, egui::Key::Space)
        });
    /* WHY: egui の近傍ヒット補正でクリップ外の余白まで作動させない。 */
    let inside = response
        .interact_pointer_pos()
        .is_some_and(|pos| response.interact_rect.contains(pos));
    let click = (response.clicked_by(egui::PointerButton::Primary) && inside)
        || keyboard
        || ui.input(|input| {
            input.has_accesskit_action_request(response.id, egui::accesskit::Action::Click)
        });
    let context = (response.secondary_clicked() && inside)
        || ui.input(|input| {
            input
                .has_accesskit_action_request(response.id, egui::accesskit::Action::ShowContextMenu)
        });
    if context {
        region.context_target.as_ref()
    } else if click {
        region.target.as_ref()
    } else {
        None
    }
}
