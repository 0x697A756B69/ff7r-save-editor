//! Edit commands. Every write goes through the library's safe path: the game must be closed,
//! the previous file is copied to the backups folder, the new bytes are written to a temporary
//! file, read back and validated, then renamed over the target.

use std::path::Path;

use ff7r_save::{EditError, ProcessProbe, SaveFile, WriteError, write_with_probe};
use serde::Serialize;

use crate::access::AppError;
use crate::dto::SaveDto;

/// Result of a successful edit: the save as re-read from disk and the backup it made.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EditOutcome {
    /// The edited file, read back from disk.
    pub save: SaveDto,
    /// File name (never a path) of the backup of the previous version.
    pub backup: Option<String>,
}

fn edit_error(e: &EditError) -> AppError {
    match e {
        EditError::OutOfRange { min, max, .. } => {
            AppError::new("out_of_range", format!("{min}..={max}"))
        }
        EditError::NotEditable => AppError::new("not_editable", e.to_string()),
        _ => AppError::new("edit_failed", e.to_string()),
    }
}

fn write_error(e: &WriteError) -> AppError {
    match e {
        WriteError::GameRunning(_) => AppError::new("game_running", e.to_string()),
        WriteError::Locked => AppError::new("locked", e.to_string()),
        WriteError::ProcessCheck(_) => AppError::new("process_check", e.to_string()),
        WriteError::NotWritable => AppError::new("not_writable", e.to_string()),
        WriteError::Inconsistent(_) => AppError::new("inconsistent", e.to_string()),
        WriteError::VerifyFailed => AppError::new("verify_failed", e.to_string()),
        WriteError::Io(io) => AppError::new("write_failed", io.kind().to_string()),
        _ => AppError::new("write_failed", "write failed"),
    }
}

/// Sets the gil of the save at `path` and writes it back safely.
///
/// # Errors
/// An [`AppError`] with a stable code (`out_of_range`, `game_running`, `not_writable`, ...);
/// the file is unchanged on error.
pub fn edit_gil(
    path: &Path,
    value: i32,
    backups: &Path,
    probe: &dyn ProcessProbe,
) -> Result<EditOutcome, AppError> {
    let mut save =
        SaveFile::read(path).map_err(|e| AppError::new("invalid_save", e.to_string()))?;
    save.set_gil(value).map_err(|e| edit_error(&e))?;
    let report = write_with_probe(&save, path, backups, probe).map_err(|e| write_error(&e))?;
    let reread = SaveFile::read(path).map_err(|e| AppError::new("invalid_save", e.to_string()))?;
    let name = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("save.sav")
        .to_owned();
    let dto = SaveDto::from_save(name, &reread).map_err(|e| AppError::new("invalid_save", e))?;
    let backup = report
        .backup
        .and_then(|p| p.file_name().and_then(|n| n.to_str()).map(str::to_owned));
    Ok(EditOutcome { save: dto, backup })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    struct Probe(Option<&'static str>);
    impl ProcessProbe for Probe {
        fn running_game(&self) -> Result<Option<String>, String> {
            Ok(self.0.map(str::to_owned))
        }
    }

    fn scratch(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("ff7r-edit-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    fn fixture(dir: &Path) -> PathBuf {
        let p = dir.join("ff7remake000.sav");
        std::fs::write(&p, ff7r_save::fixtures::consistent_slot()).unwrap();
        p
    }

    #[test]
    fn edits_gil_backs_up_and_reads_back() {
        let d = scratch("ok");
        let p = fixture(&d);
        let before = std::fs::read(&p).unwrap();
        let out = edit_gil(&p, 9_999_999, &d.join("backups"), &Probe(None)).unwrap();
        assert_eq!(out.save.slot.as_ref().unwrap().gil, Some(9_999_999));
        let name = out.backup.unwrap();
        assert!(name.ends_with(".bak"), "{name}");
        assert!(!name.contains('\\') && !name.contains('/'));
        assert_eq!(std::fs::read(d.join("backups").join(name)).unwrap(), before);
        assert_ne!(std::fs::read(&p).unwrap(), before);
    }

    #[test]
    fn refuses_while_the_game_runs_and_leaves_the_file() {
        let d = scratch("running");
        let p = fixture(&d);
        let before = std::fs::read(&p).unwrap();
        let e = edit_gil(&p, 1000, &d.join("backups"), &Probe(Some("ff7remake_.exe"))).unwrap_err();
        assert_eq!(e.code, "game_running");
        assert_eq!(std::fs::read(&p).unwrap(), before);
        assert!(!d.join("backups").exists());
    }

    #[test]
    fn refuses_out_of_range_values() {
        let d = scratch("range");
        let p = fixture(&d);
        let before = std::fs::read(&p).unwrap();
        for v in [-1, 10_000_000] {
            let e = edit_gil(&p, v, &d.join("backups"), &Probe(None)).unwrap_err();
            assert_eq!(e.code, "out_of_range");
        }
        assert_eq!(std::fs::read(&p).unwrap(), before);
    }

    #[test]
    fn error_details_hold_no_path() {
        let d = scratch("nopath");
        let e = edit_gil(&d.join("missing.sav"), 5, &d.join("b"), &Probe(None)).unwrap_err();
        assert!(!e.detail.contains(&*d.to_string_lossy()), "{}", e.detail);
    }
}
