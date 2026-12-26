use super::ConsumerArtifactPlanError;
use crate::egui::text_command_surface::EguiTextCommandSurfaceHostRootFrame;
use crate::egui::{FullRootArtifact, OpaqueRootArtifactReceiptWriter};
use image::GenericImageView;
use std::path::Path;

mod manifest;
pub(super) use manifest::write_manifest;
#[cfg(test)]
pub(super) use manifest::{
    write_manifest_with_forced_serialization_failure, write_manifest_with_forced_write_failure,
};

pub(super) fn stage_name(index: usize) -> String {
    format!("consumer-stage-{index:04}")
}

const SUFFIXES: [&str; 4] = [
    ".png",
    ".manifest.json",
    ".consumer-artifact.json",
    ".unicode-evidence.json",
];

pub(super) fn preflight_output(
    output_dir: &Path,
    stage_id: &str,
) -> Result<(), ConsumerArtifactPlanError> {
    for suffix in SUFFIXES {
        let path = output_dir.join(format!("{stage_id}{suffix}"));
        if path.exists() {
            return Err(ConsumerArtifactPlanError::ExistingMedia(path));
        }
    }
    Ok(())
}

pub(super) fn cleanup_stage_output(
    output_dir: &Path,
    stage_id: &str,
) -> Result<(), ConsumerArtifactPlanError> {
    for suffix in SUFFIXES {
        let path = output_dir.join(format!("{stage_id}{suffix}"));
        if path.exists() {
            std::fs::remove_file(&path)
                .map_err(|error| ConsumerArtifactPlanError::Artifact(error.to_string()))?;
        }
    }
    Ok(())
}

pub(super) fn capture_artifact(
    frame: &EguiTextCommandSurfaceHostRootFrame,
    output_dir: &std::path::Path,
    stage_id: &str,
) -> Result<crate::egui::FullRootArtifact, ConsumerArtifactPlanError> {
    let receipt = write_stage_artifact(frame, output_dir, stage_id)?;
    let artifact = receipt.artifact().clone();
    validate_decoded_png(&artifact)?;
    Ok(artifact)
}

fn write_stage_artifact(
    frame: &crate::egui::text_command_surface::EguiTextCommandSurfaceHostRootFrame,
    output_dir: &Path,
    stage_id: &str,
) -> Result<crate::egui::OpaqueRootArtifactReceipt, ConsumerArtifactPlanError> {
    OpaqueRootArtifactReceiptWriter::new()
        .write(frame, output_dir, stage_id)
        .map_err(|error| ConsumerArtifactPlanError::Artifact(error.to_string()))
}

pub(super) fn validate_decoded_png(
    artifact: &FullRootArtifact,
) -> Result<(), ConsumerArtifactPlanError> {
    let bytes = std::fs::read(artifact.png_path())
        .map_err(|_| ConsumerArtifactPlanError::InvalidPng(artifact.png_path().to_path_buf()))?;
    let image = image::load_from_memory_with_format(&bytes, image::ImageFormat::Png)
        .map_err(|_| ConsumerArtifactPlanError::InvalidPng(artifact.png_path().to_path_buf()))?;
    if image.dimensions() != (artifact.width(), artifact.height()) {
        return Err(ConsumerArtifactPlanError::InvalidPng(
            artifact.png_path().to_path_buf(),
        ));
    }
    Ok(())
}
