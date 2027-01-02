use super::*;

pub(super) fn frame(
    context: &egui::Context,
    adapter: &mut EguiCommandChromeAdapter,
    strip: &mut CommandChromeSearchStrip,
    events: Vec<egui::Event>,
) -> katana_ui_core::egui::command_chrome::EguiCommandChromeSearchOutput {
    frame_observed(context, adapter, strip, events, false).0
}

pub(super) fn frame_observed(
    context: &egui::Context,
    adapter: &mut EguiCommandChromeAdapter,
    strip: &mut CommandChromeSearchStrip,
    events: Vec<egui::Event>,
    discard: bool,
) -> (
    katana_ui_core::egui::command_chrome::EguiCommandChromeSearchOutput,
    String,
) {
    context.enable_accesskit();
    let mut output = None;
    let mut passes = 0;
    let mut full = context.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(900.0, 240.0),
            )),
            events,
            ..egui::RawInput::default()
        },
        |ui| {
            if discard && passes == 0 {
                ui.ctx().request_discard("text retry");
            }
            passes += 1;
            output = Some(
                adapter
                    .show_search_strip(
                        ui,
                        strip,
                        &raster_style(),
                        &paint_style(),
                        &search_style(),
                        false,
                    )
                    .expect("search strip"),
            );
        },
    );
    full.textures_delta.clear();
    if discard {
        assert_eq!(passes, 2);
    }
    let update = full.platform_output.accesskit_update.unwrap();
    let focused = update
        .nodes
        .iter()
        .find(|(id, _)| *id == update.focus)
        .and_then(|(_, n)| n.label())
        .unwrap_or_default();
    (output.expect("output"), focused.to_owned())
}

pub(super) fn strip(mode: ReplaceMode) -> CommandChromeSearchStrip {
    let replace = if mode == ReplaceMode::Disabled {
        CommandChromeCapability::unavailable("read only")
    } else {
        CommandChromeCapability::available()
    };
    CommandChromeSearchStrip::new(
        SearchControlStrip::new("Search")
            .stable_state_id("focus-contract")
            .query("x")
            .result_position(1, Some(0))
            .replace_mode(mode),
        SearchControlStrings {
            strip: text("Search"),
            query: text("Find"),
            replace: text("Replace with"),
            match_case: text("Case"),
            whole_word: text("Word"),
            use_regex: text("Regex"),
            previous: text("Prev"),
            next: text("Next"),
            replace_one: text("Replace"),
            replace_all: text("Replace all"),
            close: text("Close"),
            result_summary: SearchResultSummaryTemplate {
                empty: String::new(),
                zero_results: "0".to_owned(),
                single_result: "1".to_owned(),
                indexed_result: "{active}/{count}".to_owned(),
                count_results: "{count}".to_owned(),
            },
        },
    )
    .capabilities(SearchControlCapabilities {
        regex: CommandChromeCapability::available(),
        replace,
        navigation: CommandChromeCapability::available(),
        close: CommandChromeCapability::available(),
    })
}

fn text(value: &str) -> CommandChromeText {
    CommandChromeText::new(value, value, value)
}
fn font() -> FontToken {
    FontToken {
        name: "contract".to_owned(),
        family: FontFamily::Monospace,
        size: 16.0,
        weight: 400,
    }
}
fn raster_style() -> CommandChromeRasterStyle {
    CommandChromeRasterStyle {
        font: font(),
        text_color_rgba: [235, 235, 235, 255],
        icon_color: RgbaColor::new(235, 235, 235, 255),
        line_height_px: 24.0,
        icon_size_px: 16,
    }
}
fn paint_style() -> CommandChromePaintStyle {
    CommandChromePaintStyle {
        action_rgba: [32, 32, 32, 255],
        hovered_action_rgba: [56, 72, 96, 255],
        disabled_action_rgba: [24, 24, 24, 255],
    }
}
fn search_style() -> EguiCommandChromeSearchStyle {
    EguiCommandChromeSearchStyle {
        input_raster: TextSurfaceRasterStyle::new(font(), [235, 235, 235, 255], 24.0),
        input_paint: TextSurfacePaintStyle {
            background_rgba: [24, 24, 24, 255],
            gutter_background_rgba: [24, 24, 24, 255],
            gutter_paints: Vec::new(),
            selection_rgba: [64, 96, 160, 180],
            preedit_rgba: [255, 196, 64, 255],
            caret_rgba: [255, 255, 255, 255],
            annotation_paints: Vec::new(),
        },
        input_width_px: 192,
        input_height_px: 28,
        gap_px: 8,
        control_padding_px: 6,
        active_control_rgba: [64, 96, 160, 255],
    }
}
