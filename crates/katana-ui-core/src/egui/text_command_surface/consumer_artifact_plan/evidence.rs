use super::{
    ConsumerArtifactClipboardReceipt, ConsumerArtifactForwardingReceipt, ConsumerArtifactLeafId,
};

/// Stage evidence that excludes host targets and token bytes while publishing Unicode observations.
pub struct ConsumerArtifactEvidence {
    pub(super) diagnostics_scope_identity: Option<String>,
    pub(super) stage_id: String,
    pub(super) leaf: ConsumerArtifactLeafId,
    pub(super) root_revision: u64,
    pub(super) png_sha256: String,
    pub(super) pixel_hash: String,
    pub(super) root_record_hash: String,
    pub(super) accesskit_snapshot_hash: String,
    pub(super) unicode_evidence_hash: String,
    pub(super) unicode_evidence_json: Vec<u8>,
    pub(super) clipboard_receipt: Option<ConsumerArtifactClipboardReceipt>,
    pub(super) receipt: ConsumerArtifactForwardingReceipt,
}

impl ConsumerArtifactEvidence {
    /// Opaque identity of the requested scope verified against one ScopeSelected event and its selected radio node.
    #[must_use]
    pub fn diagnostics_scope_identity(&self) -> Option<&str> {
        self.diagnostics_scope_identity.as_deref()
    }
    #[must_use]
    pub fn stage_id(&self) -> &str {
        &self.stage_id
    }
    #[must_use]
    pub fn leaf(&self) -> &ConsumerArtifactLeafId {
        &self.leaf
    }
    #[must_use]
    pub const fn root_revision(&self) -> u64 {
        self.root_revision
    }
    #[must_use]
    pub fn png_sha256(&self) -> &str {
        &self.png_sha256
    }
    #[must_use]
    pub fn pixel_hash(&self) -> &str {
        &self.pixel_hash
    }
    #[must_use]
    pub fn root_record_hash(&self) -> &str {
        &self.root_record_hash
    }
    #[must_use]
    pub fn accesskit_snapshot_hash(&self) -> &str {
        &self.accesskit_snapshot_hash
    }
    #[must_use]
    pub fn unicode_evidence_hash(&self) -> &str {
        &self.unicode_evidence_hash
    }
    #[must_use]
    pub fn unicode_evidence_json(&self) -> &[u8] {
        &self.unicode_evidence_json
    }
    #[must_use]
    pub fn clipboard_receipt(&self) -> Option<&ConsumerArtifactClipboardReceipt> {
        self.clipboard_receipt.as_ref()
    }
    pub fn into_forwarding_receipt(self) -> ConsumerArtifactForwardingReceipt {
        self.receipt
    }
}
