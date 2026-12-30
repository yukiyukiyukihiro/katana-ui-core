//! ホバー時に閉じる操作を表示する、論理座標のタブ操作面。
use super::{
    CloseableTabClosePresentation, CloseableTabId, CloseableTabStrip, CloseableTabStripAction,
    CloseableTabStripEvent, MeasuredCloseableTab,
};
use crate::render_model::{UiDimension, UiNode, UiNodeId, UiNodeKind};

mod projection;

/// 描画先の左上を原点とする。幅を指定していないタブには default_width を使う。
#[derive(Clone, Copy, Debug)]
pub struct CloseableTabViewport<'a> {
    pub width: u16,
    pub height: u16,
    pub scroll_x: u32,
    pub default_width: u16,
    pub trailing_width: u16,
    pub measured: &'a [MeasuredCloseableTab],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CloseableTabPart {
    Body,
    Close,
    Unpin,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum CloseableTabPointer {
    Move(f32, f32),
    Press(f32, f32),
    Release(f32, f32),
    Leave,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CloseableTabTarget {
    pub tab_id: CloseableTabId,
    pub part: CloseableTabPart,
    pub left: u16,
    pub width: u16,
    pub height: u16,
    pub tooltip: Option<String>,
    pub node: UiNode,
}

impl CloseableTabTarget {
    #[must_use]
    pub fn contains(&self, x: f32, y: f32) -> bool {
        (f32::from(self.left)..f32::from(self.left) + f32::from(self.width)).contains(&x)
            && (0.0..f32::from(self.height)).contains(&y)
    }

    fn action(self) -> CloseableTabStripAction {
        let tab_id = self.tab_id;
        match self.part {
            CloseableTabPart::Body => CloseableTabStripAction::SelectTab { tab_id },
            CloseableTabPart::Close => CloseableTabStripAction::CloseTab { tab_id },
            CloseableTabPart::Unpin => CloseableTabStripAction::UnpinTab { tab_id },
        }
    }
}

/// タブ列ごとに保持する。固定解除の表示は閉じる表示と独立して指定する。
#[derive(Clone, Debug)]
pub struct CloseableTabSurface {
    unpin: CloseableTabClosePresentation,
    pointer: Option<(f32, f32)>,
    pressed: Option<UiNodeId>,
}

impl CloseableTabSurface {
    #[must_use]
    pub fn new(unpin: CloseableTabClosePresentation) -> Self {
        Self {
            unpin,
            pointer: None,
            pressed: None,
        }
    }

    /// 描画用のノードと入力対象は同じクリップ済み領域を使う。
    #[must_use]
    pub fn node(&self, strip: &CloseableTabStrip, view: CloseableTabViewport<'_>) -> UiNode {
        let root = UiNode::new(UiNodeKind::Stack, "")
            .stable_state_id(strip.state().state_id.clone())
            .width(UiDimension::Px(view.width))
            .height(UiDimension::Px(view.height));
        self.targets(strip, view)
            .into_iter()
            .fold(root, |root, target| root.child(target.node))
    }

    /// 入力ごとに現在の幅とスクロールを渡す。押下と解放が同じ操作に届いた時だけ確定する。
    pub fn input(
        &mut self,
        strip: &mut CloseableTabStrip,
        view: CloseableTabViewport<'_>,
        input: CloseableTabPointer,
    ) -> Vec<CloseableTabStripEvent> {
        use CloseableTabPointer::{Leave, Move, Press, Release};
        match input {
            Leave => {
                self.pressed = None;
                self.pointer = None;
            }
            Move(x, y) => self.pointer = Some((x, y)),
            Press(x, y) => {
                /* WHY: 非表示の末尾を押下だけで出現・確定させず、押下直前の表示対象を捕捉する。 */
                self.pressed = self
                    .targets(strip, view)
                    .into_iter()
                    .find(|target| target.contains(x, y))
                    .map(|target| target.node.id().clone());
                self.pointer = Some((x, y));
            }
            Release(x, y) => {
                self.pointer = Some((x, y));
                let pressed = self.pressed.take();
                if let Some(target) = self.targets(strip, view).into_iter().find(|target| {
                    target.contains(x, y) && Some(target.node.id()) == pressed.as_ref()
                }) {
                    return strip.apply_action(target.action());
                }
            }
        }
        Vec::new()
    }
}
