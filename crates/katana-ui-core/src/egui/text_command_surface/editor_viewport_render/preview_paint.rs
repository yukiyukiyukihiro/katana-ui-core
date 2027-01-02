use super::{
    ALPHA_CHANNEL_INDEX, Digest, EditorPreviewRootOutput, EditorViewportProjectionLease,
    NavigationPainter, RGBA_CHANNEL_COUNT, Sha256, TextCommandSurfaceStyle, TextSurfacePaintPlan,
    fitted_rect, preview_paint_plan, retain_preview_texture,
};

pub(in super::super) fn render_preview(
    ui: &mut egui::Ui,
    rect: egui::Rect,
    lease: &EditorViewportProjectionLease,
    texture_slot: &mut Option<(String, egui::TextureId)>,
    painter: &mut NavigationPainter,
    style: &TextCommandSurfaceStyle,
    background_rgba: [u8; RGBA_CHANNEL_COUNT],
) -> Result<EditorPreviewRootOutput, String> {
    let preview = &lease.preview;
    let identity = preview_identity(preview.width, preview.height, &preview.rgba);
    retain_preview_texture(ui, preview, &identity, texture_slot);
    let scroll = super::super::editor_preview_scroll::layout(ui, rect, lease, &identity);
    let destination = scroll.as_ref().map_or_else(
        || fitted_rect(rect, preview.width, preview.height, preview.fit),
        |scroll| scroll.destination,
    );
    paint_preview_contents(
        ui,
        rect,
        texture_slot.as_ref(),
        destination,
        background_rgba,
    );
    let response = ui.interact(
        rect,
        ui.make_persistent_id("kuc.generic-editor-preview"),
        egui::Sense::hover(),
    );
    response.widget_info(|| {
        egui::WidgetInfo::labeled(egui::Role::Image, true, &preview.accessibility_label)
    });
    let paint_plan = record_back_to_top_paint_operations(
        ui,
        rect,
        scroll.as_ref(),
        painter,
        preview_paint_plan(rect, destination, preview, identity, background_rgba),
        style,
    )?;
    Ok(EditorPreviewRootOutput {
        input: super::super::preview_regions::ImageInput::new(ui, rect, destination),
        source: scroll.as_ref().and_then(|s| s.source),
        scroll_offset: scroll.as_ref().map_or(0.0, |scroll| scroll.offset),
        back_to_top_visible: scroll
            .as_ref()
            .is_some_and(|scroll| scroll.back_to_top_visible),
        paint_plan,
    })
}

pub(super) fn paint_preview_contents(
    ui: &egui::Ui,
    rect: egui::Rect,
    texture: Option<&(String, egui::TextureId)>,
    destination: egui::Rect,
    background_rgba: [u8; RGBA_CHANNEL_COUNT],
) {
    ui.painter().rect_filled(
        rect,
        0.0,
        egui::Color32::from_rgba_unmultiplied(
            background_rgba[0],
            background_rgba[1],
            background_rgba[2],
            background_rgba[ALPHA_CHANNEL_INDEX],
        ),
    );
    if let Some((_, texture)) = texture {
        ui.painter().with_clip_rect(rect).image(
            *texture,
            destination,
            egui::Rect::from_min_max(egui::Pos2::ZERO, egui::pos2(1.0, 1.0)),
            egui::Color32::WHITE,
        );
    }
}

pub(super) fn record_back_to_top_paint_operations(
    ui: &egui::Ui,
    rect: egui::Rect,
    scroll: Option<&super::super::editor_preview_scroll::PreviewScrollLayout>,
    painter: &mut NavigationPainter,
    mut plan: TextSurfacePaintPlan,
    style: &TextCommandSurfaceStyle,
) -> Result<TextSurfacePaintPlan, String> {
    if let Some(scroll) = scroll {
        super::super::editor_preview_scroll::paint_back_to_top(
            ui, rect, scroll, painter, &mut plan, style,
        )?;
    }
    Ok(plan)
}

pub(super) fn preview_identity(width: u32, height: u32, rgba: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(width.to_le_bytes());
    hasher.update(height.to_le_bytes());
    hasher.update(rgba);
    hex::encode(hasher.finalize())
}
