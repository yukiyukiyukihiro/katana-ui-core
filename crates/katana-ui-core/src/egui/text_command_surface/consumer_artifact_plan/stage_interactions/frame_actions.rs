use super::super::execution_frame::{interaction_error, show_frame};
use super::super::stage_input::{RESIZED_VIEWPORT_DIMENSIONS, raw_input};
use super::super::{
    ConsumerArtifactPlanError, EguiTextCommandSurfaceHostRoot, GenericInteractionClass,
};
use crate::egui::text_command_surface::{KucInteractionActionClass, KucInteractionSelector};

pub(super) fn apply_bound_action(
    root: &mut EguiTextCommandSurfaceHostRoot,
    context: &egui::Context,
    frame: crate::egui::text_command_surface::EguiTextCommandSurfaceHostRootFrame,
    action_target: &str,
    action_class: KucInteractionActionClass,
) -> Result<
    crate::egui::text_command_surface::EguiTextCommandSurfaceHostRootFrame,
    ConsumerArtifactPlanError,
> {
    let mut request = frame
        .interaction_locator()
        .request(KucInteractionSelector::new(action_target, action_class))
        .map_err(interaction_error)?;
    let mut input = raw_input(GenericInteractionClass::ToolbarActivation);
    request
        .apply_to_raw_input_once(&mut input)
        .map_err(interaction_error)?;
    let applied = show_frame(root, context, input)?;
    ensure_bound_action_event(applied.contains_command_activation(
        action_target,
        action_class == KucInteractionActionClass::FloatingToolbar,
    ))
    .map(|()| applied)
}

pub(super) fn ensure_viewport_resize(
    before: (u32, u32),
    after: (u32, u32),
) -> Result<(), ConsumerArtifactPlanError> {
    if before == after {
        return Err(interaction_error(
            "viewport resize did not change root dimensions",
        ));
    }
    if after != RESIZED_VIEWPORT_DIMENSIONS {
        return Err(interaction_error(
            "viewport resize did not produce the requested root dimensions",
        ));
    }
    Ok(())
}

pub(super) fn apply_context_menu(
    root: &mut EguiTextCommandSurfaceHostRoot,
    context: &egui::Context,
    frame: crate::egui::text_command_surface::EguiTextCommandSurfaceHostRootFrame,
    class: GenericInteractionClass,
) -> Result<
    crate::egui::text_command_surface::EguiTextCommandSurfaceHostRootFrame,
    ConsumerArtifactPlanError,
> {
    let mut request = frame
        .interaction_locator()
        .request_context_open()
        .map_err(interaction_error)?;
    let mut input = raw_input(class);
    request
        .apply_to_raw_input_once(&mut input)
        .map_err(interaction_error)?;
    let applied = show_frame(root, context, input)?;
    ensure_context_menu_opened(
        applied.contains_context_menu_opened(),
        applied.context_menu_is_visible(),
    )
    .map(|()| applied)
}

pub(super) fn apply_accesskit_activation(
    root: &mut EguiTextCommandSurfaceHostRoot,
    context: &egui::Context,
    frame: crate::egui::text_command_surface::EguiTextCommandSurfaceHostRootFrame,
    action_target: &str,
) -> Result<
    crate::egui::text_command_surface::EguiTextCommandSurfaceHostRootFrame,
    ConsumerArtifactPlanError,
> {
    let mut request = frame
        .interaction_locator()
        .request_accesskit_activation(action_target, KucInteractionActionClass::Toolbar)
        .map_err(interaction_error)?;
    let mut input = raw_input(GenericInteractionClass::AccessibilityActivation);
    request
        .apply_to_raw_input_once(&mut input)
        .map_err(interaction_error)?;
    let applied = show_frame(root, context, input)?;
    ensure_bound_action_event(applied.contains_command_activation(action_target, false))
        .map(|()| applied)
}

pub(super) fn apply_viewport_resize(
    root: &mut EguiTextCommandSurfaceHostRoot,
    context: &egui::Context,
    frame: crate::egui::text_command_surface::EguiTextCommandSurfaceHostRootFrame,
) -> Result<
    crate::egui::text_command_surface::EguiTextCommandSurfaceHostRootFrame,
    ConsumerArtifactPlanError,
> {
    let before = frame.record().dimensions();
    show_frame(
        root,
        context,
        raw_input(GenericInteractionClass::ViewportResize),
    )
    .and_then(|resized| {
        let after = resized.record().dimensions();
        ensure_viewport_resize(
            (before.width(), before.height()),
            (after.width(), after.height()),
        )
        .map(|()| resized)
    })
}

pub(super) fn ensure_bound_action_event(observed: bool) -> Result<(), ConsumerArtifactPlanError> {
    if !observed {
        return Err(interaction_error(
            "bound action did not emit an activation event",
        ));
    }
    Ok(())
}

pub(super) fn ensure_context_menu_opened(
    observed_event: bool,
    visible: bool,
) -> Result<(), ConsumerArtifactPlanError> {
    if !observed_event {
        return Err(interaction_error(
            "context menu did not emit an opened event",
        ));
    }
    if !visible {
        return Err(interaction_error("context menu was not visible"));
    }
    Ok(())
}
