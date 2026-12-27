use super::{StoryCatalog, StoryExample};
use katana_ui_core::{atom, molecule};

impl StoryCatalog {
    pub(super) fn containers() -> Vec<StoryExample> {
        vec![
            Self::story(
                "card",
                molecule::Card::new("Card").child(atom::Text::new("Body")),
            ),
            Self::story(
                "list",
                molecule::List::new("List")
                    .child(atom::Text::new("Row 1"))
                    .child(atom::Text::new("Row 2")),
            ),
            Self::story(
                "menu",
                molecule::Menu::new("Menu")
                    .child(atom::Button::new("Open"))
                    .child(atom::Button::new("Close")),
            ),
            Self::story(
                "tooltip",
                molecule::Tooltip::new("Tooltip")
                    .open(true)
                    .child(atom::Icon::new("Info"))
                    .child(atom::Text::new("Hint")),
            ),
            Self::story(
                "modal",
                molecule::Modal::new("Modal")
                    .open(true)
                    .child(atom::Text::new("Body"))
                    .child(atom::Button::new("Close")),
            ),
            Self::story(
                "tabs",
                molecule::Tabs::new("Tabs")
                    .child(atom::Text::new("Tab"))
                    .child(atom::Text::new("Panel")),
            ),
        ]
    }

    pub(super) fn commands() -> Vec<StoryExample> {
        vec![
            Self::story(
                "toolbar",
                molecule::Toolbar::new("Toolbar")
                    .child(atom::Button::new("Save"))
                    .child(atom::Button::new("Undo")),
            ),
            Self::story(
                "form-field",
                molecule::FormField::new("Form field")
                    .child(atom::Text::new("Label"))
                    .child(atom::Input::new("Value")),
            ),
            Self::story(
                "breadcrumb",
                molecule::Breadcrumb::new("Breadcrumb")
                    .child(atom::Text::new("Root"))
                    .child(atom::Text::new("Leaf")),
            ),
            Self::story(
                "accordion",
                molecule::Accordion::new("Accordion")
                    .open(true)
                    .child(atom::Button::new("Toggle"))
                    .child(atom::Text::new("Panel")),
            ),
            Self::story(
                "code-diff",
                molecule::CodeDiff::new("Code diff")
                    .item_count(2)
                    .child(atom::Text::new("- old"))
                    .child(atom::Text::new("+ new")),
            ),
        ]
    }
}
