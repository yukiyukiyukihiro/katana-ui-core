use super::text_surface_artifact::{TextSurfacePlanPixels, write_gif, write_png};
use super::text_surface_script::{assert_sequence_contract, run_scripted_sequence};
use super::text_surface_script_types::{
    StorybookTextSurfaceManifest, TextSurfaceArtifactError, frame_png_name,
};
use std::fs;
use std::path::Path;

pub(super) const ARTIFACT_GIF_FILE: &str = "text-surface-motion.gif";
pub(super) const ARTIFACT_MANIFEST_FILE: &str = "text-surface-manifest.json";
pub(super) fn write_scripted_artifact(output_dir: &Path) -> Result<(), TextSurfaceArtifactError> {
    let sequence = run_scripted_sequence()?;
    assert_sequence_contract(&sequence)?;
    fs::create_dir_all(output_dir).map_err(TextSurfaceArtifactError::Io)?;
    clear_previous_artifact_files(output_dir)?;
    for step in &sequence.steps {
        write_png(
            &step.pixels,
            &output_dir.join(frame_png_name(step.index, step.name)),
        )
        .map_err(TextSurfaceArtifactError::Image)?;
    }
    write_gif(
        &sequence
            .steps
            .iter()
            .map(|step| step.pixels.clone())
            .collect::<Vec<TextSurfacePlanPixels>>(),
        &output_dir.join(ARTIFACT_GIF_FILE),
    )
    .map_err(TextSurfaceArtifactError::Image)?;
    let manifest = StorybookTextSurfaceManifest::from_sequence(&sequence);
    let json = serde_json::to_vec_pretty(&manifest).map_err(TextSurfaceArtifactError::Json)?;
    fs::write(output_dir.join(ARTIFACT_MANIFEST_FILE), json).map_err(TextSurfaceArtifactError::Io)
}

fn clear_previous_artifact_files(output_dir: &Path) -> Result<(), TextSurfaceArtifactError> {
    super::managed_files::clear_previous_artifact_files(
        output_dir,
        ARTIFACT_GIF_FILE,
        ARTIFACT_MANIFEST_FILE,
    )
    .map_err(TextSurfaceArtifactError::Io)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::visual::text_surface_script_types::TextSurfaceArtifactError;
    use std::fs;
    #[cfg(target_os = "linux")]
    use std::{ffi::OsString, os::unix::ffi::OsStringExt};

    #[test]
    fn frame_prefix_predicate_matches_only_expected_names() {
        assert!(super::super::managed_files::has_frame_prefix(
            "08-anything.png"
        ));
        assert!(super::super::managed_files::has_frame_prefix("00-any.png"));
        assert!(!super::super::managed_files::has_frame_prefix("a1-any.png"));
        assert!(!super::super::managed_files::has_frame_prefix("0x-any"));
        assert!(!super::super::managed_files::has_frame_prefix("abc"));
        assert!(!super::super::managed_files::has_frame_prefix("x"));
    }

    #[test]
    fn clear_previous_artifact_files_removes_managed_outputs_only()
    -> Result<(), TextSurfaceArtifactError> {
        let directory = tempfile::tempdir().map_err(TextSurfaceArtifactError::Io)?;
        let output_dir = directory.path();
        let files = [
            ARTIFACT_GIF_FILE,
            ARTIFACT_MANIFEST_FILE,
            "00-frame.png",
            "01-frame.png",
            "note.txt",
            "00-keep.txt",
        ];
        for file in files {
            fs::write(output_dir.join(file), b"data").map_err(TextSurfaceArtifactError::Io)?;
        }

        clear_previous_artifact_files(output_dir)?;

        assert!(!output_dir.join(ARTIFACT_GIF_FILE).exists());
        assert!(!output_dir.join(ARTIFACT_MANIFEST_FILE).exists());
        assert!(!output_dir.join("00-frame.png").exists());
        assert!(!output_dir.join("01-frame.png").exists());
        assert_eq!(
            fs::read(output_dir.join("note.txt")).map_err(TextSurfaceArtifactError::Io)?,
            b"data"
        );
        assert_eq!(
            fs::read(output_dir.join("00-keep.txt")).map_err(TextSurfaceArtifactError::Io)?,
            b"data"
        );
        Ok(())
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn clear_previous_artifact_files_ignores_non_utf8_names() -> Result<(), TextSurfaceArtifactError>
    {
        let directory = tempfile::tempdir().map_err(TextSurfaceArtifactError::Io)?;
        let output_dir = directory.path();
        let path = output_dir.join(OsString::from_vec(vec![0xff]));
        fs::write(&path, b"data").map_err(TextSurfaceArtifactError::Io)?;
        clear_previous_artifact_files(output_dir)?;
        assert_eq!(
            fs::read(path).map_err(TextSurfaceArtifactError::Io)?,
            b"data"
        );
        Ok(())
    }

    #[test]
    fn cleanup_propagates_io_failure_without_removing_directory()
    -> Result<(), TextSurfaceArtifactError> {
        let directory = tempfile::tempdir().map_err(TextSurfaceArtifactError::Io)?;
        let blocked = directory.path().join(ARTIFACT_MANIFEST_FILE);
        fs::create_dir(&blocked).map_err(TextSurfaceArtifactError::Io)?;
        let result = clear_previous_artifact_files(directory.path());
        assert!(matches!(result, Err(TextSurfaceArtifactError::Io(_))));
        assert!(blocked.is_dir());
        Ok(())
    }
}
