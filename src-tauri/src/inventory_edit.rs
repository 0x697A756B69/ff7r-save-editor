//! Byte-level add / remove of one inventory entry (consumable, key item, music track).
//!
//! Layout and invariants seen in the 6 samples (spec 02 A.11, Q33): 2048 entries of 0x18 bytes;
//! a free entry is exactly `00*8 | ff ff ff ff | 00*12`; one entry per `item_id`; used entries
//! are contiguous from slot 0, in acquisition order, and are not sorted by id or category.
//! Hence: an add writes the first free slot (the end of the used run), and a remove frees the
//! entry and, when it was not the last one, moves the last used entry into the hole so that the
//! run stays contiguous. Equipment sheets point at inventory *indices* (spec 02 A.12), but only
//! at protections and accessories (categories 8 and 9), which are neither added, removed nor
//! moved here, so no reference needs to change.
//!
//! Same block policy as the other edits: block 0 is always edited; the earlier-state block 19
//! gets the same bytes only where every touched entry is byte-identical to block 0's before
//! the edit. NOT VERIFIED in game (spec 05, Q33).

use std::ops::RangeInclusive;

use ff7r_save::{Content, FileKind, ItemCategory, SaveFile, Tag};

use crate::access::AppError;

/// Accepted quantity when adding a consumable. Same guess as the quantity edit (spec Q5).
pub const CONSUMABLE_QUANTITY: RangeInclusive<i32> = 1..=99;

const INVENTORY: usize = 0x3_4DA8;
const ENTRY_LEN: usize = 0x18;
const ENTRY_COUNT: usize = 0x800;
const GIL: i32 = 20;
const MOOGLE_MEDAL: i32 = 118;

/// Raw categories handled here.
const CONSUMABLE: i32 = 0;
const KEY_ITEM: i32 = 2;
const MUSIC: i32 = 10;

/// Ids observed in samples with their category. Keep in sync with `ui/src/lib/edit.ts`
/// (`ADDABLE`). Unobserved ids and Intermission-only ids (34, 174..185, 500..565) are refused.
fn category_of(id: i32) -> Option<i32> {
    match id {
        1..=19 | 21 | 22 | 32 | 33 => Some(CONSUMABLE),
        100
        | 102..=104
        | 111
        | 115..=117
        | 119..=124
        | 126
        | 127
        | 132
        | 139..=144
        | 148..=173
        | 316..=383 => Some(KEY_ITEM),
        257
        | 258
        | 260..=262
        | 264..=268
        | 270
        | 272..=276
        | 278
        | 282..=289
        | 292
        | 295
        | 300..=303 => Some(MUSIC),
        _ => None,
    }
}

fn err(code: &'static str, detail: impl Into<String>) -> AppError {
    AppError::new(code, detail.into())
}

fn global_starts(save: &SaveFile) -> Vec<usize> {
    save.blocks()
        .iter()
        .filter(|b| matches!(b.content, Content::Filled { tag: Tag::Resd, .. }))
        .filter_map(|b| b.body_range().map(|r| r.start))
        .collect()
}

fn entry_range(body_start: usize, slot: usize) -> Option<std::ops::Range<usize>> {
    let s = body_start
        .checked_add(INVENTORY)?
        .checked_add(slot.checked_mul(ENTRY_LEN)?)?;
    Some(s..s.checked_add(ENTRY_LEN)?)
}

/// The exact bytes of a free entry.
fn free_entry() -> [u8; ENTRY_LEN] {
    let mut e = [0u8; ENTRY_LEN];
    e[8..12].copy_from_slice(&(-1_i32).to_le_bytes());
    e
}

fn used_entry(item: i32, quantity: i32, category: i32, acquired_at: u32) -> [u8; ENTRY_LEN] {
    let mut e = [0u8; ENTRY_LEN];
    e[0..4].copy_from_slice(&acquired_at.to_le_bytes());
    e[8..12].copy_from_slice(&item.to_le_bytes());
    e[12..16].copy_from_slice(&quantity.to_le_bytes());
    e[16..20].copy_from_slice(&category.to_le_bytes());
    e
}

fn id_of(entry: &[u8]) -> Option<i32> {
    Some(i32::from_le_bytes(entry.get(8..12)?.try_into().ok()?))
}

fn category_raw(entry: &[u8]) -> Option<i32> {
    Some(i32::from_le_bytes(entry.get(16..20)?.try_into().ok()?))
}

type Key = (i32, i32, i32, u32);

/// Comparable summary of the inventory (item, quantity, category, acquisition time), sorted.
fn summary(save: &SaveFile) -> Option<(Vec<Key>, usize)> {
    let d = save.slot().ok()?;
    let mut v: Vec<Key> = d
        .inventory
        .iter()
        .map(|e| (e.item_id.0, e.quantity, e.category.raw(), e.acquired_at))
        .collect();
    v.sort_unstable();
    Some((v, d.check().len()))
}

/// Applies `ops` (slot, new bytes) to block 0 and to every other global block whose entries at
/// those slots equal block 0's before the edit; verifies the result against `expected`.
fn apply_ops(
    save: &SaveFile,
    ops: &[(usize, [u8; ENTRY_LEN])],
    expected: Vec<Key>,
) -> Result<SaveFile, AppError> {
    let bad = || err("edit_failed", "offset");
    let starts = global_starts(save);
    let (&first, others) = starts
        .split_first()
        .ok_or_else(|| err("not_editable", "no global block"))?;
    let bytes = save.to_bytes();
    let at = |start: usize, slot: usize| {
        entry_range(start, slot)
            .and_then(|r| bytes.get(r))
            .ok_or_else(bad)
    };
    let mut targets = vec![first];
    for &s in others {
        let mut same = true;
        for &(slot, _) in ops {
            same &= at(s, slot)? == at(first, slot)?;
        }
        if same {
            targets.push(s);
        }
    }
    let mut out = bytes.to_vec();
    for start in targets {
        for (slot, new) in ops {
            let r = entry_range(start, *slot).ok_or_else(bad)?;
            out.get_mut(r).ok_or_else(bad)?.copy_from_slice(new);
        }
    }
    let edited = SaveFile::from_bytes(out).map_err(|e| err("edit_failed", e.to_string()))?;
    let (Some((_, issues_before)), Some((got, issues_after))) = (summary(save), summary(&edited))
    else {
        return Err(err("edit_failed", "read back"));
    };
    let mut expected = expected;
    expected.sort_unstable();
    if got != expected || issues_before != issues_after {
        return Err(err("edit_failed", "read back"));
    }
    Ok(edited)
}

fn check_editable(save: &SaveFile) -> Result<(), AppError> {
    if save.kind() != FileKind::Slot || !save.is_writable() {
        return Err(err("not_editable", "not an editable slot file"));
    }
    Ok(())
}

/// Entry bytes of block 0, one per slot.
fn block0_entries(save: &SaveFile) -> Result<Vec<[u8; ENTRY_LEN]>, AppError> {
    let first = *global_starts(save)
        .first()
        .ok_or_else(|| err("not_editable", "no global block"))?;
    let bytes = save.to_bytes();
    (0..ENTRY_COUNT)
        .map(|slot| {
            entry_range(first, slot)
                .and_then(|r| bytes.get(r))
                .and_then(|b| <[u8; ENTRY_LEN]>::try_from(b).ok())
                .ok_or_else(|| err("not_editable", "bad layout"))
        })
        .collect()
}

/// Returns a copy of `save` with a new entry for `item` in the first free slot. The category is
/// derived from the id (observed ids only). `acquired_at` is the Unix time to record.
///
/// Consumables take a quantity in [`CONSUMABLE_QUANTITY`]; key items and music tracks always 1.
///
/// # Errors
/// `use_set_gil`, `item_not_addable`, `item_exists`, `out_of_range`, `inventory_full`,
/// `not_editable`, `edit_failed`; the input is unchanged.
pub fn add_item(
    save: &SaveFile,
    item: i32,
    quantity: i32,
    acquired_at: u32,
) -> Result<SaveFile, AppError> {
    if item == GIL {
        return Err(err("use_set_gil", "gil is edited from the overview"));
    }
    let category = category_of(item).ok_or_else(|| err("item_not_addable", item.to_string()))?;
    let range = if category == CONSUMABLE {
        CONSUMABLE_QUANTITY
    } else {
        1..=1
    };
    if !range.contains(&quantity) {
        return Err(err(
            "out_of_range",
            format!("{}..={}", range.start(), range.end()),
        ));
    }
    check_editable(save)?;
    let entries = block0_entries(save)?;
    if entries.iter().any(|e| id_of(e) == Some(item)) {
        return Err(err("item_exists", item.to_string()));
    }
    let slot = entries
        .iter()
        .position(|e| id_of(e) == Some(-1))
        .ok_or_else(|| err("inventory_full", ENTRY_COUNT.to_string()))?;
    let (mut expected, _) = summary(save).ok_or_else(|| err("edit_failed", "read back"))?;
    expected.push((item, quantity, category, acquired_at));
    apply_ops(
        save,
        &[(slot, used_entry(item, quantity, category, acquired_at))],
        expected,
    )
}

/// Returns a copy of `save` without the entry at inventory index `slot` (consumable, key item
/// or music track only). The last used entry is moved into the freed slot so the used run stays
/// contiguous.
///
/// # Errors
/// `item_not_found`, `use_set_gil`, `not_removable`, `not_editable`, `edit_failed`; the input is
/// unchanged.
pub fn remove_item(save: &SaveFile, slot: usize) -> Result<SaveFile, AppError> {
    check_editable(save)?;
    let entries = block0_entries(save)?;
    let entry = entries
        .get(slot)
        .filter(|e| id_of(&e[..]) != Some(-1))
        .ok_or_else(|| err("item_not_found", slot.to_string()))?;
    let id = id_of(entry).ok_or_else(|| err("item_not_found", slot.to_string()))?;
    if id == GIL {
        return Err(err("use_set_gil", "gil cannot be removed"));
    }
    let cat = category_raw(entry);
    if id == MOOGLE_MEDAL || !matches!(cat, Some(CONSUMABLE | KEY_ITEM | MUSIC)) {
        return Err(err("not_removable", id.to_string()));
    }
    let (mut expected, _) = summary(save).ok_or_else(|| err("edit_failed", "read back"))?;
    let d = save.slot().map_err(|e| err("edit_failed", e.to_string()))?;
    let removed = d
        .inventory
        .iter()
        .find(|e| e.slot == slot)
        .map(|e| (e.item_id.0, e.quantity, e.category.raw(), e.acquired_at))
        .ok_or_else(|| err("edit_failed", "read back"))?;
    let at = expected
        .iter()
        .position(|k| *k == removed)
        .ok_or_else(|| err("edit_failed", "read back"))?;
    expected.remove(at);
    let last = entries
        .iter()
        .rposition(|e| id_of(e) != Some(-1))
        .unwrap_or(slot);
    let movable = last > slot
        && entries
            .get(last)
            .and_then(|e| category_raw(e))
            .is_some_and(|c| {
                !matches!(
                    ItemCategory::from_raw(c),
                    ItemCategory::Armor
                        | ItemCategory::Accessory
                        | ItemCategory::Currency
                        | ItemCategory::Unknown(_)
                )
            });
    let moved = entries.get(last).filter(|_| movable);
    let ops = match moved {
        Some(e) => vec![(slot, *e), (last, free_entry())],
        None => vec![(slot, free_entry())],
    };
    apply_ops(save, &ops, expected)
}

#[cfg(test)]
mod tests {
    use super::*;

    const G: usize = 0x28;
    const NOW: u32 = 1_797_637_169;

    fn fixture() -> Vec<u8> {
        ff7r_save::fixtures::consistent_slot()
    }

    fn save() -> SaveFile {
        SaveFile::from_bytes(fixture()).unwrap()
    }

    fn diff(a: &[u8], b: &[u8]) -> Vec<usize> {
        assert_eq!(a.len(), b.len());
        (0..a.len()).filter(|&i| a[i] != b[i]).collect()
    }

    fn b19() -> usize {
        global_starts(&save())[1]
    }

    fn entry_off(start: usize, slot: usize) -> usize {
        start + INVENTORY + slot * ENTRY_LEN
    }

    fn row(s: &SaveFile, id: i32) -> Option<(usize, i32, i32)> {
        s.slot()
            .unwrap()
            .inventory
            .iter()
            .find(|e| e.item_id.0 == id)
            .map(|e| (e.slot, e.quantity, e.category.raw()))
    }

    #[test]
    fn adds_each_category_in_the_first_free_slot_in_both_blocks() {
        let orig = fixture();
        let s = save();
        for (id, q, cat) in [(2, 7, 0), (100, 1, 2), (257, 1, 10)] {
            let out = add_item(&s, id, q, NOW).unwrap();
            assert_eq!(row(&out, id), Some((2, q, cat)));
            assert!(out.slot().unwrap().check().is_empty());
            let allowed: Vec<usize> = [G, b19()]
                .iter()
                .flat_map(|&st| entry_off(st, 2)..entry_off(st, 3))
                .collect();
            let changed = diff(&orig, out.to_bytes());
            assert!(!changed.is_empty() && changed.iter().all(|c| allowed.contains(c)));
            let again = SaveFile::from_bytes(out.to_bytes().to_vec()).unwrap();
            assert_eq!(again.to_bytes(), out.to_bytes());
            assert_eq!(out.slot().unwrap().gil(), Some(350));
        }
    }

    #[test]
    fn add_then_remove_restores_the_exact_bytes() {
        let orig = fixture();
        let s = save();
        let a = add_item(&s, 100, 1, NOW).unwrap();
        let b = add_item(&a, 5, 3, NOW).unwrap();
        assert_ne!(b.to_bytes(), orig.as_slice());
        let c = remove_item(&b, 3).unwrap();
        let d = remove_item(&c, 2).unwrap();
        assert_eq!(d.to_bytes(), orig.as_slice());
    }

    #[test]
    fn remove_in_the_middle_moves_the_last_entry_into_the_hole() {
        let s = add_item(
            &add_item(&add_item(&save(), 100, 1, NOW).unwrap(), 5, 3, NOW).unwrap(),
            257,
            1,
            NOW,
        )
        .unwrap();
        let out = remove_item(&s, 1).unwrap(); // Potion, with 3 entries after it
        assert_eq!(row(&out, 1), None);
        assert_eq!(row(&out, 257), Some((1, 1, 10)));
        let d = out.slot().unwrap();
        let slots: Vec<usize> = d.inventory.iter().map(|e| e.slot).collect();
        assert_eq!(slots, vec![0, 1, 2, 3]); // contiguous
        assert_eq!(d.gil(), Some(350));
        let free = free_entry();
        let o = entry_off(G, 4);
        assert_eq!(&out.to_bytes()[o..o + ENTRY_LEN], &free);
    }

    #[test]
    fn rejects_bad_requests_and_leaves_the_save_alone() {
        let orig = fixture();
        let s = save();
        let code = |r: Result<SaveFile, AppError>| r.unwrap_err().code;
        assert_eq!(code(add_item(&s, 1, 5, NOW)), "item_exists");
        assert_eq!(code(add_item(&s, 20, 5, NOW)), "use_set_gil");
        assert_eq!(code(add_item(&s, 118, 1, NOW)), "item_not_addable");
        assert_eq!(code(add_item(&s, 9001, 1, NOW)), "item_not_addable");
        assert_eq!(code(add_item(&s, 777, 1, NOW)), "item_not_addable");
        assert_eq!(code(add_item(&s, 2, 0, NOW)), "out_of_range");
        assert_eq!(code(add_item(&s, 2, 100, NOW)), "out_of_range");
        assert_eq!(code(add_item(&s, 100, 2, NOW)), "out_of_range");
        assert_eq!(code(add_item(&s, 257, 0, NOW)), "out_of_range");
        assert_eq!(code(remove_item(&s, 0)), "use_set_gil");
        assert_eq!(code(remove_item(&s, 2)), "item_not_found");
        assert_eq!(code(remove_item(&s, 5000)), "item_not_found");
        assert_eq!(s.to_bytes(), orig.as_slice());
    }

    #[test]
    fn refuses_protections_and_medals_on_remove() {
        let mut img = fixture();
        let put = |img: &mut Vec<u8>, slot: usize, id: i32, cat: i32| {
            let e = entry_off(G, slot);
            img[e + 8..e + 12].copy_from_slice(&id.to_le_bytes());
            img[e + 0xC..e + 0x10].copy_from_slice(&1_i32.to_le_bytes());
            img[e + 0x10..e + 0x14].copy_from_slice(&cat.to_le_bytes());
        };
        put(&mut img, 2, 9001, 8);
        put(&mut img, 3, 118, 2);
        let s = SaveFile::from_bytes(img).unwrap();
        assert_eq!(remove_item(&s, 2).unwrap_err().code, "not_removable");
        assert_eq!(remove_item(&s, 3).unwrap_err().code, "not_removable");
    }

    #[test]
    fn a_zero_quantity_entry_can_be_removed_and_a_protection_at_the_end_is_not_moved() {
        let mut img = fixture();
        let e = entry_off(G, 1) + 0xC;
        img[e..e + 4].copy_from_slice(&0_i32.to_le_bytes());
        let p = entry_off(G, 2);
        img[p + 8..p + 12].copy_from_slice(&9001_i32.to_le_bytes());
        img[p + 0xC..p + 0x10].copy_from_slice(&1_i32.to_le_bytes());
        img[p + 0x10..p + 0x14].copy_from_slice(&8_i32.to_le_bytes());
        let s = SaveFile::from_bytes(img).unwrap();
        let out = remove_item(&s, 1).unwrap();
        assert_eq!(row(&out, 1), None);
        assert_eq!(row(&out, 9001), Some((2, 1, 8))); // not moved: it may be referenced
    }

    #[test]
    fn earlier_state_block_that_differs_is_left_alone() {
        let mut img = fixture();
        let s19 = b19();
        let e = entry_off(s19, 2);
        img[e + 8..e + 12].copy_from_slice(&6_i32.to_le_bytes()); // other item at slot 2 in block 19
        let s = SaveFile::from_bytes(img.clone()).unwrap();
        let out = add_item(&s, 100, 1, NOW).unwrap();
        assert_eq!(&out.to_bytes()[s19..s19 + 0x40], &img[s19..s19 + 0x40]);
        let b = entry_off(s19, 2);
        assert_eq!(&out.to_bytes()[b..b + ENTRY_LEN], &img[b..b + ENTRY_LEN]);
        assert_eq!(row(&out, 100), Some((2, 1, 2)));
    }

    #[test]
    fn full_inventory_is_refused() {
        let mut img = fixture();
        for slot in 0..ENTRY_COUNT {
            let e = entry_off(G, slot);
            if slot >= 2 {
                img[e + 8..e + 12].copy_from_slice(&(10_000 + slot as i32).to_le_bytes());
                img[e + 0x10..e + 0x14].copy_from_slice(&9_i32.to_le_bytes());
            }
        }
        let s = SaveFile::from_bytes(img).unwrap();
        assert_eq!(
            add_item(&s, 100, 1, NOW).unwrap_err().code,
            "inventory_full"
        );
    }

    #[test]
    fn refuses_read_only_saves() {
        let mut img = fixture();
        img[0x20..0x24].copy_from_slice(&99_i32.to_le_bytes());
        let st = SaveFile::from_bytes(img).unwrap();
        assert_eq!(add_item(&st, 100, 1, NOW).unwrap_err().code, "not_editable");
        assert_eq!(remove_item(&st, 1).unwrap_err().code, "not_editable");
    }

    #[test]
    fn every_listed_id_has_one_category_and_gil_is_not_listed() {
        assert_eq!(category_of(GIL), None);
        assert_eq!(category_of(MOOGLE_MEDAL), None);
        assert_eq!(category_of(31), None);
        assert_eq!(category_of(257), Some(MUSIC));
    }

    /// On the real saves: add a missing item then remove it (byte exact); remove a key item
    /// from the middle and check the run stays contiguous with no new consistency issue.
    #[test]
    fn real_saves_round_trip_when_samples_are_present() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../samples");
        let Ok(rd) = std::fs::read_dir(root.join("community")) else {
            eprintln!("samples/ absent: test skipped");
            return;
        };
        for f in rd.flatten() {
            let s = SaveFile::read(&f.path()).unwrap();
            let d = s.slot().unwrap();
            let Some(id) = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 100, 111]
                .into_iter()
                .find(|&i| !d.inventory.iter().any(|e| e.item_id.0 == i))
            else {
                continue;
            };
            let a = add_item(&s, id, 1, NOW).unwrap();
            let slot = a
                .slot()
                .unwrap()
                .inventory
                .iter()
                .find(|e| e.item_id.0 == id)
                .unwrap()
                .slot;
            assert_eq!(slot, d.inventory.len());
            assert_eq!(remove_item(&a, slot).unwrap().to_bytes(), s.to_bytes());
            let mid = d
                .inventory
                .iter()
                .find(|e| e.category == ItemCategory::KeyItem && e.item_id.0 != 118)
                .unwrap();
            let r = remove_item(&s, mid.slot).unwrap();
            let rd = r.slot().unwrap();
            assert_eq!(rd.inventory.len(), d.inventory.len() - 1);
            let last = d.inventory.last().unwrap();
            let movable = !matches!(last.category, ItemCategory::Armor | ItemCategory::Accessory);
            if movable || last.slot == mid.slot {
                assert!(rd.inventory.iter().enumerate().all(|(i, e)| e.slot == i));
            } else {
                // A protection/accessory at the end may be referenced by index: not moved, hole kept.
                assert!(rd.inventory.iter().any(|e| e.slot == last.slot));
            }
            assert_eq!(rd.check(), d.check());
        }
    }
}
