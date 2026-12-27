mod grid;
mod panel;
use katana_ui_core::layout::{ScrollArea, ScrollAxis, ScrollbarVisibility};
use katana_ui_core::render_model::{
    UiIconProps, UiImageSurfaceFit, UiImageSurfaceProps, UiImageSurfaceTransform, UiSvgPaintPolicy,
};
use katana_ui_core::widget::atoms::{ImageSurface, Input, TextArea};
use katana_ui_core::widget::molecules::{
    ChoiceItem, CloseableTab, CloseableTabGroup, CloseableTabStrip, ComboBox, SearchBox, SelectBox,
    SelectionList,
};

const PREVIEW_MILLI: u32 = 1_000;
const PREVIEW_RGBA: [u8; 4] = [24, 48, 96, 255];
const VIEWPORT_WIDTH: u32 = 220;
const VIEWPORT_HEIGHT: u32 = 480;
const CONTENT_HEIGHT: u32 = 960;

const SEARCH_SVG: &str =
    "<svg viewBox=\"0 0 16 16\"><circle cx=\"7\" cy=\"7\" r=\"4\"/><path d=\"M10 10l4 4\"/></svg>";
const CLOSE_SVG: &str = "<svg viewBox=\"0 0 16 16\"><path d=\"M4 4l8 8M12 4l-8 8\"/></svg>";
const DOC_SVG: &str = "<svg viewBox=\"0 0 16 16\"><path d=\"M4 2h7l2 2v10H4z\"/></svg>";

pub(crate) struct Fixtures;

impl Fixtures {
    pub(crate) fn search_input() -> Input {
        Input::new("Search")
            .placeholder("Search files")
            .leading_icon_slot("Search icon", Self::search_icon())
            .trailing_svg_icon_button("Clear", CLOSE_SVG, "consumer.search.clear")
    }

    pub(crate) fn quick_search_box() -> SearchBox {
        SearchBox::new("Quick search")
            .placeholder("Search symbols")
            .value("main")
            .clear_action("Clear")
            .submit_on_enter(true)
    }

    pub(crate) fn workspace_select() -> SelectBox {
        SelectBox::new("Workspace")
            .placeholder("Workspace")
            .item(ChoiceItem::new("source", "Source"))
            .item(ChoiceItem::new("tests", "Tests"))
            .item(ChoiceItem::new("docs", "Docs"))
            .selected_index(0)
    }

    pub(crate) fn symbol_combo() -> ComboBox {
        ComboBox::new("Symbol")
            .placeholder("Symbol")
            .item(ChoiceItem::new("main", "main"))
            .item(ChoiceItem::new("render", "render"))
            .item(ChoiceItem::new("tests", "tests"))
            .input_value("ma")
            .free_input(true)
    }

    pub(crate) fn notes_area() -> TextArea {
        TextArea::new("Notes")
            .placeholder("Write notes")
            .value("first line")
            .resize_enabled(true)
            .vertical_scroll_enabled(true)
            .vertical_scrollbar_visible(true)
    }

    pub(crate) fn preview_surface() -> ImageSurface {
        ImageSurface::new(
            "Preview image",
            UiImageSurfaceProps {
                fingerprint: "consumer-preview-surface".to_string(),
                width: 1,
                height: 1,
                display_width: 1,
                display_height: 1,
                display_width_milli: PREVIEW_MILLI,
                display_height_milli: PREVIEW_MILLI,
                rgba: PREVIEW_RGBA.to_vec(),
                content_scale: 100,
                fit: UiImageSurfaceFit::Contain,
                accessibility_label: "Consumer preview image".to_string(),
                selection_text: String::new(),
                highlight_rects: Vec::new(),
                transform: UiImageSurfaceTransform::default(),
            },
        )
    }

    pub(crate) fn workspace_tabs() -> CloseableTabStrip {
        CloseableTabStrip::new("Documents")
            .group(CloseableTabGroup::new("source", "Source"))
            .tab(
                CloseableTab::new("home", "Home")
                    .pinned(true)
                    .svg_icon(Self::doc_icon()),
            )
            .tab(
                CloseableTab::new("editor", "Editor")
                    .group_id("source")
                    .svg_icon(Self::doc_icon()),
            )
            .active_tab_id("editor")
    }

    pub(crate) fn navigation_list() -> SelectionList {
        SelectionList::new("Navigation")
            .item(ChoiceItem::new("home", "Home"))
            .item(ChoiceItem::new("editor", "Editor"))
            .item(ChoiceItem::new("settings", "Settings"))
            .selected_index(0)
    }

    pub(crate) fn navigation_scroll() -> ScrollArea {
        ScrollArea::new()
            .axis(ScrollAxis::Vertical)
            .viewport(VIEWPORT_WIDTH, VIEWPORT_HEIGHT)
            .content_extent(VIEWPORT_WIDTH, CONTENT_HEIGHT)
            .scrollbar_visibility(ScrollbarVisibility::Auto)
    }

    pub(crate) fn doc_icon() -> UiIconProps {
        UiIconProps::new(DOC_SVG)
            .role("document")
            .paint_policy(UiSvgPaintPolicy::CurrentColor)
    }

    fn search_icon() -> UiIconProps {
        UiIconProps::new(SEARCH_SVG)
            .role("search")
            .paint_policy(UiSvgPaintPolicy::CurrentColor)
    }
}
