use super::{
    AccessKitBoundsSnapshot, AccessKitEvidence, AccessKitEvidenceLedger, AccessKitEvidenceSnapshot,
    AccessKitFrameEvidence, AccessKitTargetClass, AccessKitTextInputNode, LEDGER_ID, Ledger,
    UiRect, target_class_name,
};
use crate::egui::frame_hash::hash_serialized;

fn ledger_id() -> egui::Id {
    egui::Id::unique(LEDGER_ID)
}

impl AccessKitEvidenceLedger {
    pub(crate) fn begin_frame(ctx: &egui::Context) {
        ctx.data_mut(|data| data.insert_temp(ledger_id(), Ledger::default()));
    }

    pub(crate) fn record(ctx: &egui::Context, evidence: AccessKitEvidence) {
        ctx.data_mut(|data| {
            let mut ledger = data.get_temp::<Ledger>(ledger_id()).unwrap_or_default();
            ledger.0.entries.push(evidence);
            data.insert_temp(ledger_id(), ledger);
        });
    }

    pub(crate) fn record_text_input_node(ctx: &egui::Context, node: AccessKitTextInputNode) {
        ctx.data_mut(|data| {
            let mut ledger = data.get_temp::<Ledger>(ledger_id()).unwrap_or_default();
            ledger.0.text_input_nodes.push(node);
            data.insert_temp(ledger_id(), ledger);
        });
    }

    pub(crate) fn publish_labeled_button_accesskit(
        ui: &egui::Ui,
        id: egui::Id,
        label: &str,
        disabled: bool,
        bounds: UiRect,
        target_identity: &str,
        target_class: AccessKitTargetClass,
    ) {
        ui.ctx().accesskit_node_builder(id, |node| {
            node.set_role(egui::accesskit::Role::Button);
            node.set_label(label);
            node.set_bounds(egui::accesskit::Rect {
                x0: bounds.x.into(),
                y0: bounds.y.into(),
                x1: bounds.x.saturating_add(bounds.width as i32).into(),
                y1: bounds.y.saturating_add(bounds.height as i32).into(),
            });
            node.add_action(egui::accesskit::Action::Click);
            if disabled {
                node.set_disabled();
            }
        });
        Self::record(
            ui.ctx(),
            AccessKitEvidence {
                response_id: id,
                bounds,
                label: label.to_owned(),
                disabled,
                target_identity: target_identity.to_owned(),
                target_class,
            },
        );
    }

    pub(crate) fn record_custom(
        ctx: &egui::Context,
        response_id: egui::Id,
        bounds: UiRect,
        label: &str,
        disabled: bool,
        target_identity: &str,
        target_class: AccessKitTargetClass,
    ) {
        Self::record(
            ctx,
            AccessKitEvidence {
                response_id,
                bounds,
                label: label.to_owned(),
                disabled,
                target_identity: target_identity.to_owned(),
                target_class,
            },
        );
    }

    pub(crate) fn finish_frame(ctx: &egui::Context) -> AccessKitFrameEvidence {
        ctx.data_mut(|data| {
            data.remove_temp::<Ledger>(ledger_id())
                .unwrap_or_default()
                .0
        })
    }

    pub(crate) fn snapshot_hash(entries: &[AccessKitEvidence]) -> Result<String, String> {
        let material: Vec<_> = entries
            .iter()
            .map(|entry| AccessKitEvidenceSnapshot {
                response_id: format!("{:?}", entry.response_id),
                bounds: AccessKitBoundsSnapshot::from(entry.bounds),
                label: &entry.label,
                disabled: entry.disabled,
                target_class: target_class_name(entry.target_class),
            })
            .collect();
        hash_serialized(&material)
    }
}

impl From<UiRect> for AccessKitBoundsSnapshot {
    fn from(bounds: UiRect) -> Self {
        Self {
            x: bounds.x,
            y: bounds.y,
            width: bounds.width,
            height: bounds.height,
        }
    }
}
