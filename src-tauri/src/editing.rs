//! Edit commands. Every write goes through the library's safe path: the game must be closed,
//! the previous file is copied to the backups folder, the new bytes are written to a temporary
//! file, read back and validated, then renamed over the target.

use std::path::Path;

use ff7r_save::{
    CharacterEdit, EditError, ItemId, ProcessProbe, SaveFile, WriteError, write_with_probe,
};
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
        EditError::UseSetGil => AppError::new("use_set_gil", e.to_string()),
        EditError::ItemNotFound { .. } => AppError::new("item_not_found", e.to_string()),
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
    apply(path, backups, probe, |s| {
        s.set_gil(value).map(drop).map_err(|e| edit_error(&e))
    })
}

/// Sets the quantity of a non-gil item of the save at `path` and writes it back safely.
///
/// # Errors
/// An [`AppError`] with a stable code (`out_of_range`, `item_not_found`, `use_set_gil`,
/// `game_running`, ...); the file is unchanged on error.
pub fn edit_item_quantity(
    path: &Path,
    item: i32,
    value: i32,
    backups: &Path,
    probe: &dyn ProcessProbe,
) -> Result<EditOutcome, AppError> {
    apply(path, backups, probe, |s| {
        s.set_item_quantity(ItemId(item), value)
            .map(drop)
            .map_err(|e| edit_error(&e))
    })
}

/// Adds an inventory entry (consumable, key item or music track) to the save at `path` and
/// writes it back safely. `acquired_at` is the Unix time recorded in the entry.
///
/// # Errors
/// An [`AppError`] with a stable code (`item_not_addable`, `item_exists`, `inventory_full`,
/// `out_of_range`, `use_set_gil`, `game_running`, ...); the file is unchanged on error.
pub fn add_item(
    path: &Path,
    item: i32,
    quantity: i32,
    acquired_at: u32,
    backups: &Path,
    probe: &dyn ProcessProbe,
) -> Result<EditOutcome, AppError> {
    apply(path, backups, probe, |s| {
        *s = ff7r_save::inventory_edit::add_item(s, item, quantity, acquired_at)?;
        Ok(())
    })
}

/// Removes the inventory entry at index `slot` (consumable, key item or music track) from the
/// save at `path` and writes it back safely.
///
/// # Errors
/// An [`AppError`] with a stable code (`item_not_found`, `not_removable`, `use_set_gil`,
/// `game_running`, ...); the file is unchanged on error.
pub fn remove_item(
    path: &Path,
    slot: usize,
    backups: &Path,
    probe: &dyn ProcessProbe,
) -> Result<EditOutcome, AppError> {
    apply(path, backups, probe, |s| {
        *s = ff7r_save::inventory_edit::remove_item(s, slot)?;
        Ok(())
    })
}

/// Sets the level and/or AP of the materia at table index `slot` of the save at `path` and
/// writes it back safely.
///
/// # Errors
/// An [`AppError`] with a stable code (`out_of_range`, `materia_not_found`, `game_running`,
/// ...); the file is unchanged on error.
pub fn edit_materia(
    path: &Path,
    slot: usize,
    level: Option<i32>,
    ap: Option<i32>,
    backups: &Path,
    probe: &dyn ProcessProbe,
) -> Result<EditOutcome, AppError> {
    apply(path, backups, probe, |s| {
        *s = ff7r_save::materia_edit::set_materia(s, slot, level, ap)?;
        Ok(())
    })
}

/// Adds a new materia `id` (level 1, 0 AP, owner 9) to the save at `path` and writes it back
/// safely. `acquired_at` is the Unix time recorded in the entry.
///
/// # Errors
/// An [`AppError`] with a stable code (`materia_not_addable`, `materia_exists`,
/// `materia_table_full`, `game_running`, ...); the file is unchanged on error.
pub fn add_materia(
    path: &Path,
    id: i32,
    acquired_at: u32,
    backups: &Path,
    probe: &dyn ProcessProbe,
) -> Result<EditOutcome, AppError> {
    apply(path, backups, probe, |s| {
        *s = ff7r_save::materia_edit::add_materia(s, id, acquired_at)?;
        Ok(())
    })
}

/// Removes the unused materia at table index `slot` from the save at `path` and writes it back
/// safely.
///
/// # Errors
/// An [`AppError`] with a stable code (`materia_not_found`, `materia_in_use`, `game_running`,
/// ...); the file is unchanged on error.
pub fn remove_materia(
    path: &Path,
    slot: usize,
    backups: &Path,
    probe: &dyn ProcessProbe,
) -> Result<EditOutcome, AppError> {
    apply(path, backups, probe, |s| {
        *s = ff7r_save::materia_edit::remove_materia(s, slot)?;
        Ok(())
    })
}

/// Sets level, HP, MP and/or experience of character `id` of the save at `path` and writes it
/// back safely.
///
/// # Errors
/// An [`AppError`] with a stable code (`out_of_range`, `character_unavailable`,
/// `character_not_found`, `game_running`, ...); the file is unchanged on error.
pub fn edit_character(
    path: &Path,
    id: usize,
    changes: CharacterEdit,
    backups: &Path,
    probe: &dyn ProcessProbe,
) -> Result<EditOutcome, AppError> {
    apply(path, backups, probe, |s| {
        *s = ff7r_save::character_edit::set_character(s, id, changes)?;
        Ok(())
    })
}

/// Places a materia in (or empties) socket `position` of the owned weapon at table index
/// `weapon` of the save at `path` and writes it back safely.
///
/// # Errors
/// An [`AppError`] with a stable code (`socket_out_of_range`, `materia_in_use`,
/// `materia_not_found`, `weapon_not_found`, `character_unavailable`, `game_running`, ...); the
/// file is unchanged on error.
pub fn edit_weapon_socket(
    path: &Path,
    weapon: usize,
    position: usize,
    materia: Option<usize>,
    backups: &Path,
    probe: &dyn ProcessProbe,
) -> Result<EditOutcome, AppError> {
    apply(path, backups, probe, |s| {
        *s = ff7r_save::socket_edit::set_weapon_socket(s, weapon, position, materia)?;
        Ok(())
    })
}

/// Adds weapon `id` (new, unupgraded, empty sockets) to the save at `path` and writes it back
/// safely.
///
/// # Errors
/// An [`AppError`] with a stable code (`weapon_not_addable`, `weapon_exists`,
/// `weapon_table_full`, `game_running`, ...); the file is unchanged on error.
pub fn add_weapon(
    path: &Path,
    id: i32,
    backups: &Path,
    probe: &dyn ProcessProbe,
) -> Result<EditOutcome, AppError> {
    apply(path, backups, probe, |s| {
        *s = ff7r_save::weapon_edit::add_weapon(s, id)?;
        Ok(())
    })
}

/// Removes the last owned weapon (table index `index`) from the save at `path` and writes it back
/// safely.
///
/// # Errors
/// An [`AppError`] with a stable code (`weapon_not_found`, `weapon_not_removable`,
/// `weapon_in_use`, `game_running`, ...); the file is unchanged on error.
pub fn remove_weapon(
    path: &Path,
    index: usize,
    backups: &Path,
    probe: &dyn ProcessProbe,
) -> Result<EditOutcome, AppError> {
    apply(path, backups, probe, |s| {
        *s = ff7r_save::weapon_edit::remove_weapon(s, index)?;
        Ok(())
    })
}

/// Reads the save, applies `edit`, writes it back safely and re-reads it.
fn apply(
    path: &Path,
    backups: &Path,
    probe: &dyn ProcessProbe,
    edit: impl FnOnce(&mut SaveFile) -> Result<(), AppError>,
) -> Result<EditOutcome, AppError> {
    let mut save =
        SaveFile::read(path).map_err(|e| AppError::new("invalid_save", e.to_string()))?;
    edit(&mut save)?;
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

    fn qty(out: &EditOutcome, id: i32) -> Option<i32> {
        out.save
            .slot
            .as_ref()?
            .inventory
            .iter()
            .find(|i| i.item_id == id)
            .map(|i| i.quantity)
    }

    #[test]
    fn edits_item_quantity_backs_up_and_reads_back() {
        let d = scratch("qty-ok");
        let p = fixture(&d);
        let before = std::fs::read(&p).unwrap();
        let out = edit_item_quantity(&p, 1, 77, &d.join("backups"), &Probe(None)).unwrap();
        assert_eq!(qty(&out, 1), Some(77));
        let name = out.backup.unwrap();
        assert_eq!(std::fs::read(d.join("backups").join(name)).unwrap(), before);
        assert_ne!(std::fs::read(&p).unwrap(), before);
    }

    #[test]
    fn item_quantity_unknown_item() {
        let d = scratch("qty-nf");
        let p = fixture(&d);
        let before = std::fs::read(&p).unwrap();
        let e = edit_item_quantity(&p, 777, 5, &d.join("b"), &Probe(None)).unwrap_err();
        assert_eq!(e.code, "item_not_found");
        assert_eq!(std::fs::read(&p).unwrap(), before);
    }

    #[test]
    fn item_quantity_out_of_range() {
        let d = scratch("qty-range");
        let p = fixture(&d);
        let before = std::fs::read(&p).unwrap();
        for v in [0, 100] {
            let e = edit_item_quantity(&p, 1, v, &d.join("b"), &Probe(None)).unwrap_err();
            assert_eq!(e.code, "out_of_range");
        }
        assert_eq!(std::fs::read(&p).unwrap(), before);
    }

    #[test]
    fn item_quantity_refused_while_game_runs() {
        let d = scratch("qty-run");
        let p = fixture(&d);
        let before = std::fs::read(&p).unwrap();
        let probe = Probe(Some("ff7remake_.exe"));
        let e = edit_item_quantity(&p, 1, 5, &d.join("b"), &probe).unwrap_err();
        assert_eq!(e.code, "game_running");
        assert_eq!(std::fs::read(&p).unwrap(), before);
    }

    #[test]
    fn item_quantity_refuses_gil_id() {
        let d = scratch("qty-gil");
        let p = fixture(&d);
        let before = std::fs::read(&p).unwrap();
        let e = edit_item_quantity(&p, 20, 5, &d.join("b"), &Probe(None)).unwrap_err();
        assert_eq!(e.code, "use_set_gil");
        assert_eq!(std::fs::read(&p).unwrap(), before);
    }

    #[test]
    fn adds_then_removes_an_item_backs_up_and_reads_back() {
        let d = scratch("inv-ok");
        let p = fixture(&d);
        let before = std::fs::read(&p).unwrap();
        let b = d.join("b");
        let out = add_item(&p, 100, 1, 1_797_637_169, &b, &Probe(None)).unwrap();
        assert_eq!(qty(&out, 100), Some(1));
        let name = out.backup.unwrap();
        assert_eq!(std::fs::read(b.join(name)).unwrap(), before);
        let slot = out
            .save
            .slot
            .as_ref()
            .unwrap()
            .inventory
            .iter()
            .find(|i| i.item_id == 100)
            .unwrap()
            .slot;
        let out = remove_item(&p, slot, &b, &Probe(None)).unwrap();
        assert_eq!(qty(&out, 100), None);
        assert_eq!(std::fs::read(&p).unwrap(), before);
    }

    #[test]
    fn inventory_errors_leave_the_file() {
        let d = scratch("inv-err");
        let p = fixture(&d);
        let before = std::fs::read(&p).unwrap();
        let b = d.join("b");
        let e = add_item(&p, 1, 5, 0, &b, &Probe(None)).unwrap_err();
        assert_eq!(e.code, "item_exists");
        let e = add_item(&p, 20, 5, 0, &b, &Probe(None)).unwrap_err();
        assert_eq!(e.code, "use_set_gil");
        let e = remove_item(&p, 0, &b, &Probe(None)).unwrap_err();
        assert_eq!(e.code, "use_set_gil");
        let e = add_item(&p, 100, 1, 0, &b, &Probe(Some("ff7remake_.exe"))).unwrap_err();
        assert_eq!(e.code, "game_running");
        assert_eq!(std::fs::read(&p).unwrap(), before);
    }

    /// Fixture with a materia at table index 5 in block 0 (block 19 keeps the empty entry).
    fn materia_fixture(dir: &Path) -> PathBuf {
        let p = fixture(dir);
        let mut img = std::fs::read(&p).unwrap();
        let e = 0x28 + 0x1818 + 5 * 0x20;
        img[e..e + 4].copy_from_slice(&[2, 9, 1, 0]);
        img[e + 4..e + 8].copy_from_slice(&10_001_i32.to_le_bytes());
        img[e + 8..e + 12].copy_from_slice(&500_i32.to_le_bytes());
        img[e + 0x18..e + 0x1C].copy_from_slice(&1_i32.to_le_bytes());
        std::fs::write(&p, img).unwrap();
        p
    }

    fn materia_of(out: &EditOutcome) -> (u8, i32) {
        let m = out
            .save
            .slot
            .as_ref()
            .unwrap()
            .materia
            .iter()
            .find(|m| m.slot == 5)
            .unwrap();
        (m.level, m.ap)
    }

    #[test]
    fn edits_materia_backs_up_and_reads_back() {
        let d = scratch("mat-ok");
        let p = materia_fixture(&d);
        let before = std::fs::read(&p).unwrap();
        let out = edit_materia(&p, 5, Some(3), Some(1200), &d.join("b"), &Probe(None)).unwrap();
        assert_eq!(materia_of(&out), (3, 1200));
        let name = out.backup.unwrap();
        assert_eq!(std::fs::read(d.join("b").join(name)).unwrap(), before);
        assert_ne!(std::fs::read(&p).unwrap(), before);
    }

    #[test]
    fn materia_errors_leave_the_file() {
        let d = scratch("mat-err");
        let p = materia_fixture(&d);
        let before = std::fs::read(&p).unwrap();
        let b = d.join("b");
        let e = edit_materia(&p, 5, Some(9), None, &b, &Probe(None)).unwrap_err();
        assert_eq!(e.code, "out_of_range");
        let e = edit_materia(&p, 6, Some(2), None, &b, &Probe(None)).unwrap_err();
        assert_eq!(e.code, "materia_not_found");
        let e = edit_materia(&p, 5, Some(2), None, &b, &Probe(Some("ff7remake_.exe"))).unwrap_err();
        assert_eq!(e.code, "game_running");
        assert_eq!(std::fs::read(&p).unwrap(), before);
    }

    /// `materia_fixture` with every other table entry set to the never-used pattern.
    fn pristine_materia_fixture(dir: &Path) -> PathBuf {
        let p = materia_fixture(dir);
        let mut img = std::fs::read(&p).unwrap();
        for m in (0..1000).filter(|&m| m != 5) {
            let e = 0x28 + 0x1818 + m * 0x20;
            img[e + 1] = 9;
        }
        std::fs::write(&p, img).unwrap();
        p
    }

    #[test]
    fn adds_then_removes_a_materia_backs_up_and_reads_back() {
        let d = scratch("mat-add");
        let p = pristine_materia_fixture(&d);
        let img = std::fs::read(&p).unwrap();
        let b = d.join("b");
        let out = add_materia(&p, 10_004, 1_797_637_169, &b, &Probe(None)).unwrap();
        let m = out
            .save
            .slot
            .as_ref()
            .unwrap()
            .materia
            .iter()
            .find(|m| m.item_id == 10_004)
            .unwrap();
        assert_eq!((m.level, m.ap, m.owner), (1, 0, 9));
        let name = out.backup.unwrap();
        assert_eq!(std::fs::read(b.join(name)).unwrap(), img);
        let out = remove_materia(&p, m.slot, &b, &Probe(None)).unwrap();
        assert!(
            out.save
                .slot
                .as_ref()
                .unwrap()
                .materia
                .iter()
                .all(|x| x.item_id != 10_004)
        );
        // The removed entry is 32 zero bytes (as after a sale in game); nothing else differs.
        let mut want = img;
        let e = 0x28 + 0x1818 + m.slot * 0x20;
        want[e..e + 0x20].fill(0);
        assert_eq!(std::fs::read(&p).unwrap(), want);
    }

    #[test]
    fn materia_add_remove_errors_leave_the_file() {
        let d = scratch("mat-add-err");
        let p = pristine_materia_fixture(&d);
        let before = std::fs::read(&p).unwrap();
        let b = d.join("b");
        assert_eq!(
            add_materia(&p, 5, 0, &b, &Probe(None)).unwrap_err().code,
            "materia_not_addable"
        );
        assert_eq!(
            remove_materia(&p, 6, &b, &Probe(None)).unwrap_err().code,
            "materia_not_found"
        );
        let e = add_materia(&p, 10_001, 0, &b, &Probe(Some("ff7remake_.exe"))).unwrap_err();
        assert_eq!(e.code, "game_running");
        assert_eq!(std::fs::read(&p).unwrap(), before);
    }

    #[test]
    fn weapon_errors_leave_the_file() {
        let d = scratch("weapon-err");
        let p = fixture(&d);
        let before = std::fs::read(&p).unwrap();
        let b = d.join("b");
        assert_eq!(
            add_weapon(&p, 6608, &b, &Probe(None)).unwrap_err().code,
            "weapon_not_addable"
        );
        // The synthetic save has no free-pattern weapon entry (all zero): refused untouched.
        assert_eq!(
            add_weapon(&p, 1001, &b, &Probe(None)).unwrap_err().code,
            "edit_failed"
        );
        assert_eq!(
            remove_weapon(&p, 0, &b, &Probe(None)).unwrap_err().code,
            "weapon_not_found"
        );
        assert_eq!(std::fs::read(&p).unwrap(), before);
        assert!(!b.exists());
    }

    /// Fixture where character 1 is available (level 10, HP 100/200, MP 5/10, XP 500).
    fn character_fixture(dir: &Path) -> PathBuf {
        let p = fixture(dir);
        let mut img = std::fs::read(&p).unwrap();
        let e = 0x28 + 0x008 + 0x40;
        img[e..e + 2].copy_from_slice(&[10, 1]);
        for (off, v) in [
            (0x10, 100_i32),
            (0x14, 200),
            (0x18, 5),
            (0x1C, 10),
            (0x20, 500),
        ] {
            img[e + off..e + off + 4].copy_from_slice(&v.to_le_bytes());
        }
        std::fs::write(&p, img).unwrap();
        p
    }

    fn sheet_of(out: &EditOutcome) -> (u8, i32, i32, i32, i32, i32) {
        let c = &out.save.slot.as_ref().unwrap().characters[1];
        (
            c.level,
            c.hp_current,
            c.hp_max,
            c.mp_current,
            c.mp_max,
            c.experience,
        )
    }

    #[test]
    fn edits_character_backs_up_and_reads_back() {
        let d = scratch("chr-ok");
        let p = character_fixture(&d);
        let before = std::fs::read(&p).unwrap();
        let edit = CharacterEdit {
            level: Some(20),
            hp_current: Some(150),
            hp_max: Some(300),
            experience: Some(7000),
            ..CharacterEdit::default()
        };
        let out = edit_character(&p, 1, edit, &d.join("b"), &Probe(None)).unwrap();
        assert_eq!(sheet_of(&out), (20, 150, 300, 5, 10, 7000));
        let name = out.backup.unwrap();
        assert_eq!(std::fs::read(d.join("b").join(name)).unwrap(), before);
        assert_ne!(std::fs::read(&p).unwrap(), before);
    }

    #[test]
    fn character_errors_leave_the_file() {
        let d = scratch("chr-err");
        let p = character_fixture(&d);
        let before = std::fs::read(&p).unwrap();
        let b = d.join("b");
        let lvl = |v| CharacterEdit {
            level: Some(v),
            ..CharacterEdit::default()
        };
        let e = edit_character(&p, 1, lvl(99), &b, &Probe(None)).unwrap_err();
        assert_eq!(e.code, "out_of_range");
        let e = edit_character(&p, 2, lvl(5), &b, &Probe(None)).unwrap_err();
        assert_eq!(e.code, "character_unavailable");
        let e = edit_character(&p, 1, lvl(5), &b, &Probe(Some("ff7remake_.exe"))).unwrap_err();
        assert_eq!(e.code, "game_running");
        assert_eq!(std::fs::read(&p).unwrap(), before);
    }

    /// Fixture: Cloud available, weapon 0 = 1001 with materia 5 in socket 0, materia 6 free.
    fn socket_fixture(dir: &Path) -> PathBuf {
        let p = fixture(dir);
        let mut img = std::fs::read(&p).unwrap();
        let g = 0x28;
        img[g + 0x008..g + 0x00A].copy_from_slice(&[10, 1]);
        img[g + 0xF18..g + 0xF1C].copy_from_slice(&1001_i32.to_le_bytes());
        img[g + 0xF1C..g + 0xF20].copy_from_slice(&8_i32.to_le_bytes());
        for k in 0..8 {
            let o = g + 0x4_0F28 + 0x10 + k * 4;
            img[o..o + 4].copy_from_slice(&(-1_i32).to_le_bytes());
        }
        img[g + 0x4_0F28 + 0x10..g + 0x4_0F28 + 0x14].copy_from_slice(&5_i32.to_le_bytes());
        for (m, owner) in [(5, 0u8), (6, 9)] {
            let e = g + 0x1818 + m * 0x20;
            img[e..e + 4].copy_from_slice(&[2, owner, 1, 0]);
            img[e + 4..e + 8].copy_from_slice(&10_001_i32.to_le_bytes());
            img[e + 0x18..e + 0x1C].copy_from_slice(&(m as i32).to_le_bytes());
        }
        std::fs::write(&p, img).unwrap();
        p
    }

    #[test]
    fn edits_weapon_socket_backs_up_and_reads_back() {
        let d = scratch("sock-ok");
        let p = socket_fixture(&d);
        let before = std::fs::read(&p).unwrap();
        let out = edit_weapon_socket(&p, 0, 1, Some(6), &d.join("b"), &Probe(None)).unwrap();
        let w = &out.save.slot.as_ref().unwrap().weapons[0];
        assert_eq!(w.materia_slot_refs[..2], [5, 6]);
        let name = out.backup.unwrap();
        assert_eq!(std::fs::read(d.join("b").join(name)).unwrap(), before);
        assert_ne!(std::fs::read(&p).unwrap(), before);
    }

    #[test]
    fn weapon_socket_errors_leave_the_file() {
        let d = scratch("sock-err");
        let p = socket_fixture(&d);
        let before = std::fs::read(&p).unwrap();
        let b = d.join("b");
        let e = edit_weapon_socket(&p, 0, 1, Some(5), &b, &Probe(None)).unwrap_err();
        assert_eq!(e.code, "materia_in_use");
        let e = edit_weapon_socket(&p, 0, 5, Some(6), &b, &Probe(None)).unwrap_err();
        assert_eq!(e.code, "socket_out_of_range");
        let e =
            edit_weapon_socket(&p, 0, 1, Some(6), &b, &Probe(Some("ff7remake_.exe"))).unwrap_err();
        assert_eq!(e.code, "game_running");
        assert_eq!(std::fs::read(&p).unwrap(), before);
    }

    #[test]
    fn error_details_hold_no_path() {
        let d = scratch("nopath");
        let e = edit_gil(&d.join("missing.sav"), 5, &d.join("b"), &Probe(None)).unwrap_err();
        assert!(!e.detail.contains(&*d.to_string_lossy()), "{}", e.detail);
    }
}
