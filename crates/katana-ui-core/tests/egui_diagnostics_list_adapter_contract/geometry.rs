use super::*;
use egui::accesskit::{Role, TreeUpdate};
use katana_ui_core::molecule::{DiagnosticLocation, DiagnosticsGroupBy, DiagnosticsListOptions};

fn sample(grouped: bool, scopes: bool) -> DiagnosticsList {
    let mut list = DiagnosticsList::new("Issues").option(DiagnosticsListOptions {
        group_by: if grouped {
            DiagnosticsGroupBy::Location
        } else {
            DiagnosticsGroupBy::None
        },
        ..Default::default()
    });
    if scopes {
        list = list.scope("a", "A", "Scope A").scope("b", "B", "Scope B");
    }
    for i in 0..10 {
        let key = i.to_string();
        let item = DiagnosticItem::new(
            key.clone(),
            DiagnosticSeverity::Error,
            format!("row {i}"),
            DiagnosticLocation::new(&key, 1, 1),
        )
        .quickfix(DiagnosticAction::new("fix", "Fix"));
        list = list.item(if scopes { item.scope("a") } else { item });
    }
    list
}

fn measure(list: &mut DiagnosticsList, height: f32, scale: f32) -> (TreeUpdate, Vec<String>) {
    let ctx = egui::Context::default();
    ctx.enable_accesskit();
    let mut adapter = EguiDiagnosticsListAdapter::new("boundary").unwrap();
    let mut input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(900., height),
        )),
        ..Default::default()
    };
    input
        .viewports
        .entry(egui::ViewportId::ROOT)
        .or_default()
        .native_pixels_per_point = Some(scale);
    let mut out = ctx.run_ui(input, |ui| {
        assert!(adapter.show(ui, list).unwrap().events().is_empty());
    });
    out.textures_delta.clear();
    let texts = adapter
        .raster_evidence()
        .iter()
        .map(|e| e.text.clone())
        .collect();
    (out.platform_output.accesskit_update.unwrap(), texts)
}

#[test]
fn diagnostics_header_and_viewport_do_not_depend_on_pixel_density() {
    for scale in [1., 2.] {
        for (grouped, scopes) in [(false, false), (false, true), (true, false), (true, true)] {
            let header = 58 + 28 * (i32::from(grouped) + i32::from(scopes));
            let mut list = sample(grouped, scopes);
            for remaining in [0, 1, 135, 136, 137] {
                let (tree, _) = measure(&mut list, (header + remaining) as f32, scale);
                let viewport = tree
                    .nodes
                    .iter()
                    .find(|(_, n)| {
                        n.role() == Role::List
                            && n.supports_action(egui::accesskit::Action::ScrollDown)
                    })
                    .unwrap()
                    .1
                    .bounds()
                    .unwrap();
                assert_eq!(viewport.y0, f64::from(header));
                assert_eq!(
                    viewport.y1 - viewport.y0,
                    f64::from(remaining.clamp(1, 136))
                );
            }
        }
    }
}

#[test]
fn diagnostics_group_intersection_and_bulk_clipping_are_independent() {
    for scale in [1., 2.] {
        for height in [123, 124, 125] {
            let (tree, _) = measure(&mut sample(true, false), (86 + height) as f32, scale);
            let third = tree
                .nodes
                .iter()
                .find(|(_, node)| node.label() == Some("− 2 (1)"));
            assert_eq!(third.is_some(), height >= 124);
            if let Some((_, node)) = third {
                let rect = node.bounds().unwrap();
                assert_eq!(rect.y0, 210.);
                assert_eq!(rect.y1 - rect.y0, f64::from(height - 124));
                assert_eq!(node.role(), Role::Button);
            }
        }
        let mut bulk = sample(true, false);
        bulk.apply_action(DiagnosticsListAction::OpenBulkPreview);
        for height in [135, 136] {
            let (tree, texts) = measure(&mut bulk, (86 + height) as f32, scale);
            assert!(texts.iter().any(|s| s.contains("row 3")));
            assert!(!texts.iter().any(|s| s.contains("row 5")));
            assert!(!tree.nodes.iter().any(|(_, n)| n.role() == Role::ListItem));
        }
    }
}
