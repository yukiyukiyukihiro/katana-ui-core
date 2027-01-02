use super::*;
use katana_ui_core::atom::TextArea;

use katana_ui_core::render_model::UiImageSurfaceProps;
use katana_ui_core::text_surface::{
    TextSurface, TextSurfacePresentation, TextSurfaceProps, TextSurfaceViewport,
};

type View = EditorViewportProjectionLease;
fn view() -> View {
    View::new(
        UiImageSurfaceProps::new("test", 100, 100, vec![255; 40000])
            .unwrap()
            .fit(katana_ui_core::render_model::UiImageSurfaceFit::Stretch)
            .accessibility_label("Preview"),
    )
}

fn lease(revision: u64, view: View) -> EguiTextCommandSurfaceHostProjectionLease {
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

type Log = Rc<RefCell<Vec<String>>>;
struct Port(Log);
impl NavigationActionPort for Port {
    fn activate(&mut self, target: NavigationTarget) -> Result<(), NavigationPortError> {
        self.0.borrow_mut().push(target.as_str().to_owned());
        Ok(())
    }
}

fn controls(log: Log, delay: u16, adjacent: Option<u16>, enabled: bool) -> View {
    let mut ops = Vec::new();
    for name in ["A", "B", "C"] {
        let child = format!("child {name}");
        ops.push(
            PreviewOperation::new(name, name, name)
                .enabled(enabled || name != "B")
                .outline(vec![
                    NavigationEntry::new(&child, &child, &child)
                        .target(NavigationTarget::new(child)),
                ]),
        );
    }
    ops.push(PreviewOperation::new("run", "run", "run").action(NavigationTarget::new("run")));
    let mut controls = PreviewControlsProjectionLease::new(ops, Port(log))
        .show_disabled_operations(true)
        .hover_delay_ms(delay);
    if let Some(ms) = adjacent {
        controls = controls.adjacent_hover_delay_ms(ms);
    }
    view().with_controls(controls)
}
pub struct Panel {
    ctx: egui::Context,
    root: EguiTextCommandSurfaceHostRoot,
    pub log: Log,
}
impl Panel {
    pub fn new(delay: u16, adjacent: Option<u16>) -> Self {
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        let log = Log::default();
        let root = EguiTextCommandSurfaceRootFactory::new()
            .retain_with_lease(lease(1, controls(log.clone(), delay, adjacent, true)))
            .unwrap();
        Self { ctx, root, log }
    }
    pub fn reproject(&mut self) {
        self.root
            .synchronize_with_lease(lease(2, controls(self.log.clone(), 0, Some(250), false)))
            .unwrap();
    }
    pub fn run(&mut self, ms: usize, events: Vec<Event>) -> egui::FullOutput {
        let mut frame = None;
        let mut full = self.ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    Pos2::ZERO,
                    egui::vec2(900., 600.),
                )),
                time: Some(ms as f64 / 1000.),
                events,
                ..Default::default()
            },
            |ui| frame = Some(self.root.show(ui).unwrap()),
        );
        full.textures_delta.clear();
        let frame = frame.unwrap();
        frame
            .forward_events_once(&mut forward::Forwarder::default())
            .unwrap();
        assert!(
            frame
                .forward_events_once(&mut forward::Forwarder::default())
                .is_err()
        );
        full
    }
}
pub fn has(out: &egui::FullOutput, name: &str) -> bool {
    out.platform_output
        .accesskit_update
        .as_ref()
        .unwrap()
        .nodes
        .iter()
        .any(|(_, n)| n.label() == Some(name))
}
pub fn target(out: &egui::FullOutput, name: &str) -> (NodeId, Pos2) {
    let (id, n) = out
        .platform_output
        .accesskit_update
        .as_ref()
        .unwrap()
        .nodes
        .iter()
        .find(|(_, n)| n.label() == Some(name))
        .unwrap();
    let b = n.bounds().unwrap();
    (
        *id,
        egui::pos2((b.x0 + b.x1) as f32 / 2., (b.y0 + b.y1) as f32 / 2.),
    )
}
pub fn click(pos: Pos2) -> Vec<Event> {
    let button = |pressed| Event::PointerButton {
        pos,
        button: PointerButton::Primary,
        pressed,
        modifiers: egui::Modifiers::NONE,
    };
    vec![Event::PointerMoved(pos), button(true), button(false)]
}
pub fn access(target_node: NodeId, action: Action) -> Event {
    Event::AccessKitActionRequest(egui::accesskit::ActionRequest {
        target_node,
        action,
        target_tree: egui::accesskit::TreeId::ROOT,
        data: None,
    })
}
pub fn key(key: egui::Key) -> Event {
    Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::NONE,
    }
}
