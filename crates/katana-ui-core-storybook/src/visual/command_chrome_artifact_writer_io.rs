use super::super::command_chrome_artifact::CommandChromePlanPixels;
use super::super::command_chrome_script_types::CommandChromeArtifactError;
use super::{ARTIFACT_GIF_FILE, ARTIFACT_MANIFEST_FILE};
use std::path::Path;

pub(super) use super::super::artifact_io::{write_gif, write_png};

pub(super) fn clear_previous_artifact_files(
    output_dir: &Path,
) -> Result<(), CommandChromeArtifactError> {
    super::super::managed_files::clear_previous_artifact_files(
        output_dir,
        ARTIFACT_GIF_FILE,
        ARTIFACT_MANIFEST_FILE,
    )
    .map_err(CommandChromeArtifactError::Io)
}

impl super::super::artifact_io::ArtifactPixels for CommandChromePlanPixels {
    fn width(&self) -> u32 {
        self.width
    }

    fn height(&self) -> u32 {
        self.height
    }

    fn rgba(&self) -> &[u8] {
        &self.rgba
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    #[cfg(target_os = "linux")]
    use std::{ffi::OsString, os::unix::ffi::OsStringExt};

    #[test]
    fn frame_prefix_predicate_matches_only_expected_names() {
        assert!(super::super::super::managed_files::has_frame_prefix(
            "12-frame.png"
        ));
        assert!(super::super::super::managed_files::has_frame_prefix(
            "00-foo.png"
        ));
        assert!(!super::super::super::managed_files::has_frame_prefix(
            "1x-foo.png"
        ));
        assert!(!super::super::super::managed_files::has_frame_prefix(
            "12_foo"
        ));
        assert!(!super::super::super::managed_files::has_frame_prefix("foo"));
        assert!(!super::super::super::managed_files::has_frame_prefix("x"));
    }

    #[test]
    fn clear_previous_artifact_files_keeps_only_managed_artifact_files()
    -> Result<(), CommandChromeArtifactError> {
        let directory = tempfile::tempdir()?;
        let output_dir = directory.path();
        let files = [
            ARTIFACT_GIF_FILE,
            ARTIFACT_MANIFEST_FILE,
            "00-frame.png",
            "01-frame.png",
            "note.txt",
            "00-keep.png.tmp",
        ];
        for file in files {
            let path = output_dir.join(file);
            fs::write(&path, b"data")?;
        }

        clear_previous_artifact_files(output_dir)?;

        assert!(!output_dir.join(ARTIFACT_GIF_FILE).exists());
        assert!(!output_dir.join(ARTIFACT_MANIFEST_FILE).exists());
        assert!(!output_dir.join("00-frame.png").exists());
        assert!(!output_dir.join("01-frame.png").exists());
        assert_eq!(fs::read(output_dir.join("note.txt"))?, b"data");
        assert_eq!(fs::read(output_dir.join("00-keep.png.tmp"))?, b"data");
        Ok(())
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn clear_previous_artifact_files_ignores_non_utf8_names()
    -> Result<(), CommandChromeArtifactError> {
        let directory = tempfile::tempdir()?;
        let output_dir = directory.path();
        let path = output_dir.join(OsString::from_vec(vec![0xff]));
        fs::write(&path, b"data")?;
        clear_previous_artifact_files(output_dir)?;
        assert_eq!(fs::read(path)?, b"data");
        Ok(())
    }

    #[test]
    fn cleanup_propagates_io_failure_without_removing_directory()
    -> Result<(), CommandChromeArtifactError> {
        let directory = tempfile::tempdir()?;
        let blocked = directory.path().join(ARTIFACT_GIF_FILE);
        fs::create_dir(&blocked)?;
        let result = clear_previous_artifact_files(directory.path());
        assert!(matches!(result, Err(CommandChromeArtifactError::Io(_))));
        assert!(blocked.is_dir());
        Ok(())
    }

    #[test]
    fn write_png_fails_for_invalid_pixel_dimensions() -> Result<(), CommandChromeArtifactError> {
        let directory = tempfile::tempdir()?;
        let output_dir = directory.path();
        let path = output_dir.join("invalid.png");
        let pixels = CommandChromePlanPixels {
            width: 2,
            height: 2,
            rgba: vec![255, 255, 255, 255, 255],
            paint_plan_hash: "hash".to_string(),
            pixel_hash: "hash".to_string(),
        };
        let result = write_png(&pixels, &path);
        assert!(result.is_err());
        Ok(())
    }
}
