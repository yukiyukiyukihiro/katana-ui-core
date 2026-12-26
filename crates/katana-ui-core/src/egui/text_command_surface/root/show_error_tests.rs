use super::*;

use crate::atom::TextArea;

use crate::egui::text_command_surface::{EguiTextCommandSurface, KucGlobalActionsProjection};

use crate::text_raster::PlatformFontCatalog;

use crate::text_surface::{TextSurface, TextSurfaceProps, TextSurfaceViewport};

use std::sync::Arc;

const WIDTH: u32 = 640;

const HEIGHT: u32 = 320;

struct RetainGlobal(Option<super::super::EguiTextCommandSurfaceRootEventTransport>);

#[path = "show_error_tests/global_transport.rs"]
mod global_transport;

#[test]
fn shortcut_only_global_actions_dispatch_without_rendering_a_menu_or_accesskit_entry() {
    use super::super::{KucGlobalAction, KucGlobalActionTarget, KucGlobalShortcut};
    let mut root = root();
    root.global_actions = Some(KucGlobalActionsProjection::shortcut_only().action(
        KucGlobalAction::new(
            KucGlobalActionTarget::from_opaque_bytes(b"shortcut-only"),
            "Shortcut only",
            KucGlobalShortcut::new(egui::Key::F, egui::Modifiers::COMMAND),
        ),
    ));
    let context = egui::Context::default();
    let mut result = None;
    let mut output = context.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(WIDTH as f32, HEIGHT as f32),
            )),
            events: vec![egui::Event::Key {
                key: egui::Key::F,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers::COMMAND,
            }],
            ..Default::default()
        },
        |ui| result = Some(root.show(ui, &TextCommandSurfaceStyle::standard().expect("style"))),
    );
    output.textures_delta.clear();
    let frame = result.expect("frame").expect("show");

    assert!(frame.events().has_global_events());
    assert!(root.global_renderer.is_none());
    assert!(!frame.accesskit_evidence.iter().any(|entry| {
        entry.target_class == crate::egui::accesskit_frame::AccessKitTargetClass::GlobalActionMenu
    }));
}

#[path = "show_error_tests/disabled_global_menu.rs"]
mod disabled_global_menu;

#[test]
fn failed_global_raster_keeps_initialized_renderer_for_retry() {
    let mut root = root();
    root.global_actions = Some(KucGlobalActionsProjection::new(""));
    let context = egui::Context::default();
    let mut result = None;
    let mut output = context.run_ui(egui::RawInput::default(), |ui| {
        result = Some(root.show(ui, &TextCommandSurfaceStyle::standard().expect("style")));
    });
    output.textures_delta.clear();
    assert!(matches!(
        result,
        Some(Err(EguiTextCommandSurfaceRootError::GlobalActionRaster(_)))
    ));
    assert!(root.global_renderer.is_some());
    root.global_actions = Some(KucGlobalActionsProjection::new("Actions"));
    let mut result = None;
    let mut output = context.run_ui(egui::RawInput::default(), |ui| {
        result = Some(root.show(ui, &TextCommandSurfaceStyle::standard().expect("style")));
    });
    output.textures_delta.clear();
    assert!(matches!(result, Some(Ok(_))));
    assert!(root.global_renderer.is_some());
    root.global_actions = Some(KucGlobalActionsProjection::new(""));
    let mut result = None;
    let mut output = context.run_ui(egui::RawInput::default(), |ui| {
        result = Some(root.show(ui, &TextCommandSurfaceStyle::standard().expect("style")));
    });
    output.textures_delta.clear();
    assert!(matches!(
        result,
        Some(Err(EguiTextCommandSurfaceRootError::GlobalActionRaster(_)))
    ));
    assert!(
        root.global_renderer.is_some(),
        "existing renderer survives the failed render"
    );
}

#[path = "show_error_tests/global_root.rs"]
mod global_root;
use global_root::root;

#[test]
fn diagnostics_layout_propagates_invalid_toolbar_measurement_and_recovers() {
    use crate::molecule::command_chrome::{CommandChromeAction, CommandChromeToolbar};
    use crate::render_model::UiIconProps;

    let mut root = root();
    let style = TextCommandSurfaceStyle::standard().expect("style");
    let context = egui::Context::default();
    root.surface.toolbar = Some(CommandChromeToolbar::new().action(
        CommandChromeAction::new("invalid", "Invalid").icon(UiIconProps::new("not-an-svg")),
    ));
    let mut result = None;
    let mut output = context.run_ui(egui::RawInput::default(), |ui| {
        result = Some(root.show(ui, &style));
    });
    output.textures_delta.clear();
    assert!(matches!(
        result,
        Some(Err(EguiTextCommandSurfaceRootError::Surface(
            super::super::EguiTextCommandSurfaceError::Chrome(_)
        )))
    ));
    root.surface.toolbar = None;
    let mut output = context.run_ui(egui::RawInput::default(), |ui| {
        result = Some(root.show(ui, &style));
    });
    output.textures_delta.clear();
    assert!(matches!(result, Some(Ok(_))));
}
