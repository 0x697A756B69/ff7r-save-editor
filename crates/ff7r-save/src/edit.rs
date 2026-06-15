//! Typed, in-place edits of a slot save: gil and item quantities.
//!
//! Only the 4 bytes of the quantity field are rewritten; every other byte of the file is kept.
//! Spec 05 (Q1) does not say which copy of the global block the game reads. Block 19 is an
//! earlier state of the game, not a mirror of block 0 (spec 00 section 5), so an edit always
//! goes to block 0 and is applied to block 19 only if that block held the same value before
//! the edit (the case of a save just written, which is what the in-game test used); otherwise
//! block 19 is left untouched. The chapter blocks hold no inventory and are never touched.

use std::ops::{Range, RangeInclusive};

use crate::blocks::{Content, FileKind, Tag};
use crate::error::SaveError;
use crate::ids::ItemId;
use crate::model::GIL_ITEM_ID;
use crate::save::SaveFile;

/// Accepted gil values. The real maximum is unknown (spec Q3): 9,999,999 is a conservative
/// guess, TO BE CONFIRMED in game.
pub const GIL_RANGE: RangeInclusive<i32> = 0..=9_999_999;
/// Accepted quantities for other items. The real maximum is unknown (spec Q5): 99 is a
/// conservative guess, TO BE CONFIRMED in game. Zero is refused (the entry would stay in the
/// table with no quantity); 1 is the minimum.
pub const QUANTITY_RANGE: RangeInclusive<i32> = 1..=99;

const INVENTORY: usize = 0x3_4DA8;
const INVENTORY_LEN: usize = 0x18;
const INVENTORY_COUNT: usize = 0x800;

/// Why an edit was refused.
#[derive(Debug, thiserror::Error)]
pub enum EditError {
    /// The value is outside the accepted range.
    #[error("value {value} is outside the accepted range {min}..={max}")]
    OutOfRange {
        /// Requested value.
        value: i32,
        /// Lowest accepted value.
        min: i32,
        /// Highest accepted value.
        max: i32,
    },
    /// The file is a settings file or has an unknown layout/version (read-only).
    #[error("the save is not an editable slot file")]
    NotEditable,
    /// The item has no entry in the inventory of the given block.
    #[error("item {item} has no inventory entry in block {block}")]
    ItemNotFound {
        /// Item id.
        item: i32,
        /// Block position in the chain.
        block: usize,
    },
    /// Gil must be edited with `set_gil`, other items with `set_item_quantity`.
    #[error("use set_gil for gil")]
    UseSetGil,
    /// Reading back the edited bytes did not give the requested value (never expected).
    #[error("the edited file does not read back as requested")]
    ReadBack,
    /// Underlying save error.
    #[error(transparent)]
    Save(#[from] SaveError),
}

/// Absolute offsets of the global blocks' bodies (block 0 and its copy).
fn global_bodies(save: &SaveFile) -> Vec<(usize, usize)> {
    save.blocks()
        .iter()
        .enumerate()
        .filter(|(_, b)| matches!(b.content, Content::Filled { tag: Tag::Resd, .. }))
        .filter_map(|(i, b)| Some((i, b.body_range()?.start)))
        .collect()
}

/// Absolute range of the quantity field of the entry holding `item` in a global block.
fn quantity_field(
    save: &SaveFile,
    block: usize,
    body_start: usize,
    item: ItemId,
) -> Result<Range<usize>, EditError> {
    let not_found = || EditError::ItemNotFound {
        item: item.0,
        block,
    };
    let body = save.body(block).ok_or_else(not_found)?;
    for slot in 0..INVENTORY_COUNT {
        let entry = INVENTORY
            .checked_add(slot.checked_mul(INVENTORY_LEN).ok_or_else(not_found)?)
            .ok_or_else(not_found)?;
        let id_at = entry.checked_add(8).ok_or_else(not_found)?;
        if crate::bytes::i32_at(body, id_at) == Some(item.0) {
            let start = body_start
                .checked_add(entry)
                .and_then(|s| s.checked_add(0xC))
                .ok_or_else(not_found)?;
            return Ok(start..start.checked_add(4).ok_or_else(not_found)?);
        }
    }
    Err(not_found())
}

fn check_range(value: i32, range: &RangeInclusive<i32>) -> Result<(), EditError> {
    if range.contains(&value) {
        Ok(())
    } else {
        Err(EditError::OutOfRange {
            value,
            min: *range.start(),
            max: *range.end(),
        })
    }
}

impl SaveFile {
    /// Sets the quantity of `item` in block 0 and, if it held the same value, in block 19;
    /// returns the 4-byte ranges written (the first one is always block 0).
    fn set_quantity(
        &mut self,
        item: ItemId,
        value: i32,
        range: &RangeInclusive<i32>,
    ) -> Result<Vec<Range<usize>>, EditError> {
        check_range(value, range)?;
        if self.kind() != FileKind::Slot || !self.is_writable() {
            return Err(EditError::NotEditable);
        }
        let globals = global_bodies(self);
        let Some((&(first, first_start), others)) = globals.split_first() else {
            return Err(EditError::NotEditable);
        };
        let primary = quantity_field(self, first, first_start, item)?;
        let before = crate::bytes::i32_at(self.to_bytes(), primary.start);
        let mut fields = vec![primary];
        // Block 19 is an earlier state, not a mirror (spec 00 section 5, 04 section 3): it is
        // only edited where it held the same value as block 0.
        for &(block, start) in others {
            let Ok(f) = quantity_field(self, block, start, item) else {
                continue;
            };
            if crate::bytes::i32_at(self.to_bytes(), f.start) == before {
                fields.push(f);
            }
        }
        let mut bytes = self.to_bytes().to_vec();
        for f in &fields {
            bytes
                .get_mut(f.clone())
                .ok_or(SaveError::OutOfBounds { offset: f.start })?
                .copy_from_slice(&value.to_le_bytes());
        }
        let edited = SaveFile::from_bytes(bytes)?;
        let quantity_of = |s: &SaveFile| {
            s.slot().ok().and_then(|d| {
                d.inventory
                    .iter()
                    .find(|e| e.item_id == item)
                    .map(|e| e.quantity)
            })
        };
        if quantity_of(&edited) != Some(value) {
            return Err(EditError::ReadBack);
        }
        *self = edited;
        Ok(fields)
    }

    /// Sets the gil (inventory entry with item id 20) in block 0, and in block 19 if it held
    /// the same gil (see the module docs).
    ///
    /// Accepted values: [`GIL_RANGE`]. Returns the absolute byte ranges that were written.
    ///
    /// # Errors
    /// [`EditError`]; the save is left unchanged on error.
    pub fn set_gil(&mut self, value: i32) -> Result<Vec<Range<usize>>, EditError> {
        self.set_quantity(GIL_ITEM_ID, value, &GIL_RANGE)
    }

    /// Sets the quantity of a non-gil item in block 0, and in block 19 if it held the same
    /// quantity (see the module docs).
    ///
    /// Accepted values: [`QUANTITY_RANGE`]. Returns the absolute byte ranges that were written.
    ///
    /// # Errors
    /// [`EditError`]; the save is left unchanged on error.
    pub fn set_item_quantity(
        &mut self,
        item: ItemId,
        value: i32,
    ) -> Result<Vec<Range<usize>>, EditError> {
        if item == GIL_ITEM_ID {
            return Err(EditError::UseSetGil);
        }
        self.set_quantity(item, value, &QUANTITY_RANGE)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutil as t;

    fn save() -> SaveFile {
        SaveFile::from_bytes(t::consistent_slot()).unwrap()
    }

    fn diff_offsets(a: &[u8], b: &[u8]) -> Vec<usize> {
        assert_eq!(a.len(), b.len());
        (0..a.len()).filter(|&i| a[i] != b[i]).collect()
    }

    #[test]
    fn set_gil_changes_only_the_gil_bytes_in_both_copies() {
        let orig = t::consistent_slot();
        let mut s = save();
        let ranges = s.set_gil(1_234_567).unwrap();
        let b19 = t::block19_offset(&orig) + 0x28;
        let expect = [t::G + t::INV + 0xC, b19 + t::INV + 0xC];
        assert_eq!(ranges, expect.iter().map(|&o| o..o + 4).collect::<Vec<_>>());
        assert_eq!(s.slot().unwrap().gil(), Some(1_234_567));
        let changed = diff_offsets(&orig, s.to_bytes());
        // 350 = 0x15E, 1_234_567 = 0x12D687: low 3 bytes differ at most; all inside the fields.
        assert!(!changed.is_empty());
        assert!(
            changed
                .iter()
                .all(|c| expect.iter().any(|&o| (o..o + 4).contains(c)))
        );
        let copy_body = &s.to_bytes()[b19..b19 + t::RESD_BODY];
        assert_eq!(copy_body, &s.to_bytes()[t::G..t::G + t::RESD_BODY]);
    }

    #[test]
    fn restoring_the_original_value_gives_identical_bytes() {
        let orig = t::consistent_slot();
        let mut s = save();
        s.set_gil(9_999_999).unwrap();
        assert_ne!(s.to_bytes(), orig.as_slice());
        s.set_gil(350).unwrap();
        assert_eq!(s.to_bytes(), orig.as_slice());
    }

    #[test]
    fn gil_bounds() {
        let mut s = save();
        for bad in [-1, 10_000_000, i32::MIN, i32::MAX] {
            assert!(matches!(s.set_gil(bad), Err(EditError::OutOfRange { .. })));
        }
        assert!(s.set_gil(0).is_ok());
        assert!(s.set_gil(9_999_999).is_ok());
        assert_eq!(s.slot().unwrap().gil(), Some(9_999_999));
    }

    #[test]
    fn failed_edit_leaves_save_unchanged() {
        let orig = t::consistent_slot();
        let mut s = save();
        assert!(s.set_gil(-5).is_err());
        assert!(s.set_item_quantity(ItemId(777), 5).is_err());
        assert_eq!(s.to_bytes(), orig.as_slice());
    }

    #[test]
    fn set_item_quantity_edits_other_item_only() {
        let orig = t::consistent_slot();
        let mut s = save();
        s.set_item_quantity(ItemId(1), 99).unwrap();
        let d = s.slot().unwrap();
        assert_eq!(d.gil(), Some(350));
        assert_eq!(
            d.inventory
                .iter()
                .find(|e| e.item_id == ItemId(1))
                .map(|e| e.quantity),
            Some(99)
        );
        let changed = diff_offsets(&orig, s.to_bytes());
        assert_eq!(changed.len(), 2);
        let b19 = t::block19_offset(&orig) + 0x28;
        assert_eq!(
            changed,
            [t::G + t::INV + 0x18 + 0xC, b19 + t::INV + 0x18 + 0xC]
        );
    }

    #[test]
    fn quantity_bounds_and_gil_redirect() {
        let mut s = save();
        for bad in [0, -1, 100] {
            assert!(matches!(
                s.set_item_quantity(ItemId(1), bad),
                Err(EditError::OutOfRange { .. })
            ));
        }
        assert!(matches!(
            s.set_item_quantity(GIL_ITEM_ID, 5),
            Err(EditError::UseSetGil)
        ));
    }

    #[test]
    fn refuses_settings_and_read_only_saves() {
        let mut st = SaveFile::from_bytes(t::settings()).unwrap();
        assert!(matches!(st.set_gil(1), Err(EditError::NotEditable)));
        let mut img = t::consistent_slot();
        t::put_i32(&mut img, 0x20, 99);
        let mut ro = SaveFile::from_bytes(img).unwrap();
        assert!(matches!(ro.set_gil(1), Err(EditError::NotEditable)));
    }

    #[test]
    fn earlier_state_block_with_another_value_is_left_alone() {
        let mut img = t::consistent_slot();
        let b19 = t::block19_offset(&img) + 0x28;
        t::put_i32(&mut img, b19 + t::INV + 0xC, 120); // earlier state: other gil
        let mut s = SaveFile::from_bytes(img.clone()).unwrap();
        let ranges = s.set_gil(777).unwrap();
        assert_eq!(ranges, vec![t::G + t::INV + 0xC..t::G + t::INV + 0x10]);
        let out = s.to_bytes();
        assert_eq!(&out[b19..b19 + t::RESD_BODY], &img[b19..b19 + t::RESD_BODY]);
        assert_eq!(s.slot().unwrap().gil(), Some(777));
    }

    #[test]
    fn missing_entry_in_the_earlier_state_is_not_an_error() {
        let mut img = t::consistent_slot();
        let b19 = t::block19_offset(&img) + 0x28;
        t::put_i32(&mut img, b19 + t::INV + 8, 5);
        let mut s = SaveFile::from_bytes(img.clone()).unwrap();
        assert_eq!(s.set_gil(1).unwrap().len(), 1);
        assert_eq!(
            &s.to_bytes()[b19..b19 + t::RESD_BODY],
            &img[b19..b19 + t::RESD_BODY]
        );
    }

    #[test]
    fn missing_entry_in_block_0_is_refused() {
        let mut img = t::consistent_slot();
        t::put_i32(&mut img, t::G + t::INV + 8, 5);
        let mut s = SaveFile::from_bytes(img.clone()).unwrap();
        assert!(matches!(
            s.set_gil(1),
            Err(EditError::ItemNotFound { block: 0, .. })
        ));
        assert_eq!(s.to_bytes(), img.as_slice());
    }

    use proptest::prelude::*;

    proptest! {
        #![proptest_config(ProptestConfig::with_cases(48))]

        /// Any accepted gil/quantity reads back, touches only the expected fields and survives
        /// the safe write path.
        #[test]
        fn valid_edits_read_back_and_touch_only_their_fields(
            gil in GIL_RANGE,
            qty in QUANTITY_RANGE,
            gil_first in any::<bool>(),
        ) {
            let orig = t::consistent_slot();
            let mut s = save();
            let mut fields = Vec::new();
            if gil_first {
                fields.extend(s.set_gil(gil).unwrap());
                fields.extend(s.set_item_quantity(ItemId(1), qty).unwrap());
            } else {
                fields.extend(s.set_item_quantity(ItemId(1), qty).unwrap());
                fields.extend(s.set_gil(gil).unwrap());
            }
            let d = s.slot().unwrap();
            prop_assert_eq!(d.gil(), Some(gil));
            prop_assert!(d.check().is_empty());
            for i in diff_offsets(&orig, s.to_bytes()) {
                prop_assert!(fields.iter().any(|f| f.contains(&i)));
            }
            let again = SaveFile::from_bytes(s.to_bytes().to_vec()).unwrap();
            prop_assert_eq!(again.to_bytes(), s.to_bytes());
        }

        /// Whatever bytes of the file are corrupted, an edit either fails or reads back.
        #[test]
        fn edits_on_corrupted_files_never_panic_and_read_back(
            edits in proptest::collection::vec((0..0x8F_F680usize, any::<u8>()), 0..12),
            gil in any::<i32>(),
        ) {
            let mut img = t::consistent_slot();
            for (i, b) in edits {
                img[i] = b;
            }
            let Ok(mut s) = SaveFile::from_bytes(img.clone()) else { return Ok(()); };
            if s.set_gil(gil).is_ok() {
                prop_assert_eq!(s.to_bytes().len(), img.len());
                prop_assert_eq!(s.slot().unwrap().gil(), Some(gil));
            } else {
                prop_assert_eq!(s.to_bytes(), img.as_slice());
            }
        }
    }
}
