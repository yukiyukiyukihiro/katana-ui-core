use super::*;
use katana_ui_core::egui::text_command_surface::KucRootEventBatchDispatcher;
use katana_ui_core::molecule::command_chrome::{
    CommandChromeSearchEvent, CommandChromeToolbarEvent, FloatingCommandToolbarEvent,
};
use katana_ui_core::molecule::selection::ContextMenuEvent;

#[derive(Default)]
pub(super) struct Forwarder(pub(super) Vec<TextSurfaceEvent>);

impl KucRootEventBatchForwarder for Forwarder {
    type Error = ();

    fn forward_root_event_batch(
        &mut self,
        transport: EguiTextCommandSurfaceRootEventTransport,
    ) -> Result<(), ()> {
        transport.dispatch_once(self).map(|_| ()).map_err(|_| ())
    }
}

impl KucRootEventBatchDispatcher for Forwarder {
    type Error = ();

    fn dispatch_text_events(&mut self, events: Vec<TextSurfaceEvent>) -> Result<(), ()> {
        self.0.extend(events);
        Ok(())
    }

    fn dispatch_toolbar_events(&mut self, _: Vec<CommandChromeToolbarEvent>) -> Result<(), ()> {
        Ok(())
    }

    fn dispatch_floating_events(&mut self, _: Vec<FloatingCommandToolbarEvent>) -> Result<(), ()> {
        Ok(())
    }

    fn dispatch_search_events(&mut self, _: Vec<CommandChromeSearchEvent>) -> Result<(), ()> {
        Ok(())
    }

    fn dispatch_context_menu_events(&mut self, _: Vec<ContextMenuEvent>) -> Result<(), ()> {
        Ok(())
    }
}
