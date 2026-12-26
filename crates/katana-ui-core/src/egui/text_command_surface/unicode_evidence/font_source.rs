use crate::text_raster::PlatformFontSha256;
use std::{io, path::PathBuf};

pub(in crate::egui::text_command_surface) struct FontSource;

impl FontSource {
    /* WHY: OS ごとに候補の有無は異なる。未設置だけを飛ばし、読み出しの失敗は発行元へ返す。
    宣言済みの照合値に一致する場合は候補の順序と設定をそのまま使う。 */
    pub(in crate::egui::text_command_surface) fn replacement(
        paths: &[PathBuf],
        declared: &[PlatformFontSha256],
    ) -> io::Result<Option<(PathBuf, PlatformFontSha256)>> {
        let mut first = None;
        for (index, path) in paths.iter().enumerate() {
            let bytes = match std::fs::read(path) {
                Ok(bytes) => bytes,
                Err(error) if error.kind() == io::ErrorKind::NotFound => continue,
                Err(error) => return Err(error),
            };
            let digest = PlatformFontSha256::digest(&bytes);
            if declared.get(index) == Some(&digest) {
                return Ok(None);
            }
            if first.is_none() {
                first = Some((path.clone(), digest));
            }
            if index + 1 >= declared.len() {
                break;
            }
        }
        Ok(first)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn declared_digest_takes_priority_without_reading_unneeded_files() -> io::Result<()> {
        let dir = tempfile::tempdir()?;
        let paths = [
            dir.path().join("first"),
            dir.path().join("second"),
            dir.path().to_owned(),
        ];
        std::fs::write(&paths[0], b"first")?;
        std::fs::write(&paths[1], b"second")?;
        let declared = [
            PlatformFontSha256::digest(b"stale"),
            PlatformFontSha256::digest(b"second"),
        ];
        assert_eq!(FontSource::replacement(&paths, &declared)?, None);
        let unpinned = FontSource::replacement(&paths, &[])?;
        assert_eq!(
            unpinned,
            Some((paths[0].clone(), PlatformFontSha256::digest(b"first")))
        );
        assert!(FontSource::replacement(&paths[2..], &[]).is_err());
        Ok(())
    }
}
