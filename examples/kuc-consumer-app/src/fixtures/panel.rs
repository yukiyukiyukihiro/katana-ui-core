use super::Fixtures;
use katana_ui_core::layout::{Column, Length, Row};
use katana_ui_core::widget::atoms::{
    Button, Icon, IconTextButton, ImageSurface, Input, SvgButton, Text, TextArea, TextButton,
};
use katana_ui_core::widget::molecules::{
    Accordion, ChoiceItem, CloseableTabStrip, ComboBox, ContextMenu, ContextMenuItem, GenericGrid,
    MenuButton, SearchBox, SelectBox, Toolbar,
};

const PANEL_GAP: f32 = 8.0;
const TOOLBAR_GAP: f32 = 6.0;

impl Fixtures {
    pub(crate) fn main_panel(
        tabs: CloseableTabStrip,
        search: Input,
        quick_search: SearchBox,
        workspace_select: SelectBox,
        symbol_combo: ComboBox,
        notes: TextArea,
        preview: ImageSurface,
        data_grid: GenericGrid,
    ) -> Column {
        Column::new()
            .gap(Length::px(PANEL_GAP))
            .child(tabs)
            .child(
                Toolbar::new("Document toolbar")
                    .child(Icon::new("File icon").svg_icon(Self::doc_icon()))
                    .child(search)
                    .child(quick_search)
                    .child(workspace_select)
                    .child(symbol_combo)
                    .child(SvgButton::new("Find").svg_icon(Self::search_icon()))
                    .child(TextButton::new("Preview").command("consumer.preview.open"))
                    .child(IconTextButton::new("Open").command("consumer.file.open"))
                    .child(MenuButton::new("More").item(ChoiceItem::new("copy", "Copy path")))
                    .child(Button::new("Run"))
                    .child(Button::new("Save")),
            )
            .child(
                Row::new()
                    .gap(Length::px(TOOLBAR_GAP))
                    .child(Text::new("Status: ready")),
            )
            .child(notes)
            .child(preview)
            .child(data_grid)
            .child(Accordion::new("Details").child(Text::new("Open document metadata")))
            .child(ContextMenu::new("Tab context").item(ContextMenuItem::action("close", "Close")))
    }
}
