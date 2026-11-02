//! Byte-level edit of one character sheet (level, HP, MP, experience) in the global block of a
//! slot save.
//!
//! Only the level byte (`+0x00`) and the i32 fields `hp_current` (`+0x10`), `hp_max` (`+0x14`),
//! `mp_current` (`+0x18`), `mp_max` (`+0x1C`) and `experience` (`+0x20`) of the sheet are
//! rewritten. Same policy as the materia edit: block 0 is always edited; the earlier-state
//! block 19 is edited only if it holds a byte-identical sheet (spec 04 section 3, Q1).
//! The ranges below are conservative (observed maxima, spec 05 Q31) and NOT VERIFIED in game.
//! No consistency between level and experience is enforced.

use std::ops::RangeInclusive;

use ff7r_save::{Content, FileKind, SaveFile, Tag};
use serde::Deserialize;

use crate::access::AppError;

/// Accepted levels: 1..=50 (the library's own validity range for an available character).
pub const LEVEL_RANGE: RangeInclusive<i32> = 1..=50;
/// Accepted maximum HP: 1..=9999 (highest value observed in the community saves).
pub const HP_MAX_RANGE: RangeInclusive<i32> = 1..=9_999;
/// Accepted maximum MP: 0..=152 (highest value observed in the community saves).
pub const MP_MAX_RANGE: RangeInclusive<i32> = 0..=152;
/// Accepted experience: 0..=1_503_489 (highest value observed in the community saves).
pub const EXPERIENCE_RANGE: RangeInclusive<i32> = 0..=1_503_489;

const SHEETS: usize = 0x008;
const SHEET_LEN: usize = 0x40;
const CHARACTER_COUNT: usize = 8;

/// Fields to change; `None` leaves a field untouched.
#[derive(Debug, Clone, Copy, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CharacterEdit {
    /// New level.
    pub level: Option<i32>,
    /// New current HP.
    pub hp_current: Option<i32>,
    /// New maximum HP.
    pub hp_max: Option<i32>,
    /// New current MP.
    pub mp_current: Option<i32>,
    /// New maximum MP.
    pub mp_max: Option<i32>,
    /// New experience.
    pub experience: Option<i32>,
}

fn out_of_range(r: &RangeInclusive<i32>) -> AppError {
    AppError::new("out_of_range", format!("{}..={}", r.start(), r.end()))
}

fn sheet_range(body_start: usize, id: usize) -> Option<std::ops::Range<usize>> {
    let s = body_start
        .checked_add(SHEETS)?
        .checked_add(id.checked_mul(SHEET_LEN)?)?;
    Some(s..s.checked_add(SHEET_LEN)?)
}

fn field(sheet: &[u8], off: usize) -> Option<i32> {
    let b = sheet.get(off..off.checked_add(4)?)?;
    Some(i32::from_le_bytes(b.try_into().ok()?))
}

/// Returns a copy of `save` with the given fields of character `id` changed.
///
/// # Errors
/// `out_of_range`, `not_editable`, `character_not_found` (id outside 0..=7),
/// `character_unavailable`, `edit_failed`; the input is unchanged.
pub fn set_character(
    save: &SaveFile,
    id: usize,
    edit: CharacterEdit,
) -> Result<SaveFile, AppError> {
    let CharacterEdit {
        level,
        hp_current,
        hp_max,
        mp_current,
        mp_max,
        experience,
    } = edit;
    if [level, hp_current, hp_max, mp_current, mp_max, experience]
        .iter()
        .all(Option::is_none)
    {
        return Err(AppError::new("edit_failed", "nothing to change"));
    }
    let non_negative = 0..=i32::MAX;
    let checks: [(Option<i32>, &RangeInclusive<i32>); 6] = [
        (level, &LEVEL_RANGE),
        (hp_current, &non_negative),
        (hp_max, &HP_MAX_RANGE),
        (mp_current, &non_negative),
        (mp_max, &MP_MAX_RANGE),
        (experience, &EXPERIENCE_RANGE),
    ];
    for (v, r) in checks {
        if v.is_some_and(|v| !r.contains(&v)) {
            return Err(out_of_range(r));
        }
    }
    if save.kind() != FileKind::Slot || !save.is_writable() {
        return Err(AppError::new("not_editable", "not an editable slot file"));
    }
    if id >= CHARACTER_COUNT {
        return Err(AppError::new("character_not_found", id.to_string()));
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
    let sheet_of = |start: usize| sheet_range(start, id).and_then(|r| bytes.get(r));
    let primary = sheet_of(first).ok_or_else(|| AppError::new("not_editable", "bad layout"))?;
    // Byte 1 is the availability flag.
    if primary.get(1).is_none_or(|&a| a == 0) {
        return Err(AppError::new("character_unavailable", id.to_string()));
    }
    // Resulting HP/MP must stay coherent: current <= max.
    let cur =
        |off: usize| field(primary, off).ok_or_else(|| AppError::new("edit_failed", "offset"));
    let new_hp_max = hp_max.map_or_else(|| cur(0x14), Ok)?;
    let new_hp = hp_current.map_or_else(|| cur(0x10), Ok)?;
    let new_mp_max = mp_max.map_or_else(|| cur(0x1C), Ok)?;
    let new_mp = mp_current.map_or_else(|| cur(0x18), Ok)?;
    if new_hp > new_hp_max {
        return Err(AppError::new(
            "out_of_range",
            format!("hp_current <= {new_hp_max}"),
        ));
    }
    if new_mp > new_mp_max {
        return Err(AppError::new(
            "out_of_range",
            format!("mp_current <= {new_mp_max}"),
        ));
    }
    let before = primary.to_vec();
    let mut targets = vec![first];
    targets.extend(
        others
            .iter()
            .copied()
            .filter(|&s| sheet_of(s) == Some(before.as_slice())),
    );
    let mut out = bytes.to_vec();
    for start in targets {
        let r = sheet_range(start, id).ok_or_else(|| AppError::new("edit_failed", "offset"))?;
        let e = out
            .get_mut(r)
            .ok_or_else(|| AppError::new("edit_failed", "offset"))?;
        if let (Some(v), Some(b)) = (level, e.get_mut(0)) {
            *b = u8::try_from(v).map_err(|_| out_of_range(&LEVEL_RANGE))?;
        }
        for (v, off) in [
            (hp_current, 0x10_usize),
            (hp_max, 0x14),
            (mp_current, 0x18),
            (mp_max, 0x1C),
            (experience, 0x20),
        ] {
            if let (Some(v), Some(f)) = (v, e.get_mut(off..off.saturating_add(4))) {
                f.copy_from_slice(&v.to_le_bytes());
            }
        }
    }
    let edited =
        SaveFile::from_bytes(out).map_err(|e| AppError::new("edit_failed", e.to_string()))?;
    let read = |s: &SaveFile| {
        s.slot().ok().and_then(|d| {
            d.characters
                .iter()
                .find(|c| usize::try_from(c.id.raw()) == Ok(id))
                .map(|c| {
                    (
                        [
                            i32::from(c.level),
                            c.hp_current,
                            c.hp_max,
                            c.mp_current,
                            c.mp_max,
                            c.experience,
                        ],
                        d.check(),
                    )
                })
        })
    };
    let (Some((old, issues0)), Some((got, issues1))) = (read(save), read(&edited)) else {
        return Err(AppError::new("edit_failed", "read back"));
    };
    let want = [level, hp_current, hp_max, mp_current, mp_max, experience]
        .iter()
        .zip(old)
        .map(|(n, o)| n.unwrap_or(o))
        .collect::<Vec<_>>();
    if got.as_slice() != want.as_slice() || issues0 != issues1 {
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

    fn starts(s: &SaveFile) -> Vec<usize> {
        s.blocks()
            .iter()
            .filter(|b| matches!(b.content, Content::Filled { tag: Tag::Resd, .. }))
            .filter_map(|b| b.body_range().map(|r| r.start))
            .collect()
    }

    /// Slot where character 1 is available (level 10, HP 100/200, MP 5/10, XP 500) in block 0
    /// and in block 19 if `mirror`; character 2 stays unavailable.
    fn image(mirror: bool) -> Vec<u8> {
        let mut img = ff7r_save::fixtures::consistent_slot();
        let s = SaveFile::from_bytes(img.clone()).unwrap();
        let st = starts(&s);
        assert_eq!(st[0], G);
        for (i, &b) in st.iter().enumerate() {
            if i > 0 && !mirror {
                continue;
            }
            let e = b + SHEETS + SHEET_LEN;
            put(&mut img, e, &[10, 1]);
            for (off, v) in [
                (0x10, 100_i32),
                (0x14, 200),
                (0x18, 5),
                (0x1C, 10),
                (0x20, 500),
            ] {
                put(&mut img, e + off, &v.to_le_bytes());
            }
        }
        img
    }

    fn row(s: &SaveFile, id: usize) -> [i32; 6] {
        let c = &s.slot().unwrap().characters[id];
        [
            i32::from(c.level),
            c.hp_current,
            c.hp_max,
            c.mp_current,
            c.mp_max,
            c.experience,
        ]
    }

    fn diff(a: &[u8], b: &[u8]) -> Vec<usize> {
        (0..a.len()).filter(|&i| a[i] != b[i]).collect()
    }

    fn all() -> CharacterEdit {
        CharacterEdit {
            level: Some(20),
            hp_current: Some(300),
            hp_max: Some(400),
            mp_current: Some(20),
            mp_max: Some(30),
            experience: Some(9000),
        }
    }

    #[test]
    fn edits_every_field_in_both_copies_and_nothing_else() {
        let img = image(true);
        let s = SaveFile::from_bytes(img.clone()).unwrap();
        let out = set_character(&s, 1, all()).unwrap();
        assert_eq!(row(&out, 1), [20, 300, 400, 20, 30, 9000]);
        let allowed: Vec<usize> = starts(&s)
            .iter()
            .map(|b| b + SHEETS + SHEET_LEN)
            .flat_map(|e| [e].into_iter().chain(e + 0x10..e + 0x24))
            .collect();
        let changed = diff(&img, out.to_bytes());
        assert!(changed.iter().all(|c| allowed.contains(c)), "{changed:x?}");
        let b19 = starts(&s)[1] + SHEETS + SHEET_LEN;
        assert!(changed.iter().any(|&c| c >= b19 && c < b19 + SHEET_LEN));
        assert_eq!(out.to_bytes().len(), img.len());
    }

    #[test]
    fn partial_edit_keeps_other_fields() {
        let s = SaveFile::from_bytes(image(false)).unwrap();
        let e = CharacterEdit {
            experience: Some(1),
            ..CharacterEdit::default()
        };
        assert_eq!(
            row(&set_character(&s, 1, e).unwrap(), 1),
            [10, 100, 200, 5, 10, 1]
        );
    }

    #[test]
    fn earlier_state_with_other_sheet_is_left_alone() {
        let img = image(true);
        let s = SaveFile::from_bytes(img.clone()).unwrap();
        let st = starts(&s);
        let mut img2 = img.clone();
        let b19 = st[1] + SHEETS + SHEET_LEN;
        put(&mut img2, b19 + 0x20, &7_i32.to_le_bytes());
        let s2 = SaveFile::from_bytes(img2.clone()).unwrap();
        let out = set_character(
            &s2,
            1,
            CharacterEdit {
                level: Some(11),
                ..CharacterEdit::default()
            },
        )
        .unwrap();
        assert_eq!(
            &out.to_bytes()[b19..b19 + SHEET_LEN],
            &img2[b19..b19 + SHEET_LEN]
        );
        assert_eq!(row(&out, 1)[0], 11);
    }

    #[test]
    fn refuses_bad_values_unavailable_characters_and_empty_requests() {
        let img = image(false);
        let s = SaveFile::from_bytes(img.clone()).unwrap();
        let one = |f: fn(&mut CharacterEdit)| {
            let mut e = CharacterEdit::default();
            f(&mut e);
            e
        };
        let bad = [
            one(|e| e.level = Some(0)),
            one(|e| e.level = Some(51)),
            one(|e| e.hp_current = Some(-1)),
            one(|e| e.hp_max = Some(0)),
            one(|e| e.hp_max = Some(10_000)),
            one(|e| e.mp_current = Some(-1)),
            one(|e| e.mp_max = Some(153)),
            one(|e| e.experience = Some(-1)),
            one(|e| e.experience = Some(1_503_490)),
            // current above (unchanged) max
            one(|e| e.hp_current = Some(201)),
            one(|e| e.mp_current = Some(11)),
            // max below (unchanged) current
            one(|e| e.hp_max = Some(99)),
            one(|e| e.mp_max = Some(4)),
        ];
        for e in bad {
            assert_eq!(
                set_character(&s, 1, e).unwrap_err().code,
                "out_of_range",
                "{e:?}"
            );
        }
        let ok = CharacterEdit {
            level: Some(5),
            ..CharacterEdit::default()
        };
        assert_eq!(
            set_character(&s, 2, ok).unwrap_err().code,
            "character_unavailable"
        );
        assert_eq!(
            set_character(&s, 8, ok).unwrap_err().code,
            "character_not_found"
        );
        assert_eq!(
            set_character(&s, 1, CharacterEdit::default())
                .unwrap_err()
                .code,
            "edit_failed"
        );
        assert_eq!(s.to_bytes(), img.as_slice());
    }

    #[test]
    fn restoring_values_gives_identical_bytes() {
        let img = image(true);
        let s = SaveFile::from_bytes(img.clone()).unwrap();
        let a = set_character(&s, 1, all()).unwrap();
        let back = CharacterEdit {
            level: Some(10),
            hp_current: Some(100),
            hp_max: Some(200),
            mp_current: Some(5),
            mp_max: Some(10),
            experience: Some(500),
        };
        // Lowering the maxima first would break `current <= max`: restore in one call.
        let b = set_character(&a, 1, back).unwrap();
        assert_eq!(b.to_bytes(), img.as_slice());
    }
}
