mod validation;
use super::artifact_consumer_error::map_root_error;
use super::{
    ConsumerArtifactPlanError, ConsumerArtifactPlanV1, ConsumerArtifactPlanV2,
    ConsumerArtifactStageBinding, IssuedConsumerArtifactPlan, MULTI_STAGE_SCHEMA_VERSION,
    SCHEMA_VERSION,
};
use crate::egui::text_command_surface::{
    EguiTextCommandSurfaceRootFactory, KucUnicodeColorGlyphEvidenceOptions,
};
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT_ISSUED_PLAN_IDENTITY: AtomicU64 = AtomicU64::new(1);

/// KUC issuer for opaque consumer artifact plans.
#[derive(Debug, Clone)]
pub struct ConsumerArtifactPlanIssuer {
    unicode_evidence_options:
        Result<KucUnicodeColorGlyphEvidenceOptions, ConsumerArtifactPlanError>,
}

impl ConsumerArtifactPlanIssuer {
    #[must_use]
    pub fn new() -> Self {
        Self {
            unicode_evidence_options: super::unicode_evidence::artifact_unicode_evidence_options(),
        }
    }

    /// Supplies a release-verified color-emoji pin for artifact Unicode evidence.
    #[must_use]
    pub fn with_unicode_evidence_options(
        unicode_evidence_options: KucUnicodeColorGlyphEvidenceOptions,
    ) -> Self {
        Self {
            unicode_evidence_options: Ok(unicode_evidence_options),
        }
    }
}

impl Default for ConsumerArtifactPlanIssuer {
    fn default() -> Self {
        Self::new()
    }
}

impl ConsumerArtifactPlanIssuer {
    pub fn issue(
        &self,
        plan: ConsumerArtifactPlanV1,
    ) -> Result<IssuedConsumerArtifactPlan, ConsumerArtifactPlanError> {
        if plan.schema_version != SCHEMA_VERSION {
            return Err(ConsumerArtifactPlanError::UnsupportedSchemaVersion(
                plan.schema_version,
            ));
        }
        self.issue_bindings(plan.initial_revision, plan.bindings, true)
    }

    /// Issues a generic variable-length plan while keeping v1 sequence semantics unchanged.
    pub fn issue_v2(
        &self,
        plan: ConsumerArtifactPlanV2,
    ) -> Result<IssuedConsumerArtifactPlan, ConsumerArtifactPlanError> {
        if plan.schema_version != MULTI_STAGE_SCHEMA_VERSION {
            return Err(ConsumerArtifactPlanError::UnsupportedSchemaVersion(
                plan.schema_version,
            ));
        }
        self.issue_bindings(plan.initial_revision, plan.bindings, false)
    }

    fn issue_bindings(
        &self,
        initial_revision: u64,
        mut bindings: Vec<ConsumerArtifactStageBinding>,
        requires_full_editor_sequence: bool,
    ) -> Result<IssuedConsumerArtifactPlan, ConsumerArtifactPlanError> {
        validation::validate_bindings(&bindings)?;
        validation::validate_sequence(&bindings, requires_full_editor_sequence)?;
        validation::validate_revisions(&bindings, initial_revision)?;
        let root = self.retain_root(&mut bindings)?;
        Ok(IssuedConsumerArtifactPlan {
            root,
            bindings,
            unicode_evidence_options: self.unicode_evidence_options.clone()?,
            next_stage: 0,
            prepared_stage: None,
            failed_stage: None,
            root_revision: initial_revision,
            receipt_root_identity_fingerprint: None,
            issuance_nonce: NEXT_ISSUED_PLAN_IDENTITY.fetch_add(1, Ordering::Relaxed),
            issued_receipts: BTreeMap::new(),
        })
    }

    fn retain_root(
        &self,
        bindings: &mut [ConsumerArtifactStageBinding],
    ) -> Result<super::EguiTextCommandSurfaceHostRoot, ConsumerArtifactPlanError> {
        let factory = EguiTextCommandSurfaceRootFactory::new();
        let first_token = bindings[0]
            .token()
            .ok_or(ConsumerArtifactPlanError::StageAlreadyConsumed(0))?;
        for (index, binding) in bindings.iter().enumerate().skip(1) {
            let token = binding
                .token()
                .ok_or(ConsumerArtifactPlanError::StageAlreadyConsumed(index))?;
            if !factory
                .has_same_root_identity(first_token, token)
                .map_err(map_root_error)?
            {
                return Err(ConsumerArtifactPlanError::TokenRootMismatch);
            }
        }
        if let Some(lease) = bindings[0].take_root_lease() {
            factory.retain_with_lease(lease)
        } else {
            let token = bindings[0]
                .take_token()
                .ok_or(ConsumerArtifactPlanError::StageAlreadyConsumed(0))?;
            factory.retain(token)
        }
        .map_err(map_root_error)
    }
}
