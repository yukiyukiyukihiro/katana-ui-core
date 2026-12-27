use super::{AccessKitEvidenceLedger, AccessKitTargetClass, target_class_name};
use crate::egui::frame_hash::hash_serialized;

#[test]
fn empty_accessibility_frame_retains_its_serialized_identity() {
    let expected = "4f53cda18c2baa0c0354bb5f9a3ecbe5ed12ab4d8e11ba873c2f11161202b945";
    assert_eq!(
        AccessKitEvidenceLedger::snapshot_hash(&[]).as_deref(),
        Ok(expected)
    );
}

#[test]
fn status_bar_segment_and_diagnostics_fix_class_names_are_mapped() {
    assert_eq!(
        "global-action",
        target_class_name(AccessKitTargetClass::GlobalAction)
    );
    assert_eq!(
        "dropdown-item",
        target_class_name(AccessKitTargetClass::DropdownItem)
    );
    assert_eq!(
        "status-bar-segment",
        target_class_name(AccessKitTargetClass::StatusBarSegment)
    );
    assert_eq!(
        "diagnostics-fix",
        target_class_name(AccessKitTargetClass::DiagnosticsFix)
    );
}

#[test]
fn snapshot_hash_serialization_fails_closed_for_unsupported_json_map_keys() {
    let unsupported_json_key = std::collections::BTreeMap::from([((1_u8, 2_u8), 3_u8)]);

    let error = hash_serialized(&unsupported_json_key)
        .expect_err("JSON object keys must not silently accept tuple semantics");

    assert!(error.contains("key must be a string"));
}

#[test]
fn accesskit_frame_collects_in_order_only_once_and_resets_on_begin() {
    let ctx = egui::Context::default();
    let record = |label: &str| {
        super::AccessKitEvidenceLedger::record_custom(
            &ctx,
            egui::Id::unique(label),
            crate::render_model::UiRect::new(1, 2, 3, 4),
            label,
            false,
            label,
            AccessKitTargetClass::DiagnosticsScope,
        )
    };
    super::AccessKitEvidenceLedger::begin_frame(&ctx);
    record("discarded");
    super::AccessKitEvidenceLedger::begin_frame(&ctx);
    record("first");
    record("second");
    let frame = super::AccessKitEvidenceLedger::finish_frame(&ctx);
    assert_eq!(
        frame
            .entries
            .iter()
            .map(|v| v.label.as_str())
            .collect::<Vec<_>>(),
        ["first", "second"]
    );
    assert!(
        super::AccessKitEvidenceLedger::finish_frame(&ctx)
            .entries
            .is_empty()
    );
}
