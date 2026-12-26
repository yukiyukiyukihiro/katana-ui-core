use crate::test_assert::KucTestExpect;
use std::ops::Deref;
use std::path::Path;

pub(crate) struct TestTempDir(tempfile::TempDir);

impl TestTempDir {
    pub(crate) fn new(prefix: &str) -> Self {
        Self(
            tempfile::Builder::new()
                .prefix(prefix)
                .tempdir()
                .kuc_expect("test temporary directory should create"),
        )
    }

    pub(crate) fn as_path(&self) -> &Path {
        self.0.path()
    }
}

impl Deref for TestTempDir {
    type Target = Path;

    fn deref(&self) -> &Self::Target {
        self.as_path()
    }
}
