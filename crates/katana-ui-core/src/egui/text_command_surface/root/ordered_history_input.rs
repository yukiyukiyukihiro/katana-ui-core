use super::super::KucOrderedHistoryPortError;
use crate::egui::text_surface::OrderedKeyboardInput;
use crate::text_surface::{TextSurface, TextSurfaceEvent, TextSurfaceHistoryOperation};

pub(super) struct OrderedHistoryInput<'a> {
    pub(super) port: &'a mut dyn super::super::KucOrderedHistoryPort,
    pub(super) deliveries: &'a mut Vec<super::super::KucOrderedHistoryDelivery>,
    pub(super) frame: u64,
    pub(super) selection_root: &'a std::sync::Arc<()>,
    pub(super) selection_visible: bool,
    pub(super) changed: &'a mut bool,
}

impl OrderedKeyboardInput for OrderedHistoryInput<'_> {
    fn before(
        &mut self,
        surface: &mut TextSurface,
        event: &egui::Event,
        event_index: usize,
        preceding_events: &[TextSurfaceEvent],
    ) -> bool {
        let Some(operation) = history_operation(event) else {
            return false;
        };
        let delivery = super::super::KucOrderedHistoryDelivery::new(self.frame, event_index);
        if self.deliveries.contains(&delivery) {
            return true;
        }
        self.deliveries.push(delivery);
        let selection = super::super::host_root::OrderedHistorySelection::capture(
            self.selection_root,
            self.selection_visible,
            surface,
        );
        let request = super::super::KucOrderedHistoryRequest::new(operation, delivery);
        /* WHY: 失効・消費済みの履歴キーを通常の編集入力として再配送しない。 */
        let mut response =
            match self
                .port
                .resolve_at_boundary(request, preceding_events, selection.as_ref())
            {
                Ok(Some(response)) => response,
                Ok(None) => return true,
                Err(KucOrderedHistoryPortError::StaleRequest)
                | Err(KucOrderedHistoryPortError::ResponseReused) => return true,
            };
        let (presentation, selection) = match response.take_once() {
            Ok(value) => value,
            Err(KucOrderedHistoryPortError::StaleRequest)
            | Err(KucOrderedHistoryPortError::ResponseReused) => return true,
        };
        if apply_history_selection(
            surface,
            self.selection_root,
            self.selection_visible,
            &selection,
            presentation,
        ) {
            *self.changed = true;
        }
        true
    }

    fn after(&mut self, _: &TextSurface, _: &[TextSurfaceEvent]) {}
}

fn apply_history_selection(
    surface: &mut TextSurface,
    selection_root: &std::sync::Arc<()>,
    selection_visible: bool,
    selection: &super::super::host_root::KucUiSelectionRestoreRequest,
    presentation: crate::text_surface::TextSurfacePresentation,
) -> bool {
    if !super::super::host_root::OrderedHistorySelection::is_applicable(
        selection,
        selection_root,
        selection_visible,
        surface,
        &presentation,
    ) {
        return false;
    }
    surface.synchronize_presentation(presentation);
    super::super::host_root::OrderedHistorySelection::apply(
        selection,
        selection_root,
        selection_visible,
        surface,
    )
    .is_ok()
}

fn history_operation(event: &egui::Event) -> Option<TextSurfaceHistoryOperation> {
    match event {
        egui::Event::Key {
            key: egui::Key::Z,
            pressed: true,
            modifiers,
            ..
        } if modifiers.command && modifiers.shift => Some(TextSurfaceHistoryOperation::Redo),
        egui::Event::Key {
            key: egui::Key::Z,
            pressed: true,
            modifiers,
            ..
        } if modifiers.command => Some(TextSurfaceHistoryOperation::Undo),
        _ => None,
    }
}
