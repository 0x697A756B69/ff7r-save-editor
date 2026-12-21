//! Typed, read-only view of a slot save (spec 02). Field names are this project's own.
//!
//! Offsets are relative to the body of the global block (block 0) unless noted.

use crate::blocks::{Content, Tag};
use crate::bytes::slice;
use crate::date::DateTimeUtc;
use crate::error::SaveError;
use crate::ids::{CharacterId, ItemCategory, ItemId, PartyStatus};
use crate::save::SaveFile;

/// Bounds-checked typed reads on a block body.
#[derive(Clone, Copy)]
struct Body<'a>(&'a [u8]);

fn oob(offset: usize) -> SaveError {
    SaveError::OutOfBounds { offset }
}

/// `base + index * stride`, checked.
fn at(base: usize, index: usize, stride: usize) -> Result<usize, SaveError> {
    index
        .checked_mul(stride)
        .and_then(|o| o.checked_add(base))
        .ok_or_else(|| oob(base))
}

/// `base + extra`, checked.
fn plus(base: usize, extra: usize) -> Result<usize, SaveError> {
    base.checked_add(extra).ok_or_else(|| oob(base))
}

impl<'a> Body<'a> {
    fn u8(self, off: usize) -> Result<u8, SaveError> {
        crate::bytes::u8_at(self.0, off).ok_or_else(|| oob(off))
    }
    fn u32(self, off: usize) -> Result<u32, SaveError> {
        crate::bytes::u32_at(self.0, off).ok_or_else(|| oob(off))
    }
    fn i32(self, off: usize) -> Result<i32, SaveError> {
        crate::bytes::i32_at(self.0, off).ok_or_else(|| oob(off))
    }
    fn u64(self, off: usize) -> Result<u64, SaveError> {
        crate::bytes::u64_at(self.0, off).ok_or_else(|| oob(off))
    }
    fn bytes(self, off: usize, len: usize) -> Result<&'a [u8], SaveError> {
        slice(self.0, off, len).ok_or_else(|| oob(off))
    }
}

/// Global progress information.
#[derive(Debug, Clone, PartialEq)]
pub struct Progress {
    /// `block_index` (0..=17 main game, 18..=19 Intermission) of the active chapter block
    /// (`0x000`); not its position in the file.
    pub current_chapter_slot: u8,
    /// Chapter id (`0x006`), probably chapter number minus one.
    pub current_chapter_id: u8,
    /// Copy of the chapter slot (`0x007`), same value in the samples.
    pub current_chapter_slot_copy: u8,
    /// Chapter number (`0x42F5D`): 1..=18 in the main game, 19..=23 in the Intermission.
    pub chapter_number: u8,
    /// Character currently controlled (`0x42F5C`, unconfirmed).
    pub controlled_character: CharacterId,
    /// Play time in seconds (`0x288`).
    pub play_time_seconds: i32,
    /// Save date as raw ticks of 100 ns since 0001-01-01 UTC (`0x368`).
    pub saved_at_ticks: u64,
    /// Save date decoded.
    pub saved_at: DateTimeUtc,
    /// Current area name (`0x48094`), if present and printable ASCII.
    pub zone_name: Option<String>,
    /// Unknown bytes `0x001..0x006`.
    pub unknown_001: [u8; 5],
    /// Unknown `0x28C`.
    pub unknown_28c: i32,
    /// Unknown `0x290` (f32 bits).
    pub unknown_290: u32,
    /// Unknown `0x294`.
    pub unknown_294: i32,
}

const ZONE_NAME_OFFSET: usize = 0x4_8094;
const ZONE_NAME_WINDOW: usize = 64;

fn zone_name(b: Body<'_>) -> Result<Option<String>, SaveError> {
    let window = b.bytes(ZONE_NAME_OFFSET, ZONE_NAME_WINDOW)?;
    let Some(end) = window.iter().position(|&c| c == 0) else {
        return Ok(None);
    };
    let text = window.get(..end).unwrap_or(&[]);
    if text.is_empty() || !text.iter().all(|c| (0x20..0x7F).contains(c)) {
        return Ok(None);
    }
    Ok(Some(String::from_utf8_lossy(text).into_owned()))
}

fn read_progress(b: Body<'_>) -> Result<Progress, SaveError> {
    let mut unknown_001 = [0u8; 5];
    for (i, slot) in unknown_001.iter_mut().enumerate() {
        *slot = b.u8(plus(1, i)?)?;
    }
    let saved_at_ticks = b.u64(0x368)?;
    Ok(Progress {
        current_chapter_slot: b.u8(0)?,
        current_chapter_id: b.u8(6)?,
        current_chapter_slot_copy: b.u8(7)?,
        chapter_number: b.u8(0x4_2F5D)?,
        controlled_character: CharacterId::from_raw(u32::from(b.u8(0x4_2F5C)?)),
        play_time_seconds: b.i32(0x288)?,
        saved_at_ticks,
        saved_at: DateTimeUtc::from_ticks(saved_at_ticks),
        zone_name: zone_name(b)?,
        unknown_001,
        unknown_28c: b.i32(0x28C)?,
        unknown_290: b.u32(0x290)?,
        unknown_294: b.i32(0x294)?,
    })
}

/// A character sheet (8 sheets; index = character id).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Character {
    /// Character this sheet belongs to.
    pub id: CharacterId,
    /// Level (`+0x00`; 1..=50 expected).
    pub level: u8,
    /// Availability byte (`+0x01`; 1 = available, 0 = not).
    pub availability: u8,
    /// ATB segments (`+0x02`, unconfirmed).
    pub atb_segments: u8,
    /// Unknown byte `+0x03`.
    pub unknown_03: u8,
    /// Limit gauge (`+0x04`, unconfirmed).
    pub limit_gauge: i32,
    /// Unknown `+0x08`.
    pub unknown_08: i32,
    /// Unknown `+0x0C`.
    pub unknown_0c: i32,
    /// Current HP.
    pub hp_current: i32,
    /// Maximum HP.
    pub hp_max: i32,
    /// Current MP.
    pub mp_current: i32,
    /// Maximum MP.
    pub mp_max: i32,
    /// Experience points.
    pub experience: i32,
    /// Unknown `+0x24`.
    pub unknown_24: i32,
    /// Attack (derived, unconfirmed).
    pub attack: i32,
    /// Magic attack (derived, unconfirmed).
    pub magic_attack: i32,
    /// Defense (derived, unconfirmed).
    pub defense: i32,
    /// Magic defense (derived, unconfirmed).
    pub magic_defense: i32,
    /// Luck (unconfirmed).
    pub luck: i32,
    /// Unknown `+0x3C`.
    pub unknown_3c: i32,
    /// Base strength (table at `0x208`, unconfirmed).
    pub strength: i32,
    /// Base magic.
    pub magic: i32,
    /// Base vitality.
    pub vitality: i32,
    /// Base spirit.
    pub spirit: i32,
}

impl Character {
    /// `true` if the availability byte is non-zero.
    #[must_use]
    pub fn is_available(&self) -> bool {
        self.availability != 0
    }
}

const CHARACTER_COUNT: usize = 8;
const CHARACTER_SHEETS: usize = 0x008;
const CHARACTER_SHEET_LEN: usize = 0x40;
const BASE_STATS: usize = 0x208;
const BASE_STATS_LEN: usize = 0x10;

fn read_character(b: Body<'_>, n: usize) -> Result<Character, SaveError> {
    let s = at(CHARACTER_SHEETS, n, CHARACTER_SHEET_LEN)?;
    let f = |o: usize| plus(s, o);
    let st = at(BASE_STATS, n, BASE_STATS_LEN)?;
    let id = u32::try_from(n).map_err(|_| oob(s))?;
    Ok(Character {
        id: CharacterId::from_raw(id),
        level: b.u8(f(0)?)?,
        availability: b.u8(f(1)?)?,
        atb_segments: b.u8(f(2)?)?,
        unknown_03: b.u8(f(3)?)?,
        limit_gauge: b.i32(f(4)?)?,
        unknown_08: b.i32(f(8)?)?,
        unknown_0c: b.i32(f(0xC)?)?,
        hp_current: b.i32(f(0x10)?)?,
        hp_max: b.i32(f(0x14)?)?,
        mp_current: b.i32(f(0x18)?)?,
        mp_max: b.i32(f(0x1C)?)?,
        experience: b.i32(f(0x20)?)?,
        unknown_24: b.i32(f(0x24)?)?,
        attack: b.i32(f(0x28)?)?,
        magic_attack: b.i32(f(0x2C)?)?,
        defense: b.i32(f(0x30)?)?,
        magic_defense: b.i32(f(0x34)?)?,
        luck: b.i32(f(0x38)?)?,
        unknown_3c: b.i32(f(0x3C)?)?,
        strength: b.i32(plus(st, 0)?)?,
        magic: b.i32(plus(st, 4)?)?,
        vitality: b.i32(plus(st, 8)?)?,
        spirit: b.i32(plus(st, 0xC)?)?,
    })
}

fn read_characters(b: Body<'_>) -> Result<Vec<Character>, SaveError> {
    (0..CHARACTER_COUNT).map(|n| read_character(b, n)).collect()
}

/// A used inventory entry (items, key items, gil, armor, accessories).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InventoryEntry {
    /// Position in the 2048-entry table.
    pub slot: usize,
    /// Acquisition time, Unix seconds (`+0x00`).
    pub acquired_at: u32,
    /// Unknown `+0x04`.
    pub unknown_04: i32,
    /// Item id (`+0x08`).
    pub item_id: ItemId,
    /// Quantity (`+0x0C`).
    pub quantity: i32,
    /// Category (`+0x10`).
    pub category: ItemCategory,
    /// Unknown `+0x14`.
    pub unknown_14: i32,
}

/// Item id of gil in the inventory table.
pub const GIL_ITEM_ID: ItemId = ItemId(20);
const INVENTORY: usize = 0x3_4DA8;
const INVENTORY_LEN: usize = 0x18;
const INVENTORY_COUNT: usize = 0x800;

fn read_inventory(b: Body<'_>) -> Result<Vec<InventoryEntry>, SaveError> {
    let mut out = Vec::new();
    for slot in 0..INVENTORY_COUNT {
        let s = at(INVENTORY, slot, INVENTORY_LEN)?;
        let item_id = b.i32(plus(s, 8)?)?;
        if item_id == -1 {
            continue;
        }
        out.push(InventoryEntry {
            slot,
            acquired_at: b.u32(s)?,
            unknown_04: b.i32(plus(s, 4)?)?,
            item_id: ItemId(item_id),
            quantity: b.i32(plus(s, 0xC)?)?,
            category: ItemCategory::from_raw(b.i32(plus(s, 0x10)?)?),
            unknown_14: b.i32(plus(s, 0x14)?)?,
        });
    }
    Ok(out)
}

/// A weapon owned by the party.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WeaponEntry {
    /// Index in the 128-entry weapon table (what `weapon_ref` points to).
    pub slot: usize,
    /// Weapon item id (`+0x0`).
    pub item_id: ItemId,
    /// Unique equipment number (`+0x4`).
    pub equipment_uid: i32,
    /// Reserved `+0x8`.
    pub unknown_08: i32,
    /// Reserved `+0xC`.
    pub unknown_0c: i32,
    /// Materia in the weapon sockets: indices in the materia table (see
    /// [`SlotData::materia_at`]), or -1 when empty. These are not `materia_uid - 1`.
    pub materia_slot_refs: [i32; 8],
    /// `ArrayIndex` of the nodes bought in the weapon's upgrade sheet (`a > 0`, spec 02 A.17), in
    /// ascending order; `None` when the save has no upgrade sheet for this weapon id.
    pub upgrade_nodes: Option<Vec<usize>>,
}

/// What a character wears. References are indices, not item ids.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Equipment {
    /// Character this belongs to.
    pub character: CharacterId,
    /// Index in the weapon table, or -1.
    pub weapon_ref: i32,
    /// Index in the inventory table (armor), or -1.
    pub armor_ref: i32,
    /// Index in the inventory table (accessory), or -1 (unconfirmed).
    pub accessory_ref: i32,
    /// Reserved words `+0x0C..+0x20`.
    pub unknown: [i32; 5],
}

const WEAPONS: usize = 0xF18;
const WEAPON_LEN: usize = 0x10;
const WEAPON_COUNT: usize = 0x80;
const WEAPON_SOCKETS: usize = 0x4_0F28;
const WEAPON_SOCKETS_LEN: usize = 0x30;
const WEAPON_SOCKETS_COUNT: usize = 0x78;
const PROTECTION_SHEETS: usize = 0x4_0DA8;
const EQUIPMENT: usize = 0x1718;
const EQUIPMENT_LEN: usize = 0x20;
const UPGRADES: usize = 0x1_41A8;
const UPGRADE_LEN: usize = 0x810;
const UPGRADE_COUNT: usize = 33;
/// Node records of an upgrade sheet: 128 x 16 bytes from `+0x10`; `a` (spent SP) at `+0`.
const UPGRADE_NODES: usize = 0x10;
const UPGRADE_NODE_COUNT: usize = 128;
const UPGRADE_NODE_LEN: usize = 0x10;

/// Bought nodes (`a > 0`) of the upgrade sheet of weapon `id`, found by `weapon_id`, never by
/// the weapon's table index.
fn read_upgrade_nodes(b: Body<'_>, id: i32) -> Result<Option<Vec<usize>>, SaveError> {
    for s in 0..UPGRADE_COUNT {
        let sheet = at(UPGRADES, s, UPGRADE_LEN)?;
        if b.i32(sheet)? != id {
            continue;
        }
        let mut nodes = Vec::new();
        for n in 0..UPGRADE_NODE_COUNT {
            let rec = plus(
                sheet,
                plus(UPGRADE_NODES, n.saturating_mul(UPGRADE_NODE_LEN))?,
            )?;
            if b.i32(rec)? > 0 {
                nodes.push(n);
            }
        }
        return Ok(Some(nodes));
    }
    Ok(None)
}

fn read_weapons(b: Body<'_>) -> Result<Vec<WeaponEntry>, SaveError> {
    let mut out = Vec::new();
    for slot in 0..WEAPON_COUNT {
        let s = at(WEAPONS, slot, WEAPON_LEN)?;
        let item_id = b.i32(s)?;
        if item_id == 0 {
            continue;
        }
        let mut refs = [-1i32; 8];
        if slot < WEAPON_SOCKETS_COUNT {
            let sock = at(WEAPON_SOCKETS, slot, WEAPON_SOCKETS_LEN)?;
            for (i, r) in refs.iter_mut().enumerate() {
                *r = b.i32(plus(at(sock, i, 4)?, 0x10)?)?;
            }
        }
        out.push(WeaponEntry {
            slot,
            item_id: ItemId(item_id),
            equipment_uid: b.i32(plus(s, 4)?)?,
            unknown_08: b.i32(plus(s, 8)?)?,
            unknown_0c: b.i32(plus(s, 0xC)?)?,
            materia_slot_refs: refs,
            upgrade_nodes: read_upgrade_nodes(b, item_id)?,
        });
    }
    Ok(out)
}

fn read_protection_refs(b: Body<'_>) -> Result<Vec<[i32; 8]>, SaveError> {
    (0..CHARACTER_COUNT)
        .map(|n| {
            let sheet = at(PROTECTION_SHEETS, n, WEAPON_SOCKETS_LEN)?;
            let mut refs = [-1i32; 8];
            for (i, r) in refs.iter_mut().enumerate() {
                *r = b.i32(plus(at(sheet, i, 4)?, 0x10)?)?;
            }
            Ok(refs)
        })
        .collect()
}

const SUMMONS: usize = 0x4_4EAC;

fn read_summon_refs(b: Body<'_>) -> Result<Vec<i32>, SaveError> {
    (0..CHARACTER_COUNT)
        .map(|n| b.i32(at(SUMMONS, n, 4)?))
        .collect()
}

/// A materia placed in a socket sheet, resolved against the materia table.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SocketedMateria {
    /// Position in the sheet, 0..8 (kept as stored; empty positions are not compacted).
    pub position: usize,
    /// Index of the materia in the 1000-entry table (the stored reference).
    pub slot: usize,
    /// Unique acquisition number of the materia.
    pub materia_uid: i32,
    /// Materia item id.
    pub item_id: ItemId,
    /// Materia level.
    pub level: u8,
    /// Ability points (unconfirmed).
    pub ap: i32,
}

fn read_equipment(b: Body<'_>) -> Result<Vec<Equipment>, SaveError> {
    (0..CHARACTER_COUNT)
        .map(|n| {
            let s = at(EQUIPMENT, n, EQUIPMENT_LEN)?;
            let mut unknown = [0i32; 5];
            for (i, u) in unknown.iter_mut().enumerate() {
                *u = b.i32(plus(at(s, i, 4)?, 0xC)?)?;
            }
            Ok(Equipment {
                character: CharacterId::from_raw(u32::try_from(n).map_err(|_| oob(s))?),
                weapon_ref: b.i32(s)?,
                armor_ref: b.i32(plus(s, 4)?)?,
                accessory_ref: b.i32(plus(s, 8)?)?,
                unknown,
            })
        })
        .collect()
}

/// A materia in the pouch or equipped (entries with `is_present == 1`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MateriaEntry {
    /// Position in the 1000-entry table.
    pub slot: usize,
    /// Materia level (`+0x00`).
    pub level: u8,
    /// Owning character (`+0x01`; `NoOne` when unequipped).
    pub owner: CharacterId,
    /// Reserved byte `+0x03`.
    pub reserved_03: u8,
    /// Materia item id (`+0x04`).
    pub item_id: ItemId,
    /// Ability points (`+0x08`, unconfirmed).
    pub ap: i32,
    /// Unknown `+0x0C`.
    pub unknown_0c: i32,
    /// Acquisition time, Unix seconds (`+0x10`).
    pub acquired_at: u32,
    /// Unknown `+0x14`.
    pub unknown_14: i32,
    /// Unique acquisition number (`+0x18`); socket references do not use it (they hold the
    /// position of the entry in the table, [`MateriaEntry::slot`]).
    pub materia_uid: i32,
    /// Unknown `+0x1C`.
    pub unknown_1c: i32,
}

const MATERIA: usize = 0x1818;
const MATERIA_LEN: usize = 0x20;
const MATERIA_COUNT: usize = 1000;

fn read_materia(b: Body<'_>) -> Result<Vec<MateriaEntry>, SaveError> {
    let mut out = Vec::new();
    for slot in 0..MATERIA_COUNT {
        let s = at(MATERIA, slot, MATERIA_LEN)?;
        if b.u8(plus(s, 2)?)? != 1 {
            continue;
        }
        out.push(MateriaEntry {
            slot,
            level: b.u8(s)?,
            owner: CharacterId::from_raw(u32::from(b.u8(plus(s, 1)?)?)),
            reserved_03: b.u8(plus(s, 3)?)?,
            item_id: ItemId(b.i32(plus(s, 4)?)?),
            ap: b.i32(plus(s, 8)?)?,
            unknown_0c: b.i32(plus(s, 0xC)?)?,
            acquired_at: b.u32(plus(s, 0x10)?)?,
            unknown_14: b.i32(plus(s, 0x14)?)?,
            materia_uid: b.i32(plus(s, 0x18)?)?,
            unknown_1c: b.i32(plus(s, 0x1C)?)?,
        });
    }
    Ok(out)
}

/// State of the active chapter block (spec 02 section B).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChapterState {
    /// Position of the block in the chain.
    pub block_index: usize,
    /// `is_active` byte (`+0x000`, unconfirmed).
    pub is_active: u8,
    /// Chapter id (`+0x001`).
    pub chapter_id: u8,
    /// Controlled character (`+0x003`, unconfirmed).
    pub controlled_character: CharacterId,
    /// Party status of characters 0..7 (`+0x004`).
    pub party_status: [PartyStatus; 8],
    /// Seconds counter (`+0x64CDC`; likely time spent in the chapter).
    pub timer_seconds: i32,
}

/// A data inconsistency found by [`SlotData::check`] (spec 04 section 2).
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum Issue {
    /// No filled chapter block carries the active chapter slot as its `block_index`.
    #[error("current chapter slot {0} does not point to a filled chapter block")]
    ChapterSlot(u8),
    /// Chapter number not valid for the active slot (1..=18 for slots below 18, 19..=23 for the
    /// Intermission slots 18 and 19).
    #[error("chapter number {0} does not fit the active chapter slot")]
    ChapterNumber(u8),
    /// The copy of the chapter slot (`0x007`) differs from `0x000`.
    #[error("chapter slot {0} differs from its copy {1}")]
    ChapterSlotCopy(u8, u8),
    /// Controlled character outside 0..=6.
    #[error("controlled character {0} is outside 0..=6")]
    ControlledCharacter(u32),
    /// Level of an available character outside 1..=50.
    #[error("{0:?} has level {1} (expected 1..=50)")]
    Level(CharacterId, u8),
    /// HP or MP above its maximum, or a negative value.
    #[error("{0:?} has inconsistent HP/MP")]
    HpMp(CharacterId),
    /// Limit gauge outside 0..=1000.
    #[error("{0:?} has limit gauge {1} (expected 0..=1000)")]
    LimitGauge(CharacterId, i32),
    /// Weapon reference does not point to an owned weapon.
    #[error("{0:?} weapon reference {1} is invalid")]
    WeaponRef(CharacterId, i32),
    /// Armor reference does not point to an armor inventory entry.
    #[error("{0:?} armor reference {1} is invalid")]
    ArmorRef(CharacterId, i32),
    /// Accessory reference does not point to an accessory inventory entry.
    #[error("{0:?} accessory reference {1} is invalid")]
    AccessoryRef(CharacterId, i32),
    /// A protection socket points to no present materia.
    #[error("{0:?} protection socket reference {1} points to no materia")]
    ProtectionSocket(CharacterId, i32),
    /// A protection materia is owned by another character.
    #[error("{0:?} protection materia {1} belongs to another character")]
    ProtectionOwner(CharacterId, i32),
    /// The summon reference of a character points to no present materia.
    #[error("{0:?} summon reference {1} points to no materia")]
    SummonSocket(CharacterId, i32),
    /// The summon materia of a character is owned by another character.
    #[error("{0:?} summon materia {1} belongs to another character")]
    SummonOwner(CharacterId, i32),
    /// A weapon socket points to no present materia.
    #[error("weapon {0} socket reference {1} points to no materia")]
    MateriaSocket(usize, i32),
    /// A weapon socket holds a materia owned by another character than the weapon's.
    #[error("weapon {0} socket reference {1} belongs to another character")]
    WeaponMateriaOwner(usize, i32),
    /// A materia appears twice in the same socket sheet.
    #[error("materia {0} appears twice in one socket sheet")]
    DuplicateSocket(i32),
    /// A materia appears twice in the active equipment of a character.
    #[error("{0:?} has materia {1} twice in the active equipment")]
    DuplicateActive(CharacterId, i32),
    /// A materia is used by two different characters.
    #[error("materia {0} is used by several characters")]
    MateriaSharedBetweenCharacters(i32),
    /// Two present materia share a unique number.
    #[error("materia unique number {0} is used twice")]
    DuplicateMateriaUid(i32),
    /// Two owned weapons share an equipment number.
    #[error("equipment number {0} is used twice")]
    DuplicateEquipmentUid(i32),
    /// Two inventory entries hold the same item id.
    #[error("item {0:?} has several inventory entries")]
    DuplicateInventoryItem(ItemId),
    /// An inventory entry has a negative quantity.
    #[error("inventory slot {0} has a negative quantity")]
    NegativeQuantity(usize),
}

/// Chapter slots are `block_index` values below this (0..=17 main game, 18..=19 Intermission).
const CHAPTER_SLOTS: u8 = 20;
/// First chapter slot of the Intermission DLC.
const INTERMISSION_FIRST_SLOT: u8 = 18;

/// Position in the chain of the filled group 1 block whose `block_index` is `slot`.
fn chapter_block_position(file: &SaveFile, slot: u8) -> Option<usize> {
    if slot >= CHAPTER_SLOTS {
        return None;
    }
    file.blocks().iter().position(|b| {
        b.group == 1
            && b.rank == slot
            && matches!(b.content, Content::Filled { tag: Tag::Losd, .. })
    })
}

fn read_chapter(file: &SaveFile, slot: u8) -> Result<Option<ChapterState>, SaveError> {
    let Some(block_index) = chapter_block_position(file, slot) else {
        return Ok(None);
    };
    let Some(body) = file.body(block_index) else {
        return Ok(None);
    };
    let b = Body(body);
    let mut party_status = [PartyStatus::Hidden; 8];
    for (i, p) in party_status.iter_mut().enumerate() {
        *p = PartyStatus::from_raw(u32::from(b.u8(plus(4, i)?)?));
    }
    Ok(Some(ChapterState {
        block_index,
        is_active: b.u8(0)?,
        chapter_id: b.u8(1)?,
        controlled_character: CharacterId::from_raw(u32::from(b.u8(3)?)),
        party_status,
        timer_seconds: b.i32(0x6_4CDC)?,
    }))
}

/// Read-only typed view of a slot save.
#[derive(Debug, Clone, PartialEq)]
pub struct SlotData {
    /// Chapter, play time, save date.
    pub progress: Progress,
    /// The 8 character sheets, indexed by character id.
    pub characters: Vec<Character>,
    /// Used inventory entries (free entries, `item_id == -1`, are omitted).
    pub inventory: Vec<InventoryEntry>,
    /// Owned weapons (free entries, `item_id == 0`, are omitted).
    pub weapons: Vec<WeaponEntry>,
    /// Raw socket references of the 8 per-character sheets (indices in the materia table,
    /// -1 = empty).
    ///
    /// Role: protection (armor) materia; this is a strong hypothesis that is
    /// unconfirmed in game. The number of usable sockets is not in the save.
    pub protection_slot_refs: Vec<[i32; 8]>,
    /// Summon materia of the 8 characters: index in the materia table, or -1.
    pub summon_refs: Vec<i32>,
    /// Equipment of the 8 character sheets.
    pub equipment: Vec<Equipment>,
    /// Materia in use (`is_present == 1`).
    pub materia: Vec<MateriaEntry>,
    /// Active chapter block, found by `block_index`; `None` if no filled chapter block of the
    /// first group carries `current_chapter_slot`.
    pub chapter: Option<ChapterState>,
}

impl SlotData {
    /// Checks the data-level consistency rules of spec 04 section 2.
    ///
    /// An empty list means no inconsistency was detected. Issues never prevent reading.
    #[must_use]
    pub fn check(&self) -> Vec<Issue> {
        let mut out = Vec::new();
        let p = &self.progress;
        if self.chapter.is_none() {
            out.push(Issue::ChapterSlot(p.current_chapter_slot));
        }
        let numbers = if p.current_chapter_slot < INTERMISSION_FIRST_SLOT {
            1..=18
        } else {
            19..=23
        };
        if !numbers.contains(&p.chapter_number) {
            out.push(Issue::ChapterNumber(p.chapter_number));
        }
        if p.current_chapter_slot != p.current_chapter_slot_copy {
            out.push(Issue::ChapterSlotCopy(
                p.current_chapter_slot,
                p.current_chapter_slot_copy,
            ));
        }
        if p.controlled_character.raw() > 6 {
            out.push(Issue::ControlledCharacter(p.controlled_character.raw()));
        }
        for c in self.characters.iter().filter(|c| c.is_available()) {
            if !(1..=50).contains(&c.level) {
                out.push(Issue::Level(c.id, c.level));
            }
            let bad = c.hp_current < 0
                || c.mp_current < 0
                || c.hp_current > c.hp_max
                || c.mp_current > c.mp_max;
            if bad {
                out.push(Issue::HpMp(c.id));
            }
            if !(0..=1000).contains(&c.limit_gauge) {
                out.push(Issue::LimitGauge(c.id, c.limit_gauge));
            }
        }
        for e in self.equipment.iter().take(7) {
            if e.weapon_ref != -1 && !self.weapon_exists(e.weapon_ref) {
                out.push(Issue::WeaponRef(e.character, e.weapon_ref));
            }
            if e.armor_ref != -1 && !self.inventory_has(e.armor_ref, ItemCategory::Armor) {
                out.push(Issue::ArmorRef(e.character, e.armor_ref));
            }
            if e.accessory_ref != -1
                && !self.inventory_has(e.accessory_ref, ItemCategory::Accessory)
            {
                out.push(Issue::AccessoryRef(e.character, e.accessory_ref));
            }
        }
        self.check_materia_references(&mut out);
        let mut seen = std::collections::BTreeSet::new();
        for m in &self.materia {
            if !seen.insert(m.materia_uid) {
                out.push(Issue::DuplicateMateriaUid(m.materia_uid));
            }
        }
        let mut seen = std::collections::BTreeSet::new();
        for w in &self.weapons {
            if !seen.insert(w.equipment_uid) {
                out.push(Issue::DuplicateEquipmentUid(w.equipment_uid));
            }
        }
        let mut seen = std::collections::BTreeSet::new();
        for i in &self.inventory {
            if !seen.insert(i.item_id) {
                out.push(Issue::DuplicateInventoryItem(i.item_id));
            }
        }
        for i in self.inventory.iter().filter(|i| i.quantity < 0) {
            out.push(Issue::NegativeQuantity(i.slot));
        }
        out
    }

    /// The present materia stored at `index` of the materia table (what socket and summon
    /// references hold), or `None` if the index is out of range or the entry is absent.
    #[must_use]
    pub fn materia_at(&self, index: i32) -> Option<&MateriaEntry> {
        let index = usize::try_from(index).ok()?;
        self.materia.iter().find(|m| m.slot == index)
    }

    fn socketed(&self, position: usize, r: i32) -> Option<SocketedMateria> {
        let m = self.materia_at(r)?;
        Some(SocketedMateria {
            position,
            slot: m.slot,
            materia_uid: m.materia_uid,
            item_id: m.item_id,
            level: m.level,
            ap: m.ap,
        })
    }

    /// Protection materia of a character, by socket position (0..8), empty and
    /// dangling sockets skipped without compacting positions.
    ///
    /// The sheet at body offset `0x40DA8` holds one entry per character. That it
    /// is the armor/protection materia is a strong hypothesis, unconfirmed in game.
    /// The number of sockets the item offers is unknown (not in the save).
    #[must_use]
    pub fn protection_materia(&self, who: CharacterId) -> Vec<SocketedMateria> {
        let Some(refs) = usize::try_from(who.raw())
            .ok()
            .and_then(|n| self.protection_slot_refs.get(n))
        else {
            return Vec::new();
        };
        refs.iter()
            .enumerate()
            .filter_map(|(position, &r)| self.socketed(position, r))
            .collect()
    }

    /// Summon materia of a character (`0x44EAC`), if it points to a present materia.
    #[must_use]
    pub fn summon_materia(&self, who: CharacterId) -> Option<SocketedMateria> {
        let r = usize::try_from(who.raw())
            .ok()
            .and_then(|n| self.summon_refs.get(n))?;
        self.socketed(0, *r)
    }

    /// Character a weapon belongs to: from the id pattern `1000 x (p + 1) + n` of the four
    /// original characters, else the character who wears it.
    fn weapon_user(&self, w: &WeaponEntry) -> Option<CharacterId> {
        let id = w.item_id.0;
        if (1001..=4099).contains(&id) && (1..=99).contains(&(id % 1000)) {
            return u32::try_from((id / 1000).saturating_sub(1))
                .ok()
                .map(CharacterId::from_raw);
        }
        self.equipment
            .iter()
            .find(|e| usize::try_from(e.weapon_ref).is_ok_and(|r| r == w.slot))
            .map(|e| e.character)
    }

    fn weapon_by_ref(&self, r: i32) -> Option<&WeaponEntry> {
        let r = usize::try_from(r).ok()?;
        self.weapons.iter().find(|w| w.slot == r)
    }

    /// Spec 04 section 2 rules on materia references (indices into the materia table).
    fn check_materia_references(&self, out: &mut Vec<Issue>) {
        use std::collections::{BTreeMap, BTreeSet};
        let mut users: BTreeMap<i32, BTreeSet<u32>> = BTreeMap::new();
        let mut used_by = |r: i32, who: Option<CharacterId>| {
            if let Some(who) = who {
                users.entry(r).or_default().insert(who.raw());
            }
        };
        for w in &self.weapons {
            let user = self.weapon_user(w);
            let expected = user.filter(|u| u.raw() < 4 && (1001..=4099).contains(&w.item_id.0));
            let mut seen = BTreeSet::new();
            for &r in w.materia_slot_refs.iter().filter(|&&r| r != -1) {
                let Some(m) = self.materia_at(r) else {
                    out.push(Issue::MateriaSocket(w.slot, r));
                    continue;
                };
                if !seen.insert(r) {
                    out.push(Issue::DuplicateSocket(r));
                }
                if expected.is_some_and(|u| u != m.owner) {
                    out.push(Issue::WeaponMateriaOwner(w.slot, r));
                }
                used_by(r, user);
            }
        }
        for (n, refs) in self.protection_slot_refs.iter().enumerate() {
            let who = CharacterId::from_raw(u32::try_from(n).unwrap_or(u32::MAX));
            let mut seen = BTreeSet::new();
            for &r in refs.iter().filter(|&&r| r != -1) {
                match self.materia_at(r) {
                    None => out.push(Issue::ProtectionSocket(who, r)),
                    Some(m) => {
                        if m.owner != who {
                            out.push(Issue::ProtectionOwner(who, r));
                        }
                        if !seen.insert(r) {
                            out.push(Issue::DuplicateSocket(r));
                        }
                    }
                }
            }
        }
        for (n, &r) in self.summon_refs.iter().enumerate() {
            let who = CharacterId::from_raw(u32::try_from(n).unwrap_or(u32::MAX));
            match r {
                -1 => {}
                r => match self.materia_at(r) {
                    None => out.push(Issue::SummonSocket(who, r)),
                    Some(m) if m.owner != who => out.push(Issue::SummonOwner(who, r)),
                    Some(_) => {}
                },
            }
        }
        // Active equipment: worn weapon sheet + protection sheet + summon, per character.
        for e in &self.equipment {
            let n = usize::try_from(e.character.raw()).unwrap_or(usize::MAX);
            let mut active: Vec<i32> = Vec::new();
            if let Some(w) = self.weapon_by_ref(e.weapon_ref) {
                active.extend(w.materia_slot_refs);
            }
            active.extend(self.protection_slot_refs.get(n).into_iter().flatten());
            active.extend(self.summon_refs.get(n));
            let mut seen = BTreeSet::new();
            for r in active.into_iter().filter(|&r| r != -1) {
                if self.materia_at(r).is_none() {
                    continue;
                }
                if !seen.insert(r) {
                    out.push(Issue::DuplicateActive(e.character, r));
                }
                used_by(r, Some(e.character));
            }
        }
        for (r, who) in users {
            if who.len() > 1 {
                out.push(Issue::MateriaSharedBetweenCharacters(r));
            }
        }
    }

    fn weapon_exists(&self, r: i32) -> bool {
        usize::try_from(r).is_ok_and(|r| self.weapons.iter().any(|w| w.slot == r))
    }

    fn inventory_has(&self, r: i32, cat: ItemCategory) -> bool {
        usize::try_from(r).is_ok_and(|r| {
            self.inventory
                .iter()
                .any(|i| i.slot == r && i.category == cat)
        })
    }

    /// Gil: the quantity of the inventory entry whose item id is 20.
    #[must_use]
    pub fn gil(&self) -> Option<i32> {
        self.inventory
            .iter()
            .find(|e| e.item_id == GIL_ITEM_ID)
            .map(|e| e.quantity)
    }
}

impl SaveFile {
    /// Decodes the typed view of a slot file.
    ///
    /// # Errors
    /// [`SaveError::NotASlot`] for settings files, [`SaveError::MissingBlock`] if the
    /// global block is empty, [`SaveError::OutOfBounds`] if a field cannot be read.
    pub fn slot(&self) -> Result<SlotData, SaveError> {
        if self.kind() != crate::blocks::FileKind::Slot {
            return Err(SaveError::NotASlot);
        }
        let global = Body(self.body(0).ok_or(SaveError::MissingBlock { index: 0 })?);
        let progress = read_progress(global)?;
        Ok(SlotData {
            progress: progress.clone(),
            characters: read_characters(global)?,
            inventory: read_inventory(global)?,
            weapons: read_weapons(global)?,
            protection_slot_refs: read_protection_refs(global)?,
            summon_refs: read_summon_refs(global)?,
            equipment: read_equipment(global)?,
            materia: read_materia(global)?,
            chapter: read_chapter(self, progress.current_chapter_slot)?,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutil as t;

    const G: usize = 0x28;

    fn image() -> Vec<u8> {
        prepare(t::slot(2))
    }

    /// Intermission: chapter slots 18 and 19 stored at positions 1 and 2.
    fn intermission_image() -> Vec<u8> {
        let mut chapters = [None; 18];
        chapters[0] = Some(18);
        chapters[1] = Some(19);
        let mut img = prepare(t::slot_layout(chapters, [Some(19), None, None]));
        img[G] = 19;
        img[G + 7] = 19;
        img[G + 6] = 19;
        img[G + 0x42F5D] = 23;
        img[G + 0x42F5C] = 5;
        img
    }

    fn prepare(mut img: Vec<u8>) -> Vec<u8> {
        img[G] = 1;
        img[G + 6] = 1;
        img[G + 7] = 1;
        img[G + 1..G + 6].copy_from_slice(&[1, 0, 0, 0, 1]);
        img[G + 0x42F5C] = 0;
        img[G + 0x42F5D] = 2;
        t::put_i32(&mut img, G + 0x288, 3231);
        // 2026-12-20 02:03:39.212 UTC
        let ticks = 621_355_968_000_000_000u64 + 1_797_732_219u64 * 10_000_000 + 2_120_000;
        t::put_u64(&mut img, G + 0x368, ticks);
        let name = b"EnvSet_8th_OuterWall\0";
        img[G + 0x48094..G + 0x48094 + name.len()].copy_from_slice(name);
        img
    }

    #[test]
    fn reads_progress() {
        let save = SaveFile::from_bytes(image()).unwrap();
        let p = save.slot().unwrap().progress;
        assert_eq!(p.current_chapter_slot, 1);
        assert_eq!(p.current_chapter_id, 1);
        assert_eq!(p.chapter_number, 2);
        assert_eq!(p.controlled_character, CharacterId::Cloud);
        assert_eq!(p.play_time_seconds, 3231);
        assert_eq!(p.saved_at.to_string(), "2026-12-20 02:03:39");
        assert_eq!(p.saved_at.millis, 212);
        assert_eq!(p.zone_name.as_deref(), Some("EnvSet_8th_OuterWall"));
        assert_eq!(p.unknown_001, [1, 0, 0, 0, 1]);
    }

    #[test]
    fn zone_name_rejects_unterminated_or_binary() {
        let mut img = image();
        for i in 0..64 {
            img[G + 0x48094 + i] = b'A';
        }
        let p = SaveFile::from_bytes(img.clone())
            .unwrap()
            .slot()
            .unwrap()
            .progress;
        assert_eq!(p.zone_name, None);
        img[G + 0x48094 + 3] = 0x01;
        img[G + 0x48094 + 4] = 0;
        let p = SaveFile::from_bytes(img).unwrap().slot().unwrap().progress;
        assert_eq!(p.zone_name, None);
    }

    #[test]
    fn reads_character_sheets() {
        let mut img = image();
        let s = G + 0x008;
        img[s] = 50;
        img[s + 1] = 1;
        img[s + 2] = 2;
        img[s + 3] = 55;
        for (i, v) in [
            (0x10, 4820),
            (0x14, 4820),
            (0x18, 77),
            (0x1C, 77),
            (0x20, 1_000_263),
            (0x28, 236),
            (0x38, 72),
        ] {
            t::put_i32(&mut img, s + i, v);
        }
        let st = G + 0x208;
        for (i, v) in [107, 100, 63, 63].into_iter().enumerate() {
            t::put_i32(&mut img, st + i * 4, v);
        }
        t::put_i32(&mut img, G + 0x008 + 7 * 0x40 + 0x10, 1);
        let c = SaveFile::from_bytes(img)
            .unwrap()
            .slot()
            .unwrap()
            .characters;
        assert_eq!(c.len(), 8);
        assert_eq!(c[0].id, CharacterId::Cloud);
        assert_eq!(
            (
                c[0].level,
                c[0].is_available(),
                c[0].atb_segments,
                c[0].unknown_03
            ),
            (50, true, 2, 55)
        );
        assert_eq!(
            (c[0].hp_current, c[0].hp_max, c[0].mp_max),
            (4820, 4820, 77)
        );
        assert_eq!(
            (c[0].experience, c[0].attack, c[0].luck),
            (1_000_263, 236, 72)
        );
        assert_eq!(
            (c[0].strength, c[0].magic, c[0].vitality, c[0].spirit),
            (107, 100, 63, 63)
        );
        assert_eq!(c[1].level, 0);
        assert!(!c[1].is_available());
        assert_eq!(c[7].id, CharacterId::Unused7);
        assert_eq!(c[7].hp_current, 1);
    }

    #[test]
    fn reads_inventory_and_gil() {
        let mut img = image();
        let base = G + 0x34DA8;
        // The fixture is zero-filled: mark every entry free first, as in real saves.
        for i in 0..0x800 {
            t::put_i32(&mut img, base + i * 0x18 + 8, -1);
        }
        for (i, (id, q, cat)) in [(9001, 3, 8), (1, 22, 0), (20, 350, 1)]
            .into_iter()
            .enumerate()
        {
            let e = base + i * 0x18;
            t::put_u32(&mut img, e, 1_797_637_169);
            t::put_i32(&mut img, e + 8, id);
            t::put_i32(&mut img, e + 0xC, q);
            t::put_i32(&mut img, e + 0x10, cat);
        }
        t::put_i32(&mut img, base + 2047 * 0x18 + 8, 118);
        t::put_i32(&mut img, base + 2047 * 0x18 + 0xC, 5);
        let d = SaveFile::from_bytes(img).unwrap().slot().unwrap();
        assert_eq!(d.inventory.len(), 4);
        assert_eq!(d.inventory[0].item_id, ItemId(9001));
        assert_eq!(d.inventory[0].category, ItemCategory::Armor);
        assert_eq!(d.inventory[1].quantity, 22);
        assert_eq!(d.inventory[2].slot, 2);
        assert_eq!(d.inventory[3].slot, 2047);
        assert_eq!(d.gil(), Some(350));
        assert_eq!(d.inventory[0].acquired_at, 1_797_637_169);
    }

    #[test]
    fn gil_absent_is_none() {
        let d = SaveFile::from_bytes(image()).unwrap().slot().unwrap();
        // zero-filled fixture: item_id 0 everywhere, none equal to 20
        assert_eq!(d.gil(), None);
    }

    #[test]
    fn reads_weapons_and_equipment() {
        let mut img = image();
        let w = G + 0xF18;
        for i in 0..0x80 {
            t::put_i32(&mut img, w + i * 0x10 + 4, -1);
        }
        t::put_i32(&mut img, w, 1001);
        t::put_i32(&mut img, w + 4, 8);
        t::put_i32(&mut img, w + 0x10, 2001);
        t::put_i32(&mut img, w + 0x14, 9);
        let sock = G + 0x40F28;
        for i in 0..8 {
            t::put_i32(&mut img, sock + 0x10 + i * 4, -1);
        }
        t::put_i32(&mut img, sock + 0x10, 0);
        let eq = G + 0x1718;
        t::put_i32(&mut img, eq, 0);
        t::put_i32(&mut img, eq + 4, 3);
        t::put_i32(&mut img, eq + 8, -1);
        t::put_i32(&mut img, eq + 0x20, 1);
        let d = SaveFile::from_bytes(img).unwrap().slot().unwrap();
        assert_eq!(d.weapons.len(), 2);
        assert_eq!(d.weapons[0].item_id, ItemId(1001));
        assert_eq!(d.weapons[0].equipment_uid, 8);
        assert_eq!(
            d.weapons[0].materia_slot_refs,
            [0, -1, -1, -1, -1, -1, -1, -1]
        );
        assert_eq!(d.weapons[1].slot, 1);
        assert_eq!(d.weapons[1].materia_slot_refs, [0; 8]);
        assert_eq!(d.equipment.len(), 8);
        assert_eq!(d.equipment[0].character, CharacterId::Cloud);
        assert_eq!(
            (
                d.equipment[0].weapon_ref,
                d.equipment[0].armor_ref,
                d.equipment[0].accessory_ref
            ),
            (0, 3, -1)
        );
        assert_eq!(d.equipment[1].weapon_ref, 1);
    }

    #[test]
    fn reads_materia() {
        let mut img = image();
        let m = G + 0x1818;
        img[m] = 1;
        img[m + 1] = 0;
        img[m + 2] = 1;
        t::put_i32(&mut img, m + 4, 10004);
        t::put_u32(&mut img, m + 0x10, 1_797_637_169);
        t::put_i32(&mut img, m + 0x18, 1);
        let free = m + 0x20;
        img[free + 1] = 9;
        t::put_i32(&mut img, m + 999 * 0x20 + 4, 13018);
        img[m + 999 * 0x20 + 2] = 1;
        img[m + 999 * 0x20 + 1] = 3;
        let d = SaveFile::from_bytes(img).unwrap().slot().unwrap();
        assert_eq!(d.materia.len(), 2);
        assert_eq!(d.materia[0].item_id, ItemId(10004));
        assert_eq!(d.materia[0].owner, CharacterId::Cloud);
        assert_eq!(d.materia[0].materia_uid, 1);
        assert_eq!(d.materia[0].level, 1);
        assert_eq!(d.materia[1].slot, 999);
        assert_eq!(d.materia[1].owner, CharacterId::Aerith);
    }

    #[test]
    fn reads_active_chapter_and_party() {
        let mut img = image();
        let c = 0x5_0010 + 0x6_6110 + 0x28; // chapter rank 1
        img[c] = 1;
        img[c + 1] = 1;
        img[c + 3] = 0;
        img[c + 4..c + 12].copy_from_slice(&[1, 2, 0, 2, 4, 5, 0, 0]);
        t::put_i32(&mut img, c + 0x64CDC, 133);
        let d = SaveFile::from_bytes(img).unwrap().slot().unwrap();
        let ch = d.chapter.unwrap();
        assert_eq!(ch.block_index, 2);
        assert_eq!(ch.chapter_id, 1);
        assert_eq!(ch.party_status[0], PartyStatus::Active);
        assert_eq!(ch.party_status[1], PartyStatus::Reserve);
        assert_eq!(ch.party_status[4], PartyStatus::Unknown(4));
        assert_eq!(ch.party_status[5], PartyStatus::Guest);
        assert_eq!(ch.timer_seconds, 133);
    }

    #[test]
    fn chapter_is_none_when_slot_out_of_range_or_empty() {
        let mut img = image();
        img[G] = 200;
        assert_eq!(
            SaveFile::from_bytes(img).unwrap().slot().unwrap().chapter,
            None
        );
        let mut img = image();
        img[G] = 5; // block 6 is empty in the fixture
        assert_eq!(
            SaveFile::from_bytes(img).unwrap().slot().unwrap().chapter,
            None
        );
    }

    #[test]
    fn active_chapter_is_found_by_block_index_not_position() {
        let d = SaveFile::from_bytes(intermission_image())
            .unwrap()
            .slot()
            .unwrap();
        let ch = d.chapter.unwrap();
        assert_eq!(ch.block_index, 2);
        assert_eq!(ch.chapter_id, 19);
        assert_eq!(d.progress.chapter_number, 23);
        assert_eq!(d.progress.controlled_character, CharacterId::Yuffie);
    }

    #[test]
    fn active_chapter_must_be_a_filled_group_1_block() {
        // slot 1 exists as a block_index in group 3 only: not an active chapter
        let mut chapters = [None; 18];
        chapters[3] = Some(4);
        let img = prepare(t::slot_layout(chapters, [Some(1), None, None]));
        let d = SaveFile::from_bytes(img).unwrap().slot().unwrap();
        assert_eq!(d.chapter, None);
        assert!(d.check().contains(&Issue::ChapterSlot(1)));
    }

    #[test]
    fn chapter_number_ranges_follow_the_chapter_slot() {
        let mut img = intermission_image();
        let d = SaveFile::from_bytes(img.clone()).unwrap().slot().unwrap();
        assert!(!d.check().contains(&Issue::ChapterNumber(23)));
        for ok in 19..=23 {
            img[G + 0x42F5D] = ok;
            let d = SaveFile::from_bytes(img.clone()).unwrap().slot().unwrap();
            assert!(
                !d.check()
                    .iter()
                    .any(|i| matches!(i, Issue::ChapterNumber(_)))
            );
        }
        for bad in [0, 24, 255] {
            img[G + 0x42F5D] = bad;
            let d = SaveFile::from_bytes(img.clone()).unwrap().slot().unwrap();
            assert!(d.check().contains(&Issue::ChapterNumber(bad)));
        }
        // main game slot with an Intermission-only number
        let mut img = image();
        img[G + 0x42F5D] = 20;
        let d = SaveFile::from_bytes(img).unwrap().slot().unwrap();
        assert!(d.check().contains(&Issue::ChapterNumber(20)));
    }

    #[test]
    fn chapter_slot_copy_must_match() {
        let mut img = image();
        img[G + 7] = 3;
        let d = SaveFile::from_bytes(img).unwrap().slot().unwrap();
        assert!(d.check().contains(&Issue::ChapterSlotCopy(1, 3)));
    }

    #[test]
    fn check_reports_inconsistencies() {
        let mut img = image();
        img[G + 0x42F5D] = 40; // chapter number
        img[G + 0x42F5C] = 9; // controlled character
        let s = G + 8; // Cloud sheet: available, hp above max
        img[s] = 60;
        img[s + 1] = 1;
        t::put_i32(&mut img, s + 0x10, 100);
        t::put_i32(&mut img, s + 0x14, 50);
        let eq = G + 0x1718;
        t::put_i32(&mut img, eq, 5); // no such weapon
        t::put_i32(&mut img, eq + 4, 0); // inventory[0] is not armor
        t::put_i32(&mut img, eq + 8, -1);
        let d = SaveFile::from_bytes(img).unwrap().slot().unwrap();
        let issues = d.check();
        assert!(issues.contains(&Issue::ChapterNumber(40)));
        assert!(issues.contains(&Issue::ControlledCharacter(9)));
        assert!(issues.contains(&Issue::Level(CharacterId::Cloud, 60)));
        assert!(issues.contains(&Issue::HpMp(CharacterId::Cloud)));
        assert!(issues.contains(&Issue::WeaponRef(CharacterId::Cloud, 5)));
        assert!(issues.contains(&Issue::ArmorRef(CharacterId::Cloud, 0)));
        assert!(
            !issues
                .iter()
                .any(|i| matches!(i, Issue::AccessoryRef(CharacterId::Cloud, _)))
        );
    }

    /// Image with a coherent set of references, built on `image()`: materia table entries
    /// `(index, owner, uid)`, weapon table `(slot, item_id)`, and an equipment of Cloud.
    struct Fx {
        img: Vec<u8>,
    }

    impl Fx {
        fn new() -> Self {
            let mut img = image();
            for i in 0..0x80 {
                t::put_i32(&mut img, G + 0xF18 + i * 0x10 + 4, -1);
            }
            for i in 0..8 {
                for k in 0..8 {
                    t::put_i32(&mut img, G + 0x40DA8 + i * 0x30 + 0x10 + k * 4, -1);
                }
                t::put_i32(&mut img, G + 0x44EAC + i * 4, -1);
                for k in 0..3 {
                    t::put_i32(&mut img, G + 0x1718 + i * 0x20 + k * 4, -1);
                }
            }
            for i in 0..0x78 {
                for k in 0..8 {
                    t::put_i32(&mut img, G + 0x40F28 + i * 0x30 + 0x10 + k * 4, -1);
                }
            }
            for i in 0..0x800 {
                t::put_i32(&mut img, G + 0x34DA8 + i * 0x18 + 8, -1);
            }
            Self { img }
        }
        fn materia(&mut self, index: usize, owner: u8, uid: i32, present: bool) -> &mut Self {
            let m = G + 0x1818 + index * 0x20;
            self.img[m] = 1;
            self.img[m + 1] = owner;
            self.img[m + 2] = u8::from(present);
            t::put_i32(&mut self.img, m + 4, 10004);
            t::put_i32(&mut self.img, m + 0x18, uid);
            self
        }
        fn weapon(&mut self, slot: usize, item: i32, refs: &[i32]) -> &mut Self {
            t::put_i32(&mut self.img, G + 0xF18 + slot * 0x10, item);
            t::put_i32(&mut self.img, G + 0xF18 + slot * 0x10 + 4, 8 + slot as i32);
            for (k, r) in refs.iter().enumerate() {
                t::put_i32(&mut self.img, G + 0x40F28 + slot * 0x30 + 0x10 + k * 4, *r);
            }
            self
        }
        fn equip_weapon(&mut self, who: usize, slot: i32) -> &mut Self {
            t::put_i32(&mut self.img, G + 0x1718 + who * 0x20, slot);
            self
        }
        fn protection(&mut self, who: usize, refs: &[i32]) -> &mut Self {
            for (k, r) in refs.iter().enumerate() {
                t::put_i32(&mut self.img, G + 0x40DA8 + who * 0x30 + 0x10 + k * 4, *r);
            }
            self
        }
        fn summon(&mut self, who: usize, r: i32) -> &mut Self {
            t::put_i32(&mut self.img, G + 0x44EAC + who * 4, r);
            self
        }
        fn data(&self) -> SlotData {
            SaveFile::from_bytes(self.img.clone())
                .unwrap()
                .slot()
                .unwrap()
        }
        fn issues(&self) -> Vec<Issue> {
            self.data().check()
        }
    }

    #[test]
    fn fixture_without_references_is_clean() {
        assert_eq!(Fx::new().issues(), vec![]);
    }

    #[test]
    fn references_are_table_indices_not_uids() {
        let mut f = Fx::new();
        // index 86 holds uid 119 and index 75 uid 125: `uid - 1` would find neither
        f.materia(86, 0, 119, true)
            .materia(75, 0, 125, true)
            .weapon(0, 1001, &[-1, -1, -1, -1, 86])
            .protection(0, &[-1, 86])
            .summon(0, 75);
        let d = f.data();
        assert_eq!(d.materia_at(86).map(|m| m.materia_uid), Some(119));
        assert_eq!(d.materia_at(120), None);
        assert_eq!(d.materia_at(-1), None);
        assert_eq!(
            d.summon_materia(CharacterId::Cloud).map(|m| m.slot),
            Some(75)
        );
        let p = d.protection_materia(CharacterId::Cloud);
        assert_eq!(
            p.iter()
                .map(|m| (m.position, m.slot, m.materia_uid))
                .collect::<Vec<_>>(),
            [(1, 86, 119)]
        );
        assert_eq!(f.issues(), vec![]);
    }

    #[test]
    fn dangling_and_absent_references_are_reported() {
        let mut f = Fx::new();
        f.materia(3, 0, 4, false)
            .weapon(0, 1001, &[3, 1000])
            .protection(0, &[3])
            .summon(0, 5);
        let issues = f.issues();
        assert!(issues.contains(&Issue::MateriaSocket(0, 3)), "{issues:?}");
        assert!(issues.contains(&Issue::MateriaSocket(0, 1000)));
        assert!(issues.contains(&Issue::ProtectionSocket(CharacterId::Cloud, 3)));
        assert!(issues.contains(&Issue::SummonSocket(CharacterId::Cloud, 5)));
    }

    #[test]
    fn a_materia_may_sit_in_several_weapons_of_the_same_character() {
        let mut f = Fx::new();
        f.materia(2, 0, 3, true)
            .weapon(0, 1001, &[2])
            .weapon(1, 1003, &[-1, 2])
            .weapon(2, 1004, &[2, -1, -1])
            .equip_weapon(0, 0);
        assert_eq!(f.issues(), vec![]);
    }

    #[test]
    fn same_materia_twice_in_one_sheet_is_reported() {
        let mut f = Fx::new();
        f.materia(2, 0, 3, true).weapon(0, 1001, &[2, -1, 2]);
        assert_eq!(f.issues(), vec![Issue::DuplicateSocket(2)]);
        let mut f = Fx::new();
        f.materia(2, 0, 3, true).protection(0, &[2, 2]);
        assert!(f.issues().contains(&Issue::DuplicateSocket(2)));
    }

    #[test]
    fn active_equipment_must_not_hold_a_materia_twice() {
        let mut f = Fx::new();
        f.materia(2, 0, 3, true)
            .weapon(0, 1001, &[2])
            .equip_weapon(0, 0)
            .protection(0, &[2]);
        assert_eq!(
            f.issues(),
            vec![Issue::DuplicateActive(CharacterId::Cloud, 2)]
        );
        // not equipped: the weapon's remembered configuration is not active
        let mut f = Fx::new();
        f.materia(2, 0, 3, true)
            .weapon(0, 1001, &[2])
            .protection(0, &[2]);
        assert_eq!(f.issues(), vec![]);
    }

    #[test]
    fn materia_must_belong_to_the_character_using_it() {
        let mut f = Fx::new();
        f.materia(2, 1, 3, true).weapon(0, 1001, &[2]);
        assert_eq!(f.issues(), vec![Issue::WeaponMateriaOwner(0, 2)]);
        let mut f = Fx::new();
        f.materia(2, 1, 3, true).protection(0, &[2]);
        assert_eq!(
            f.issues(),
            vec![Issue::ProtectionOwner(CharacterId::Cloud, 2)]
        );
        let mut f = Fx::new();
        f.materia(2, 9, 3, true).summon(0, 2);
        assert_eq!(f.issues(), vec![Issue::SummonOwner(CharacterId::Cloud, 2)]);
    }

    #[test]
    fn a_materia_is_never_shared_between_two_characters() {
        let mut f = Fx::new();
        f.materia(2, 0, 3, true)
            .weapon(0, 1001, &[2])
            .weapon(1, 2001, &[2]);
        let issues = f.issues();
        assert!(
            issues.contains(&Issue::MateriaSharedBetweenCharacters(2)),
            "{issues:?}"
        );
        // weapons outside the 1000 x (p + 1) pattern are attributed through the equipment
        let mut f = Fx::new();
        f.materia(2, 4, 3, true)
            .materia(3, 0, 4, true)
            .weapon(0, 5001, &[2])
            .equip_weapon(4, 0)
            .protection(0, &[2]);
        assert!(
            f.issues()
                .contains(&Issue::MateriaSharedBetweenCharacters(2))
        );
    }

    #[test]
    fn unique_numbers_must_be_unique() {
        let mut f = Fx::new();
        f.materia(0, 0, 7, true).materia(1, 0, 7, true);
        assert!(f.issues().contains(&Issue::DuplicateMateriaUid(7)));
        // an absent entry with leftovers is ignored
        let mut f = Fx::new();
        f.materia(0, 0, 7, true).materia(1, 9, 7, false);
        assert_eq!(f.issues(), vec![]);
        let mut f = Fx::new();
        f.weapon(0, 1001, &[]).weapon(1, 1002, &[]);
        t::put_i32(&mut f.img, G + 0xF18 + 0x10 + 4, 8);
        assert!(f.issues().contains(&Issue::DuplicateEquipmentUid(8)));
    }

    #[test]
    fn inventory_category_is_read_and_ids_are_unique() {
        let mut f = Fx::new();
        let base = G + 0x34DA8;
        // item 9040 as a protection (8), 9045 as an accessory (9): no range-based rule
        for (i, (id, cat)) in [(9040, 8), (9045, 9), (9040, 8)].into_iter().enumerate() {
            t::put_i32(&mut f.img, base + i * 0x18 + 8, id);
            t::put_i32(&mut f.img, base + i * 0x18 + 0xC, 1);
            t::put_i32(&mut f.img, base + i * 0x18 + 0x10, cat);
        }
        t::put_i32(&mut f.img, G + 0x1718 + 4, 0);
        t::put_i32(&mut f.img, G + 0x1718 + 8, 1);
        assert_eq!(
            f.issues(),
            vec![Issue::DuplicateInventoryItem(ItemId(9040))]
        );
    }

    #[test]
    fn settings_file_is_not_a_slot() {
        let save = SaveFile::from_bytes(t::settings()).unwrap();
        assert!(matches!(save.slot(), Err(SaveError::NotASlot)));
    }
}
