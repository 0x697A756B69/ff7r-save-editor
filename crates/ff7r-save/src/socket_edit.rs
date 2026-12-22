//! Byte-level edit of one weapon socket (place or remove a materia) in the global block of a
//! slot save.
//!
//! Scope is deliberately narrow: only a reference in an existing weapon socket sheet and the
//! `owner_character` byte of the one or two materia entries involved are written. No weapon
//! swap, no armor, no change of the number of sockets.
//!
//! Rules (spec 02 A.10-A.13, spec 05 Q21, Q22, Q29, Q32; NOT VERIFIED in game):
//! - a socket references an entry of the materia table by index; empty is -1;
//! - a position may be edited only if it is below the real socket capacity of the weapon
//!   (`socket_capacity`: `min(8, base + sum of the coefficients of the bought MATERIA_UP nodes)`,
//!   Q21/Q29/Q35); a weapon outside `weapon-sockets.json` keeps the old prudent rule
//!   `max(base sockets, highest used position + 1)`;
//! - the materia placed must be present, unreferenced by any weapon sheet, protection sheet or
//!   summon slot, not a summon materia, and owned by nobody (9); it then belongs to the
//!   character who uses the weapon, as in every equipped materia of the samples;
//! - the materia removed gets owner 9 again when nothing else references it afterwards (as every
//!   unreferenced materia of the samples), else its owner is kept;
//! - block 19 (earlier state) is edited only if every region touched is byte-identical to block 0.

use std::collections::HashMap;
use std::sync::OnceLock;

use crate::{Content, FileKind, SaveFile, Tag};
use serde::Deserialize;

use crate::AppError;

const NO_OWNER: u8 = 9;
const SHEETS: usize = 0x008;
const SHEET_LEN: usize = 0x40;
const WEAPONS: usize = 0xF18;
const WEAPON_LEN: usize = 0x10;
const WEAPON_SOCKETS: usize = 0x4_0F28;
const SOCKET_SHEET_LEN: usize = 0x30;
const SOCKET_SHEETS: usize = 0x78;
const SOCKETS: usize = 8;
const PROTECTION: usize = 0x4_0DA8;
const SUMMONS: usize = 0x4_4EAC;
const CHARACTERS: usize = 8;
const EQUIPMENT: usize = 0x1718;
const EQUIPMENT_LEN: usize = 0x20;
const MATERIA: usize = 0x1818;
const MATERIA_LEN: usize = 0x20;
const MATERIA_COUNT: usize = 1000;
/// Summon materia (14xxx) live in the summon slot, never in weapon sockets (all samples).
pub(crate) const SUMMON_KIND: std::ops::Range<i32> = 14_000..15_000;

/// Game table of the editor (also used by the UI): base sockets of every weapon.
const GEAR: &str = include_str!("../../../ui/src/lib/gear-stats.json");

#[derive(Deserialize)]
struct Gear {
    sd: Option<usize>,
    ss: Option<usize>,
}

/// Sockets a weapon has before any upgrade (linked pairs count for two), 0 if unknown.
fn base_sockets(item_id: i32) -> usize {
    static TABLE: OnceLock<HashMap<String, Gear>> = OnceLock::new();
    let table = TABLE.get_or_init(|| serde_json::from_str(GEAR).unwrap_or_default());
    table.get(&item_id.to_string()).map_or(0, |g| {
        g.sd.unwrap_or(0)
            .saturating_mul(2)
            .saturating_add(g.ss.unwrap_or(0))
    })
}

/// Per-weapon table (one source of truth with the UI): base sockets and, per `ArrayIndex` of the
/// upgrade sheet, the sockets that MATERIA_UP node adds (spec 02 A.17, spec 05 Q35).
const WEAPON_SOCKETS_TABLE: &str = include_str!("../../../ui/src/lib/weapon-sockets.json");

#[derive(Deserialize)]
struct SocketRow {
    base: usize,
    nodes: HashMap<String, usize>,
}

/// Real socket count of weapon `item_id`: `min(8, base + coefficients of the bought nodes)`.
/// `nodes` are the bought `ArrayIndex` (`WeaponEntry::upgrade_nodes`); `used` is the highest used
/// socket position + 1. Falls back to the old rule `min(8, max(base from gear-stats, used))` for a
/// weapon that is not in the table (6001, 3934, 6608, 1871, 3431, 9579: node indexes unknown) or
/// when the save has no upgrade sheet for it.
pub(crate) fn socket_capacity(item_id: i32, nodes: Option<&[usize]>, used: usize) -> usize {
    static TABLE: OnceLock<HashMap<String, SocketRow>> = OnceLock::new();
    let table =
        TABLE.get_or_init(|| serde_json::from_str(WEAPON_SOCKETS_TABLE).unwrap_or_default());
    match (table.get(&item_id.to_string()), nodes) {
        (Some(row), Some(nodes)) => {
            let added: usize = nodes
                .iter()
                .filter_map(|n| row.nodes.get(&n.to_string()))
                .sum();
            row.base.saturating_add(added).min(SOCKETS)
        }
        _ => base_sockets(item_id).max(used).min(SOCKETS),
    }
}

fn i32_at(b: &[u8], off: usize) -> Option<i32> {
    let s = b.get(off..off.checked_add(4)?)?;
    Some(i32::from_le_bytes(s.try_into().ok()?))
}

fn fail(what: &str) -> AppError {
    AppError::new("edit_failed", what)
}

/// Offset (in the body) of the whole socket sheet of weapon `weapon`.
fn sheet_pos(weapon: usize) -> Option<usize> {
    WEAPON_SOCKETS.checked_add(weapon.checked_mul(SOCKET_SHEET_LEN)?)
}

/// Offset (in the body) of socket `position` of the sheet starting at `sheet`.
fn socket_in(sheet: usize, position: usize) -> Option<usize> {
    sheet
        .checked_add(0x10)?
        .checked_add(position.checked_mul(4)?)
}

/// Offset (in the body) of materia table entry `idx`.
fn entry_pos(idx: usize) -> Option<usize> {
    MATERIA.checked_add(idx.checked_mul(MATERIA_LEN)?)
}

fn at(base: usize, n: usize, len: usize) -> Option<usize> {
    base.checked_add(n.checked_mul(len)?)
}

/// Character who uses a weapon: the id pattern `1000 x (p + 1) + n` of the four original
/// characters (as the library does), else the character wearing it.
fn weapon_user(body: &[u8], weapon: usize, item_id: i32) -> Option<usize> {
    if (1001..=4099).contains(&item_id) && (1..=99).contains(&(item_id % 1000)) {
        return usize::try_from(item_id / 1000).ok()?.checked_sub(1);
    }
    (0..CHARACTERS).find(|&c| {
        at(EQUIPMENT, c, EQUIPMENT_LEN)
            .and_then(|o| i32_at(body, o))
            .and_then(|r| usize::try_from(r).ok())
            .is_some_and(|r| r == weapon)
    })
}

/// Every socket reference of the body: owned weapons' sheets, protection sheets and summon
/// slots (dangling or empty values included).
pub(crate) fn all_refs(body: &[u8]) -> Vec<i32> {
    let mut out = Vec::new();
    for w in 0..SOCKET_SHEETS {
        let owned = at(WEAPONS, w, WEAPON_LEN)
            .and_then(|o| i32_at(body, o))
            .is_some_and(|id| id != 0);
        if owned {
            let sheet = sheet_pos(w);
            out.extend((0..SOCKETS).filter_map(|p| i32_at(body, socket_in(sheet?, p)?)));
        }
    }
    for c in 0..CHARACTERS {
        let sheet = at(PROTECTION, c, SOCKET_SHEET_LEN);
        out.extend((0..SOCKETS).filter_map(|p| i32_at(body, socket_in(sheet?, p)?)));
        out.extend(at(SUMMONS, c, 4).and_then(|o| i32_at(body, o)));
    }
    out
}

fn entry(body: &[u8], idx: usize) -> Option<&[u8]> {
    let s = entry_pos(idx)?;
    body.get(s..s.checked_add(MATERIA_LEN)?)
}

/// Returns a copy of `save` with socket `position` of the owned weapon at table index `weapon`
/// set to the materia at table index `materia`, or emptied (-1) when `materia` is `None`.
///
/// # Errors
/// `not_editable`, `weapon_not_found`, `socket_out_of_range`, `character_unavailable`,
/// `materia_not_found`, `materia_not_equippable`, `materia_in_use`, `edit_failed`; the input is
/// unchanged.
pub fn set_weapon_socket(
    save: &SaveFile,
    weapon: usize,
    position: usize,
    materia: Option<usize>,
) -> Result<SaveFile, AppError> {
    if save.kind() != FileKind::Slot || !save.is_writable() {
        return Err(AppError::new("not_editable", "not an editable slot file"));
    }
    let not_found = || AppError::new("weapon_not_found", weapon.to_string());
    if weapon >= SOCKET_SHEETS {
        return Err(not_found());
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
    let body = bytes
        .get(first..)
        .ok_or_else(|| AppError::new("not_editable", "bad layout"))?;
    let item_id = at(WEAPONS, weapon, WEAPON_LEN)
        .and_then(|o| i32_at(body, o))
        .filter(|&id| id != 0)
        .ok_or_else(not_found)?;
    let user = weapon_user(body, weapon, item_id).ok_or_else(not_found)?;
    let available = at(SHEETS, user, SHEET_LEN)
        .and_then(|o| body.get(o.checked_add(1)?))
        .is_some_and(|&a| a != 0);
    if user >= CHARACTERS || !available {
        return Err(AppError::new("character_unavailable", user.to_string()));
    }
    let user_byte = u8::try_from(user).map_err(|_| fail("user"))?;
    // Socket range: real capacity (base + bought MATERIA_UP nodes), Q35.
    let sheet = sheet_pos(weapon).ok_or_else(|| fail("offset"))?;
    let refs: Vec<i32> = (0..SOCKETS)
        .map(|p| {
            socket_in(sheet, p)
                .and_then(|o| i32_at(body, o))
                .ok_or_else(|| fail("offset"))
        })
        .collect::<Result<_, _>>()?;
    let used = refs
        .iter()
        .rposition(|&r| r != -1)
        .map_or(0, |p| p.saturating_add(1));
    let nodes = save
        .slot()
        .ok()
        .and_then(|d| d.weapons.into_iter().find(|w| w.slot == weapon))
        .and_then(|w| w.upgrade_nodes);
    if position >= SOCKETS || position >= socket_capacity(item_id, nodes.as_deref(), used) {
        return Err(AppError::new("socket_out_of_range", position.to_string()));
    }
    let old = *refs.get(position).ok_or_else(|| fail("position"))?;
    let new = match materia {
        Some(m) => {
            i32::try_from(m).map_err(|_| AppError::new("materia_not_found", m.to_string()))?
        }
        None => -1,
    };
    if new == old {
        return Err(fail("nothing to change"));
    }
    let every = all_refs(body);
    // Owner bytes to write: (materia index, new owner).
    let mut owners: Vec<(usize, u8)> = Vec::new();
    if let Some(m) = materia {
        let e = (m < MATERIA_COUNT)
            .then(|| entry(body, m))
            .flatten()
            .filter(|e| e.get(2) == Some(&1))
            .ok_or_else(|| AppError::new("materia_not_found", m.to_string()))?;
        if SUMMON_KIND.contains(&i32_at(e, 4).unwrap_or(0)) {
            return Err(AppError::new("materia_not_equippable", m.to_string()));
        }
        if every.contains(&new) || e.get(1) != Some(&NO_OWNER) {
            return Err(AppError::new("materia_in_use", m.to_string()));
        }
        owners.push((m, user_byte));
    }
    if let Some(o) = usize::try_from(old).ok().filter(|&o| o < MATERIA_COUNT) {
        // This position counts once among the references; any other one keeps the owner.
        let still = every.iter().filter(|&&r| r == old).count() > 1;
        let owned = entry(body, o).is_some_and(|e| e.get(1) == Some(&user_byte));
        if !still && owned {
            owners.push((o, NO_OWNER));
        }
    }
    // Regions touched, relative to a body start: the socket sheet and each materia entry.
    let mut regions = vec![(sheet, SOCKET_SHEET_LEN)];
    for &(i, _) in &owners {
        regions.push((entry_pos(i).ok_or_else(|| fail("offset"))?, MATERIA_LEN));
    }
    let region = |b: &[u8], (s, l): (usize, usize)| b.get(s..s.checked_add(l)?).map(<[u8]>::to_vec);
    let before: Vec<Option<Vec<u8>>> = regions.iter().map(|&r| region(body, r)).collect();
    let mut targets = vec![first];
    targets.extend(others.iter().copied().filter(|&s| {
        bytes.get(s..).is_some_and(|b| {
            regions
                .iter()
                .zip(&before)
                .all(|(&r, want)| region(b, r) == *want)
        })
    }));
    let mut out = bytes.to_vec();
    for start in targets {
        let put = socket_in(sheet, position)
            .and_then(|o| o.checked_add(start))
            .ok_or_else(|| fail("offset"))?;
        out.get_mut(put..put.checked_add(4).ok_or_else(|| fail("offset"))?)
            .ok_or_else(|| fail("offset"))?
            .copy_from_slice(&new.to_le_bytes());
        for &(i, v) in &owners {
            let o = entry_pos(i)
                .and_then(|o| o.checked_add(start)?.checked_add(1))
                .ok_or_else(|| fail("offset"))?;
            *out.get_mut(o).ok_or_else(|| fail("offset"))? = v;
        }
    }
    let edited = SaveFile::from_bytes(out).map_err(|e| fail(&e.to_string()))?;
    let read = |s: &SaveFile| {
        s.slot().ok().map(|d| {
            (
                d.weapons
                    .iter()
                    .find(|w| w.slot == weapon)
                    .map(|w| w.materia_slot_refs),
                d.materia
                    .iter()
                    .map(|m| (m.slot, m.owner.raw()))
                    .collect::<Vec<_>>(),
                d.check(),
            )
        })
    };
    let (Some((Some(r0), o0, i0)), Some((Some(r1), o1, i1))) = (read(save), read(&edited)) else {
        return Err(fail("read back"));
    };
    let mut want_refs = r0;
    *want_refs
        .get_mut(position)
        .ok_or_else(|| fail("position"))? = new;
    let mut want_owners = o0;
    for &(i, v) in &owners {
        if let Some(e) = want_owners.iter_mut().find(|(s, _)| *s == i) {
            e.1 = u32::from(v);
        }
    }
    if r1 != want_refs || o1 != want_owners || i0 != i1 {
        return Err(fail("read back"));
    }
    Ok(edited)
}

#[cfg(test)]
mod tests {
    use super::*;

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

    /// Synthetic slot. Weapons: 0 = 1001 (Cloud, base 2 sockets, materia 5 at position 0),
    /// 1 = 1002 (Cloud, base 3), 2 = 2001 (Barret, unavailable), 3 = 1003 (Cloud, base 4, used
    /// position 4 -> materia 11). Materia: 5 equipped (owner 0), 6/7 free, 8 in a
    /// protection sheet, 9 summon, 10 owned by Barret, 12 in a summon slot, 13 absent.
    fn image(mirror: bool) -> Vec<u8> {
        let mut img = crate::fixtures::consistent_slot();
        let s = SaveFile::from_bytes(img.clone()).unwrap();
        for (i, &st) in starts(&s).iter().enumerate() {
            if i > 0 && !mirror {
                continue;
            }
            put(&mut img, st + SHEETS, &[10, 1]);
            put(&mut img, st + SHEETS + 0x10, &100_i32.to_le_bytes());
            put(&mut img, st + SHEETS + 0x14, &200_i32.to_le_bytes());
            for (w, id) in [(0, 1001_i32), (1, 1002), (2, 2001), (3, 1003)] {
                put(&mut img, st + WEAPONS + w * WEAPON_LEN, &id.to_le_bytes());
                put(
                    &mut img,
                    st + WEAPONS + w * WEAPON_LEN + 4,
                    &(8 + w as i32).to_le_bytes(),
                );
                for p in 0..SOCKETS {
                    put(
                        &mut img,
                        st + socket_in(sheet_pos(w).unwrap(), p).unwrap(),
                        &(-1_i32).to_le_bytes(),
                    );
                }
            }
            put(
                &mut img,
                st + socket_in(sheet_pos(0).unwrap(), 0).unwrap(),
                &5_i32.to_le_bytes(),
            );
            put(
                &mut img,
                st + socket_in(sheet_pos(3).unwrap(), 4).unwrap(),
                &11_i32.to_le_bytes(),
            );
            put(&mut img, st + PROTECTION + 0x10, &8_i32.to_le_bytes());
            put(&mut img, st + SUMMONS, &12_i32.to_le_bytes());
            for (m, owner, kind, present) in [
                (5, 0u8, 10_001_i32, 1u8),
                (6, 9, 10_002, 1),
                (7, 9, 11_001, 1),
                (8, 0, 12_001, 1),
                (9, 9, 14_005, 1),
                (10, 1, 13_001, 1),
                (11, 0, 12_004, 1),
                (12, 0, 13_002, 1),
                (13, 9, 10_003, 0),
            ] {
                let e = st + MATERIA + m * MATERIA_LEN;
                put(&mut img, e, &[2, owner, present, 0]);
                put(&mut img, e + 4, &kind.to_le_bytes());
                put(&mut img, e + 8, &300_i32.to_le_bytes());
                put(&mut img, e + 0x18, &(m as i32 + 1).to_le_bytes());
            }
        }
        img
    }

    fn diff(a: &[u8], b: &[u8]) -> Vec<usize> {
        (0..a.len()).filter(|&i| a[i] != b[i]).collect()
    }

    fn refs(s: &SaveFile, weapon: usize) -> [i32; 8] {
        let d = s.slot().unwrap();
        d.weapons
            .iter()
            .find(|w| w.slot == weapon)
            .unwrap()
            .materia_slot_refs
    }

    fn owner(s: &SaveFile, m: usize) -> u32 {
        s.slot()
            .unwrap()
            .materia
            .iter()
            .find(|x| x.slot == m)
            .unwrap()
            .owner
            .raw()
    }

    fn code(r: Result<SaveFile, AppError>) -> String {
        r.unwrap_err().code.to_string()
    }

    #[test]
    fn places_a_materia_in_both_copies_and_changes_only_intended_bytes() {
        let img = image(true);
        let s = SaveFile::from_bytes(img.clone()).unwrap();
        assert_eq!(s.slot().unwrap().check(), vec![]);
        let out = set_weapon_socket(&s, 0, 1, Some(6)).unwrap();
        assert_eq!(refs(&out, 0), [5, 6, -1, -1, -1, -1, -1, -1]);
        assert_eq!((owner(&out, 6), owner(&out, 5)), (0, 0));
        assert!(out.slot().unwrap().check().is_empty());
        let allowed: Vec<usize> = starts(&s)
            .iter()
            .flat_map(|&st| {
                [
                    st + socket_in(sheet_pos(0).unwrap(), 1).unwrap(),
                    st + MATERIA + 6 * MATERIA_LEN + 1,
                ]
            })
            .collect();
        let changed = diff(&img, out.to_bytes());
        assert_eq!(changed.len(), 2 * (4 + 1), "{changed:x?}");
        assert!(
            changed
                .iter()
                .all(|c| (0..4).any(|k| allowed.contains(&(c - k))) || allowed.contains(c))
        );
        assert_eq!(out.to_bytes().len(), img.len());
    }

    #[test]
    fn replacing_frees_the_old_materia_and_unequip_restores_the_empty_marker() {
        let s = SaveFile::from_bytes(image(true)).unwrap();
        let out = set_weapon_socket(&s, 0, 0, Some(6)).unwrap();
        assert_eq!((owner(&out, 6), owner(&out, 5)), (0, 9));
        let off = set_weapon_socket(&s, 0, 0, None).unwrap();
        assert_eq!(refs(&off, 0), [-1; 8]);
        assert_eq!(owner(&off, 5), 9);
    }

    #[test]
    fn set_then_restore_is_byte_exact() {
        let img = image(true);
        let s = SaveFile::from_bytes(img.clone()).unwrap();
        // Place in an empty socket, then unequip.
        let a = set_weapon_socket(&s, 0, 1, Some(7)).unwrap();
        let b = set_weapon_socket(&a, 0, 1, None).unwrap();
        assert_eq!(b.to_bytes(), img.as_slice());
        // Replace, then put the original back.
        let a = set_weapon_socket(&s, 0, 0, Some(6)).unwrap();
        let b = set_weapon_socket(&a, 0, 0, Some(5)).unwrap();
        assert_eq!(b.to_bytes(), img.as_slice());
        // Unequip, then put the original back.
        let a = set_weapon_socket(&s, 0, 0, None).unwrap();
        let b = set_weapon_socket(&a, 0, 0, Some(5)).unwrap();
        assert_eq!(b.to_bytes(), img.as_slice());
    }

    #[test]
    fn earlier_state_with_other_sheet_is_left_alone() {
        let img = image(true);
        let s = SaveFile::from_bytes(img.clone()).unwrap();
        let st = starts(&s);
        let mut img2 = img.clone();
        put(
            &mut img2,
            st[1] + MATERIA + 6 * MATERIA_LEN + 8,
            &7_i32.to_le_bytes(),
        );
        let s2 = SaveFile::from_bytes(img2.clone()).unwrap();
        let out = set_weapon_socket(&s2, 0, 1, Some(6)).unwrap();
        let sheet = st[1] + WEAPON_SOCKETS;
        assert_eq!(
            &out.to_bytes()[sheet..sheet + 8 * SOCKETS],
            &img2[sheet..sheet + 8 * SOCKETS]
        );
        assert_eq!(refs(&out, 0)[1], 6);
    }

    #[test]
    fn refuses_unsafe_requests_and_leaves_the_input() {
        let img = image(false);
        let s = SaveFile::from_bytes(img.clone()).unwrap();
        // Double references: equipped, in a protection sheet, in a summon slot.
        assert_eq!(code(set_weapon_socket(&s, 1, 0, Some(5))), "materia_in_use");
        assert_eq!(code(set_weapon_socket(&s, 0, 1, Some(8))), "materia_in_use");
        assert_eq!(
            code(set_weapon_socket(&s, 0, 1, Some(12))),
            "materia_in_use"
        );
        // Owned by someone else, summon, absent, out of table.
        assert_eq!(
            code(set_weapon_socket(&s, 0, 1, Some(10))),
            "materia_in_use"
        );
        assert_eq!(
            code(set_weapon_socket(&s, 0, 1, Some(9))),
            "materia_not_equippable"
        );
        assert_eq!(
            code(set_weapon_socket(&s, 0, 1, Some(13))),
            "materia_not_found"
        );
        assert_eq!(
            code(set_weapon_socket(&s, 0, 1, Some(1000))),
            "materia_not_found"
        );
        // Socket range: weapon 0 has base 2 and uses 1; weapon 1 has base 3.
        assert_eq!(
            code(set_weapon_socket(&s, 0, 2, Some(6))),
            "socket_out_of_range"
        );
        assert_eq!(
            code(set_weapon_socket(&s, 0, 8, Some(6))),
            "socket_out_of_range"
        );
        assert_eq!(
            code(set_weapon_socket(&s, 1, 3, Some(6))),
            "socket_out_of_range"
        );
        assert!(set_weapon_socket(&s, 1, 2, Some(6)).is_ok());
        // Positions up to the highest used one stay allowed even beyond the base (weapon 3).
        assert!(set_weapon_socket(&s, 3, 4, None).is_ok());
        assert_eq!(
            code(set_weapon_socket(&s, 3, 5, Some(6))),
            "socket_out_of_range"
        );
        // Unavailable character, missing weapon, no change.
        assert_eq!(
            code(set_weapon_socket(&s, 2, 0, Some(6))),
            "character_unavailable"
        );
        assert_eq!(
            code(set_weapon_socket(&s, 4, 0, Some(6))),
            "weapon_not_found"
        );
        assert_eq!(
            code(set_weapon_socket(&s, 200, 0, Some(6))),
            "weapon_not_found"
        );
        assert_eq!(code(set_weapon_socket(&s, 0, 0, Some(5))), "edit_failed");
        assert_eq!(code(set_weapon_socket(&s, 0, 1, None)), "edit_failed");
        assert_eq!(s.to_bytes(), img.as_slice());
    }

    #[test]
    fn a_materia_still_referenced_elsewhere_keeps_its_owner_when_removed() {
        let mut img = image(false);
        let st = starts(&SaveFile::from_bytes(img.clone()).unwrap())[0];
        // Materia 5 also sits in weapon 1 (same character), like the samples' per-weapon sheets.
        put(
            &mut img,
            st + socket_in(sheet_pos(1).unwrap(), 0).unwrap(),
            &5_i32.to_le_bytes(),
        );
        let s = SaveFile::from_bytes(img).unwrap();
        let out = set_weapon_socket(&s, 0, 0, None).unwrap();
        assert_eq!(owner(&out, 5), 0);
    }

    /// On the real community saves: an unreferenced materia can be placed in an already used
    /// socket range and taken out again, byte for byte, without a new consistency issue.
    #[test]
    fn real_saves_round_trip_when_samples_are_present() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../samples/community");
        let Ok(rd) = std::fs::read_dir(dir) else {
            eprintln!("samples/ absent: test skipped");
            return;
        };
        for f in rd.flatten() {
            let s = SaveFile::read(&f.path()).unwrap();
            let d = s.slot().unwrap();
            let Some(w) = d.weapons.iter().find(|w| {
                (1001..=4099).contains(&w.item_id.0)
                    && (1..=99).contains(&(w.item_id.0 % 1000))
                    && w.materia_slot_refs.contains(&-1)
                    && d.characters[usize::try_from(w.item_id.0 / 1000 - 1).unwrap()].is_available()
            }) else {
                continue;
            };
            let user = u32::try_from(w.item_id.0 / 1000 - 1).unwrap();
            let Some(pos) = (0..8).find(|&p| {
                w.materia_slot_refs[p] == -1
                    && p < socket_capacity(
                        w.item_id.0,
                        w.upgrade_nodes.as_deref(),
                        1 + w
                            .materia_slot_refs
                            .iter()
                            .rposition(|&r| r != -1)
                            .unwrap_or(0),
                    )
            }) else {
                continue;
            };
            let Some(free) = d.materia.iter().find(|m| {
                m.owner.raw() == 9
                    && !SUMMON_KIND.contains(&m.item_id.0)
                    && !all_refs(
                        &s.to_bytes()[s
                            .blocks()
                            .iter()
                            .find_map(|b| b.body_range().map(|r| r.start))
                            .unwrap()..],
                    )
                    .contains(&i32::try_from(m.slot).unwrap())
            }) else {
                continue;
            };
            let a = set_weapon_socket(&s, w.slot, pos, Some(free.slot)).unwrap();
            assert_eq!(owner(&a, free.slot), user);
            assert_eq!(a.slot().unwrap().check(), d.check());
            let b = set_weapon_socket(&a, w.slot, pos, None).unwrap();
            assert_eq!(b.to_bytes(), s.to_bytes());
        }
    }

    #[test]
    fn capacity_is_base_plus_bought_nodes_capped_at_8() {
        // 1001: base 2, nodes 16:1 23:1 30:2 36:1 37:1 38:2.
        assert_eq!(socket_capacity(1001, Some(&[]), 0), 2);
        assert_eq!(socket_capacity(1001, Some(&[16, 30]), 0), 5);
        assert_eq!(socket_capacity(1001, Some(&[16, 23, 30, 36, 37, 38]), 0), 8);
        // Unknown node index counts for nothing; the used range is ignored for a known weapon.
        assert_eq!(socket_capacity(1001, Some(&[99]), 6), 2);
        // 5001 has no node: capacity 3.
        assert_eq!(socket_capacity(5001, Some(&[]), 0), 3);
        // Weapon outside the table or without an upgrade sheet: old rule.
        assert_eq!(socket_capacity(6001, Some(&[]), 0), 0);
        assert_eq!(socket_capacity(6001, Some(&[]), 3), 3);
        assert_eq!(socket_capacity(1001, None, 5), 5);
        assert_eq!(socket_capacity(1001, None, 0), 2);
    }

    #[test]
    fn every_addable_weapon_is_in_the_socket_table_and_6001_is_not() {
        let table: HashMap<String, SocketRow> = serde_json::from_str(WEAPON_SOCKETS_TABLE).unwrap();
        for id in 0..10_000 {
            assert_eq!(
                crate::weapon_edit::is_addable(id),
                table.contains_key(&id.to_string()),
                "weapon {id}"
            );
        }
        assert!(table.values().all(|r| r.base <= SOCKETS));
    }

    fn sample_files(dir: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
        let Ok(rd) = std::fs::read_dir(dir) else {
            return;
        };
        for e in rd.flatten() {
            let p = e.path();
            if p.is_dir() {
                sample_files(&p, out);
            } else if p.extension().is_some_and(|x| x == "sav") {
                out.push(p);
            }
        }
    }

    /// Spec 05 Q35: on every owned weapon of every sample save, no filled socket may sit at or
    /// beyond the capacity given by the formula. Any mismatch is listed by file, weapon id and
    /// position.
    #[test]
    fn capacity_formula_holds_on_every_sample_weapon() {
        let mut files = Vec::new();
        sample_files(
            &std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../samples"),
            &mut files,
        );
        if files.is_empty() {
            eprintln!("samples/ absent: test skipped");
            return;
        }
        let mut mismatches = Vec::new();
        let (mut checked, mut formula) = (0_usize, 0_usize);
        for f in files {
            let Ok(s) = SaveFile::read(&f) else { continue };
            let Ok(d) = s.slot() else { continue };
            for w in &d.weapons {
                let used = w
                    .materia_slot_refs
                    .iter()
                    .rposition(|&r| r != -1)
                    .map_or(0, |p| p + 1);
                let cap = socket_capacity(w.item_id.0, w.upgrade_nodes.as_deref(), used);
                checked += 1;
                formula += usize::from(w.upgrade_nodes.is_some() && cap > 0 && cap != used);
                for (p, r) in w.materia_slot_refs.iter().enumerate() {
                    if *r != -1 && p >= cap {
                        mismatches.push(format!(
                            "{}: weapon {} (slot {}) has socket {} filled but capacity {} (nodes {:?})",
                            f.display(), w.item_id.0, w.slot, p, cap, w.upgrade_nodes
                        ));
                    }
                }
            }
        }
        eprintln!(
            "{checked} weapons checked, {formula} with a capacity different from the used range"
        );
        assert!(
            mismatches.is_empty(),
            "capacity formula contradicted:\n{}",
            mismatches.join("\n")
        );
    }
}
