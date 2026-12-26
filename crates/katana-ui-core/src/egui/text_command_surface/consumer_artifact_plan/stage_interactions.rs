use super::execution_frame::{interaction_error, show_frame};

use super::stage_input::raw_input;

use super::text_interactions::{
    apply_scroll, apply_text_input, complete_search_navigation, complete_search_trace,
    complete_selection,
};

use super::{
    ConsumerArtifactPlanError, ConsumerArtifactSearchNavigationKey, EguiTextCommandSurfaceHostRoot,
    GenericInteractionClass,
};

use crate::egui::text_command_surface::KucInteractionActionClass;

mod clipboard;
mod frame_actions;
mod scope;

#[cfg(test)]
mod search_tests;

pub(super) use clipboard::apply_clipboard_stage;

use frame_actions::{
    apply_accesskit_activation, apply_bound_action, apply_context_menu, apply_viewport_resize,
};

#[cfg(test)]
mod tests;

pub(super) fn render_stage(
    root: &mut EguiTextCommandSurfaceHostRoot,
    context: &egui::Context,
    class: GenericInteractionClass,
    action_target: &str,
    search_navigation_key: Option<ConsumerArtifactSearchNavigationKey>,
) -> Result<
    crate::egui::text_command_surface::EguiTextCommandSurfaceHostRootFrame,
    ConsumerArtifactPlanError,
> {
    if class == GenericInteractionClass::Search {
        let _ = root.reopen_search_for_artifact();
    }
    let frame = show_frame(root, context, raw_input(initial_class(class)))?;
    match class {
        GenericInteractionClass::TextInput | GenericInteractionClass::ImeCommit => {
            apply_text_input(root, context, frame, class)
        }
        GenericInteractionClass::Selection => complete_selection(root, context, frame),
        GenericInteractionClass::Scroll => apply_scroll(root, context, frame),
        GenericInteractionClass::ToolbarActivation => apply_bound_action(
            root,
            context,
            frame,
            action_target,
            KucInteractionActionClass::Toolbar,
        ),
        GenericInteractionClass::FloatingToolbar => {
            let selected = complete_selection(root, context, frame)?;
            apply_bound_action(
                root,
                context,
                selected,
                action_target,
                KucInteractionActionClass::FloatingToolbar,
            )
        }
        GenericInteractionClass::ContextMenu => apply_context_menu(root, context, frame, class),
        GenericInteractionClass::Search => match search_navigation_key {
            Some(key) => complete_search_navigation(root, context, frame, key),
            None => complete_search_trace(root, context, frame),
        },
        GenericInteractionClass::DiagnosticsScopeActivation => {
            scope::activate(root, context, frame, action_target)
        }
        GenericInteractionClass::AccessibilityActivation => {
            apply_accesskit_activation(root, context, frame, action_target)
        }
        GenericInteractionClass::ViewportResize => apply_viewport_resize(root, context, frame),
        GenericInteractionClass::Clipboard => Err(interaction_error(
            "clipboard stages require a typed host clipboard port",
        )),
    }
}

fn initial_class(class: GenericInteractionClass) -> GenericInteractionClass {
    match class {
        GenericInteractionClass::TextInput
        | GenericInteractionClass::ImeCommit
        | GenericInteractionClass::Scroll
        | GenericInteractionClass::Search
        | GenericInteractionClass::ViewportResize
        | GenericInteractionClass::Clipboard => GenericInteractionClass::Selection,
        _ => class,
    }
}
