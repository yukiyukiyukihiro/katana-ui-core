use std::ops::Deref;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock, Weak};

struct Binary {
    _directory: tempfile::TempDir,
    path: PathBuf,
}

pub(super) struct Shared(Arc<OnceLock<Binary>>);

pub(in crate::egui::motion_artifact_writer) struct Compiled {
    path: PathBuf,
    _owner: Shared,
}

impl Deref for Compiled {
    type Target = Path;

    fn deref(&self) -> &Path {
        &self.path
    }
}

impl AsRef<Path> for Compiled {
    fn as_ref(&self) -> &Path {
        self
    }
}

impl Shared {
    pub(super) fn path(&self) -> &Path {
        &self
            .0
            .get_or_init(|| {
                let directory = tempfile::Builder::new()
                    .prefix("kuc-native-fake-ffmpeg-")
                    .tempdir()
                    .expect("native fixture directory");
                Binary {
                    path: super::compile_fixture(directory.path()),
                    _directory: directory,
                }
            })
            .path
    }

    pub(super) fn installed(self, path: PathBuf) -> Compiled {
        Compiled { path, _owner: self }
    }
}

pub(super) fn acquire() -> Shared {
    /* WHY: 静的変数には弱参照だけを置き、最後の利用者が共有元を回収する。 */
    static ACTIVE: Mutex<Weak<OnceLock<Binary>>> = Mutex::new(Weak::new());
    let mut active = ACTIVE.lock().expect("encoder lease");
    if let Some(binary) = active.upgrade() {
        return Shared(binary);
    }
    let binary = Arc::new(OnceLock::new());
    *active = Arc::downgrade(&binary);
    Shared(binary)
}

#[test]
fn shared_executable_outlives_one_of_two_simultaneous_users() {
    let first = acquire();
    let second = acquire();
    let path = first.path().to_path_buf();
    assert_eq!(path, second.path());
    drop(first);
    assert!(path.is_file());
}
