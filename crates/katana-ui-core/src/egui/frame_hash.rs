use serde::Serialize;
use sha2::{Digest, Sha256};

pub(super) fn hash_serialized(value: &impl Serialize) -> Result<String, String> {
    serde_json::to_vec(value)
        .map(|bytes| hex::encode(Sha256::digest(bytes)))
        .map_err(|error| error.to_string())
}
