//! Byte-level add / remove of an owned weapon in the global block of a slot save.
//!
//! NOT VERIFIED in game (spec 05 Q35): the layout comes from the data analyst's findings
//! (`docs/notes/data-analyst-findings.md`, "Ajouter une arme") and from the samples, never from a
//! before / after capture of a real pick-up.
//!
//! Adding weapon `id` writes, in block 0 (and in the earlier-state blocks only when every region
//! touched is byte-identical to block 0, as in `socket_edit`):
//! - the first free entry `i` of the weapon table (`0xF18 + i * 0x10`): `id`, `equipment_uid`
//!   `8 + i`, two reserved words 0;
//! - the socket sheet at the same index (`0x40F28 + i * 0x30`): owner 9, `id`, two words 0, eight
//!   references -1;
//! - `is_owned` (+4) of the upgrade sheet whose `weapon_id` is `id` (`0x141A8 + s * 0x810`, sheets
//!   are not in weapon order): 0 -> 1. Level and nodes are NOT written: in every sample an unowned
//!   sheet already holds the level its character's other weapons have and no node, which is what a
//!   new weapon has, so leaving them keeps the add reversible byte for byte;
//! - the journal (`0x718 + j * 0x10`): `02 01 00 00 id` in the first free slot, only if the id is
//!   not in the journal yet and a free slot follows the used ones.
//!
//! Removing the weapon is only allowed for the LAST owned entry (so the table stays contiguous
//! without moving another weapon, its socket sheet or its upgrade-sheet link), when no character
//! wears it, nothing is in its sockets and its upgrade sheet has no node. It writes the free
//! patterns back (entry `0, -1, 0, 0`; sheet `9, -1, 0, 0, -1 x 8`), `is_owned` 0, and clears the
//! last journal entry if it is exactly `02 01 00 00 id`.

use ff7r_save::{Content, FileKind, SaveFile, Tag};

use crate::access::AppError;

const WEAPONS: usize = 0xF18;
const WEAPON_LEN: usize = 0x10;
const WEAPON_COUNT: usize = 0x80;
const SHEETS: usize = 0x4_0F28;
const SHEET_LEN: usize = 0x30;
/// Socket sheets exist for the first 120 entries only.
const SHEET_COUNT: usize = 0x78;
const UPGRADES: usize = 0x1_41A8;
const UPGRADE_LEN: usize = 0x810;
const UPGRADE_COUNT: usize = 33;
/// Node records of an upgrade sheet start here.
const NODES: usize = 0x10;
const JOURNAL: usize = 0x718;
const JOURNAL_LEN: usize = 0x10;
const JOURNAL_COUNT: usize = 0x80;
const EQUIPMENT: usize = 0x1718;
const EQUIPMENT_LEN: usize = 0x20;
const CHARACTERS: usize = 8;
/// `equipment_uid` of entry 0; entry `i` gets `8 + i` (samples: contiguous, uid 8..N+7).
const FIRST_UID: i32 = 8;
const NO_OWNER: i32 = 9;

/// Ids that can be added: the weapons of `data/weapons.json` (27: names, character and
/// `gear-stats.json` entry). Keep in sync with `WEAPON_ADDABLE` in `ui/src/lib/edit.ts` (a test
/// compares both with the data file).
pub fn is_addable(id: i32) -> bool {
    matches!(id, 1001..=1006 | 2001..=2006 | 3001..=3006 | 4001..=4006 | 5001 | 3423 | 8181)
}

fn fail(what: &str) -> AppError {
    AppError::new("edit_failed", what)
}

fn i32_at(b: &[u8], off: usize) -> Option<i32> {
    let s = b.get(off..off.checked_add(4)?)?;
    Some(i32::from_le_bytes(s.try_into().ok()?))
}

/// `base + n * len`.
fn at(base: usize, n: usize, len: usize) -> Option<usize> {
    base.checked_add(n.checked_mul(len)?)
}

fn words(w: &[i32]) -> Vec<u8> {
    w.iter().flat_map(|v| v.to_le_bytes()).collect()
}

/// A free weapon table entry: `0, -1, 0, 0`.
fn free_entry() -> Vec<u8> {
    words(&[0, -1, 0, 0])
}

fn entry_bytes(id: i32, uid: i32) -> Vec<u8> {
    words(&[id, uid, 0, 0])
}

/// A free socket sheet: owner 9, item -1, two zero words, eight references -1.
fn free_sheet() -> Vec<u8> {
    sheet_bytes(-1)
}

fn sheet_bytes(item: i32) -> Vec<u8> {
    let mut w = vec![NO_OWNER, item, 0, 0];
    w.extend([-1; 8]);
    words(&w)
}

/// A journal entry for an obtained weapon: `02 01 00 00 id`, rest 0.
fn journal_bytes(id: i32) -> Vec<u8> {
    let mut e = vec![2, 1, 0, 0];
    e.extend(id.to_le_bytes());
    e.resize(JOURNAL_LEN, 0);
    e
}

fn globals_of(save: &SaveFile) -> Vec<usize> {
    save.blocks()
        .iter()
        .filter(|b| matches!(b.content, Content::Filled { tag: Tag::Resd, .. }))
        .filter_map(|b| b.body_range().map(|r| r.start))
        .collect()
}

fn check_editable(save: &SaveFile) -> Result<(), AppError> {
    if save.kind() != FileKind::Slot || !save.is_writable() {
        return Err(AppError::new("not_editable", "not an editable slot file"));
    }
    Ok(())
}

/// `(item id, uid)` of every weapon table entry.
fn table(body: &[u8]) -> Result<Vec<(i32, i32)>, AppError> {
    (0..WEAPON_COUNT)
        .map(|i| {
            let o = at(WEAPONS, i, WEAPON_LEN)?;
            Some((i32_at(body, o)?, i32_at(body, o.checked_add(4)?)?))
        })
        .collect::<Option<_>>()
        .ok_or_else(|| AppError::new("not_editable", "bad layout"))
}

/// Offset of the upgrade sheet of weapon `id`.
fn upgrade_sheet(body: &[u8], id: i32) -> Option<usize> {
    (0..UPGRADE_COUNT)
        .filter_map(|s| at(UPGRADES, s, UPGRADE_LEN))
        .find(|&o| i32_at(body, o) == Some(id))
}

fn has_no_node(body: &[u8], sheet: usize) -> Option<bool> {
    let s = body.get(sheet.checked_add(NODES)?..sheet.checked_add(UPGRADE_LEN)?)?;
    Some(s.iter().all(|&b| b == 0))
}

fn journal(body: &[u8]) -> Option<Vec<&[u8]>> {
    (0..JOURNAL_COUNT)
        .map(|j| {
            let o = at(JOURNAL, j, JOURNAL_LEN)?;
            body.get(o..o.checked_add(JOURNAL_LEN)?)
        })
        .collect()
}

/// Writes `patches` (offset relative to a body start, new bytes) in block 0 and in every other
/// global block whose bytes at all those offsets equal block 0's before the edit. Only those
/// bytes may differ from the input afterwards.
fn write_patches(save: &SaveFile, patches: &[(usize, Vec<u8>)]) -> Result<Vec<u8>, AppError> {
    let starts = globals_of(save);
    let (&first, others) = starts
        .split_first()
        .ok_or_else(|| AppError::new("not_editable", "no global block"))?;
    let bytes = save.to_bytes();
    let span = |start: usize, off: usize, len: usize| -> Option<&[u8]> {
        let s = start.checked_add(off)?;
        bytes.get(s..s.checked_add(len)?)
    };
    let mut targets = vec![first];
    targets.extend(others.iter().copied().filter(|&s| {
        patches
            .iter()
            .all(|(off, new)| span(s, *off, new.len()) == span(first, *off, new.len()))
    }));
    let mut out = bytes.to_vec();
    for start in targets {
        for (off, new) in patches {
            let s = start.checked_add(*off).ok_or_else(|| fail("offset"))?;
            out.get_mut(s..s.checked_add(new.len()).ok_or_else(|| fail("offset"))?)
                .ok_or_else(|| fail("offset"))?
                .copy_from_slice(new);
        }
    }
    Ok(out)
}

/// Re-reads `out` and checks the weapon list is `expected` and the consistency issues unchanged.
fn verify(
    save: &SaveFile,
    out: Vec<u8>,
    expected: Vec<ff7r_save::WeaponEntry>,
) -> Result<SaveFile, AppError> {
    let edited = SaveFile::from_bytes(out).map_err(|e| fail(&e.to_string()))?;
    let (Ok(before), Ok(after)) = (save.slot(), edited.slot()) else {
        return Err(fail("read back"));
    };
    if after.weapons != expected || before.check() != after.check() {
        return Err(fail("read back"));
    }
    Ok(edited)
}

/// Returns a copy of `save` with weapon `id` added as a new, unupgraded, empty-socket weapon.
///
/// # Errors
/// `weapon_not_addable` (unknown id, or no upgrade sheet for it in this save, or a sheet that is
/// not a pristine unowned one), `weapon_exists` (already in the table or its sheet is owned),
/// `weapon_table_full`, `not_editable`, `edit_failed`; the input is unchanged. NOT verified in game.
pub fn add_weapon(save: &SaveFile, id: i32) -> Result<SaveFile, AppError> {
    if !is_addable(id) {
        return Err(AppError::new("weapon_not_addable", id.to_string()));
    }
    check_editable(save)?;
    let first = *globals_of(save)
        .first()
        .ok_or_else(|| AppError::new("not_editable", "no global block"))?;
    let bytes = save.to_bytes();
    let body = bytes
        .get(first..)
        .ok_or_else(|| AppError::new("not_editable", "bad layout"))?;
    let entries = table(body)?;
    if entries.iter().any(|e| e.0 == id) {
        return Err(AppError::new("weapon_exists", id.to_string()));
    }
    let idx = entries
        .iter()
        .position(|e| e.0 == 0)
        .filter(|&i| i < SHEET_COUNT && entries.iter().skip(i).all(|e| e.0 == 0))
        .ok_or_else(|| AppError::new("weapon_table_full", SHEET_COUNT.to_string()))?;
    let entry_at = at(WEAPONS, idx, WEAPON_LEN).ok_or_else(|| fail("offset"))?;
    let sheet_at = at(SHEETS, idx, SHEET_LEN).ok_or_else(|| fail("offset"))?;
    let slice = |o: usize, len: usize| body.get(o..o.checked_add(len)?);
    if slice(entry_at, WEAPON_LEN) != Some(free_entry().as_slice())
        || slice(sheet_at, SHEET_LEN) != Some(free_sheet().as_slice())
    {
        return Err(fail("free entry is not in the free pattern"));
    }
    let up = upgrade_sheet(body, id)
        .ok_or_else(|| AppError::new("weapon_not_addable", format!("{id}: no upgrade sheet")))?;
    match i32_at(body, up.checked_add(4).ok_or_else(|| fail("offset"))?) {
        Some(0) => {}
        Some(_) => return Err(AppError::new("weapon_exists", id.to_string())),
        None => return Err(fail("offset")),
    }
    if has_no_node(body, up) != Some(true) {
        return Err(AppError::new(
            "weapon_not_addable",
            format!("{id}: upgraded sheet"),
        ));
    }
    let uid = if entries
        .iter()
        .any(|e| e.1 == FIRST_UID.saturating_add(i32::try_from(idx).unwrap_or(0)))
    {
        entries
            .iter()
            .map(|e| e.1)
            .max()
            .unwrap_or(0)
            .saturating_add(1)
    } else {
        FIRST_UID.saturating_add(i32::try_from(idx).map_err(|_| fail("index"))?)
    };
    let mut patches = vec![
        (entry_at, entry_bytes(id, uid)),
        (sheet_at, sheet_bytes(id)),
        (
            up.checked_add(4).ok_or_else(|| fail("offset"))?,
            words(&[1]),
        ),
    ];
    // Journal: only when absent and a free slot follows the used ones.
    let jr = journal(body).ok_or_else(|| fail("journal"))?;
    let in_journal = jr.iter().any(|e| i32_at(e, 4) == Some(id));
    let used = jr
        .iter()
        .rposition(|e| e.iter().any(|&b| b != 0))
        .map_or(0, |p| p.saturating_add(1));
    if !in_journal && used < JOURNAL_COUNT {
        patches.push((
            at(JOURNAL, used, JOURNAL_LEN).ok_or_else(|| fail("offset"))?,
            journal_bytes(id),
        ));
    }
    let out = write_patches(save, &patches)?;
    let mut expected = save.slot().map_err(|_| fail("read back"))?.weapons;
    expected.push(ff7r_save::WeaponEntry {
        slot: idx,
        item_id: ff7r_save::ItemId(id),
        equipment_uid: uid,
        unknown_08: 0,
        unknown_0c: 0,
        materia_slot_refs: [-1; 8],
        upgrade_nodes: Some(Vec::new()),
    });
    verify(save, out, expected)
}

/// Returns a copy of `save` without the weapon at table index `index`, which must be the last
/// owned entry (no other entry is moved), worn by nobody, with empty sockets and an upgrade sheet
/// without node. The upgrade sheet goes back to `is_owned` 0.
///
/// # Errors
/// `weapon_not_found`, `weapon_not_removable` (not the last entry, upgraded), `weapon_in_use`
/// (worn or materia in a socket), `not_editable`, `edit_failed`; the input is unchanged. NOT
/// verified in game.
pub fn remove_weapon(save: &SaveFile, index: usize) -> Result<SaveFile, AppError> {
    check_editable(save)?;
    let first = *globals_of(save)
        .first()
        .ok_or_else(|| AppError::new("not_editable", "no global block"))?;
    let bytes = save.to_bytes();
    let body = bytes
        .get(first..)
        .ok_or_else(|| AppError::new("not_editable", "bad layout"))?;
    let entries = table(body)?;
    let not_found = || AppError::new("weapon_not_found", index.to_string());
    let id = entries
        .get(index)
        .map(|e| e.0)
        .filter(|&i| i != 0)
        .ok_or_else(not_found)?;
    if entries
        .iter()
        .skip(index.saturating_add(1))
        .any(|e| e.0 != 0)
    {
        return Err(AppError::new("weapon_not_removable", "not the last weapon"));
    }
    if index >= SHEET_COUNT {
        return Err(fail("no socket sheet"));
    }
    let worn = (0..CHARACTERS).any(|c| {
        at(EQUIPMENT, c, EQUIPMENT_LEN)
            .and_then(|o| i32_at(body, o))
            .and_then(|r| usize::try_from(r).ok())
            == Some(index)
    });
    let sheet_at = at(SHEETS, index, SHEET_LEN).ok_or_else(|| fail("offset"))?;
    let sheet = body
        .get(
            sheet_at
                ..sheet_at
                    .checked_add(SHEET_LEN)
                    .ok_or_else(|| fail("offset"))?,
        )
        .ok_or_else(|| fail("offset"))?;
    let empty = (0..8usize).all(|p| at(0x10, p, 4).and_then(|o| i32_at(sheet, o)) == Some(-1));
    if worn || !empty {
        return Err(AppError::new("weapon_in_use", index.to_string()));
    }
    if i32_at(sheet, 4) != Some(id) {
        return Err(fail("socket sheet of another weapon"));
    }
    let up = upgrade_sheet(body, id).ok_or_else(|| fail("no upgrade sheet"))?;
    let owned_at = up.checked_add(4).ok_or_else(|| fail("offset"))?;
    if i32_at(body, owned_at) != Some(1) {
        return Err(fail("upgrade sheet is not owned"));
    }
    if has_no_node(body, up) != Some(true) {
        return Err(AppError::new("weapon_not_removable", "upgraded"));
    }
    let entry_at = at(WEAPONS, index, WEAPON_LEN).ok_or_else(|| fail("offset"))?;
    let mut patches = vec![
        (entry_at, free_entry()),
        (sheet_at, free_sheet()),
        (owned_at, words(&[0])),
    ];
    let jr = journal(body).ok_or_else(|| fail("journal"))?;
    if let Some(last) = jr.iter().rposition(|e| e.iter().any(|&b| b != 0)) {
        if jr.get(last).copied() == Some(journal_bytes(id).as_slice()) {
            patches.push((
                at(JOURNAL, last, JOURNAL_LEN).ok_or_else(|| fail("offset"))?,
                vec![0; JOURNAL_LEN],
            ));
        }
    }
    let out = write_patches(save, &patches)?;
    let mut expected = save.slot().map_err(|_| fail("read back"))?.weapons;
    expected.retain(|w| w.slot != index);
    verify(save, out, expected)
}

#[cfg(test)]
mod tests {
    use super::*;

    const G: usize = 0x28;
    const NOW_ID: i32 = 1002;

    fn put(img: &mut [u8], off: usize, v: &[u8]) {
        img[off..off + v.len()].copy_from_slice(v);
    }

    fn starts(s: &SaveFile) -> Vec<usize> {
        globals_of(s)
    }

    /// Synthetic slot: weapon table 0 = 1001 (worn by Cloud), 1 = 2001 (empty), 2 = 3001 (materia
    /// 4 in socket 0); the other entries and socket sheets are free; upgrade sheets for 1001,
    /// 2001, 3001 (owned), 1002 and 1003 (unowned), 4001 (unowned, with a node), 1004 (owned
    /// flag set but absent from the table); journal with two entries.
    fn image(mirror: bool) -> Vec<u8> {
        let mut img = ff7r_save::fixtures::consistent_slot();
        let s = SaveFile::from_bytes(img.clone()).unwrap();
        for (i, &st) in starts(&s).iter().enumerate() {
            if i > 0 && !mirror {
                continue;
            }
            for w in 0..WEAPON_COUNT {
                put(&mut img, st + WEAPONS + w * WEAPON_LEN, &free_entry());
            }
            for w in 0..SHEET_COUNT {
                put(&mut img, st + SHEETS + w * SHEET_LEN, &free_sheet());
            }
            for (w, id) in [(0usize, 1001), (1, 2001), (2, 3001)] {
                put(
                    &mut img,
                    st + WEAPONS + w * WEAPON_LEN,
                    &entry_bytes(id, 8 + i32::try_from(w).unwrap()),
                );
                put(&mut img, st + SHEETS + w * SHEET_LEN, &sheet_bytes(id));
            }
            put(&mut img, st + SHEETS + 2 * SHEET_LEN + 0x10, &words(&[4]));
            put(&mut img, st + EQUIPMENT, &words(&[0]));
            for (n, (id, owned)) in [
                (1001, 1),
                (2001, 1),
                (3001, 1),
                (1002, 0),
                (1003, 0),
                (4001, 0),
                (1004, 1),
            ]
            .into_iter()
            .enumerate()
            {
                let o = st + UPGRADES + n * UPGRADE_LEN;
                put(&mut img, o, &words(&[id, owned, 0x206]));
            }
            // 4001 has an upgrade node.
            put(
                &mut img,
                st + UPGRADES + 5 * UPGRADE_LEN + 0x18,
                &words(&[3]),
            );
            put(&mut img, st + JOURNAL, &journal_bytes(1001));
            put(
                &mut img,
                st + JOURNAL + JOURNAL_LEN,
                &[1, 0, 0, 0, 0xB9, 0x0B, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
            );
        }
        img
    }

    fn diff(a: &[u8], b: &[u8]) -> Vec<usize> {
        (0..a.len()).filter(|&i| a[i] != b[i]).collect()
    }

    fn ids(s: &SaveFile) -> Vec<(usize, i32)> {
        s.slot()
            .unwrap()
            .weapons
            .iter()
            .map(|w| (w.slot, w.item_id.0))
            .collect()
    }

    #[test]
    fn add_writes_the_first_free_entry_its_sheet_the_owned_flag_and_the_journal() {
        for mirror in [false, true] {
            let img = image(mirror);
            let s = SaveFile::from_bytes(img.clone()).unwrap();
            let out = add_weapon(&s, NOW_ID).unwrap();
            let o = out.to_bytes();
            assert!(ids(&out).contains(&(3, NOW_ID)));
            let w = out
                .slot()
                .unwrap()
                .weapons
                .into_iter()
                .find(|w| w.slot == 3)
                .unwrap();
            assert_eq!(
                (
                    w.equipment_uid,
                    w.unknown_08,
                    w.unknown_0c,
                    w.materia_slot_refs
                ),
                (11, 0, 0, [-1; 8])
            );
            let blocks: Vec<usize> = starts(&s)
                .into_iter()
                .take(if mirror { 99 } else { 1 })
                .collect();
            let mut allowed = Vec::new();
            for &st in &blocks {
                assert_eq!(
                    &o[st + WEAPONS + 3 * WEAPON_LEN..][..16],
                    entry_bytes(NOW_ID, 11).as_slice()
                );
                assert_eq!(
                    &o[st + SHEETS + 3 * SHEET_LEN..][..SHEET_LEN],
                    sheet_bytes(NOW_ID).as_slice()
                );
                // Upgrade sheet n = 3 is 1002: owned 1, level word and nodes untouched.
                assert_eq!(
                    &o[st + UPGRADES + 3 * UPGRADE_LEN..][..12],
                    words(&[NOW_ID, 1, 0x206]).as_slice()
                );
                assert_eq!(
                    &o[st + JOURNAL + 2 * JOURNAL_LEN..][..16],
                    journal_bytes(NOW_ID).as_slice()
                );
                allowed.extend(st + WEAPONS + 3 * WEAPON_LEN..st + WEAPONS + 4 * WEAPON_LEN);
                allowed.extend(st + SHEETS + 3 * SHEET_LEN..st + SHEETS + 4 * SHEET_LEN);
                allowed.extend(
                    st + UPGRADES + 3 * UPGRADE_LEN + 4..st + UPGRADES + 3 * UPGRADE_LEN + 8,
                );
                allowed.extend(st + JOURNAL + 2 * JOURNAL_LEN..st + JOURNAL + 3 * JOURNAL_LEN);
            }
            let changed = diff(&img, o);
            assert!(
                !changed.is_empty() && changed.iter().all(|c| allowed.contains(c)),
                "{changed:x?}"
            );
            assert_eq!(o.len(), img.len());
        }
    }

    #[test]
    fn add_then_remove_restores_the_bytes_exactly() {
        for mirror in [false, true] {
            let img = image(mirror);
            let s = SaveFile::from_bytes(img.clone()).unwrap();
            let a = add_weapon(&s, 1003).unwrap();
            let b = remove_weapon(&a, 3).unwrap();
            assert_eq!(b.to_bytes(), img.as_slice());
            // Two adds, two removes (the last one first).
            let a2 = add_weapon(&a, NOW_ID).unwrap();
            assert!(ids(&a2).contains(&(3, 1003)) && ids(&a2).contains(&(4, NOW_ID)));
            let b2 = remove_weapon(&remove_weapon(&a2, 4).unwrap(), 3).unwrap();
            assert_eq!(b2.to_bytes(), img.as_slice());
        }
    }

    #[test]
    fn add_skips_the_journal_when_the_id_is_known_or_the_journal_is_full() {
        let img = image(false);
        // The journal already has 1003.
        let mut known = img.clone();
        put(
            &mut known,
            G + JOURNAL + 2 * JOURNAL_LEN,
            &journal_bytes(1003),
        );
        let s = SaveFile::from_bytes(known.clone()).unwrap();
        let out = add_weapon(&s, 1003).unwrap();
        assert_eq!(
            &out.to_bytes()[G + JOURNAL..G + JOURNAL + 0x100],
            &known[G + JOURNAL..G + JOURNAL + 0x100]
        );
        // Full journal: the weapon is still added.
        let mut full = img;
        for j in 0..JOURNAL_COUNT {
            put(
                &mut full,
                G + JOURNAL + j * JOURNAL_LEN,
                &journal_bytes(2000 + i32::try_from(j).unwrap()),
            );
        }
        let s = SaveFile::from_bytes(full.clone()).unwrap();
        let out = add_weapon(&s, 1003).unwrap();
        assert_eq!(
            &out.to_bytes()[G + JOURNAL..G + JOURNAL + 0x800],
            &full[G + JOURNAL..G + JOURNAL + 0x800]
        );
        assert!(ids(&out).contains(&(3, 1003)));
    }

    #[test]
    fn add_rejects_what_it_must() {
        let img = image(false);
        let s = SaveFile::from_bytes(img.clone()).unwrap();
        for id in [
            0, -1, 1007, 5002, 6001, 6608, 9579, 3934, 3431, 1871, 9001, 2000, 1_000_000,
        ] {
            assert_eq!(
                add_weapon(&s, id).unwrap_err().code,
                "weapon_not_addable",
                "{id}"
            );
        }
        // In the table, or sheet already owned.
        assert_eq!(add_weapon(&s, 1001).unwrap_err().code, "weapon_exists");
        // Addable id without sheet in this save (4002), and an upgraded unowned sheet (4001).
        assert_eq!(add_weapon(&s, 4002).unwrap_err().code, "weapon_not_addable");
        assert_eq!(add_weapon(&s, 4001).unwrap_err().code, "weapon_not_addable");
        // Sheet flagged owned while the table has no such weapon.
        assert_eq!(add_weapon(&s, 1004).unwrap_err().code, "weapon_exists");
        assert_eq!(s.to_bytes(), img.as_slice());
        // Full table: no entry left for a socket sheet (120 entries).
        let mut full = img.clone();
        for w in 3..SHEET_COUNT {
            put(
                &mut full,
                G + WEAPONS + w * WEAPON_LEN,
                &entry_bytes(
                    9000 + i32::try_from(w).unwrap(),
                    8 + i32::try_from(w).unwrap(),
                ),
            );
        }
        let f = SaveFile::from_bytes(full).unwrap();
        assert_eq!(add_weapon(&f, 1003).unwrap_err().code, "weapon_table_full");
        // A free entry that is not the free pattern is refused.
        let mut odd = img;
        put(&mut odd, G + SHEETS + 3 * SHEET_LEN + 0x10, &words(&[5]));
        let o = SaveFile::from_bytes(odd).unwrap();
        assert_eq!(add_weapon(&o, 1003).unwrap_err().code, "edit_failed");
    }

    #[test]
    fn remove_only_the_last_unworn_empty_unupgraded_weapon() {
        let img = image(false);
        let s = SaveFile::from_bytes(img.clone()).unwrap();
        // 2 is the last, but holds a materia.
        assert_eq!(remove_weapon(&s, 2).unwrap_err().code, "weapon_in_use");
        assert_eq!(
            remove_weapon(&s, 1).unwrap_err().code,
            "weapon_not_removable"
        );
        assert_eq!(
            remove_weapon(&s, 0).unwrap_err().code,
            "weapon_not_removable"
        );
        for i in [3, 127, 128, 5000] {
            assert_eq!(
                remove_weapon(&s, i).unwrap_err().code,
                "weapon_not_found",
                "{i}"
            );
        }
        // Worn.
        let a = add_weapon(&s, 1003).unwrap();
        let mut worn = a.to_bytes().to_vec();
        put(&mut worn, G + EQUIPMENT + 4 * EQUIPMENT_LEN, &words(&[3]));
        let w = SaveFile::from_bytes(worn).unwrap();
        assert_eq!(remove_weapon(&w, 3).unwrap_err().code, "weapon_in_use");
        // Materia in a socket.
        let mut sock = a.to_bytes().to_vec();
        put(&mut sock, G + SHEETS + 3 * SHEET_LEN + 0x14, &words(&[7]));
        let m = SaveFile::from_bytes(sock).unwrap();
        assert_eq!(remove_weapon(&m, 3).unwrap_err().code, "weapon_in_use");
        // An upgraded sheet.
        let mut up = a.to_bytes().to_vec();
        put(&mut up, G + UPGRADES + 4 * UPGRADE_LEN + 0x10, &words(&[1])); // sheet 4 = 1003
        let u = SaveFile::from_bytes(up).unwrap();
        assert_eq!(
            remove_weapon(&u, 3).unwrap_err().code,
            "weapon_not_removable"
        );
        assert_eq!(s.to_bytes(), img.as_slice());
    }

    #[test]
    fn remove_clears_the_journal_only_when_it_is_the_exact_last_entry() {
        let s = SaveFile::from_bytes(image(false)).unwrap();
        let a = add_weapon(&s, 1003).unwrap();
        // Another entry came after: the journal is left alone.
        let mut later = a.to_bytes().to_vec();
        put(
            &mut later,
            G + JOURNAL + 3 * JOURNAL_LEN,
            &journal_bytes(7777),
        );
        let l = SaveFile::from_bytes(later.clone()).unwrap();
        let r = remove_weapon(&l, 3).unwrap();
        assert_eq!(
            &r.to_bytes()[G + JOURNAL..G + JOURNAL + 0x80],
            &later[G + JOURNAL..G + JOURNAL + 0x80]
        );
        assert!(!ids(&r).contains(&(3, 1003)));
    }

    /// Every addable weapon of the samples that has a free sheet: add then remove is byte exact,
    /// only intended bytes change, the check() issues are unchanged.
    #[test]
    fn real_saves_round_trip_when_samples_are_present() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../samples");
        let Ok(rd) = std::fs::read_dir(dir.join("community")) else {
            eprintln!("samples/ absent: test skipped");
            return;
        };
        let mut done = 0;
        for f in rd
            .flatten()
            .map(|f| f.path())
            .chain([dir.join("ff7remake000.sav")])
        {
            let Ok(s) = SaveFile::read(&f) else { continue };
            let before = s.slot().unwrap();
            for id in (1001..=5001).chain([3423, 8181]).filter(|&i| is_addable(i)) {
                if before.weapons.iter().any(|w| w.item_id.0 == id) {
                    assert_eq!(add_weapon(&s, id).unwrap_err().code, "weapon_exists");
                    continue;
                }
                let a = add_weapon(&s, id).unwrap();
                let after = a.slot().unwrap();
                assert_eq!(after.weapons.len(), before.weapons.len() + 1);
                assert_eq!(after.check(), before.check());
                let new = after.weapons.last().unwrap();
                assert_eq!((new.item_id.0, new.materia_slot_refs), (id, [-1; 8]));
                assert_eq!(new.equipment_uid, 8 + i32::try_from(new.slot).unwrap());
                // Only intended bytes: the entry, its sheet, the owned flag, one journal entry.
                let st = starts(&s);
                let mut allowed = Vec::new();
                for &b in &st {
                    allowed.extend(
                        b + WEAPONS + new.slot * WEAPON_LEN
                            ..b + WEAPONS + (new.slot + 1) * WEAPON_LEN,
                    );
                    allowed.extend(
                        b + SHEETS + new.slot * SHEET_LEN..b + SHEETS + (new.slot + 1) * SHEET_LEN,
                    );
                    for sh in 0..UPGRADE_COUNT {
                        allowed.extend(
                            b + UPGRADES + sh * UPGRADE_LEN + 4
                                ..b + UPGRADES + sh * UPGRADE_LEN + 8,
                        );
                    }
                    allowed.extend(b + JOURNAL..b + JOURNAL + JOURNAL_COUNT * JOURNAL_LEN);
                }
                let changed = diff(s.to_bytes(), a.to_bytes());
                assert!(
                    changed.iter().all(|c| allowed.contains(c)),
                    "{}: {id}",
                    f.display()
                );
                // Exactly one upgrade sheet flipped.
                let flips = (0..UPGRADE_COUNT)
                    .filter(|&sh| {
                        let o = st[0] + UPGRADES + sh * UPGRADE_LEN;
                        i32_at(a.to_bytes(), o + 4) != i32_at(s.to_bytes(), o + 4)
                    })
                    .count();
                assert_eq!(flips, 1);
                let b = remove_weapon(&a, new.slot).unwrap();
                assert_eq!(b.to_bytes(), s.to_bytes(), "{}: {id}", f.display());
                done += 1;
            }
        }
        assert!(done > 0);
    }

    #[test]
    fn addable_ids_are_the_weapons_of_the_data_files() {
        let weapons: serde_json::Value =
            serde_json::from_str(include_str!("../../data/weapons.json")).unwrap();
        let gear: serde_json::Value =
            serde_json::from_str(include_str!("../../ui/src/lib/gear-stats.json")).unwrap();
        let mut from_data: Vec<i32> = weapons["entries"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|e| e.get("character_id").is_some())
            .map(|e| i32::try_from(e["id"].as_i64().unwrap()).unwrap())
            .collect();
        from_data.sort_unstable();
        let mut mine: Vec<i32> = (0..10_000).filter(|&i| is_addable(i)).collect();
        mine.sort_unstable();
        assert_eq!(mine, from_data);
        assert!(mine.iter().all(|i| gear.get(i.to_string()).is_some()));
    }
}
