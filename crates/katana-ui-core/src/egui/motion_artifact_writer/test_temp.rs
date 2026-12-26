use std::ops::Deref;
use std::path::Path;

pub(crate) struct TestTempDir(tempfile::TempDir);

impl TestTempDir {
    pub(crate) fn new(prefix: &str) -> Self {
        Self(
            tempfile::Builder::new()
                .prefix(prefix)
                .tempdir()
                .expect("test temporary directory should create"),
        )
    }

    pub(crate) fn as_path(&self) -> &Path {
        self.0.path()
    }

    pub(crate) fn close(self) -> std::io::Result<()> {
        self.0.close()
    }
}

impl Deref for TestTempDir {
    type Target = Path;

    fn deref(&self) -> &Self::Target {
        self.as_path()
    }
}

impl AsRef<Path> for TestTempDir {
    fn as_ref(&self) -> &Path {
        self.as_path()
    }
}

#[cfg(test)]
mod tests {
    use super::TestTempDir;
    use std::panic::{AssertUnwindSafe, catch_unwind};

    #[test]
    fn early_drop_removes_the_owned_directory() {
        let directory = TestTempDir::new("kuc-temp-lifetime-early-");
        let path = directory.as_path().to_owned();
        drop(directory);
        assert!(!path.exists());
    }

    #[test]
    fn panic_unwind_removes_the_owned_directory() {
        let mut path = None;
        let result = catch_unwind(AssertUnwindSafe(|| {
            let directory = TestTempDir::new("kuc-temp-lifetime-panic-");
            path = Some(directory.as_path().to_owned());
            panic!("intentional test panic");
        }));
        assert!(result.is_err());
        assert!(!path.expect("panic test should record path").exists());
    }

    #[test]
    fn explicit_close_reports_a_removal_failure() {
        let directory = TestTempDir::new("kuc-temp-lifetime-close-");
        let path = directory.as_path().to_owned();
        std::fs::remove_dir(&path).expect("empty test directory should remove");
        std::fs::write(&path, b"replacement").expect("replacement should create");
        assert!(directory.close().is_err());
        std::fs::remove_file(path).expect("replacement should clean up");
    }
}
