use super::super::{
    ConsumerArtifactEvidence, ConsumerArtifactPlanError, SCHEMA_VERSION, encoding::sha256,
};
use std::path::Path;

#[derive(serde::Serialize)]
struct ConsumerArtifactManifest<'a> {
    schema: &'static str,
    schema_version: u16,
    stage_id: &'a str,
    leaf_id: &'a str,
    root_revision: u64,
    png_sha256: &'a str,
    pixel_hash: &'a str,
    root_record_hash: &'a str,
    accesskit_snapshot_hash: &'a str,
    unicode_evidence_hash: &'a str,
    unicode_evidence_payload_sha256: String,
    unicode_evidence_file: &'a str,
    forwarding_receipt_fingerprint: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    diagnostics_scope_identity: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    clipboard_operation: Option<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    clipboard_document_changed: Option<bool>,
}

type ManifestSerializer =
    for<'a> fn(&'a ConsumerArtifactManifest<'a>) -> Result<Vec<u8>, serde_json::Error>;

type ManifestWriter = fn(&Path, &[u8]) -> std::io::Result<()>;

fn serialize_manifest<'a>(
    manifest: &'a ConsumerArtifactManifest<'a>,
) -> Result<Vec<u8>, serde_json::Error> {
    serde_json::to_vec(manifest)
}

fn write_manifest_bytes(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    std::fs::write(path, bytes)
}

pub(in super::super) fn write_manifest(
    output_dir: &Path,
    evidence: &ConsumerArtifactEvidence,
) -> Result<(), ConsumerArtifactPlanError> {
    write_manifest_with_dependencies(
        output_dir,
        evidence,
        serialize_manifest,
        write_manifest_bytes,
    )
}

fn write_manifest_with_dependencies(
    output_dir: &Path,
    evidence: &ConsumerArtifactEvidence,
    serializer: ManifestSerializer,
    writer: ManifestWriter,
) -> Result<(), ConsumerArtifactPlanError> {
    let unicode_evidence_file = format!("{}.unicode-evidence.json", evidence.stage_id);
    let unicode_evidence_path = output_dir.join(&unicode_evidence_file);
    if unicode_evidence_path.exists() {
        return Err(ConsumerArtifactPlanError::ExistingMedia(
            unicode_evidence_path,
        ));
    }
    std::fs::write(&unicode_evidence_path, evidence.unicode_evidence_json())
        .map_err(|error| ConsumerArtifactPlanError::Artifact(error.to_string()))?;
    let manifest = ConsumerArtifactManifest {
        schema: "kuc.consumer-full-editor-artifact.v1",
        schema_version: SCHEMA_VERSION,
        stage_id: &evidence.stage_id,
        leaf_id: evidence.leaf.as_str(),
        root_revision: evidence.root_revision,
        png_sha256: &evidence.png_sha256,
        pixel_hash: &evidence.pixel_hash,
        root_record_hash: &evidence.root_record_hash,
        accesskit_snapshot_hash: &evidence.accesskit_snapshot_hash,
        unicode_evidence_hash: &evidence.unicode_evidence_hash,
        unicode_evidence_payload_sha256: sha256(evidence.unicode_evidence_json()),
        unicode_evidence_file: &unicode_evidence_file,
        forwarding_receipt_fingerprint: &evidence.receipt.fingerprint,
        diagnostics_scope_identity: evidence.diagnostics_scope_identity(),
        clipboard_operation: evidence
            .clipboard_receipt()
            .map(|receipt| receipt.operation().as_str()),
        clipboard_document_changed: evidence
            .clipboard_receipt()
            .map(|receipt| receipt.document_changed()),
    };
    let bytes = serializer(&manifest)
        .map_err(|error| ConsumerArtifactPlanError::Artifact(error.to_string()))?;
    let path = output_dir.join(format!("{}.consumer-artifact.json", evidence.stage_id));
    if path.exists() {
        return Err(ConsumerArtifactPlanError::ExistingMedia(path));
    }
    writer(&path, &bytes).map_err(|error| ConsumerArtifactPlanError::Artifact(error.to_string()))
}

#[cfg(test)]
pub(in super::super) fn write_manifest_with_forced_serialization_failure(
    output_dir: &Path,
    evidence: &ConsumerArtifactEvidence,
) -> Result<(), ConsumerArtifactPlanError> {
    write_manifest_with_dependencies(
        output_dir,
        evidence,
        |_| {
            Err(serde_json::Error::io(std::io::Error::other(
                "intentional serialization failure",
            )))
        },
        write_manifest_bytes,
    )
}

#[cfg(test)]
pub(in super::super) fn write_manifest_with_forced_write_failure(
    output_dir: &Path,
    evidence: &ConsumerArtifactEvidence,
) -> Result<(), ConsumerArtifactPlanError> {
    write_manifest_with_dependencies(output_dir, evidence, serialize_manifest, |_, _| {
        Err(std::io::Error::other("intentional manifest write failure"))
    })
}
