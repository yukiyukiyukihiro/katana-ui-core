use super::{ConsumerArtifactPlanError, GenericEffectClass};
use crate::egui::text_command_surface::EguiTextCommandSurfaceRootFactoryError;

pub(super) fn map_root_error(
    error: EguiTextCommandSurfaceRootFactoryError,
) -> ConsumerArtifactPlanError {
    match error {
        EguiTextCommandSurfaceRootFactoryError::IdentityChanged
        | EguiTextCommandSurfaceRootFactoryError::StaleRevision { .. }
        | EguiTextCommandSurfaceRootFactoryError::RevisionConflict { .. } => {
            ConsumerArtifactPlanError::TokenRootMismatch
        }
        other => ConsumerArtifactPlanError::Root(other.to_string()),
    }
}

impl std::fmt::Display for ConsumerArtifactPlanError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        format_core_error(self, f).unwrap_or_else(|| format_artifact_error(self, f))
    }
}

fn format_core_error(
    error: &ConsumerArtifactPlanError,
    f: &mut std::fmt::Formatter<'_>,
) -> Option<std::fmt::Result> {
    Some(match error {
        ConsumerArtifactPlanError::UnsupportedSchemaVersion(value) => {
            write!(f, "unsupported consumer artifact schema version {value}")
        }
        ConsumerArtifactPlanError::UnsupportedEffectClass(GenericEffectClass::OpaqueForwarding) => {
            f.write_str("opaque forwarding is unsupported by consumer artifact plans")
        }
        ConsumerArtifactPlanError::UnsupportedEffectClass(GenericEffectClass::NoHostEffect) => {
            f.write_str("consumer artifact effect class is unsupported")
        }
        ConsumerArtifactPlanError::EmptyPlan => f.write_str("consumer artifact plan is empty"),
        ConsumerArtifactPlanError::InvalidLeafId => {
            f.write_str("consumer artifact leaf id is invalid")
        }
        ConsumerArtifactPlanError::DuplicateLeaf(value) => {
            write!(f, "duplicate consumer artifact leaf {value}")
        }
        ConsumerArtifactPlanError::RevisionOverflow => {
            f.write_str("consumer artifact revision overflow")
        }
        ConsumerArtifactPlanError::StaleRevision {
            stage,
            expected,
            actual,
        } => write!(
            f,
            "stage {stage} revision {actual} does not match expected {expected}"
        ),
        ConsumerArtifactPlanError::StageAlreadyConsumed(stage) => {
            write!(f, "consumer artifact stage {stage} was already consumed")
        }
        ConsumerArtifactPlanError::IncompleteStageSequence => {
            f.write_str("consumer artifact stages must be executed in full sequence")
        }
        ConsumerArtifactPlanError::SearchNavigationRequiresSearchStage => {
            f.write_str("search navigation requires a Search interaction stage")
        }
        ConsumerArtifactPlanError::StageExecutionFailed(stage) => {
            write!(
                f,
                "consumer artifact stage {stage} failed after root mutation"
            )
        }
        _ => return None,
    })
}

pub(super) fn format_artifact_error(
    error: &ConsumerArtifactPlanError,
    f: &mut std::fmt::Formatter<'_>,
) -> std::fmt::Result {
    match error {
        ConsumerArtifactPlanError::PlanComplete => {
            f.write_str("consumer artifact plan is complete")
        }
        ConsumerArtifactPlanError::TokenRootMismatch => {
            f.write_str("consumer artifact token does not match retained root")
        }
        ConsumerArtifactPlanError::Root(error) => {
            write!(f, "consumer artifact root failed: {error}")
        }
        ConsumerArtifactPlanError::ExistingMedia(path) => write!(
            f,
            "consumer artifact media already exists: {}",
            path.display()
        ),
        ConsumerArtifactPlanError::MissingFrame => {
            f.write_str("consumer artifact stage did not produce a frame")
        }
        ConsumerArtifactPlanError::Artifact(error) => {
            write!(f, "consumer artifact write failed: {error}")
        }
        ConsumerArtifactPlanError::InvalidPng(path) => {
            write!(f, "consumer artifact PNG is invalid: {}", path.display())
        }
        ConsumerArtifactPlanError::UnicodeEvidence(error) => {
            write!(f, "consumer artifact unicode evidence failed: {error}")
        }
        ConsumerArtifactPlanError::ReceiptReuse => {
            f.write_str("consumer artifact receipt was reused")
        }
        ConsumerArtifactPlanError::ReceiptCrossBind => {
            f.write_str("consumer artifact receipt is bound to another stage")
        }
        ConsumerArtifactPlanError::UnsupportedClipboardBinding => {
            f.write_str("clipboard operation requires a Clipboard artifact stage")
        }
        ConsumerArtifactPlanError::ClipboardPortRequired => {
            f.write_str("clipboard artifact stage requires a host clipboard port")
        }
        ConsumerArtifactPlanError::ClipboardPort(error) => {
            write!(f, "consumer artifact clipboard port failed: {error}")
        }
        ConsumerArtifactPlanError::StaleClipboardResponse => {
            f.write_str("consumer artifact clipboard response is stale or reused")
        }
        _ => unreachable!("core errors are formatted before artifact errors"),
    }
}

impl std::error::Error for ConsumerArtifactPlanError {}
