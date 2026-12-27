use super::*;

pub(super) fn compare_hidden_and_revealed() {
    let ctx = egui::Context::default();
    ctx.enable_accesskit();
    let render = |last: &str| {
        let list = diagnostics((0..10).map(|index| {
            let id = if index == 9 {
                last.to_owned()
            } else {
                index.to_string()
            };
            item(&id, &id, 1).quickfix(katana_ui_core::molecule::DiagnosticAction::new(
                "fix", "Fix",
            ))
        }))
        .option(DiagnosticsListOptions {
            group_by: DiagnosticsGroupBy::Location,
            ..Default::default()
        });
        let mut root = root(list);
        let normal = show(&ctx, &mut root, None);
        normal.node("− 0 (1)");
        assert!(normal.lookup(&format!("− {last} (1)")).is_empty());
        show(&ctx, &mut root, Some(normal.node("一括修正のプレビュー")));
        let preview = show(&ctx, &mut root, None);
        preview.node("キャンセル");
        assert_ne!(normal.pixels, preview.pixels);
        assert!(preview.lookup(&format!("Error: 診断 {last}")).is_empty());
        show(&ctx, &mut root, Some(preview.node("キャンセル")));
        let mut visible = show(&ctx, &mut root, None);
        for _ in 0..6 {
            let target_node = visible
                .tree
                .nodes
                .iter()
                .find(|(_, node)| {
                    node.role() == egui::accesskit::Role::List
                        && node.supports_action(Action::ScrollDown)
                })
                .unwrap()
                .0;
            visible = super::render(
                &ctx,
                &mut root,
                vec![egui::Event::AccessKitActionRequest(ActionRequest {
                    action: Action::ScrollDown,
                    target_tree: TreeId::ROOT,
                    target_node,
                    data: None,
                })],
            );
            if !visible.lookup(&format!("Error: 診断 {last}")).is_empty() {
                break;
            }
        }
        visible.node(&format!("Error: 診断 {last}"));
        (normal.pixels, preview.pixels, visible.pixels)
    };
    let a = render("hidden-a");
    let b = render("hidden-b");
    assert_eq!(a.0, b.0);
    assert_eq!(a.1, b.1);
    assert_ne!(a.2, b.2);
}
