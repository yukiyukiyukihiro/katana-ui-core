use super::{StoryCatalog, StoryExample};
use katana_ui_core::atom;

impl StoryCatalog {
    pub(super) fn atom_examples() -> Vec<StoryExample> {
        vec![
            Self::story("text", atom::Text::new("Text").accessibility_label("Text")),
            Self::story("icon", atom::Icon::new("Icon").accessibility_label("Icon")),
            Self::story("button", atom::Button::new("Button").focusable(true)),
            Self::story("text-button", atom::TextButton::new("Text button")),
            Self::story("svg-button", atom::SvgButton::new("Svg button")),
            Self::story("icon-text-button", atom::IconTextButton::new("Icon text")),
            Self::story(
                "text-input",
                atom::Input::new("Text input")
                    .focusable(true)
                    .value("typed"),
            ),
            Self::story("checkbox", atom::Checkbox::new("Checkbox")),
            Self::story("radio", atom::Radio::new("Radio")),
            Self::story(
                "badge",
                atom::Badge::new("Badge").accessibility_label("Status badge"),
            ),
            Self::story("divider", atom::Divider::new("Divider")),
            Self::story("spacer", atom::Spacer::new("Spacer")),
            Self::story(
                "key-cap",
                atom::KeyCap::new("Key cap").accessibility_label("Shortcut"),
            ),
            Self::story("loading-dots", atom::LoadingDots::new("Loading dots")),
            Self::story(
                "spinner",
                atom::Spinner::new("Spinner").accessibility_label("Loading"),
            ),
            Self::story("progress-bar", atom::ProgressBar::new("Progress bar")),
            Self::story(
                "color-swatch",
                atom::ColorSwatch::new("Color swatch").value("rgba(64, 128, 255, 1)"),
            ),
            Self::story("toggle", atom::Toggle::new("Toggle").selected(true)),
            Self::story("slide-control", atom::SlideControl::new("Slide control")),
        ]
    }
}
