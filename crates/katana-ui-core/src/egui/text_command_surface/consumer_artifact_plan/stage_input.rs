use super::GenericInteractionClass;

const STAGE_WIDTH: f32 = 1280.0;

const STAGE_HEIGHT: f32 = 720.0;

pub(super) const RESIZED_VIEWPORT_DIMENSIONS: (u32, u32) = (900, 520);

pub(super) fn raw_input(class: GenericInteractionClass) -> egui::RawInput {
    let events = match class {
        GenericInteractionClass::TextInput => vec![egui::Event::Text("日本語⭐️".to_owned())],
        GenericInteractionClass::ImeCommit => vec![egui::Event::Ime(egui::ImeEvent::Commit(
            "日本語⭐️".to_owned(),
        ))],
        /* WHY: KUC resolves physical interaction coordinates from the retained root's locator. */
        GenericInteractionClass::Selection
        | GenericInteractionClass::ToolbarActivation
        | GenericInteractionClass::FloatingToolbar
        | GenericInteractionClass::ContextMenu => Vec::new(),
        GenericInteractionClass::Scroll => vec![egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta: egui::vec2(0.0, 24.0),
            modifiers: egui::Modifiers::NONE,
            phase: egui::TouchPhase::Move,
            source: egui::MouseWheelSource::Unknown,
        }],
        GenericInteractionClass::Search
        | GenericInteractionClass::DiagnosticsScopeActivation
        | GenericInteractionClass::AccessibilityActivation => Vec::new(),
        GenericInteractionClass::ViewportResize | GenericInteractionClass::Clipboard => Vec::new(),
    };
    let size = if matches!(class, GenericInteractionClass::ViewportResize) {
        let (width, height) = RESIZED_VIEWPORT_DIMENSIONS;
        egui::vec2(width as f32, height as f32)
    } else {
        egui::vec2(STAGE_WIDTH, STAGE_HEIGHT)
    };
    egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, size)),
        events,
        ..egui::RawInput::default()
    }
}
