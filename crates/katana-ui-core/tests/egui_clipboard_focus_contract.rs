#![cfg(feature = "egui")]

use katana_ui_core::egui::command_chrome::{
    CommandChromePaintStyle, CommandChromeRasterStyle, EguiCommandChromeAdapter,
    EguiCommandChromeSearchStyle,
};
use katana_ui_core::egui::text_surface::{TextSurfacePaintStyle, TextSurfaceRasterStyle};
use katana_ui_core::molecule::RgbaColor;
use katana_ui_core::molecule::command_chrome::{
    CommandChromeCapability, CommandChromeSearchStrip, CommandChromeText,
    SearchControlCapabilities, SearchControlStrings, SearchResultSummaryTemplate,
};
use katana_ui_core::molecule::structured::{ReplaceMode, SearchControlStrip};
use katana_ui_core::text_raster::PlatformTextRasterConfig;
use katana_ui_core::theme::{FontFamily, FontToken};

#[path = "egui_clipboard_focus_contract/support.rs"]
mod support;
use support::{frame, strip};

#[test]
fn reopening_find_reacquires_only_the_requested_input() {
    let ctx = egui::Context::default();
    let mut adapter = EguiCommandChromeAdapter::default();
    for name in ["open", "reopen"] {
        let mut search = strip(ReplaceMode::Visible);
        search.synchronize_query_focus_request(Some(
            katana_ui_core::text_surface::TextSurfaceFocusRequest::new(
                katana_ui_core::text_surface::TextSurfaceFocusRequestToken::new(name),
                true,
            ),
        ));
        let (_, label) = support::frame_observed(&ctx, &mut adapter, &mut search, vec![], true);
        assert_eq!(label, "Find");
        frame(
            &ctx,
            &mut adapter,
            &mut search,
            vec![egui::Event::Text("y".into())],
        );
        assert_eq!(
            (search.query_model(), search.replace_value_model()),
            ("xy", "")
        );
        let mut closed = ctx.run_ui(Default::default(), |ui| ui.button("other").request_focus());
        closed.textures_delta.clear();
    }
}

#[test]
fn query_focus_request_stays_on_find_for_all_replace_visibility_states() {
    for mode in [
        ReplaceMode::Hidden,
        ReplaceMode::Disabled,
        ReplaceMode::Visible,
    ] {
        let context = egui::Context::default();
        context.enable_accesskit();
        let mut adapter = EguiCommandChromeAdapter::new(
            PlatformTextRasterConfig::default(),
            katana_ui_core::svg_raster::UiSvgRasterConfig::default(),
        );
        let mut strip = strip(mode);
        strip.synchronize_query_focus_request(Some(
            katana_ui_core::text_surface::TextSurfaceFocusRequest::new(
                katana_ui_core::text_surface::TextSurfaceFocusRequestToken::new("find-once"),
                true,
            ),
        ));
        let (_, first) =
            support::frame_observed(&context, &mut adapter, &mut strip, Vec::new(), false);
        assert_eq!(first, "Find");
        let (output, focused) = support::frame_observed(
            &context,
            &mut adapter,
            &mut strip,
            vec![egui::Event::Text("y".to_owned())],
            true,
        );
        assert_eq!(focused, "Find");
        assert_eq!(strip.query_model(), "xy");
        assert_eq!(strip.replace_value_model(), "");
        assert!(
            output
                .record
                .focused_target
                .as_deref()
                .is_some_and(|id| id.ends_with(":query"))
        );
    }
}

#[test]
fn explicit_replace_focus_and_ime_input_are_not_reclaimed_by_find_request() {
    let context = egui::Context::default();
    let mut adapter = EguiCommandChromeAdapter::default();
    let mut strip = strip(ReplaceMode::Visible);
    let token = katana_ui_core::text_surface::TextSurfaceFocusRequest::new(
        katana_ui_core::text_surface::TextSurfaceFocusRequestToken::new("move-to-replace"),
        true,
    );
    strip.synchronize_query_focus_request(Some(token.clone()));
    let first = frame(&context, &mut adapter, &mut strip, Vec::new());
    let replace = first
        .record
        .replace
        .expect("replace input")
        .frame
        .content_bounds;
    let _ = frame(
        &context,
        &mut adapter,
        &mut strip,
        vec![egui::Event::PointerButton {
            pos: egui::pos2(replace.x as f32 + 2.0, replace.y as f32 + 2.0),
            button: egui::PointerButton::Primary,
            pressed: true,
            modifiers: egui::Modifiers::NONE,
        }],
    );
    let _ = frame(
        &context,
        &mut adapter,
        &mut strip,
        vec![egui::Event::PointerButton {
            pos: egui::pos2(replace.x as f32 + 2.0, replace.y as f32 + 2.0),
            button: egui::PointerButton::Primary,
            pressed: false,
            modifiers: egui::Modifiers::NONE,
        }],
    );
    assert!(!strip.synchronize_query_focus_request(Some(token)));
    let output = frame(
        &context,
        &mut adapter,
        &mut strip,
        vec![egui::Event::Ime(egui::ImeEvent::Commit("z".to_owned()))],
    );
    assert!(output.text_events.iter().any(|event| matches!(
        event,
        katana_ui_core::text_surface::TextSurfaceEvent::TextArea(
            katana_ui_core::atom::TextAreaEvent::ImeCommit(value)
        ) if value == "z"
    )));
    assert_eq!(strip.query_model(), "x");
    assert_eq!(strip.replace_value_model(), "z");
}

#[test]
fn consumed_find_token_survives_reprojection_and_routes_ime_to_find_once() {
    let context = egui::Context::default();
    let mut adapter = EguiCommandChromeAdapter::default();
    let mut strip = strip(ReplaceMode::Visible);
    let token = katana_ui_core::text_surface::TextSurfaceFocusRequestToken::new("reproject-once");
    strip.synchronize_query_focus_request(Some(
        katana_ui_core::text_surface::TextSurfaceFocusRequest::new(token.clone(), true),
    ));
    let _ = frame(&context, &mut adapter, &mut strip, Vec::new());
    let typed = frame(
        &context,
        &mut adapter,
        &mut strip,
        vec![egui::Event::Text("y".to_owned())],
    );
    assert!(
        typed
            .record
            .focused_target
            .as_deref()
            .is_some_and(|id| id.ends_with(":query"))
    );
    assert_eq!(strip.query_model(), "xy");
    assert!(!strip.synchronize_query_focus_request(Some(
        katana_ui_core::text_surface::TextSurfaceFocusRequest::new(token, true),
    )));
    let _ = frame(&context, &mut adapter, &mut strip, Vec::new());
    let committed = frame(
        &context,
        &mut adapter,
        &mut strip,
        vec![egui::Event::Ime(egui::ImeEvent::Commit("z".to_owned()))],
    );
    assert!(committed.text_events.iter().any(|event| matches!(
        event,
        katana_ui_core::text_surface::TextSurfaceEvent::TextArea(
            katana_ui_core::atom::TextAreaEvent::ImeCommit(value)
        ) if value == "z"
    )));
    assert_eq!(strip.query_model(), "xyz");
    assert_eq!(strip.replace_value_model(), "");
}
