//! Byte-level edit of one materia (level and/or AP), and add / remove of a materia, in the global
//! block of a slot save. Add and remove: see `add_materia` and `remove_materia` (spec 05 Q34).
//!
//! Only the level byte (`+0x00`) and the AP field (`+0x08`, i32) of the entry are rewritten.
//! Same policy as the library's gil/quantity edits: block 0 is always edited; the earlier-state
//! block 19 is edited only if it holds a byte-identical entry (spec 04 section 3, Q1).
//! Level and AP are bounded per materia by the game table `materia-levels.json` (shared with the
//! UI): level `1..=max`; the AP is the progress inside the current level, so `0..=threshold` of
//! that level (at the maximum level: up to the last threshold, 0 when the maximum is 1). The
//! table comes from the data analyst (spec 05 Q30) and contradicts none of the samples; NOT
//! VERIFIED in game.

use std::collections::HashMap;
use std::ops::RangeInclusive;
use std::sync::OnceLock;

use crate::{Content, FileKind, SaveFile, Tag};
use serde::Deserialize;

use crate::AppError;
use crate::socket_edit::{SUMMON_KIND, all_refs};

/// Per-materia maximum level and AP thresholds (`ui/src/lib/materia-levels.json`): one source of
/// truth for the backend and the UI.
const LEVELS: &str = include_str!("../../../ui/src/lib/materia-levels.json");

#[derive(Deserialize)]
struct Limits {
    /// Maximum level.
    max: i32,
    /// AP needed to leave level 1, 2, ... (`max - 1` values).
    ap: Vec<i32>,
}

fn limits(id: i32) -> Option<&'static Limits> {
    static TABLE: OnceLock<HashMap<String, Limits>> = OnceLock::new();
    TABLE
        .get_or_init(|| serde_json::from_str(LEVELS).unwrap_or_default())
        .get(&id.to_string())
}

const MATERIA: usize = 0x1818;
const ENTRY_LEN: usize = 0x20;
const MATERIA_COUNT: usize = 1000;

fn out_of_range(r: &RangeInclusive<i32>) -> AppError {
    AppError::new("out_of_range", format!("{}..={}", r.start(), r.end()))
}

/// Checks a `(level, ap)` pair of materia `id` against the table.
fn check_pair(id: i32, level: i32, ap: i32) -> Result<(), AppError> {
    let l = limits(id).ok_or_else(|| AppError::new("out_of_range", "unknown materia"))?;
    if !(1..=l.max).contains(&level) {
        return Err(out_of_range(&(1..=l.max)));
    }
    let idx = usize::try_from(level).ok().and_then(|v| v.checked_sub(1));
    let cap = if level < l.max {
        idx.and_then(|i| l.ap.get(i)).copied()
    } else {
        Some(l.ap.last().copied().unwrap_or(0))
    };
    let cap = cap.ok_or_else(|| AppError::new("out_of_range", "table"))?;
    if !(0..=cap).contains(&ap) {
        return Err(out_of_range(&(0..=cap)));
    }
    Ok(())
}

fn entry_range(body_start: usize, slot: usize) -> Option<std::ops::Range<usize>> {
    let s = body_start
        .checked_add(MATERIA)?
        .checked_add(slot.checked_mul(ENTRY_LEN)?)?;
    Some(s..s.checked_add(ENTRY_LEN)?)
}

/// Returns a copy of `save` with the level and/or AP of the present materia at table index
/// `slot` changed. `None` leaves a field untouched. The resulting pair must satisfy the table
/// (see the module doc); the error detail is the range of the field that fails.
///
/// # Errors
/// `out_of_range`, `not_editable`, `materia_not_found`, `edit_failed`; the input is unchanged.
pub fn set_materia(
    save: &SaveFile,
    slot: usize,
    level: Option<i32>,
    ap: Option<i32>,
) -> Result<SaveFile, AppError> {
    if level.is_none() && ap.is_none() {
        return Err(AppError::new("edit_failed", "nothing to change"));
    }
    if save.kind() != FileKind::Slot || !save.is_writable() {
        return Err(AppError::new("not_editable", "not an editable slot file"));
    }
    if slot >= MATERIA_COUNT {
        return Err(AppError::new("materia_not_found", slot.to_string()));
    }
    let globals: Vec<usize> = save
        .blocks()
        .iter()
        .filter(|b| matches!(b.content, Content::Filled { tag: Tag::Resd, .. }))
        .filter_map(|b| b.body_range().map(|r| r.start))
        .collect();
    let Some((&first, others)) = globals.split_first() else {
        return Err(AppError::new("not_editable", "no global block"));
    };
    let bytes = save.to_bytes();
    let entry_of = |start: usize| entry_range(start, slot).and_then(|r| bytes.get(r));
    let primary = entry_of(first).ok_or_else(|| AppError::new("not_editable", "bad layout"))?;
    // Byte 2 is `is_present`.
    if primary.get(2) != Some(&1) {
        return Err(AppError::new("materia_not_found", slot.to_string()));
    }
    let before = primary.to_vec();
    let cur_level = i32::from(*before.first().ok_or_else(|| fail("entry"))?);
    let cur_ap = before
        .get(8..12)
        .and_then(|b| b.try_into().ok())
        .map(i32::from_le_bytes)
        .ok_or_else(|| fail("entry"))?;
    let id = id_of(&before).ok_or_else(|| fail("entry"))?;
    check_pair(id, level.unwrap_or(cur_level), ap.unwrap_or(cur_ap))?;
    let mut targets = vec![first];
    targets.extend(
        others
            .iter()
            .copied()
            .filter(|&s| entry_of(s) == Some(before.as_slice())),
    );
    let mut out = bytes.to_vec();
    for start in targets {
        let r = entry_range(start, slot).ok_or_else(|| AppError::new("edit_failed", "offset"))?;
        let e = out
            .get_mut(r)
            .ok_or_else(|| AppError::new("edit_failed", "offset"))?;
        if let (Some(v), Some(b)) = (level, e.get_mut(0)) {
            *b = u8::try_from(v).map_err(|_| out_of_range(&(1..=5)))?;
        }
        if let (Some(v), Some(f)) = (ap, e.get_mut(8..12)) {
            f.copy_from_slice(&v.to_le_bytes());
        }
    }
    let edited =
        SaveFile::from_bytes(out).map_err(|e| AppError::new("edit_failed", e.to_string()))?;
    let read = |s: &SaveFile| {
        s.slot().ok().map(|d| {
            (
                d.materia
                    .iter()
                    .find(|m| m.slot == slot)
                    .map(|m| (i32::from(m.level), m.ap)),
                d.check(),
            )
        })
    };
    let (Some((Some((l0, a0)), issues0)), Some((got, issues1))) = (read(save), read(&edited))
    else {
        return Err(AppError::new("edit_failed", "read back"));
    };
    if got != Some((level.unwrap_or(l0), ap.unwrap_or(a0))) || issues0 != issues1 {
        return Err(AppError::new("edit_failed", "read back"));
    }
    Ok(edited)
}

/// Ids that can be added: the 53 materia ids observed in the samples (spec 03 section 7;
/// 13017 was never seen and is refused). Keep in sync with `MATERIA_ADDABLE` in `ui/src/lib/edit.ts`.
pub fn is_addable(id: i32) -> bool {
    matches!(id, 10_001..=10_012 | 11_001..=11_008 | 12_001..=12_006 | 13_001..=13_016 | 13_018 | 14_001..=14_010)
}

/// The bytes of a never-used entry: `00 09 00 00` then zeros (all samples; the tail of the table).
const PRISTINE: [u8; ENTRY_LEN] = {
    let mut e = [0u8; ENTRY_LEN];
    e[1] = NO_OWNER;
    e
};
/// The bytes the game leaves when a materia is sold or lost: 32 zeros (C18 index 120, 121, 124,
/// 125; Intermission 53, 57, 62, 69). Written by `remove_materia`; also a free entry for an add.
const ZEROED: [u8; ENTRY_LEN] = [0u8; ENTRY_LEN];
const NO_OWNER: u8 = 9;

fn fail(what: &str) -> AppError {
    AppError::new("edit_failed", what)
}

fn globals_of(save: &SaveFile) -> Vec<usize> {
    save.blocks()
        .iter()
        .filter(|b| matches!(b.content, Content::Filled { tag: Tag::Resd, .. }))
        .filter_map(|b| b.body_range().map(|r| r.start))
        .collect()
}

fn entry_at(bytes: &[u8], start: usize, slot: usize) -> Option<&[u8]> {
    entry_range(start, slot).and_then(|r| bytes.get(r))
}

fn id_of(e: &[u8]) -> Option<i32> {
    Some(i32::from_le_bytes(e.get(4..8)?.try_into().ok()?))
}

fn uid_of(e: &[u8]) -> Option<i32> {
    Some(i32::from_le_bytes(e.get(0x18..0x1C)?.try_into().ok()?))
}

fn check_editable(save: &SaveFile) -> Result<(), AppError> {
    if save.kind() != FileKind::Slot || !save.is_writable() {
        return Err(AppError::new("not_editable", "not an editable slot file"));
    }
    Ok(())
}

/// Summary used to verify a write: `(slot, id, level, ap, owner)` of every present materia, and
/// the consistency issues of the save.
type Rows = Vec<(usize, i32, u8, i32, u32)>;

fn rows(save: &SaveFile) -> Option<(Rows, usize)> {
    let d = save.slot().ok()?;
    let r = d
        .materia
        .iter()
        .map(|m| (m.slot, m.item_id.0, m.level, m.ap, m.owner.raw()))
        .collect();
    Some((r, d.check().len()))
}

/// Writes `new` at table index `slot` of block 0 and of every other global block whose entry
/// there equals block 0's before the edit (and, for an add, holds no entry with the same number).
fn write_entry(
    save: &SaveFile,
    slot: usize,
    new: &[u8; ENTRY_LEN],
    unique_uid: Option<i32>,
    expected: Rows,
) -> Result<SaveFile, AppError> {
    let starts = globals_of(save);
    let (&first, others) = starts
        .split_first()
        .ok_or_else(|| AppError::new("not_editable", "no global block"))?;
    let bytes = save.to_bytes();
    let before = entry_at(bytes, first, slot).ok_or_else(|| fail("offset"))?;
    let mut targets = vec![first];
    targets.extend(others.iter().copied().filter(|&s| {
        entry_at(bytes, s, slot) == Some(before)
            && unique_uid.is_none_or(|u| {
                (0..MATERIA_COUNT).all(|i| entry_at(bytes, s, i).and_then(uid_of) != Some(u))
            })
    }));
    let mut out = bytes.to_vec();
    for start in targets {
        let r = entry_range(start, slot).ok_or_else(|| fail("offset"))?;
        out.get_mut(r)
            .ok_or_else(|| fail("offset"))?
            .copy_from_slice(new);
    }
    let edited = SaveFile::from_bytes(out).map_err(|e| fail(&e.to_string()))?;
    let (Some((_, issues0)), Some((mut got, issues1))) = (rows(save), rows(&edited)) else {
        return Err(fail("read back"));
    };
    let mut want = expected;
    want.sort_unstable();
    got.sort_unstable();
    if got != want || issues0 != issues1 {
        return Err(fail("read back"));
    }
    Ok(edited)
}

/// Returns a copy of `save` with a new materia `id` (level 1, 0 AP, owner 9) in the first
/// free entry of the table (never-used ones first, else the first zeroed one). `acquired_at` is the Unix time recorded in the entry.
///
/// The entry mimics every byte of a freshly obtained materia in the samples: level 1, owner 9,
/// `is_present` 1, the id, AP 0, the acquisition time, an acquisition number one above the
/// highest of the table (numbers are never reused in the samples and grow with the time), all
/// other bytes 0. Only entries that are exactly the never-used pattern (`00 09 00 00...`) or 32
/// zeros (what the game writes for a sold or lost materia) are taken; those with leftover data
/// (`is_present` 0 but id, AP, number kept: spec 05 Q26) are never reused.
/// Several entries may share an id, except summon materia (14xxx): one per id.
///
/// # Errors
/// `materia_not_addable`, `materia_exists`, `materia_table_full`, `not_editable`, `edit_failed`;
/// the input is unchanged. NOT verified in game (spec 05 Q34).
pub fn add_materia(save: &SaveFile, id: i32, acquired_at: u32) -> Result<SaveFile, AppError> {
    if !is_addable(id) {
        return Err(AppError::new("materia_not_addable", id.to_string()));
    }
    check_editable(save)?;
    let first = *globals_of(save)
        .first()
        .ok_or_else(|| AppError::new("not_editable", "no global block"))?;
    let bytes = save.to_bytes();
    let table: Vec<&[u8]> = (0..MATERIA_COUNT)
        .map(|i| {
            entry_at(bytes, first, i).ok_or_else(|| AppError::new("not_editable", "bad layout"))
        })
        .collect::<Result<_, _>>()?;
    if SUMMON_KIND.contains(&id)
        && table
            .iter()
            .any(|e| e.get(2) == Some(&1) && id_of(e) == Some(id))
    {
        return Err(AppError::new("materia_exists", id.to_string()));
    }
    let slot = table
        .iter()
        .position(|e| **e == PRISTINE)
        .or_else(|| table.iter().position(|e| **e == ZEROED))
        .ok_or_else(|| AppError::new("materia_table_full", MATERIA_COUNT.to_string()))?;
    let uid = table
        .iter()
        .filter_map(|e| uid_of(e))
        .max()
        .unwrap_or(0)
        .max(0)
        .checked_add(1)
        .ok_or_else(|| fail("uid"))?;
    let mut new = [0u8; ENTRY_LEN];
    new[..4].copy_from_slice(&[1, NO_OWNER, 1, 0]);
    new[4..8].copy_from_slice(&id.to_le_bytes());
    new[0x10..0x14].copy_from_slice(&acquired_at.to_le_bytes());
    new[0x18..0x1C].copy_from_slice(&uid.to_le_bytes());
    let (mut expected, _) = rows(save).ok_or_else(|| fail("read back"))?;
    expected.push((slot, id, 1, 0, u32::from(NO_OWNER)));
    write_entry(save, slot, &new, Some(uid), expected)
}

/// Returns a copy of `save` without the materia at table index `slot`: the entry becomes 32
/// zeros, as when the game sells or loses a materia. The table is not compacted (references are
/// indices).
///
/// Only a present materia that nothing references (no owned weapon sheet, protection sheet or
/// summon slot) and that belongs to nobody (9) can be removed.
///
/// # Errors
/// `materia_not_found`, `materia_in_use`, `not_editable`, `edit_failed`; the input is unchanged.
/// NOT verified in game (spec 05 Q34).
pub fn remove_materia(save: &SaveFile, slot: usize) -> Result<SaveFile, AppError> {
    check_editable(save)?;
    let not_found = || AppError::new("materia_not_found", slot.to_string());
    let first = *globals_of(save)
        .first()
        .ok_or_else(|| AppError::new("not_editable", "no global block"))?;
    let bytes = save.to_bytes();
    let e = entry_at(bytes, first, slot)
        .filter(|e| e.get(2) == Some(&1))
        .ok_or_else(not_found)?;
    let body = bytes.get(first..).ok_or_else(|| fail("offset"))?;
    let referenced = i32::try_from(slot).is_ok_and(|s| all_refs(body).contains(&s));
    if referenced || e.get(1) != Some(&NO_OWNER) {
        return Err(AppError::new("materia_in_use", slot.to_string()));
    }
    let (mut expected, _) = rows(save).ok_or_else(|| fail("read back"))?;
    let at = expected
        .iter()
        .position(|r| r.0 == slot)
        .ok_or_else(|| fail("read back"))?;
    expected.remove(at);
    write_entry(save, slot, &ZEROED, None, expected)
}

#[cfg(test)]
mod tests {
    use super::*;

    const G: usize = 0x28;

    fn put(img: &mut [u8], off: usize, v: &[u8]) {
        img[off..off + v.len()].copy_from_slice(v);
    }

    /// Synthetic slot with a materia at table index 5 in block 0 (and in block 19 if `mirror`).
    fn image(mirror: bool) -> Vec<u8> {
        let mut img = crate::fixtures::consistent_slot();
        let s = SaveFile::from_bytes(img.clone()).unwrap();
        let starts: Vec<usize> = s
            .blocks()
            .iter()
            .filter(|b| matches!(b.content, Content::Filled { tag: Tag::Resd, .. }))
            .filter_map(|b| b.body_range().map(|r| r.start))
            .collect();
        assert_eq!(starts[0], G);
        for (i, &st) in starts.iter().enumerate() {
            if i > 0 && !mirror {
                continue;
            }
            let e = st + MATERIA + 5 * ENTRY_LEN;
            put(&mut img, e, &[2, 9, 1, 0]);
            put(&mut img, e + 4, &10_001_i32.to_le_bytes());
            put(&mut img, e + 8, &500_i32.to_le_bytes());
            put(&mut img, e + 0x18, &1_i32.to_le_bytes());
        }
        img
    }

    fn diff(a: &[u8], b: &[u8]) -> Vec<usize> {
        (0..a.len()).filter(|&i| a[i] != b[i]).collect()
    }

    fn row(s: &SaveFile) -> (i32, i32) {
        let d = s.slot().unwrap();
        let m = d.materia.iter().find(|m| m.slot == 5).unwrap();
        (i32::from(m.level), m.ap)
    }

    #[test]
    fn edits_level_and_ap_in_both_copies_and_nothing_else() {
        let img = image(true);
        let s = SaveFile::from_bytes(img.clone()).unwrap();
        let out = set_materia(&s, 5, Some(4), Some(1200)).unwrap();
        assert_eq!(row(&out), (4, 1200));
        let off = MATERIA + 5 * ENTRY_LEN;
        let allowed: Vec<usize> = s
            .blocks()
            .iter()
            .filter(|b| matches!(b.content, Content::Filled { tag: Tag::Resd, .. }))
            .filter_map(|b| b.body_range().map(|r| r.start + off))
            .flat_map(|e| [e, e + 8, e + 9, e + 10, e + 11])
            .collect();
        assert_eq!(allowed.len(), 10);
        let changed = diff(&img, out.to_bytes());
        assert!(!changed.is_empty());
        assert!(changed.iter().all(|c| allowed.contains(c)), "{changed:x?}");
        // Both copies were edited (level byte of each).
        assert!(changed.contains(&allowed[0]) && changed.contains(&allowed[5]));
        assert_eq!(out.to_bytes().len(), img.len());
    }

    #[test]
    fn level_only_keeps_ap_and_ap_only_keeps_level() {
        let s = SaveFile::from_bytes(image(false)).unwrap();
        assert_eq!(row(&set_materia(&s, 5, Some(3), None).unwrap()), (3, 500));
        assert_eq!(row(&set_materia(&s, 5, None, Some(0)).unwrap()), (2, 0));
    }

    #[test]
    fn earlier_state_with_other_entry_is_left_alone() {
        let img = image(true);
        let s = SaveFile::from_bytes(img.clone()).unwrap();
        // Change block 19's AP so that it no longer equals block 0.
        let mut img2 = img.clone();
        let starts: Vec<usize> = s
            .blocks()
            .iter()
            .filter(|b| matches!(b.content, Content::Filled { tag: Tag::Resd, .. }))
            .filter_map(|b| b.body_range().map(|r| r.start))
            .collect();
        put(
            &mut img2,
            starts[1] + MATERIA + 5 * ENTRY_LEN + 8,
            &7_i32.to_le_bytes(),
        );
        let s2 = SaveFile::from_bytes(img2.clone()).unwrap();
        let out = set_materia(&s2, 5, Some(3), None).unwrap();
        let b19 = starts[1] + MATERIA + 5 * ENTRY_LEN;
        assert_eq!(
            &out.to_bytes()[b19..b19 + ENTRY_LEN],
            &img2[b19..b19 + ENTRY_LEN]
        );
        assert_eq!(row(&out), (3, 500));
    }

    #[test]
    fn refuses_bad_values_absent_entries_and_empty_requests() {
        let img = image(false);
        let s = SaveFile::from_bytes(img.clone()).unwrap();
        // Materia 10001 (Soins): level 4 at most, 300 / 750 / 1200 AP per level; the entry is at level 2, 500 AP.
        for (l, a) in [
            (Some(0), None),
            (Some(5), None),
            (None, Some(-1)),
            (None, Some(751)),
            (Some(1), None),
            (Some(4), Some(1201)),
            (Some(1), Some(301)),
        ] {
            assert_eq!(
                set_materia(&s, 5, l, a).unwrap_err().code,
                "out_of_range",
                "{l:?} {a:?}"
            );
        }
        assert!(set_materia(&s, 5, Some(1), Some(300)).is_ok());
        assert!(set_materia(&s, 5, None, Some(750)).is_ok());
        assert_eq!(
            set_materia(&s, 6, Some(2), None).unwrap_err().code,
            "materia_not_found"
        );
        assert_eq!(
            set_materia(&s, 1000, Some(2), None).unwrap_err().code,
            "materia_not_found"
        );
        assert_eq!(
            set_materia(&s, 5, None, None).unwrap_err().code,
            "edit_failed"
        );
        assert_eq!(s.to_bytes(), img.as_slice());
    }

    #[test]
    fn restoring_values_gives_identical_bytes() {
        let img = image(true);
        let s = SaveFile::from_bytes(img.clone()).unwrap();
        let a = set_materia(&s, 5, Some(4), Some(1200)).unwrap();
        let b = set_materia(&a, 5, Some(2), Some(500)).unwrap();
        assert_eq!(b.to_bytes(), img.as_slice());
    }

    // ---- add / remove ----

    const WEAPONS: usize = 0xF18;
    const WEAPON_SOCKETS: usize = 0x4_0F28;
    const PROTECTION: usize = 0x4_0DA8;
    const SUMMONS: usize = 0x4_4EAC;
    const NOW: u32 = 1_797_637_169;

    fn starts_of(s: &SaveFile) -> Vec<usize> {
        globals_of(s)
    }

    fn set_entry(img: &mut [u8], st: usize, m: usize, owner: u8, present: u8, id: i32, uid: i32) {
        let e = st + MATERIA + m * ENTRY_LEN;
        put(img, e, &[1, owner, present, 0]);
        put(img, e + 4, &id.to_le_bytes());
        put(img, e + 0x10, &NOW.to_le_bytes());
        put(img, e + 0x18, &uid.to_le_bytes());
    }

    /// Slot whose table is the never-used pattern everywhere except: 0 equipped (weapon 0,
    /// socket 0), 1 free, 2 free summon, 3 in a protection sheet, 4 in a summon slot, 5 owned by
    /// Barret, 6 zeroed by the game, 7 residual (not present, uid 50).
    fn add_image(mirror: bool) -> Vec<u8> {
        let mut img = crate::fixtures::consistent_slot();
        let s = SaveFile::from_bytes(img.clone()).unwrap();
        for (i, &st) in starts_of(&s).iter().enumerate() {
            if i > 0 && !mirror {
                continue;
            }
            for m in 0..MATERIA_COUNT {
                put(&mut img, st + MATERIA + m * ENTRY_LEN, &PRISTINE);
            }
            for k in 0..8 {
                let neg = (-1_i32).to_le_bytes();
                put(&mut img, st + PROTECTION + k * 0x30 + 0x10 + 4 * k, &neg);
                put(&mut img, st + SUMMONS + 4 * k, &neg);
                for p in 0..8 {
                    put(&mut img, st + PROTECTION + k * 0x30 + 0x10 + 4 * p, &neg);
                    put(&mut img, st + WEAPON_SOCKETS + 0x10 + 4 * p, &neg);
                }
            }
            put(&mut img, st + WEAPONS, &1001_i32.to_le_bytes());
            put(&mut img, st + WEAPONS + 4, &8_i32.to_le_bytes());
            put(&mut img, st + WEAPON_SOCKETS + 0x10, &0_i32.to_le_bytes());
            put(&mut img, st + PROTECTION + 0x10, &3_i32.to_le_bytes());
            put(&mut img, st + SUMMONS, &4_i32.to_le_bytes());
            set_entry(&mut img, st, 0, 0, 1, 10_001, 1);
            set_entry(&mut img, st, 1, 9, 1, 10_002, 2);
            set_entry(&mut img, st, 2, 9, 1, 14_005, 3);
            set_entry(&mut img, st, 3, 9, 1, 13_001, 4);
            set_entry(&mut img, st, 4, 9, 1, 13_002, 5);
            set_entry(&mut img, st, 5, 1, 1, 12_001, 6);
            put(&mut img, st + MATERIA + 6 * ENTRY_LEN, &[0; ENTRY_LEN]);
            set_entry(&mut img, st, 7, 9, 0, 11_001, 50);
        }
        img
    }

    fn present(s: &SaveFile) -> Vec<(usize, i32)> {
        s.slot()
            .unwrap()
            .materia
            .iter()
            .map(|m| (m.slot, m.item_id.0))
            .collect()
    }

    #[test]
    fn add_takes_the_first_never_used_entry_with_a_fresh_pattern() {
        let img = add_image(true);
        let s = SaveFile::from_bytes(img.clone()).unwrap();
        let out = add_materia(&s, 10_004, NOW + 5).unwrap();
        assert!(present(&out).contains(&(8, 10_004)));
        let mut want = [0u8; ENTRY_LEN];
        want[..4].copy_from_slice(&[1, 9, 1, 0]);
        want[4..8].copy_from_slice(&10_004_i32.to_le_bytes());
        want[0x10..0x14].copy_from_slice(&(NOW + 5).to_le_bytes());
        // 51 = one above the residual entry's number.
        want[0x18..0x1C].copy_from_slice(&51_i32.to_le_bytes());
        let starts = starts_of(&s);
        let changed = diff(&img, out.to_bytes());
        for &st in &starts {
            let e = st + MATERIA + 8 * ENTRY_LEN;
            assert_eq!(&out.to_bytes()[e..e + ENTRY_LEN], &want);
            assert!(
                changed
                    .iter()
                    .filter(|&&c| (e..e + ENTRY_LEN).contains(&c))
                    .count()
                    > 0
            );
        }
        // Only the entry of each copy changed.
        let allowed: Vec<usize> = starts
            .iter()
            .flat_map(|&st| st + MATERIA + 8 * ENTRY_LEN..st + MATERIA + 9 * ENTRY_LEN)
            .collect();
        assert!(changed.iter().all(|c| allowed.contains(c)), "{changed:x?}");
        assert_eq!(out.to_bytes().len(), img.len());
        let m = out
            .slot()
            .unwrap()
            .materia
            .into_iter()
            .find(|m| m.slot == 8)
            .unwrap();
        assert_eq!((m.level, m.ap, m.owner.raw()), (1, 0, 9));
    }

    /// Expected image after removing the entries `slots` of an image: those 32 bytes become zeros
    /// in every global block, nothing else changes.
    fn zeroed(img: &[u8], starts: &[usize], slots: &[usize]) -> Vec<u8> {
        let mut want = img.to_vec();
        for &st in starts {
            for &m in slots {
                put(&mut want, st + MATERIA + m * ENTRY_LEN, &ZEROED);
            }
        }
        want
    }

    #[test]
    fn add_then_remove_leaves_32_zero_bytes_in_the_entry_and_nothing_else() {
        for mirror in [false, true] {
            let img = add_image(mirror);
            let s = SaveFile::from_bytes(img.clone()).unwrap();
            let starts: Vec<usize> = starts_of(&s)
                .into_iter()
                .take(if mirror { 99 } else { 1 })
                .collect();
            let a = add_materia(&s, 13_005, NOW).unwrap();
            let b = remove_materia(&a, 8).unwrap();
            // The entry was a never-used one; it is now what the game writes for a sold materia.
            assert_eq!(b.to_bytes(), zeroed(&img, &starts, &[8]).as_slice());
            let changed = diff(&img, b.to_bytes());
            let allowed: Vec<usize> = starts
                .iter()
                .flat_map(|&st| st + MATERIA + 8 * ENTRY_LEN..st + MATERIA + 9 * ENTRY_LEN)
                .collect();
            assert!(changed.iter().all(|c| allowed.contains(c)), "{changed:x?}");
            assert_eq!(
                &b.to_bytes()[G + MATERIA + 8 * ENTRY_LEN..][..ENTRY_LEN],
                &ZEROED
            );
            // The zeroed entry is free again: the next add takes the next never-used one (9),
            // duplicates of a non-summon id are fine, and each gets its own number.
            let c = add_materia(&b, 13_005, NOW).unwrap();
            let d = add_materia(&c, 13_005, NOW).unwrap();
            assert!(present(&d).contains(&(9, 13_005)) && present(&d).contains(&(10, 13_005)));
            let back = remove_materia(&remove_materia(&d, 10).unwrap(), 9).unwrap();
            assert_eq!(
                back.to_bytes(),
                zeroed(&img, &starts, &[8, 9, 10]).as_slice()
            );
        }
    }

    #[test]
    fn add_takes_a_zeroed_entry_only_when_no_never_used_one_is_left() {
        let img = add_image(false);
        // Every never-used entry from 8 on becomes a present materia: left are 6 (zeroed by the
        // game) and 7 (residual, never reused).
        let mut full = img.clone();
        for m in 8..MATERIA_COUNT {
            set_entry(
                &mut full,
                G,
                m,
                9,
                1,
                13_001,
                1000 + i32::try_from(m).unwrap(),
            );
        }
        let s = SaveFile::from_bytes(full.clone()).unwrap();
        let out = add_materia(&s, 10_004, NOW).unwrap();
        assert!(present(&out).contains(&(6, 10_004)));
        let e = G + MATERIA + 7 * ENTRY_LEN;
        assert_eq!(&out.to_bytes()[e..e + ENTRY_LEN], &full[e..e + ENTRY_LEN]);
        // The number is above every number of the table, residual entries and the new ones included.
        let m = out
            .slot()
            .unwrap()
            .materia
            .into_iter()
            .find(|m| m.slot == 6)
            .unwrap();
        assert_eq!((m.level, m.ap, m.owner.raw()), (1, 0, 9));
        let uid = &out.to_bytes()[G + MATERIA + 6 * ENTRY_LEN + 0x18..][..4];
        assert_eq!(i32::from_le_bytes(uid.try_into().unwrap()), 1000 + 999 + 1);
        // Same with the zeroed entry gone as well: nothing is free.
        let mut none = full;
        set_entry(&mut none, G, 6, 9, 1, 13_001, 5000);
        let s = SaveFile::from_bytes(none).unwrap();
        assert_eq!(
            add_materia(&s, 10_004, NOW).unwrap_err().code,
            "materia_table_full"
        );
    }

    #[test]
    fn limits_table_is_consistent_and_covers_every_addable_id() {
        for id in (10_001..=14_010).chain(13_017..=13_017) {
            let Some(l) = limits(id) else {
                assert!(!is_addable(id), "{id}");
                continue;
            };
            assert!((1..=5).contains(&l.max), "{id}");
            assert_eq!(l.ap.len(), usize::try_from(l.max - 1).unwrap(), "{id}");
            assert!(
                l.ap.windows(2).all(|w| w[0] < w[1]) && l.ap.iter().all(|&a| a > 0),
                "{id}"
            );
        }
        assert!(
            (10_001..=14_010)
                .filter(|&i| is_addable(i))
                .all(|i| limits(i).is_some())
        );
        assert!(limits(13_017).is_some() && limits(10_000).is_none());
        // Spot checks of the analyst's table.
        assert_eq!(
            limits(10_012).map(|l| (l.max, l.ap.clone())),
            Some((2, vec![1200]))
        );
        assert_eq!(
            limits(12_004).map(|l| (l.max, l.ap.clone())),
            Some((5, vec![50, 150, 450, 1350]))
        );
        assert_eq!(
            limits(14_003).map(|l| (l.max, l.ap.clone())),
            Some((1, vec![]))
        );
        assert!(check_pair(14_003, 1, 0).is_ok() && check_pair(14_003, 1, 1).is_err());
        assert!(check_pair(10_001, 4, 1200).is_ok() && check_pair(10_001, 4, 1201).is_err());
        assert!(check_pair(10_001, 2, 750).is_ok() && check_pair(10_001, 2, 751).is_err());
        assert!(check_pair(10_000, 1, 0).is_err());
    }

    #[test]
    fn add_refuses_unknown_ids_summon_duplicates_and_a_full_table() {
        let img = add_image(false);
        let s = SaveFile::from_bytes(img.clone()).unwrap();
        for id in [0, 5, 13_017, 10_000, 14_011, 15_001, -1] {
            assert_eq!(
                add_materia(&s, id, NOW).unwrap_err().code,
                "materia_not_addable",
                "{id}"
            );
        }
        assert_eq!(
            add_materia(&s, 14_005, NOW).unwrap_err().code,
            "materia_exists"
        );
        let other = add_materia(&s, 14_006, NOW).unwrap();
        assert_eq!(
            add_materia(&other, 14_006, NOW).unwrap_err().code,
            "materia_exists"
        );
        assert_eq!(s.to_bytes(), img.as_slice());
        // Table without any free entry (6 was zeroed by the game; 7 is residual).
        let mut full = img.clone();
        for m in (8..MATERIA_COUNT).chain([6]) {
            set_entry(
                &mut full,
                G,
                m,
                9,
                1,
                13_001,
                1000 + i32::try_from(m).unwrap(),
            );
        }
        let f = SaveFile::from_bytes(full).unwrap();
        assert_eq!(
            add_materia(&f, 10_001, NOW).unwrap_err().code,
            "materia_table_full"
        );
    }

    #[test]
    fn remove_refuses_used_owned_and_absent_materia() {
        let img = add_image(false);
        let s = SaveFile::from_bytes(img.clone()).unwrap();
        for m in [0, 3, 4, 5] {
            assert_eq!(
                remove_materia(&s, m).unwrap_err().code,
                "materia_in_use",
                "{m}"
            );
        }
        for m in [6, 7, 8, 1000, 5000] {
            assert_eq!(
                remove_materia(&s, m).unwrap_err().code,
                "materia_not_found",
                "{m}"
            );
        }
        // A free materia, even a summon one, can go; the table is not compacted.
        let out = remove_materia(&remove_materia(&s, 1).unwrap(), 2).unwrap();
        assert_eq!(
            present(&out).iter().map(|p| p.0).collect::<Vec<_>>(),
            [0, 3, 4, 5]
        );
        let e = G + MATERIA + ENTRY_LEN;
        assert_eq!(&out.to_bytes()[e..e + ENTRY_LEN], &ZEROED);
    }

    #[test]
    fn earlier_state_with_a_different_entry_is_left_alone() {
        let img = add_image(true);
        let s = SaveFile::from_bytes(img.clone()).unwrap();
        let starts = starts_of(&s);
        // Block 19 already holds something else at the first never-used slot (8): not touched.
        let mut other = img.clone();
        put(
            &mut other,
            starts[1] + MATERIA + 8 * ENTRY_LEN + 0x1C,
            &1_i32.to_le_bytes(),
        );
        let o = SaveFile::from_bytes(other.clone()).unwrap();
        let a = add_materia(&o, 10_001, NOW).unwrap();
        let e = starts[1] + MATERIA + 8 * ENTRY_LEN;
        assert_eq!(&a.to_bytes()[e..e + ENTRY_LEN], &other[e..e + ENTRY_LEN]);
        let e0 = starts[0] + MATERIA + 8 * ENTRY_LEN;
        assert_eq!(a.to_bytes()[e0 + 1], 9);
        // Same for a remove whose entry differs in block 19.
        let mut other = img.clone();
        put(
            &mut other,
            starts[1] + MATERIA + ENTRY_LEN + 8,
            &7_i32.to_le_bytes(),
        );
        let o = SaveFile::from_bytes(other.clone()).unwrap();
        let r = remove_materia(&o, 1).unwrap();
        let e = starts[1] + MATERIA + ENTRY_LEN;
        assert_eq!(&r.to_bytes()[e..e + ENTRY_LEN], &other[e..e + ENTRY_LEN]);
        assert_eq!(
            &r.to_bytes()[starts[0] + MATERIA + ENTRY_LEN..][..ENTRY_LEN],
            &ZEROED
        );
    }

    /// On the real saves: add then remove changes only the entry (it ends as 32 zeros), and the
    /// added materia is a plain level 1 materia without owner. Also checks that the limits table
    /// contradicts no present materia of the samples.
    #[test]
    fn real_saves_round_trip_when_samples_are_present() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../samples");
        let Ok(rd) = std::fs::read_dir(dir.join("community")) else {
            eprintln!("samples/ absent: test skipped");
            return;
        };
        for f in rd
            .flatten()
            .map(|f| f.path())
            .chain([dir.join("ff7remake000.sav")])
        {
            let Ok(s) = SaveFile::read(&f) else { continue };
            let before = s.slot().unwrap();
            let a = add_materia(&s, 10_004, NOW).unwrap();
            let after = a.slot().unwrap();
            assert_eq!(after.materia.len(), before.materia.len() + 1);
            assert_eq!(after.check(), before.check());
            let slot = after
                .materia
                .iter()
                .find(|m| !before.materia.iter().any(|b| b.slot == m.slot))
                .unwrap()
                .slot;
            let b = remove_materia(&a, slot).unwrap();
            let allowed: Vec<usize> = starts_of(&s)
                .iter()
                .flat_map(|&st| {
                    st + MATERIA + slot * ENTRY_LEN..st + MATERIA + (slot + 1) * ENTRY_LEN
                })
                .collect();
            let changed = diff(s.to_bytes(), b.to_bytes());
            assert!(changed.iter().all(|c| allowed.contains(c)), "{changed:x?}");
            let e = starts_of(&s)[0] + MATERIA + slot * ENTRY_LEN;
            assert_eq!(&b.to_bytes()[e..e + ENTRY_LEN], &ZEROED);
            for m in &before.materia {
                assert!(
                    check_pair(m.item_id.0, i32::from(m.level), m.ap).is_ok(),
                    "{} {m:?}",
                    f.display()
                );
            }
        }
    }
}
