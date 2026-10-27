//! Byte-level edit of one materia (level and/or AP) in the global block of a slot save.
//!
//! Only the level byte (`+0x00`) and the AP field (`+0x08`, i32) of the entry are rewritten.
//! Same policy as the library's gil/quantity edits: block 0 is always edited; the earlier-state
//! block 19 is edited only if it holds a byte-identical entry (spec 04 section 3, Q1).
//! No AP threshold or per-materia maximum level is available (spec 05, Q5), so level and AP are
//! bounded independently and are not tied to each other: NOT VERIFIED in game.

use std::ops::RangeInclusive;

use ff7r_save::{Content, FileKind, SaveFile, Tag};

use crate::access::AppError;

/// Accepted levels: 1..=5 (highest level observed in the community saves; spec 04 section 2).
/// The real maximum per materia is unknown: NOT VERIFIED in game.
pub const LEVEL_RANGE: RangeInclusive<i32> = 1..=5;
/// Accepted AP: 0..=10000 (highest value observed; spec 02 A.10). NOT VERIFIED in game.
pub const AP_RANGE: RangeInclusive<i32> = 0..=10_000;

const MATERIA: usize = 0x1818;
const ENTRY_LEN: usize = 0x20;
const MATERIA_COUNT: usize = 1000;

fn out_of_range(r: &RangeInclusive<i32>) -> AppError {
    AppError::new("out_of_range", format!("{}..={}", r.start(), r.end()))
}

fn entry_range(body_start: usize, slot: usize) -> Option<std::ops::Range<usize>> {
    let s = body_start
        .checked_add(MATERIA)?
        .checked_add(slot.checked_mul(ENTRY_LEN)?)?;
    Some(s..s.checked_add(ENTRY_LEN)?)
}

/// Returns a copy of `save` with the level and/or AP of the present materia at table index
/// `slot` changed. `None` leaves a field untouched.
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
    if level.is_some_and(|v| !LEVEL_RANGE.contains(&v)) {
        return Err(out_of_range(&LEVEL_RANGE));
    }
    if ap.is_some_and(|v| !AP_RANGE.contains(&v)) {
        return Err(out_of_range(&AP_RANGE));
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
            *b = u8::try_from(v).map_err(|_| out_of_range(&LEVEL_RANGE))?;
        }
        if let (Some(v), Some(f)) = (ap, e.get_mut(8..12)) {
            f.copy_from_slice(&v.to_le_bytes());
        }
    }
    let edited = SaveFile::from_bytes(out).map_err(|e| AppError::new("edit_failed", e.to_string()))?;
    let read = |s: &SaveFile| {
        s.slot().ok().map(|d| {
            (
                d.materia.iter().find(|m| m.slot == slot).map(|m| (i32::from(m.level), m.ap)),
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

#[cfg(test)]
mod tests {
    use super::*;

    const G: usize = 0x28;

    fn put(img: &mut [u8], off: usize, v: &[u8]) {
        img[off..off + v.len()].copy_from_slice(v);
    }

    /// Synthetic slot with a materia at table index 5 in block 0 (and in block 19 if `mirror`).
    fn image(mirror: bool) -> Vec<u8> {
        let mut img = ff7r_save::fixtures::consistent_slot();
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
        let out = set_materia(&s, 5, Some(4), Some(1234)).unwrap();
        assert_eq!(row(&out), (4, 1234));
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
        put(&mut img2, starts[1] + MATERIA + 5 * ENTRY_LEN + 8, &7_i32.to_le_bytes());
        let s2 = SaveFile::from_bytes(img2.clone()).unwrap();
        let out = set_materia(&s2, 5, Some(5), None).unwrap();
        let b19 = starts[1] + MATERIA + 5 * ENTRY_LEN;
        assert_eq!(&out.to_bytes()[b19..b19 + ENTRY_LEN], &img2[b19..b19 + ENTRY_LEN]);
        assert_eq!(row(&out), (5, 500));
    }

    #[test]
    fn refuses_bad_values_absent_entries_and_empty_requests() {
        let img = image(false);
        let s = SaveFile::from_bytes(img.clone()).unwrap();
        for (l, a) in [(Some(0), None), (Some(6), None), (None, Some(-1)), (None, Some(10_001))] {
            assert_eq!(set_materia(&s, 5, l, a).unwrap_err().code, "out_of_range");
        }
        assert_eq!(set_materia(&s, 6, Some(2), None).unwrap_err().code, "materia_not_found");
        assert_eq!(set_materia(&s, 1000, Some(2), None).unwrap_err().code, "materia_not_found");
        assert_eq!(set_materia(&s, 5, None, None).unwrap_err().code, "edit_failed");
        assert_eq!(s.to_bytes(), img.as_slice());
    }

    #[test]
    fn restoring_values_gives_identical_bytes() {
        let img = image(true);
        let s = SaveFile::from_bytes(img.clone()).unwrap();
        let a = set_materia(&s, 5, Some(5), Some(10_000)).unwrap();
        let b = set_materia(&a, 5, Some(2), Some(500)).unwrap();
        assert_eq!(b.to_bytes(), img.as_slice());
    }
}
