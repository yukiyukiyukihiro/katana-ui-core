use super::types::EguiTextCommandSurfaceOutput;
use crate::text_surface::TextSurfaceEvent;

/// 水平は左右、垂直は上下に配置する。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum EditorSplitAxis {
    Horizontal,
    Vertical,
}

/// 分割時は順序・軸を変えても比率の基準は常に本文。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EditorViewportLayoutMode {
    DocumentOnly,
    PreviewOnly,
    Split {
        axis: EditorSplitAxis,
        preview_first: bool,
    },
}

impl Default for EditorViewportLayoutMode {
    fn default() -> Self {
        Self::Split {
            axis: EditorSplitAxis::Horizontal,
            preview_first: false,
        }
    }
}

/// フレームで実際に位置を変えた入力。ホストからの同期をユーザー操作と区別する。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EditorViewportInput {
    User,
    Host,
}

/// ルートの描画と同じポイント座標。表示されていないペインの値は None。
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct EditorViewportSnapshot {
    pub document: Option<egui::Rect>,
    pub preview: Option<egui::Rect>,
    pub handle: Option<egui::Rect>,
    pub document_ratio_percent: Option<u8>,
    pub split_change: Option<EditorViewportInput>,
    pub document_scroll_y: Option<i32>,
    pub preview_scroll_y: Option<f32>,
    pub document_scroll_change: Option<EditorViewportInput>,
    pub preview_scroll_change: Option<EditorViewportInput>,
}

impl EditorViewportSnapshot {
    pub(super) fn observe(mut self, output: &EguiTextCommandSurfaceOutput) -> Self {
        if self.document.is_some() {
            self.document_scroll_y = Some(output.text.record.frame.viewport.scroll_y);
            for event in &output.text.events {
                match event {
                    TextSurfaceEvent::Scrolled { .. } if self.document_scroll_change.is_none() => {
                        self.document_scroll_change = Some(EditorViewportInput::User);
                    }
                    TextSurfaceEvent::ScrollRequestAcknowledged(_) => {
                        self.document_scroll_change = Some(EditorViewportInput::Host);
                    }
                    _ => {}
                }
            }
        }
        if let Some(preview) = &output.preview {
            self.preview_scroll_y = Some(preview.scroll_offset);
            self.preview_scroll_change = preview.source;
        }
        self
    }
}
