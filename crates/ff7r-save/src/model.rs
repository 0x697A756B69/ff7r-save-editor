//! Typed, read-only view of a slot save (spec 02). Field names are this project's own.
//!
//! Offsets are relative to the body of the global block (block 0) unless noted.

use crate::bytes::slice;
use crate::date::DateTimeUtc;
use crate::error::SaveError;
use crate::ids::CharacterId;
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
    /// Rank (0..17) of the active chapter block (`0x000`).
    pub current_chapter_slot: u8,
    /// Chapter id (`0x006`), probably chapter number minus one.
    pub current_chapter_id: u8,
    /// Copy of the chapter slot (`0x007`), same value in the samples.
    pub current_chapter_slot_copy: u8,
    /// Chapter number, 1..=18 (`0x42F5D`).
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

/// Read-only typed view of a slot save.
#[derive(Debug, Clone, PartialEq)]
pub struct SlotData {
    /// Chapter, play time, save date.
    pub progress: Progress,
    /// The 8 character sheets, indexed by character id.
    pub characters: Vec<Character>,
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
        Ok(SlotData {
            progress: read_progress(global)?,
            characters: read_characters(global)?,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutil as t;

    const G: usize = 0x28;

    fn image() -> Vec<u8> {
        let mut img = t::slot(2);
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
    fn settings_file_is_not_a_slot() {
        let save = SaveFile::from_bytes(t::settings()).unwrap();
        assert!(matches!(save.slot(), Err(SaveError::NotASlot)));
    }
}
