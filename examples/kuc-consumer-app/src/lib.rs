use katana_ui_core::component::ComponentTree;
use katana_ui_core::layout::{Column, ScrollArea, SplitPane, SplitPaneAxis, SplitPaneResizeMode};
use katana_ui_core::panel::{Panel, PanelRegion};
use katana_ui_core::render_model::{UiNodeKind, UiTree};
use katana_ui_core::theme::ThemeSnapshot;
use katana_ui_core::widget::atoms::{ImageSurface, Input, TextArea};
use katana_ui_core::widget::molecules::{
    CloseableTabStrip, ComboBox, GenericGrid, SearchBox, SelectBox, SelectionList,
};

mod actions;
mod fixtures;
mod queries;
#[cfg(test)]
mod tests;

const SPLIT_DEFAULT_RATIO: u8 = 26;
const SPLIT_MIN_RATIO: u8 = 18;
const SPLIT_MAX_RATIO: u8 = 50;

#[derive(Debug, Clone)]
pub struct ConsumerApp {
    search: Input,
    quick_search: SearchBox,
    workspace_select: SelectBox,
    symbol_combo: ComboBox,
    notes: TextArea,
    preview: ImageSurface,
    tabs: CloseableTabStrip,
    navigation: SelectionList,
    navigation_scroll: ScrollArea,
    split: SplitPane,
    data_grid: GenericGrid,
}

impl ConsumerApp {
    #[must_use]
    pub fn new() -> Self {
        Self {
            search: fixtures::Fixtures::search_input(),
            quick_search: fixtures::Fixtures::quick_search_box(),
            workspace_select: fixtures::Fixtures::workspace_select(),
            symbol_combo: fixtures::Fixtures::symbol_combo(),
            notes: fixtures::Fixtures::notes_area(),
            preview: fixtures::Fixtures::preview_surface(),
            tabs: fixtures::Fixtures::workspace_tabs(),
            navigation: fixtures::Fixtures::navigation_list(),
            navigation_scroll: fixtures::Fixtures::navigation_scroll(),
            split: SplitPane::new()
                .axis(SplitPaneAxis::Horizontal)
                .ratio_percent(SPLIT_DEFAULT_RATIO)
                .min_percent(SPLIT_MIN_RATIO)
                .max_percent(SPLIT_MAX_RATIO)
                .resize_mode(SplitPaneResizeMode::PointerAndKeyboard),
            data_grid: fixtures::Fixtures::data_grid(),
        }
    }

    #[must_use]
    pub fn render(&self) -> UiTree {
        ComponentTree::new(
            Panel::new("KUC consumer app", PanelRegion::Root, ThemeSnapshot::dark()).child(
                self.split
                    .clone()
                    .child(self.navigation_panel())
                    .child(self.main_panel()),
            ),
        )
        .into_tree()
    }

    fn navigation_panel(&self) -> ScrollArea {
        self.navigation_scroll
            .clone()
            .child(self.navigation.clone())
    }

    fn main_panel(&self) -> Column {
        fixtures::Fixtures::main_panel(
            self.tabs.clone(),
            self.search.clone(),
            self.quick_search.clone(),
            self.workspace_select.clone(),
            self.symbol_combo.clone(),
            self.notes.clone(),
            self.preview.clone(),
            self.data_grid.clone(),
        )
    }
}

impl Default for ConsumerApp {
    fn default() -> Self {
        Self::new()
    }
}

impl ConsumerApp {
    #[must_use]
    pub fn root_kind(tree: &UiTree) -> UiNodeKind {
        tree.root().kind()
    }
}
