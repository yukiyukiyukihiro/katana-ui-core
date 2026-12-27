//! Consumer-defined full-editor artifacts without consumer-owned input or rendering.
use super::EguiTextCommandSurfaceHostRoot;
use types::{MULTI_STAGE_SCHEMA_VERSION, SCHEMA_VERSION};

mod artifact_consumer_error;
mod clipboard;
mod consumer_artifact_plan_v1;
mod encoding;
mod evidence;
mod execution;
mod execution_error;
mod execution_frame;
mod issuer;
mod multi_stage_plan;
mod receipt;
mod stage_binding;
mod stage_input;
mod stage_interactions;
mod stage_output;
mod text_interactions;
mod types;
mod unicode_evidence;

pub use clipboard::{
    ConsumerArtifactClipboardOperation, ConsumerArtifactClipboardPort,
    ConsumerArtifactClipboardPortError, ConsumerArtifactClipboardReceipt,
    ConsumerArtifactClipboardRequest, ConsumerArtifactClipboardResponse,
};
pub use consumer_artifact_plan_v1::ConsumerArtifactPlanV1;
pub use evidence::ConsumerArtifactEvidence;
pub use execution::IssuedConsumerArtifactPlan;
pub use execution_error::ConsumerArtifactPlanExecutionError;
pub use issuer::ConsumerArtifactPlanIssuer;
pub use multi_stage_plan::ConsumerArtifactPlanV2;
pub use receipt::ConsumerArtifactForwardingReceipt;
pub use stage_binding::ConsumerArtifactStageBinding;
pub use types::{
    ConsumerArtifactLeafId, ConsumerArtifactPlanError, ConsumerArtifactSearchNavigationKey,
    GenericEffectClass, GenericInteractionClass,
};

#[cfg(test)]
mod tests;
#[cfg(test)]
use artifact_consumer_error::format_artifact_error;
