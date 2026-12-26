use super::{ConsumerArtifactStageBinding, SCHEMA_VERSION};

/// Versioned input to the KUC artifact issuer.
pub struct ConsumerArtifactPlanV1 {
    pub(super) schema_version: u16,
    pub(super) initial_revision: u64,
    pub(super) bindings: Vec<ConsumerArtifactStageBinding>,
}

impl ConsumerArtifactPlanV1 {
    #[must_use]
    pub fn new(initial_revision: u64, bindings: Vec<ConsumerArtifactStageBinding>) -> Self {
        Self {
            schema_version: SCHEMA_VERSION,
            initial_revision,
            bindings,
        }
    }

    /// Allows a consumer to declare its wire schema explicitly; unsupported values fail at issue.
    #[must_use]
    pub fn with_schema_version(
        schema_version: u16,
        initial_revision: u64,
        bindings: Vec<ConsumerArtifactStageBinding>,
    ) -> Self {
        Self {
            schema_version,
            initial_revision,
            bindings,
        }
    }
}
