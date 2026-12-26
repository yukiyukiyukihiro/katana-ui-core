use super::{StoryCatalog, StoryExample};
use katana_ui_core::{atom, molecule};

impl StoryCatalog {
    pub(super) fn selection() -> Vec<StoryExample> {
        vec![
            Self::story(
                "search-box",
                molecule::SearchBox::new("Search box")
                    .value("query")
                    .child(atom::Input::new("Query"))
                    .child(atom::Button::new("Clear")),
            ),
            Self::story(
                "segmented-toggle",
                molecule::SegmentedToggle::new("Segmented toggle")
                    .selected_index(1)
                    .item_count(2)
                    .child(atom::Toggle::new("A"))
                    .child(atom::Toggle::new("B")),
            ),
            Self::story(
                "select-box",
                molecule::SelectBox::new("Select box")
                    .selected_index(0)
                    .item_count(2)
                    .child(atom::Button::new("Trigger"))
                    .child(molecule::List::new("Options")),
            ),
            Self::story(
                "selection-list",
                molecule::SelectionList::new("Selection list")
                    .child(atom::Text::new("First"))
                    .child(atom::Text::new("Second")),
            ),
        ]
    }

    pub(super) fn navigation() -> Vec<StoryExample> {
        vec![
            Self::story(
                "side-menu",
                molecule::SideMenu::new("Side menu")
                    .child(atom::Button::new("Files"))
                    .child(atom::Button::new("Settings")),
            ),
            Self::story(
                "status-bar",
                molecule::StatusBar::new("Status bar")
                    .child(atom::Badge::new("Ready"))
                    .child(atom::Text::new("Ln 1")),
            ),
            Self::story(
                "tree-view",
                molecule::TreeView::new("Tree view")
                    .open(true)
                    .item_count(2)
                    .child(atom::Text::new("Parent"))
                    .child(atom::Text::new("Child")),
            ),
        ]
    }
}
