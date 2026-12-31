use super::*;

pub(super) fn presentation(
    binding: &str,
    value: &str,
    selection: (usize, usize),
) -> EguiTextCommandSurfacePresentation {
    let surface = TextSurface::new(TextSurfaceProps::new(
        TextArea::new("Document").value(value),
        Vec::new(),
        TextSurfaceViewport::new(0, 0, 1280, 720),
    ));
    let mut text = TextSurfacePresentation::from_props(surface.props());
    text.accessibility_label = "Document".into();
    text.selection_start = selection.0;
    text.selection_end = selection.1;
    text.focus_request = Some(TextSurfaceFocusRequest::new(
        TextSurfaceFocusRequestToken::new(format!("focus-{binding}")),
        true,
    ));
    EguiTextCommandSurfacePresentation {
        text_state_id: Some(UiStateId::new(binding)),
        text,
        toolbar: None,
        floating: None,
        search: None,
        context_menu: None,
    }
}

impl Fixture {
    pub(super) fn new(value: &str, selection: (usize, usize)) -> Self {
        Self::from_presentation(presentation("document-a", value, selection))
    }

    pub(super) fn from_presentation(value: EguiTextCommandSurfacePresentation) -> Self {
        let events = Rc::new(RefCell::new(Vec::new()));
        let root = EguiTextCommandSurfaceRootFactory::new()
            .retain_with_lease(lease(1, value, events.clone()))
            .expect("root");
        let context = egui::Context::default();
        context.enable_accesskit();
        let mut fixture = Self {
            context,
            root,
            events,
            foreign_value: String::new(),
            last_selection: None,
            last_value: None,
        };
        fixture.frame(Vec::new());
        fixture.frame(Vec::new());
        fixture
    }

    pub(super) fn frame(&mut self, events: Vec<egui::Event>) -> Vec<TextSurfaceEvent> {
        self.frame_with_foreign_focus(events, false)
    }

    pub(super) fn frame_with_discard(&mut self, events: Vec<egui::Event>) -> Vec<TextSurfaceEvent> {
        self.frame_internal(events, false, true)
    }

    pub(super) fn frame_with_sizing(&mut self, events: Vec<egui::Event>) -> Vec<TextSurfaceEvent> {
        self.events.borrow_mut().clear();
        let mut frame = None;
        let mut full = self.context.run_ui(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(1280.0, 720.0),
                )),
                events,
                ..Default::default()
            },
            |ui| {
                ui.scope_builder(egui::UiBuilder::new().sizing_pass().invisible(), |ui| {
                    frame = Some(self.root.show(ui).expect("sizing show"));
                });
            },
        );
        self.capture_accesskit(&full);
        full.textures_delta.clear();
        let frame = frame.expect("sizing frame");
        self.forward_confirmed(&frame)
    }

    pub(super) fn frame_with_foreign_focus(
        &mut self,
        events: Vec<egui::Event>,
        focus_foreign: bool,
    ) -> Vec<TextSurfaceEvent> {
        self.frame_internal(events, focus_foreign, false)
    }

    pub(super) fn frame_internal(
        &mut self,
        events: Vec<egui::Event>,
        focus_foreign: bool,
        discard_first: bool,
    ) -> Vec<TextSurfaceEvent> {
        self.events.borrow_mut().clear();
        let mut frame = None;
        let mut passes = 0;
        let mut full = self.context.run_ui(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(1280.0, 720.0),
                )),
                events,
                ..Default::default()
            },
            |ui| {
                frame = Some(self.root.show(ui).expect("show"));
                if focus_foreign {
                    let foreign = ui.add(
                        egui::TextEdit::singleline(&mut self.foreign_value)
                            .id_salt("foreign-text-input"),
                    );
                    foreign.request_focus();
                } else {
                    let _ = ui.button("Next control");
                }
                if discard_first && passes == 0 {
                    ui.ctx().request_discard("IME terminal retry");
                }
                passes += 1;
            },
        );
        if discard_first {
            assert_eq!(2, passes, "egui retries the discarded input pass");
        }
        self.capture_accesskit(&full);
        full.textures_delta.clear();
        let frame = frame.expect("frame");
        self.forward_confirmed(&frame)
    }

    fn forward_confirmed(
        &self,
        frame: &katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceHostRootFrame,
    ) -> Vec<TextSurfaceEvent> {
        let mut delivered = Forwarder::default();
        frame.forward_events_once(&mut delivered).expect("once");
        assert!(frame.forward_events_once(&mut delivered).is_err());
        assert_eq!(delivered.0.as_slice(), self.events.borrow().as_slice());
        delivered.0
    }
}
