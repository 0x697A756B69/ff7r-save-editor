//! Safe, atomic writing of a save file.
//!
//! Mandatory path of [`write_safely`]:
//! 1. refuse if the game seems to be running or holds the file open;
//! 2. refuse if the save is not writable or its data is inconsistent;
//! 3. copy the existing target to `backup_dir` as `<file>.<YYYYMMDD-HHMMSS>.bak`;
//! 4. write the bytes to a temporary file in the target directory;
//! 5. read the temporary file back and validate it;
//! 6. rename it over the target.
//!
//! If a step fails the target is left untouched and the temporary file is removed.

use std::fs::{File, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};

use crate::blocks::FileKind;
use crate::date::DateTimeUtc;
use crate::error::SaveError;
use crate::save::SaveFile;

/// Process names of the game, as confirmed on a machine running it.
pub const GAME_PROCESS_NAMES: [&str; 2] = ["ff7remake.exe", "ff7remake_.exe"];

/// Why a write was refused or failed.
#[derive(Debug, thiserror::Error)]
pub enum WriteError {
    /// The game process is running.
    #[error("the game appears to be running ({0}); close it first")]
    GameRunning(String),
    /// The target file is held open by another process.
    #[error("the target file is locked by another process")]
    Locked,
    /// The running processes could not be listed, so the check is inconclusive.
    #[error("cannot check running processes: {0}")]
    ProcessCheck(String),
    /// The save has warnings (unknown layout or versions): read-only.
    #[error("the save is not writable (unknown version or layout)")]
    NotWritable,
    /// The data failed the consistency checks.
    #[error("the save data is inconsistent: {0}")]
    Inconsistent(String),
    /// The file written to disk differs from the expected bytes or does not parse.
    #[error("verification of the temporary file failed")]
    VerifyFailed,
    /// A step failed on purpose (tests only).
    #[error("injected failure at {0:?}")]
    Injected(Step),
    /// Underlying save error.
    #[error(transparent)]
    Save(#[from] SaveError),
    /// I/O error.
    #[error("i/o error: {0}")]
    Io(#[from] std::io::Error),
}

/// A step of the write path (used to inject failures in tests).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    /// Backup of the original.
    Backup,
    /// Writing the temporary file.
    TempWrite,
    /// Read-back verification.
    Verify,
    /// Final rename.
    Rename,
}

/// Tells whether the game process is running.
pub trait ProcessProbe {
    /// Name of a running game process, if any.
    ///
    /// # Errors
    /// A message if the process list is unavailable (the write is then refused).
    fn running_game(&self) -> Result<Option<String>, String>;
}

/// Probe using the operating system (`tasklist` on Windows; no check elsewhere).
#[derive(Debug, Clone, Copy, Default)]
pub struct SystemProbe;

/// Finds one of [`GAME_PROCESS_NAMES`] in `tasklist /FO CSV /NH` output.
fn find_game_in_tasklist(csv: &str) -> Option<String> {
    csv.lines()
        .filter_map(|l| l.strip_prefix('"')?.split('"').next())
        .find(|name| {
            GAME_PROCESS_NAMES
                .iter()
                .any(|g| name.eq_ignore_ascii_case(g))
        })
        .map(str::to_owned)
}

impl ProcessProbe for SystemProbe {
    fn running_game(&self) -> Result<Option<String>, String> {
        if !cfg!(windows) {
            return Ok(None);
        }
        // Absolute path: a `tasklist` planted next to the app or on the PATH is not run.
        let root = std::env::var_os("SystemRoot").ok_or("SystemRoot is not set")?;
        let mut cmd = std::process::Command::new(Path::new(&root).join("System32\\tasklist.exe"));
        cmd.args(["/FO", "CSV", "/NH"]);
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            // CREATE_NO_WINDOW: no console flash from the GUI app.
            cmd.creation_flags(0x0800_0000);
        }
        let out = cmd.output().map_err(|e| e.to_string())?;
        if !out.status.success() {
            return Err(format!("tasklist exited with {}", out.status));
        }
        Ok(find_game_in_tasklist(&String::from_utf8_lossy(&out.stdout)))
    }
}

/// What a successful write did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WriteReport {
    /// Backup of the previous target, if there was one.
    pub backup: Option<PathBuf>,
}

/// Fails if another process holds `path` open (exclusive open; Windows only).
fn ensure_not_locked(path: &Path) -> Result<(), WriteError> {
    if !path.exists() {
        return Ok(());
    }
    let mut o = OpenOptions::new();
    o.read(true).write(true);
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        o.share_mode(0);
    }
    match o.open(path) {
        Ok(_) => Ok(()),
        Err(e) if cfg!(windows) && matches!(e.raw_os_error(), Some(32 | 33 | 5)) => {
            Err(WriteError::Locked)
        }
        Err(e) => Err(e.into()),
    }
}

fn check_writable(save: &SaveFile) -> Result<(), WriteError> {
    if !save.is_writable() {
        return Err(WriteError::NotWritable);
    }
    if save.kind() == FileKind::Slot {
        let issues = save.slot()?.check();
        if let Some(first) = issues.first() {
            return Err(WriteError::Inconsistent(format!(
                "{first} ({} finding(s))",
                issues.len()
            )));
        }
    }
    Ok(())
}

fn timestamp(now_unix: u32) -> String {
    let d = DateTimeUtc::from_unix_seconds(now_unix);
    format!(
        "{:04}{:02}{:02}-{:02}{:02}{:02}",
        d.year, d.month, d.day, d.hour, d.minute, d.second
    )
}

/// Copies `target` into `backup_dir` without overwriting an existing backup.
fn backup(target: &Path, backup_dir: &Path, now_unix: u32) -> Result<PathBuf, WriteError> {
    std::fs::create_dir_all(backup_dir)?;
    let name = target
        .file_name()
        .map_or_else(|| "save".to_owned(), |n| n.to_string_lossy().into_owned());
    let stamp = timestamp(now_unix);
    for n in 0u32..1000 {
        let file = if n == 0 {
            format!("{name}.{stamp}.bak")
        } else {
            format!("{name}.{stamp}-{n}.bak")
        };
        let dest = backup_dir.join(file);
        let mut out = match OpenOptions::new().write(true).create_new(true).open(&dest) {
            Ok(f) => f,
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(e.into()),
        };
        let copy = (|| -> std::io::Result<()> {
            let mut src = File::open(target)?;
            let expected = src.metadata()?.len();
            let copied = std::io::copy(&mut src, &mut out)?;
            if copied != expected {
                return Err(std::io::Error::new(
                    std::io::ErrorKind::UnexpectedEof,
                    "backup size differs from the source",
                ));
            }
            out.sync_all()
        })();
        if let Err(e) = copy {
            drop(out);
            let _ = std::fs::remove_file(&dest);
            return Err(e.into());
        }
        return Ok(dest);
    }
    Err(std::io::Error::new(
        std::io::ErrorKind::AlreadyExists,
        "too many backups with the same timestamp",
    )
    .into())
}

fn inject(at: Option<Step>, step: Step) -> Result<(), WriteError> {
    if at == Some(step) {
        Err(WriteError::Injected(step))
    } else {
        Ok(())
    }
}

/// Writes the temporary file, verifies it and renames it over `target`.
fn replace(
    save: &SaveFile,
    target: &Path,
    tmp: &Path,
    fail_at: Option<Step>,
) -> Result<(), WriteError> {
    inject(fail_at, Step::TempWrite)?;
    let mut f = OpenOptions::new().write(true).create_new(true).open(tmp)?;
    f.write_all(save.to_bytes())?;
    f.sync_all()?;
    drop(f);
    inject(fail_at, Step::Verify)?;
    let back = std::fs::read(tmp)?;
    if back != save.to_bytes() || SaveFile::from_bytes(back).is_err() {
        return Err(WriteError::VerifyFailed);
    }
    inject(fail_at, Step::Rename)?;
    std::fs::rename(tmp, target)?;
    Ok(())
}

/// Full implementation with an injectable probe, clock and failure point.
pub(crate) fn write_impl(
    save: &SaveFile,
    target: &Path,
    backup_dir: &Path,
    probe: &dyn ProcessProbe,
    now_unix: u32,
    fail_at: Option<Step>,
) -> Result<WriteReport, WriteError> {
    match probe.running_game() {
        Ok(Some(name)) => return Err(WriteError::GameRunning(name)),
        Ok(None) => {}
        Err(e) => return Err(WriteError::ProcessCheck(e)),
    }
    ensure_not_locked(target)?;
    check_writable(save)?;
    let backup_path = if target.exists() {
        inject(fail_at, Step::Backup)?;
        Some(backup(target, backup_dir, now_unix)?)
    } else {
        None
    };
    sweep_stale_temps(target);
    let tmp = tmp_path(target);
    let result = replace(save, target, &tmp, fail_at);
    if result.is_err() {
        let _ = std::fs::remove_file(&tmp);
        // The target was not replaced: the fresh backup is redundant with the current file.
        if let Some(b) = &backup_path {
            let _ = std::fs::remove_file(b);
        }
    }
    result?;
    Ok(WriteReport {
        backup: backup_path,
    })
}

/// Removes obsolete temporary files `.<name>.<pid>.tmp` left by a crashed earlier write, once they
/// are at least ten minutes old (a concurrent writer's temporary file is not touched).
fn sweep_stale_temps(target: &Path) {
    let Some(dir) = target.parent() else {
        return;
    };
    let name = target
        .file_name()
        .map_or_else(|| "save".to_owned(), |n| n.to_string_lossy().into_owned());
    let prefix = format!(".{name}.");
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    let now = std::time::SystemTime::now();
    for entry in entries.flatten() {
        let file_name = entry.file_name();
        let Some(name) = file_name.to_str() else {
            continue;
        };
        let Some(rest) = name.strip_prefix(&prefix) else {
            continue;
        };
        let Some(pid) = rest.strip_suffix(".tmp") else {
            continue;
        };
        if pid.is_empty() || !pid.bytes().all(|b| b.is_ascii_digit()) {
            continue;
        }
        if pid.parse::<u32>().ok() == Some(std::process::id()) {
            continue;
        }
        let old = entry
            .metadata()
            .and_then(|m| m.modified())
            .ok()
            .and_then(|t| now.duration_since(t).ok())
            .is_some_and(|d| d.as_secs() > 600);
        if old {
            let _ = std::fs::remove_file(entry.path());
        }
    }
}

fn tmp_path(target: &Path) -> PathBuf {
    let name = target
        .file_name()
        .map_or_else(|| "save".to_owned(), |n| n.to_string_lossy().into_owned());
    target.with_file_name(format!(".{name}.{}.tmp", std::process::id()))
}

/// Writes `save` to `target` through the safe path described in the module docs.
///
/// If `target` exists it is first copied to `backup_dir` (created if needed).
///
/// # Errors
/// A [`WriteError`]; the target is unchanged when an error is returned.
pub fn write_safely(
    save: &SaveFile,
    target: &Path,
    backup_dir: &Path,
) -> Result<WriteReport, WriteError> {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| u32::try_from(d.as_secs()).unwrap_or(u32::MAX));
    write_impl(save, target, backup_dir, &SystemProbe, now, None)
}

/// Same as [`write_safely`] with a caller-supplied process probe (for tests of callers).
///
/// # Errors
/// A [`WriteError`]; the target is unchanged when an error is returned.
pub fn write_with_probe(
    save: &SaveFile,
    target: &Path,
    backup_dir: &Path,
    probe: &dyn ProcessProbe,
) -> Result<WriteReport, WriteError> {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| u32::try_from(d.as_secs()).unwrap_or(u32::MAX));
    write_impl(save, target, backup_dir, probe, now, None)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutil as t;

    struct Probe(Result<Option<String>, String>);
    impl ProcessProbe for Probe {
        fn running_game(&self) -> Result<Option<String>, String> {
            self.0.clone()
        }
    }
    const IDLE: Probe = Probe(Ok(None));

    fn dir(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("ff7r_write_{name}_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    fn files_in(d: &Path) -> Vec<String> {
        let mut v: Vec<String> = std::fs::read_dir(d)
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        v.sort();
        v
    }

    fn new_save() -> SaveFile {
        SaveFile::from_bytes(t::consistent_slot()).unwrap()
    }

    #[test]
    fn tasklist_parsing() {
        let csv = "\"System\",\"4\",\"Services\",\"0\",\"1 K\"\r\n\"ff7remake_.exe\",\"123\",\"Console\",\"1\",\"9 K\"\r\n";
        assert_eq!(
            find_game_in_tasklist(csv).as_deref(),
            Some("ff7remake_.exe")
        );
        assert_eq!(find_game_in_tasklist("\"notepad.exe\",\"1\"\r\n"), None);
        assert_eq!(find_game_in_tasklist(""), None);
        assert_eq!(
            find_game_in_tasklist("\"FF7Remake.exe\",\"1\"\r\n").as_deref(),
            Some("FF7Remake.exe")
        );
    }

    #[test]
    fn timestamp_format() {
        assert_eq!(timestamp(0), "19700101-000000");
        assert_eq!(timestamp(1_797_637_169), "20261218-233929");
    }

    #[test]
    fn writes_new_file_without_backup() {
        let d = dir("new");
        let target = d.join("out.sav");
        let save = new_save();
        let r = write_impl(&save, &target, &d.join("backups"), &IDLE, 0, None).unwrap();
        assert_eq!(r.backup, None);
        assert_eq!(std::fs::read(&target).unwrap(), save.to_bytes());
        assert_eq!(files_in(&d), ["out.sav"]);
    }

    #[test]
    fn overwrite_makes_backup_and_leaves_no_temp() {
        let d = dir("overwrite");
        let target = d.join("slot.sav");
        let old = new_save();
        std::fs::write(&target, old.to_bytes()).unwrap();
        let mut img = old.to_bytes().to_vec();
        img[0x28 + 0x288] = 7;
        let newer = SaveFile::from_bytes(img).unwrap();
        let bdir = d.join("backups");
        let r = write_impl(&newer, &target, &bdir, &IDLE, 1_797_637_169, None).unwrap();
        assert_eq!(std::fs::read(&target).unwrap(), newer.to_bytes());
        let b = r.backup.unwrap();
        assert_eq!(b, bdir.join("slot.sav.20261218-233929.bak"));
        assert_eq!(std::fs::read(&b).unwrap(), old.to_bytes());
        assert_eq!(files_in(&d), ["backups", "slot.sav"]);
    }

    #[test]
    fn backup_never_overwrites_existing_backup() {
        let d = dir("nooverwrite");
        let target = d.join("slot.sav");
        let save = new_save();
        std::fs::write(&target, save.to_bytes()).unwrap();
        let bdir = d.join("backups");
        let a = write_impl(&save, &target, &bdir, &IDLE, 5, None).unwrap();
        let b = write_impl(&save, &target, &bdir, &IDLE, 5, None).unwrap();
        assert_ne!(a.backup, b.backup);
        assert_eq!(files_in(&bdir).len(), 2);
    }

    #[test]
    fn refuses_when_game_runs_or_probe_fails() {
        let d = dir("game");
        let target = d.join("slot.sav");
        let save = new_save();
        std::fs::write(&target, b"original").unwrap();
        let running = Probe(Ok(Some("ff7remake_.exe".to_owned())));
        let e = write_impl(&save, &target, &d.join("b"), &running, 0, None).unwrap_err();
        assert!(matches!(e, WriteError::GameRunning(_)));
        let broken = Probe(Err("boom".to_owned()));
        let e = write_impl(&save, &target, &d.join("b"), &broken, 0, None).unwrap_err();
        assert!(matches!(e, WriteError::ProcessCheck(_)));
        assert_eq!(std::fs::read(&target).unwrap(), b"original");
        assert_eq!(files_in(&d), ["slot.sav"]);
    }

    #[cfg(windows)]
    #[test]
    fn refuses_locked_target() {
        use std::os::windows::fs::OpenOptionsExt;
        let d = dir("locked");
        let target = d.join("slot.sav");
        std::fs::write(&target, b"original").unwrap();
        let _held = OpenOptions::new()
            .read(true)
            .share_mode(1)
            .open(&target)
            .unwrap();
        let e = write_impl(&new_save(), &target, &d.join("b"), &IDLE, 0, None).unwrap_err();
        assert!(matches!(e, WriteError::Locked), "{e:?}");
        assert_eq!(files_in(&d), ["slot.sav"]);
    }

    #[test]
    fn refuses_read_only_save() {
        let d = dir("ro");
        let mut img = t::slot(1);
        t::put_i32(&mut img, 0x20, 99);
        let save = SaveFile::from_bytes(img).unwrap();
        let target = d.join("o.sav");
        let e = write_impl(&save, &target, &d.join("b"), &IDLE, 0, None).unwrap_err();
        assert!(matches!(e, WriteError::NotWritable));
        assert!(files_in(&d).is_empty());
    }

    #[test]
    fn refuses_inconsistent_data() {
        let d = dir("bad");
        // Default synthetic slot: chapter number 0 is outside 1..=18.
        let save = SaveFile::from_bytes(t::slot(2)).unwrap();
        let e = write_impl(&save, &d.join("o.sav"), &d.join("b"), &IDLE, 0, None).unwrap_err();
        assert!(matches!(e, WriteError::Inconsistent(_)), "{e:?}");
        assert!(files_in(&d).is_empty());
    }

    #[test]
    fn every_failing_step_leaves_original_intact_and_no_temp() {
        for step in [Step::Backup, Step::TempWrite, Step::Verify, Step::Rename] {
            let d = dir(&format!("fail_{step:?}"));
            let target = d.join("slot.sav");
            std::fs::write(&target, b"original").unwrap();
            let e =
                write_impl(&new_save(), &target, &d.join("b"), &IDLE, 0, Some(step)).unwrap_err();
            assert!(matches!(e, WriteError::Injected(s) if s == step), "{e:?}");
            assert_eq!(std::fs::read(&target).unwrap(), b"original", "{step:?}");
            assert!(
                !files_in(&d).iter().any(|f| f.ends_with(".tmp")),
                "{step:?}: {:?}",
                files_in(&d)
            );
        }
    }

    #[test]
    fn sweep_removes_only_old_foreign_temps() {
        let d = dir("sweep");
        let target = d.join("slot.sav");
        let old = d.join(".slot.sav.12345.tmp");
        let fresh = d.join(".slot.sav.12346.tmp");
        let other = d.join(".other.sav.12347.tmp");
        for f in [&old, &other] {
            let fh = File::create(f).unwrap();
            fh.set_modified(std::time::UNIX_EPOCH).unwrap();
        }
        File::create(&fresh).unwrap();
        sweep_stale_temps(&target);
        assert!(!old.exists());
        assert!(other.exists());
        // A temp touched now is kept.
        assert!(fresh.exists());
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn public_entry_point_writes_when_game_is_not_running() {
        let d = dir("public");
        let target = d.join("o.sav");
        let save = new_save();
        // On a machine where the game runs this is correctly refused.
        match write_safely(&save, &target, &d.join("b")) {
            Ok(_) => assert_eq!(std::fs::read(&target).unwrap(), save.to_bytes()),
            Err(WriteError::GameRunning(_) | WriteError::ProcessCheck(_)) => {}
            Err(e) => panic!("{e:?}"),
        }
    }
}
