use super::*;
use katana_ui_core::egui::text_command_surface::{
    ConsumerArtifactEvidence, ConsumerArtifactPlanError,
};
use sha2::{Digest, Sha256};
use std::{fs, path::Path};

const SUFFIXES: [&str; 4] = [
    "png",
    "manifest.json",
    "unicode-evidence.json",
    "consumer-artifact.json",
];

pub(super) fn verify(
    output: &Path,
    name: &str,
    key: &str,
    manifest: &serde_json::Value,
    evidence: &ConsumerArtifactEvidence,
) {
    let read = |ext: &str| fs::read(output.join(format!("{name}.{ext}"))).unwrap();
    let png = read("png");
    let decoded = image::load_from_memory_with_format(&png, image::ImageFormat::Png).unwrap();
    assert_eq!((decoded.width(), decoded.height()), (1280, 720));
    assert_eq!(hex::encode(Sha256::digest(&png)), evidence.png_sha256());
    let unicode = read("unicode-evidence.json");
    assert_eq!(unicode, evidence.unicode_evidence_json());
    assert_eq!(
        manifest["unicode_evidence_file"],
        format!("{name}.unicode-evidence.json")
    );
    assert_eq!(
        manifest["unicode_evidence_payload_sha256"],
        hex::encode(Sha256::digest(&unicode))
    );
    assert_eq!(manifest["schema"], "kuc.consumer-full-editor-artifact.v1");
    assert_eq!(manifest["leaf_id"], evidence.leaf().as_str());
    let media: serde_json::Value = serde_json::from_slice(&read("manifest.json")).unwrap();
    assert_eq!(media["png_sha256"], evidence.png_sha256());
    for ext in &SUFFIXES[1..] {
        let json = String::from_utf8(read(ext)).unwrap();
        assert!(!json.contains(key));
        assert!(!json.contains("diagnostics-retention-root"));
        assert!(
            serde_json::from_str::<serde_json::Value>(&json)
                .unwrap()
                .is_object()
        );
    }
}

#[test]
fn existing_stage_output_preserves_input_and_every_prior_byte() {
    let ctx = egui::Context::default();
    for suffix in SUFFIXES {
        let mut plan = ConsumerArtifactPlanIssuer::new()
            .issue_v2(ConsumerArtifactPlanV2::new(1, vec![stage(1, "opaque-two")]))
            .unwrap();
        let out = tempfile::tempdir().unwrap();
        let collision = out.path().join(format!("consumer-stage-0000.{suffix}"));
        fs::write(&collision, b"keep").unwrap();
        assert!(matches!(plan.execute_next(&ctx, out.path()),
            Err(ConsumerArtifactPlanError::ExistingMedia(path)) if path == collision));
        assert_eq!(fs::read(&collision).unwrap(), b"keep");
        assert_eq!(fs::read_dir(out.path()).unwrap().count(), 1);
        assert_eq!(plan.remaining_stage_count(), 1);
        let retry = tempfile::tempdir().unwrap();
        let evidence = plan.execute_next(&ctx, retry.path()).unwrap();
        assert_eq!(plan.remaining_stage_count(), 0);
        assert_eq!(evidence.stage_id(), "consumer-stage-0000");
        plan.consume_forwarding_receipt_once(evidence.into_forwarding_receipt())
            .unwrap();
    }
}

#[test]
fn failed_second_scope_does_not_replay_or_remove_a_completed_stage() {
    let mut plan = ConsumerArtifactPlanIssuer::new()
        .issue_v2(ConsumerArtifactPlanV2::new(
            1,
            vec![stage(1, "opaque-two"), stage(2, "unknown")],
        ))
        .unwrap();
    let out = tempfile::tempdir().unwrap();
    let ctx = egui::Context::default();
    let first = plan.execute_next(&ctx, out.path()).unwrap();
    fs::write(out.path().join("unrelated"), b"keep").unwrap();
    let snapshot = || {
        fs::read_dir(out.path())
            .unwrap()
            .map(|entry| {
                let path = entry.unwrap().path();
                (path.clone(), fs::read(path).unwrap())
            })
            .collect::<std::collections::BTreeMap<_, _>>()
    };
    let before = snapshot();
    assert_eq!(before.len(), 5);
    assert!(plan.execute_next(&ctx, out.path()).is_err());
    assert!(matches!(
        plan.execute_next(&ctx, out.path()),
        Err(ConsumerArtifactPlanError::StageExecutionFailed(1))
    ));
    assert_eq!(plan.remaining_stage_count(), 1);
    assert_eq!(snapshot(), before);
    plan.consume_forwarding_receipt_once(first.into_forwarding_receipt())
        .unwrap();
}

#[test]
fn artifact_write_failure_never_replays_a_stage_or_changes_the_blocking_file() {
    let ctx = egui::Context::default();
    let mut plan = ConsumerArtifactPlanIssuer::new()
        .issue_v2(ConsumerArtifactPlanV2::new(1, vec![stage(1, "opaque-two")]))
        .unwrap();
    let out = tempfile::tempdir().unwrap();
    let blocked = out.path().join("not-a-directory");
    fs::write(&blocked, b"keep").unwrap();
    assert!(matches!(
        plan.execute_next(&ctx, &blocked),
        Err(ConsumerArtifactPlanError::Artifact(_))
    ));
    assert!(matches!(
        plan.execute_next(&ctx, out.path()),
        Err(ConsumerArtifactPlanError::StageExecutionFailed(0))
    ));
    assert_eq!(plan.remaining_stage_count(), 1);
    assert_eq!(fs::read(&blocked).unwrap(), b"keep");
    assert_eq!(fs::read_dir(out.path()).unwrap().count(), 1);
}
