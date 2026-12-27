//! Temporary folders that remove themselves: when a test ends, whether it
//! passed or panicked, nothing of it stays under the system's temporary
//! directory.

use std::ops::Deref;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};

/// A folder under the system's temporary directory, removed with
/// everything in it when this value is dropped.
pub struct TempDir {
    path: PathBuf,
}

impl TempDir {
    /// A new folder named after `prefix`, the process and a counter, so
    /// tests running at once never share one.
    pub fn new(prefix: &str) -> TempDir {
        static NEXT: AtomicU32 = AtomicU32::new(0);
        TempDir::named(&format!(
            "{prefix}-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ))
    }

    /// The folder `name`, for a caller that already has a unique name.
    pub fn named(name: &str) -> TempDir {
        let path = std::env::temp_dir().join(name);
        std::fs::create_dir_all(&path).unwrap();
        TempDir { path }
    }
}

// Book ch. 15 (the `Deref` trait): a `&TempDir` can be used wherever a
// `&PathBuf` or a `&Path` is expected, and `join` works on it directly.
impl Deref for TempDir {
    type Target = PathBuf;

    fn deref(&self) -> &PathBuf {
        &self.path
    }
}

// Book ch. 15 (the `Drop` trait): Rust runs `drop` when the value goes out
// of scope, also while a panic unwinds the stack (ch. 9), so a failing
// test cleans up too.
impl Drop for TempDir {
    fn drop(&mut self) {
        // The error is ignored: a panic inside `drop` during another panic
        // would abort the whole test binary.
        let _ = std::fs::remove_dir_all(&self.path);
    }
}

/// One folder inside a [`TempDir`] that several values share: the whole
/// tree is removed when the last of them is dropped.
pub struct TempSubdir {
    path: PathBuf,
    // Never read: it is held only so that the root outlives this value.
    _root: Arc<TempDir>,
}

impl TempSubdir {
    /// `name` inside `root`. The folder itself is not created.
    pub fn new(root: &Arc<TempDir>, name: &str) -> TempSubdir {
        TempSubdir {
            path: root.join(name),
            // Book ch. 15 (`Rc<T>`) and ch. 16 (`Arc<T>`): cloning adds an
            // owner; the value is dropped with the last one.
            _root: Arc::clone(root),
        }
    }
}

impl Deref for TempSubdir {
    type Target = PathBuf;

    fn deref(&self) -> &PathBuf {
        &self.path
    }
}

// These tests log nothing, so they are also safe in the `logs` binary.
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_folder_goes_with_its_guard() {
        let dir = TempDir::new("lambdaria-temp-guard");
        let path = dir.to_path_buf();
        std::fs::create_dir(dir.join("inner")).unwrap();
        std::fs::write(dir.join("inner/file"), "x").unwrap();
        drop(dir);
        assert!(!path.exists());
    }

    #[test]
    fn the_folder_goes_on_panic() {
        let dir = TempDir::new("lambdaria-temp-guard");
        let path = dir.to_path_buf();
        // Book ch. 9 (unwinding): `catch_unwind` stops the panic here, after
        // the closure's values were dropped. `move` gives it the guard.
        let result = std::panic::catch_unwind(move || {
            std::fs::write(dir.join("file"), "x").unwrap();
            panic!("a test that fails");
        });
        assert!(result.is_err());
        assert!(!path.exists());
    }

    #[test]
    fn a_shared_root_stays_until_the_last_subfolder_is_dropped() {
        let root = Arc::new(TempDir::new("lambdaria-temp-guard"));
        let path = root.to_path_buf();
        let one = TempSubdir::new(&root, "one");
        let two = TempSubdir::new(&root, "two");
        drop(root);
        drop(one);
        assert!(path.exists());
        drop(two);
        assert!(!path.exists());
    }
}
