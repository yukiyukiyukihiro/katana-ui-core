use katana_ui_core::atom::TextArea;
use katana_ui_core::egui::text_command_surface::*;
use katana_ui_core::render_model::UiImageSurfaceProps;
use katana_ui_core::text_surface::{
    TextSurface, TextSurfacePresentation, TextSurfaceProps, TextSurfaceViewport,
};

pub type Root = EguiTextCommandSurfaceHostRoot;
pub type Frame = EguiTextCommandSurfaceHostRootFrame;
pub type View = EditorViewportProjectionLease;
pub fn view() -> View {
    View::new(
        UiImageSurfaceProps::new("test", 100, 100, vec![255; 40000])
            .unwrap()
            .fit(katana_ui_core::render_model::UiImageSurfaceFit::Stretch)
            .accessibility_label("Preview"),
    )
}

pub fn lease(revision: u64, view: View) -> EguiTextCommandSurfaceHostProjectionLease {
    let text = TextSurface::new(TextSurfaceProps::new(
        TextArea::new("editor").value("seed"),
        vec![],
        TextSurfaceViewport::new(0, 0, 320, 180),
    ));
    let token = EguiTextCommandSurfaceHostProjectionEncoder::token(
        revision,
        b"viewport".to_vec(),
        EguiTextCommandSurfacePresentation {
            text_state_id: None,
            text: TextSurfacePresentation::from_props(text.props()),
            toolbar: None,
            floating: None,
            search: None,
            context_menu: None,
        },
        TextCommandSurfaceStyle::standard().unwrap(),
    )
    .unwrap();
    EguiTextCommandSurfaceHostProjectionLease::new(token, |_: KucRootEventBatchContext| Ok(None))
        .with_editor_viewport(view)
}

pub fn root(view: View) -> Root {
    EguiTextCommandSurfaceRootFactory::new()
        .retain_with_lease(lease(1, view))
        .unwrap()
}

pub fn run(
    ctx: &egui::Context,
    root: &mut Root,
    size: egui::Vec2,
    events: Vec<egui::Event>,
    discard: bool,
) -> (Frame, egui::FullOutput) {
    ctx.enable_accesskit();
    let mut frame = None;
    let mut output = ctx.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, size)),
            events,
            ..Default::default()
        },
        |ui| {
            let current = root.show(ui).unwrap();
            if discard && frame.is_none() {
                ui.ctx().request_discard("input replay");
            }
            frame = Some(current);
        },
    );
    output.textures_delta.clear();
    (frame.unwrap(), output)
}

pub fn node<'a>(
    out: &'a egui::FullOutput,
    name: &str,
) -> (egui::accesskit::NodeId, &'a egui::accesskit::Node) {
    out.platform_output
        .accesskit_update
        .as_ref()
        .unwrap()
        .nodes
        .iter()
        .find_map(|(id, n)| (n.label() == Some(name)).then_some((*id, n)))
        .unwrap_or_else(|| panic!("missing {name}"))
}
pub fn key(key: egui::Key) -> egui::Event {
    egui::Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::NONE,
    }
}
pub fn pointer(pos: egui::Pos2, pressed: bool) -> egui::Event {
    egui::Event::PointerButton {
        pos,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: egui::Modifiers::NONE,
    }
}

#[path = "forward.rs"]
mod forward;
pub use forward::Forwarder;
