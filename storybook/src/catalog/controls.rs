use super::{StoryCatalog, StoryExample};
use katana_ui_core::{atom, molecule};

impl StoryCatalog {
    pub(super) fn editors() -> Vec<StoryExample> {
        vec![
            Self::story(
                "color-picker-rgba",
                molecule::ColorPicker::new("Color picker")
                    .open(true)
                    .value("rgba(64, 128, 255, 1)")
                    .child(atom::ColorSwatch::new("Preview"))
                    .child(atom::SlideControl::new("Alpha")),
            ),
            Self::story(
                "combo-box",
                molecule::ComboBox::new("Combo box")
                    .open(true)
                    .selected_index(0)
                    .item_count(1)
                    .child(atom::Input::new("Search"))
                    .child(atom::Text::new("Option")),
            ),
            Self::story(
                "command-palette",
                molecule::CommandPalette::new("Command palette")
                    .open(true)
                    .selected_index(0)
                    .item_count(1)
                    .child(molecule::SearchBox::new("Search"))
                    .child(molecule::SelectionList::new("Commands"))
                    .child(atom::Text::new("Action")),
            ),
            Self::story(
                "dynamic-array-editor",
                molecule::DynamicArrayEditor::new("Dynamic array")
                    .item_count(1)
                    .child(atom::Button::new("Add"))
                    .child(atom::Text::new("Item")),
            ),
        ]
    }

    pub(super) fn overlays() -> Vec<StoryExample> {
        vec![
            Self::story(
                "menu-button",
                molecule::MenuButton::new("Menu button")
                    .open(true)
                    .item_count(1)
                    .child(atom::Button::new("Trigger"))
                    .child(molecule::Menu::new("Menu")),
            ),
            Self::story(
                "modal-overlay",
                molecule::ModalOverlay::new("Modal overlay")
                    .open(true)
                    .child(molecule::Modal::new("Dialog"))
                    .child(atom::Button::new("Dismiss")),
            ),
            Self::story(
                "notification-toast",
                molecule::NotificationToast::new("Notification")
                    .open(true)
                    .child(atom::Badge::new("Info"))
                    .child(atom::Text::new("Message")),
            ),
            Self::story(
                "popover",
                molecule::Popover::new("Popover")
                    .open(true)
                    .child(atom::Button::new("Anchor"))
                    .child(atom::Text::new("Content")),
            ),
        ]
    }
}
