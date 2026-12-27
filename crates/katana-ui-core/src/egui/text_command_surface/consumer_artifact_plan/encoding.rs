use super::ConsumerArtifactPlanError;
use sha2::{Digest, Sha256};

pub(super) fn json_bytes<T: serde::Serialize>(
    value: &T,
) -> Result<Vec<u8>, ConsumerArtifactPlanError> {
    serde_json::to_vec(value)
        .map_err(|error| ConsumerArtifactPlanError::Artifact(error.to_string()))
}

pub(super) fn sha256(bytes: &[u8]) -> String {
    hex::encode(Sha256::digest(bytes))
}
