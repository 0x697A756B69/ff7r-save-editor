//! Serializable views of a parsed save, defined here so the library stays UI-free.

use ff7r_save::{FileKind, SaveFile, SlotData};
use serde::Serialize;

/// A whole opened file.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SaveDto {
    /// Opaque handle the UI passes back to edit this file; 0 until the backend sets it.
    pub handle: u32,
    /// File name only.
    pub file_name: String,
    /// `slot` or `settings`.
    pub kind: &'static str,
    /// Whether the library considers the file safe to write (informational).
    pub writable: bool,
    /// Non-fatal parser findings.
    pub warnings: Vec<String>,
    /// Consistency findings on the slot content.
    pub issues: Vec<String>,
    /// Decoded content, absent for settings files.
    pub slot: Option<SlotDto>,
}

/// Decoded slot content.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SlotDto {
    /// Gil, if present.
    pub gil: Option<i32>,
    /// Global progress.
    pub progress: ProgressDto,
    /// The seven character records.
    pub characters: Vec<CharacterDto>,
    /// Inventory entries.
    pub inventory: Vec<InventoryDto>,
    /// Weapon table.
    pub weapons: Vec<WeaponDto>,
    /// Equipment per character.
    pub equipment: Vec<EquipmentDto>,
    /// Socket references of the eight protection sheets (materia table indices, -1 = empty).
    pub protection_refs: Vec<Vec<i32>>,
    /// Summon slot of the eight characters (materia table index, -1 = empty).
    pub summon_refs: Vec<i32>,
    /// Materia table.
    pub materia: Vec<MateriaDto>,
    /// Current chapter block, if any.
    pub chapter: Option<ChapterDto>,
}

/// Progress summary.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProgressDto {
    /// Chapter number (1..=18).
    pub chapter_number: u8,
    /// Chapter id.
    pub chapter_id: u8,
    /// Controlled character id.
    pub controlled_character: u32,
    /// Play time in seconds.
    pub play_time_seconds: i32,
    /// Save date, `YYYY-MM-DD HH:MM:SS` UTC.
    pub saved_at: String,
    /// Zone name stored in the file.
    pub zone_name: Option<String>,
}

/// One character.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CharacterDto {
    /// Character id.
    pub id: u32,
    /// Level.
    pub level: u8,
    /// Whether the character is available.
    pub available: bool,
    /// Current HP.
    pub hp_current: i32,
    /// Max HP.
    pub hp_max: i32,
    /// Current MP.
    pub mp_current: i32,
    /// Max MP.
    pub mp_max: i32,
    /// Experience.
    pub experience: i32,
    /// Limit gauge.
    pub limit_gauge: i32,
    /// Attack.
    pub attack: i32,
    /// Magic attack.
    pub magic_attack: i32,
    /// Defense.
    pub defense: i32,
    /// Magic defense.
    pub magic_defense: i32,
    /// Luck.
    pub luck: i32,
    /// Strength.
    pub strength: i32,
    /// Magic.
    pub magic: i32,
    /// Vitality.
    pub vitality: i32,
    /// Spirit.
    pub spirit: i32,
    /// Protection materia by socket position (role unconfirmed in game).
    pub protection_materia: Vec<SocketedMateriaDto>,
}

/// A materia in a socket of the protection sheet.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SocketedMateriaDto {
    /// Socket position, 0..8, as stored.
    pub position: usize,
    /// Unique number of the materia.
    pub materia_uid: i32,
    /// Materia item id.
    pub item_id: i32,
    /// Level.
    pub level: u8,
    /// Ability points.
    pub ap: i32,
}

/// One inventory entry.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InventoryDto {
    /// Slot index.
    pub slot: usize,
    /// Item id.
    pub item_id: i32,
    /// Quantity.
    pub quantity: i32,
    /// Raw category.
    pub category: i32,
}

/// One weapon entry.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WeaponDto {
    /// Index in the weapon table.
    pub slot: usize,
    /// Item id.
    pub item_id: i32,
    /// Equipment uid.
    pub equipment_uid: i32,
    /// Materia slot references.
    pub materia_slot_refs: Vec<i32>,
    /// `ArrayIndex` of the bought upgrade nodes; null when the save has no upgrade sheet for it.
    pub upgrade_nodes: Option<Vec<usize>>,
}

/// Equipment of a character (references into the tables).
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EquipmentDto {
    /// Character id.
    pub character: u32,
    /// Weapon table index, -1 if none.
    pub weapon_ref: i32,
    /// Armor reference, -1 if none.
    pub armor_ref: i32,
    /// Accessory reference, -1 if none.
    pub accessory_ref: i32,
}

/// One materia.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MateriaDto {
    /// Slot index.
    pub slot: usize,
    /// Item id.
    pub item_id: i32,
    /// Level.
    pub level: u8,
    /// Ability points.
    pub ap: i32,
    /// Owner character id.
    pub owner: u32,
}

/// Current chapter state.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ChapterDto {
    /// Whether the chapter is active.
    pub is_active: bool,
    /// Chapter id.
    pub chapter_id: u8,
    /// Party status per character (raw).
    pub party_status: Vec<u32>,
}

impl SlotDto {
    fn from_slot(slot: &SlotData) -> Self {
        Self {
            gil: slot.gil(),
            progress: ProgressDto {
                chapter_number: slot.progress.chapter_number,
                chapter_id: slot.progress.current_chapter_id,
                controlled_character: slot.progress.controlled_character.raw(),
                play_time_seconds: slot.progress.play_time_seconds,
                saved_at: slot.progress.saved_at.to_string(),
                zone_name: slot.progress.zone_name.clone(),
            },
            characters: slot
                .characters
                .iter()
                .map(|c| CharacterDto {
                    id: c.id.raw(),
                    level: c.level,
                    available: c.is_available(),
                    hp_current: c.hp_current,
                    hp_max: c.hp_max,
                    mp_current: c.mp_current,
                    mp_max: c.mp_max,
                    experience: c.experience,
                    limit_gauge: c.limit_gauge,
                    attack: c.attack,
                    magic_attack: c.magic_attack,
                    defense: c.defense,
                    magic_defense: c.magic_defense,
                    luck: c.luck,
                    strength: c.strength,
                    magic: c.magic,
                    vitality: c.vitality,
                    spirit: c.spirit,
                    protection_materia: slot
                        .protection_materia(c.id)
                        .into_iter()
                        .map(|m| SocketedMateriaDto {
                            position: m.position,
                            materia_uid: m.materia_uid,
                            item_id: m.item_id.0,
                            level: m.level,
                            ap: m.ap,
                        })
                        .collect(),
                })
                .collect(),
            inventory: slot
                .inventory
                .iter()
                .map(|i| InventoryDto {
                    slot: i.slot,
                    item_id: i.item_id.0,
                    quantity: i.quantity,
                    category: i.category.raw(),
                })
                .collect(),
            weapons: slot
                .weapons
                .iter()
                .map(|w| WeaponDto {
                    slot: w.slot,
                    item_id: w.item_id.0,
                    equipment_uid: w.equipment_uid,
                    materia_slot_refs: w.materia_slot_refs.to_vec(),
                    upgrade_nodes: w.upgrade_nodes.clone(),
                })
                .collect(),
            equipment: slot
                .equipment
                .iter()
                .map(|e| EquipmentDto {
                    character: e.character.raw(),
                    weapon_ref: e.weapon_ref,
                    armor_ref: e.armor_ref,
                    accessory_ref: e.accessory_ref,
                })
                .collect(),
            protection_refs: slot
                .protection_slot_refs
                .iter()
                .map(|r| r.to_vec())
                .collect(),
            summon_refs: slot.summon_refs.clone(),
            materia: slot
                .materia
                .iter()
                .map(|m| MateriaDto {
                    slot: m.slot,
                    item_id: m.item_id.0,
                    level: m.level,
                    ap: m.ap,
                    owner: m.owner.raw(),
                })
                .collect(),
            chapter: slot.chapter.as_ref().map(|c| ChapterDto {
                is_active: c.is_active != 0,
                chapter_id: c.chapter_id,
                party_status: c.party_status.iter().map(|s| s.raw()).collect(),
            }),
        }
    }
}

impl SaveDto {
    /// Returns the DTO with the handle the UI will use to edit this file.
    #[must_use]
    pub fn with_handle(mut self, handle: u32) -> Self {
        self.handle = handle;
        self
    }

    /// Builds the DTO of `save`, whose file name is `file_name`.
    ///
    /// # Errors
    /// Returns the library's message if a slot cannot be decoded.
    pub fn from_save(file_name: String, save: &SaveFile) -> Result<Self, String> {
        let warnings = save.warnings().iter().map(|w| format!("{w:?}")).collect();
        let writable = save.is_writable();
        match save.kind() {
            FileKind::Settings => Ok(Self {
                handle: 0,
                file_name,
                kind: "settings",
                writable,
                warnings,
                issues: Vec::new(),
                slot: None,
            }),
            FileKind::Slot => {
                let slot = save.slot().map_err(|e| e.to_string())?;
                let issues = slot.check().iter().map(ToString::to_string).collect();
                Ok(Self {
                    handle: 0,
                    file_name,
                    kind: "slot",
                    writable,
                    warnings,
                    issues,
                    slot: Some(SlotDto::from_slot(&slot)),
                })
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn synthetic_slot_converts_and_serializes_camel_case() {
        let save = SaveFile::from_bytes(ff7r_save::fixtures::consistent_slot()).unwrap();
        let dto = SaveDto::from_save("ff7remake000.sav".into(), &save).unwrap();
        assert_eq!(dto.kind, "slot");
        let slot = dto.slot.as_ref().unwrap();
        assert_eq!(slot.gil, Some(350));
        assert_eq!(slot.progress.chapter_number, 2);
        let json = serde_json::to_string(&dto).unwrap();
        assert!(json.contains("\"fileName\""));
        assert!(json.contains("\"handle\":0"));
        assert!(json.contains("\"playTimeSeconds\""));
        assert!(json.contains("\"protectionMateria\""));
        assert!(
            slot.characters
                .iter()
                .all(|c| c.protection_materia.len() <= 8)
        );
        assert_eq!(dto.with_handle(7).handle, 7);
    }
}
