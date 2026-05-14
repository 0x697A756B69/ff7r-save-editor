//! Path authorization: the backend only opens files it obtained itself (native
//! dialog or detected save folder), referenced by opaque handles.

use std::collections::HashMap;
use std::fmt;
use std::path::{Component, Path, PathBuf};

use serde::Serialize;

/// Largest file the backend will open (16 MiB).
pub const MAX_SAVE_BYTES: u64 = 16 * 1024 * 1024;

/// Error sent to the UI: a stable `code` the UI translates, plus a technical `detail`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct AppError {
    /// Stable machine-readable code.
    pub code: &'static str,
    /// Technical detail (never contains the user's profile path).
    pub detail: String,
}

impl AppError {
    /// Builds an error.
    pub fn new(code: &'static str, detail: impl Into<String>) -> Self {
        Self {
            code,
            detail: detail.into(),
        }
    }
}

impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.code, self.detail)
    }
}

/// Validates a candidate file and returns its canonical path.
///
/// Rejects parent-directory components, non-files, non-`.sav` extensions and
/// files larger than [`MAX_SAVE_BYTES`].
///
/// # Errors
/// Returns an [`AppError`] describing the first rule violated.
pub fn check_file(path: &Path) -> Result<PathBuf, AppError> {
    if path.components().any(|c| matches!(c, Component::ParentDir)) {
        return Err(AppError::new(
            "path_traversal",
            "parent directory component",
        ));
    }
    let canonical = path
        .canonicalize()
        .map_err(|e| AppError::new("io", e.kind().to_string()))?;
    let is_sav = canonical
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("sav"));
    if !is_sav {
        return Err(AppError::new("not_a_save", "extension is not .sav"));
    }
    let meta =
        std::fs::metadata(&canonical).map_err(|e| AppError::new("io", e.kind().to_string()))?;
    if !meta.is_file() {
        return Err(AppError::new("not_a_save", "not a regular file"));
    }
    if meta.len() > MAX_SAVE_BYTES {
        return Err(AppError::new("too_large", format!("{} bytes", meta.len())));
    }
    Ok(canonical)
}

/// Paths the UI may ask to open, keyed by opaque handle.
#[derive(Debug, Default)]
pub struct AllowList {
    next: u32,
    paths: HashMap<u32, PathBuf>,
}

impl AllowList {
    /// Validates `path` and registers it. Returns the handle and canonical path.
    ///
    /// # Errors
    /// See [`check_file`].
    pub fn authorize(&mut self, path: &Path) -> Result<(u32, PathBuf), AppError> {
        let canonical = check_file(path)?;
        if let Some((handle, _)) = self.paths.iter().find(|(_, p)| **p == canonical) {
            return Ok((*handle, canonical));
        }
        self.next = self.next.saturating_add(1);
        let handle = self.next;
        self.paths.insert(handle, canonical.clone());
        Ok((handle, canonical))
    }

    /// Returns the path for a handle, re-validated at use time.
    ///
    /// # Errors
    /// `not_allowed` for an unknown handle, or any [`check_file`] error.
    pub fn resolve(&self, handle: u32) -> Result<PathBuf, AppError> {
        let stored = self
            .paths
            .get(&handle)
            .ok_or_else(|| AppError::new("not_allowed", "unknown handle"))?;
        let again = check_file(stored)?;
        if &again != stored {
            return Err(AppError::new("not_allowed", "path changed"));
        }
        Ok(again)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("ff7r-ui-test-{}-{name}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn accepts_small_sav_and_returns_stable_handle() {
        let dir = scratch("ok");
        let file = dir.join("a.sav");
        std::fs::write(&file, b"x").unwrap();
        let mut list = AllowList::default();
        let (h1, _) = list.authorize(&file).unwrap();
        let (h2, _) = list.authorize(&file).unwrap();
        assert_eq!(h1, h2);
        assert!(list.resolve(h1).is_ok());
    }

    #[test]
    fn rejects_unknown_handle() {
        let list = AllowList::default();
        assert_eq!(list.resolve(7).unwrap_err().code, "not_allowed");
    }

    #[test]
    fn rejects_traversal() {
        let dir = scratch("trav");
        std::fs::write(dir.join("a.sav"), b"x").unwrap();
        let sneaky = dir.join("sub").join("..").join("a.sav");
        assert_eq!(check_file(&sneaky).unwrap_err().code, "path_traversal");
    }

    #[test]
    fn rejects_wrong_extension_and_directories() {
        let dir = scratch("ext");
        let txt = dir.join("a.txt");
        std::fs::write(&txt, b"x").unwrap();
        assert_eq!(check_file(&txt).unwrap_err().code, "not_a_save");
        let sub = dir.join("d.sav");
        std::fs::create_dir_all(&sub).unwrap();
        assert_eq!(check_file(&sub).unwrap_err().code, "not_a_save");
    }

    #[test]
    fn rejects_files_over_16_mib() {
        let dir = scratch("big");
        let file = dir.join("big.sav");
        let f = std::fs::File::create(&file).unwrap();
        f.set_len(MAX_SAVE_BYTES + 1).unwrap();
        drop(f);
        assert_eq!(check_file(&file).unwrap_err().code, "too_large");
        let mut ok = std::fs::File::create(dir.join("ok.sav")).unwrap();
        ok.write_all(b"x").unwrap();
    }
}
