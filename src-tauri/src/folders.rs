//! Opening a known folder in the system file manager. The UI sends a folder kind, never a path.

use std::path::{Path, PathBuf};
use std::process::Command;

use crate::access::AppError;

/// Resolves a folder kind to a directory: `saves` is the parent of `save_file` (required),
/// `backups` is `backups`; anything else is refused.
///
/// # Errors
/// `not_allowed` for an unknown kind, a missing save file or a file without parent.
pub fn resolve_folder(
    kind: &str,
    save_file: Option<&Path>,
    backups: Option<&Path>,
) -> Result<PathBuf, AppError> {
    match kind {
        "saves" => save_file
            .and_then(Path::parent)
            .map(Path::to_path_buf)
            .ok_or_else(|| AppError::new("not_allowed", "no save file")),
        "backups" => backups
            .map(Path::to_path_buf)
            .ok_or_else(|| AppError::new("io", "no backup folder")),
        _ => Err(AppError::new("not_allowed", "unknown folder")),
    }
}

/// Opens `dir` in the system file manager without going through a shell.
///
/// # Errors
/// `open_failed` if the file manager cannot be started.
pub fn open_dir(dir: &Path) -> Result<(), AppError> {
    let program = if cfg!(windows) {
        "explorer.exe"
    } else if cfg!(target_os = "macos") {
        "open"
    } else {
        "xdg-open"
    };
    // Explorer exits with 1 even on success, so only a spawn failure is an error.
    Command::new(program)
        .arg(dir)
        .spawn()
        .map(drop)
        .map_err(|e| AppError::new("open_failed", e.kind().to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn saves_is_the_parent_of_the_file() {
        let f = Path::new("a").join("b").join("x.sav");
        let got = resolve_folder("saves", Some(&f), None).unwrap();
        assert_eq!(got, Path::new("a").join("b"));
    }

    #[test]
    fn saves_needs_a_file() {
        let e = resolve_folder("saves", None, None).unwrap_err();
        assert_eq!(e.code, "not_allowed");
    }

    #[test]
    fn backups_uses_the_backup_dir() {
        let b = Path::new("bk");
        assert_eq!(resolve_folder("backups", None, Some(b)).unwrap(), b);
        assert!(resolve_folder("backups", None, None).is_err());
    }

    #[test]
    fn unknown_kind_is_refused() {
        let e = resolve_folder("..", Some(Path::new("a/x.sav")), Some(Path::new("b"))).unwrap_err();
        assert_eq!(
            (e.code, e.detail.as_str()),
            ("not_allowed", "unknown folder")
        );
    }
}
