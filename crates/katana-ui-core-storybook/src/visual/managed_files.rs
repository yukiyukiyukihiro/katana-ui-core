use std::fs;
use std::path::Path;

const FRAME_NAME_PREFIX_LENGTH: usize = 3;
const FRAME_TENS_INDEX: usize = 0;
const FRAME_ONES_INDEX: usize = 1;
const FRAME_SEPARATOR_INDEX: usize = 2;

pub(super) fn clear_previous_artifact_files(
    output_dir: &Path,
    gif_file: &str,
    manifest_file: &str,
) -> std::io::Result<()> {
    for entry in fs::read_dir(output_dir)? {
        let entry = entry?;
        let path = entry.path();
        let Some(name) = path.file_name().and_then(|value| value.to_str()) else {
            continue;
        };
        if is_managed_artifact_file(&path, name, gif_file, manifest_file) {
            fs::remove_file(path)?;
        }
    }
    Ok(())
}

pub(super) fn is_managed_artifact_file(
    path: &Path,
    name: &str,
    gif_file: &str,
    manifest_file: &str,
) -> bool {
    name == gif_file
        || name == manifest_file
        || (has_frame_prefix(name) && path.extension().is_some_and(|extension| extension == "png"))
}

pub(super) fn has_frame_prefix(name: &str) -> bool {
    if name.len() < FRAME_NAME_PREFIX_LENGTH {
        return false;
    }
    let prefix = &name.as_bytes()[..FRAME_NAME_PREFIX_LENGTH];
    prefix[FRAME_TENS_INDEX].is_ascii_digit()
        && prefix[FRAME_ONES_INDEX].is_ascii_digit()
        && prefix[FRAME_SEPARATOR_INDEX] == b'-'
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn managed_predicate_requires_two_digits_and_png_extension() {
        let path = Path::new("00-frame.png");
        assert!(is_managed_artifact_file(
            path,
            "00-frame.png",
            "motion.gif",
            "manifest.json"
        ));
        assert!(!is_managed_artifact_file(
            Path::new("00-frame.txt"),
            "00-frame.txt",
            "motion.gif",
            "manifest.json"
        ));
        assert!(!has_frame_prefix("0x-frame.png"));
    }

    #[test]
    fn cleanup_reports_directory_instead_of_removing_it() -> Result<(), std::io::Error> {
        let directory = tempfile::tempdir()?;
        fs::create_dir(directory.path().join("motion.gif"))?;
        assert!(
            clear_previous_artifact_files(directory.path(), "motion.gif", "manifest.json").is_err()
        );
        assert!(directory.path().join("motion.gif").is_dir());
        Ok(())
    }
}
