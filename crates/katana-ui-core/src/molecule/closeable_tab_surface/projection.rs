use super::{
    CloseableTabClosePresentation as Presentation, CloseableTabPart as Part, CloseableTabStrip,
    CloseableTabSurface, CloseableTabTarget, CloseableTabViewport, UiDimension, UiNode, UiNodeKind,
};
use crate::molecule::CloseableTab;
use crate::render_model::{
    UiCommonProps, UiEdgeInsets, UiHostActionSpec, UiInteractionState, UiOverflow, UiPosition,
    UiVariant,
};
use std::collections::HashMap;

impl CloseableTabSurface {
    /// タブ本体と表示中の末尾を別々の操作として返す。領域は重ならない。
    #[must_use]
    pub fn targets(
        &self,
        strip: &CloseableTabStrip,
        view: CloseableTabViewport<'_>,
    ) -> Vec<CloseableTabTarget> {
        let widths: HashMap<_, _> = view.measured.iter().map(|m| (&m.tab_id, m.width)).collect();
        let mut targets = Vec::new();
        let mut start = -i64::from(view.scroll_x);
        let right = i64::from(view.width);
        for tab in strip.visual_tabs() {
            if start >= right || view.height == 0 {
                break;
            }
            let end = start + i64::from(*widths.get(&tab.id).unwrap_or(&view.default_width));
            let left = start.max(0) as u16;
            let limit = end.clamp(0, right) as u16;
            start = end;
            if left >= limit {
                continue;
            }
            let hovered = self.pointer.is_some_and(|(x, y)| {
                (f32::from(left)..f32::from(limit)).contains(&x)
                    && (0.0..f32::from(view.height)).contains(&y)
            });
            let trailing = tab.pinned || (tab.closeable && hovered);
            /* WHY: 先に全幅で末尾を配置し、ビューポート外にある操作を右端へ引き戻さない。 */
            let split = if trailing {
                (end - i64::from(view.trailing_width)).clamp(i64::from(left), i64::from(limit))
                    as u16
            } else {
                limit
            };
            let slot = Slot {
                tab,
                selected: strip.state().active_tab_id.as_ref() == Some(&tab.id),
                strip_id: strip.state().state_id.as_str(),
                height: view.height,
            };
            if split > left {
                targets.push(slot.target(Part::Body, left, split, &self.unpin));
            }
            if split < limit {
                let part = if tab.pinned { Part::Unpin } else { Part::Close };
                targets.push(slot.target(part, split, limit, &self.unpin));
            }
        }
        targets
    }
}

struct Slot<'a> {
    tab: &'a CloseableTab,
    selected: bool,
    strip_id: &'a str,
    height: u16,
}

impl Slot<'_> {
    fn presentation(
        &self,
        part: Part,
        unpin: &Presentation,
    ) -> (&'static str, String, Option<String>, String) {
        let tab = self.tab;
        match part {
            Part::Body => (
                "ui.tab.select",
                tab.title.clone(),
                tab.tooltip.clone(),
                tab.accessibility_text(),
            ),
            Part::Close => {
                let close = tab
                    .close_presentation
                    .as_deref()
                    .cloned()
                    .unwrap_or_else(|| {
                        Presentation::new("×", "Close", format!("Close {}", tab.title))
                    });
                (
                    "ui.tab.close",
                    close.visible_label,
                    Some(close.tooltip),
                    close.accessibility_label,
                )
            }
            Part::Unpin => (
                "ui.tab.unpin",
                unpin.visible_label.clone(),
                Some(unpin.tooltip.clone()),
                unpin.accessibility_label.clone(),
            ),
        }
    }

    fn target(&self, part: Part, left: u16, end: u16, unpin: &Presentation) -> CloseableTabTarget {
        let tab = self.tab;
        let (command, label, tooltip, accessible) = self.presentation(part, unpin);
        let id = format!(
            "{command}:{}:{}:{}",
            self.strip_id.len(),
            self.strip_id,
            tab.id.as_str()
        );
        let width = end - left;
        let active = self.selected && part == Part::Body;
        let common = UiCommonProps::default()
            .position(UiPosition::Absolute)
            .margin(UiEdgeInsets {
                left: UiDimension::Px(left),
                ..UiEdgeInsets::default()
            })
            .width(UiDimension::Px(width))
            .height(UiDimension::Px(self.height))
            .overflow(UiOverflow::Hidden)
            .host_action(UiHostActionSpec::command(command, &accessible).payload(tab.id.as_str()));
        let node = UiNode::new(UiNodeKind::Button, label)
            .stable_state_id(id.clone())
            .stable_node_id(id)
            .common(common)
            .focusable(true)
            .accessibility_label(accessible)
            .interaction(UiInteractionState {
                active,
                ..UiInteractionState::default()
            })
            .variant(if active {
                UiVariant::Filled
            } else {
                UiVariant::Icon
            });
        CloseableTabTarget {
            tab_id: tab.id.clone(),
            part,
            left,
            width,
            height: self.height,
            tooltip,
            node,
        }
    }
}
