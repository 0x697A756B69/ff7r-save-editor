//! Opening a known folder in the system file manager. The UI sends a folder kind, never a path.

use std::path::{Path, PathBuf};
use std::process::Command;

use crate::access::AppError;

/// Resolves a folder kind to a directory: `saves` is `saves` (the folder of the open file, or
/// the detected game folder), `backups` is `backups`; anything else is refused.
///
/// # Errors
/// `not_allowed` for an unknown kind, `io` when the folder is unknown.
pub fn resolve_folder(
    kind: &str,
    saves: Option<&Path>,
    backups: Option<&Path>,
) -> Result<PathBuf, AppError> {
    match kind {
        "saves" => saves
            .map(Path::to_path_buf)
            .ok_or_else(|| AppError::new("io", "no save folder")),
        "backups" => backups
            .map(Path::to_path_buf)
            .ok_or_else(|| AppError::new("io", "no backup folder")),
        _ => Err(AppError::new("not_allowed", "unknown folder")),
    }
}

/// The game's save folder under `documents`: the first account folder holding a `.sav`,
/// else the first account folder, else the game folder itself, if any exists.
pub fn game_save_dir(documents: &Path) -> Option<PathBuf> {
    let root = documents.join("My Games").join("FINAL FANTASY VII REMAKE");
    let mut accounts = Vec::new();
    for store in sub_dirs(&root) {
        accounts.extend(sub_dirs(&store));
    }
    let has_save = |d: &PathBuf| {
        std::fs::read_dir(d).is_ok_and(|r| {
            r.flatten().any(|e| {
                e.path()
                    .extension()
                    .is_some_and(|x| x.eq_ignore_ascii_case("sav"))
            })
        })
    };
    accounts
        .iter()
        .find(|d| has_save(d))
        .or_else(|| accounts.first())
        .cloned()
        .or_else(|| root.is_dir().then_some(root))
}

fn sub_dirs(dir: &Path) -> Vec<PathBuf> {
    let mut v: Vec<PathBuf> = std::fs::read_dir(dir)
        .map(|r| {
            r.flatten()
                .map(|e| e.path())
                .filter(|p| p.is_dir())
                .collect()
        })
        .unwrap_or_default();
    v.sort();
    v
}

/// Opens `dir` in the system file manager without going through a shell.
///
/// # Errors
/// `open_failed` if the file manager cannot be started.
pub fn open_dir(dir: &Path) -> Result<(), AppError> {
    let mut cmd;
    if cfg!(windows) {
        // Absolute path: an `explorer.exe` planted next to the app or on the PATH is not run.
        let root = std::env::var_os("SystemRoot")
            .ok_or_else(|| AppError::new("open_failed", "SystemRoot is not set"))?;
        cmd = Command::new(Path::new(&root).join("System32\\explorer.exe"));
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            // CREATE_NO_WINDOW: no console flash from the GUI app.
            cmd.creation_flags(0x0800_0000);
        }
    } else if cfg!(target_os = "macos") {
        cmd = Command::new("open");
    } else {
        cmd = Command::new("xdg-open");
    }
    // Explorer exits with 1 even on success, so only a spawn failure is an error.
    cmd.arg(dir)
        .spawn()
        .map(drop)
        .map_err(|e| AppError::new("open_failed", e.kind().to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn saves_uses_the_given_dir() {
        let d = Path::new("a").join("b");
        assert_eq!(resolve_folder("saves", Some(&d), None).unwrap(), d);
    }

    #[test]
    fn saves_needs_a_dir() {
        let e = resolve_folder("saves", None, None).unwrap_err();
        assert_eq!(e.code, "io");
    }

    #[test]
    fn game_dir_prefers_the_account_with_saves() {
        let tmp = std::env::temp_dir().join(format!("ff7r-gsd-{}", std::process::id()));
        let root = tmp
            .join("My Games")
            .join("FINAL FANTASY VII REMAKE")
            .join("Steam");
        std::fs::create_dir_all(root.join("1empty")).unwrap();
        std::fs::create_dir_all(root.join("2full")).unwrap();
        std::fs::write(root.join("2full").join("x.sav"), b"x").unwrap();
        assert_eq!(game_save_dir(&tmp).unwrap(), root.join("2full"));
        assert!(game_save_dir(&tmp.join("none")).is_none());
        std::fs::remove_dir_all(&tmp).unwrap();
    }

    #[test]
    fn backups_uses_the_backup_dir() {
        let b = Path::new("bk");
        assert_eq!(resolve_folder("backups", None, Some(b)).unwrap(), b);
        assert!(resolve_folder("backups", None, None).is_err());
    }

    #[test]
    fn unknown_kind_is_refused() {
        let e = resolve_folder("..", Some(Path::new("a")), Some(Path::new("b"))).unwrap_err();
        assert_eq!(
            (e.code, e.detail.as_str()),
            ("not_allowed", "unknown folder")
        );
    }
}
