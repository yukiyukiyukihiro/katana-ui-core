use super::{StoryCatalog, StoryExample};
use katana_ui_core::{atom, layout, molecule};

impl StoryCatalog {
    pub(super) fn layout_examples() -> Vec<StoryExample> {
        vec![
            Self::story("row", layout::Row::new().child(atom::Text::new("Row item"))),
            Self::story(
                "column",
                layout::Column::new().child(atom::Text::new("Column item")),
            ),
            Self::story(
                "stack",
                layout::Stack::new().child(atom::Text::new("Stack item")),
            ),
            Self::story(
                "grid",
                layout::Grid::new()
                    .child(atom::Text::new("Grid item"))
                    .child(atom::Text::new("Grid item 2")),
            ),
            Self::story(
                "scroll-area",
                layout::ScrollArea::new().child(atom::Text::new("Scroll item")),
            ),
            Self::story(
                "split-pane",
                layout::SplitPane::new()
                    .value("0.5")
                    .child(atom::Text::new("Left"))
                    .child(atom::Text::new("Right")),
            ),
            Self::story(
                "align-center",
                layout::AlignCenter::new().child(atom::Text::new("Centered")),
            ),
            Self::story(
                "theme-tokens",
                molecule::Card::new("Theme tokens")
                    .child(atom::Badge::new("Light/Dark"))
                    .child(atom::ColorSwatch::new("Accent")),
            ),
        ]
    }
}
