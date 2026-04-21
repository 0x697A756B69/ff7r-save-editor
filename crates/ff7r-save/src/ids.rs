//! Typed identifiers and enumerations. Every enum keeps an `Unknown` variant so no
//! raw value is ever lost or rejected.

/// Character identifier (spec 03 section 1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CharacterId {
    /// Cloud (0).
    Cloud,
    /// Barret (1).
    Barret,
    /// Tifa (2).
    Tifa,
    /// Aerith (3).
    Aerith,
    /// Red XIII (4).
    RedXiii,
    /// Yuffie, Intermission DLC (5).
    Yuffie,
    /// Sonon, Intermission DLC (6).
    Sonon,
    /// Unused slot (7).
    Unused7,
    /// Unused (8).
    Unused8,
    /// No character / not equipped (9).
    NoOne,
    /// Any other value, kept as read.
    Unknown(u32),
}

impl CharacterId {
    /// Converts a raw value.
    #[must_use]
    pub fn from_raw(v: u32) -> Self {
        match v {
            0 => Self::Cloud,
            1 => Self::Barret,
            2 => Self::Tifa,
            3 => Self::Aerith,
            4 => Self::RedXiii,
            5 => Self::Yuffie,
            6 => Self::Sonon,
            7 => Self::Unused7,
            8 => Self::Unused8,
            9 => Self::NoOne,
            other => Self::Unknown(other),
        }
    }

    /// The raw value.
    #[must_use]
    pub fn raw(self) -> u32 {
        match self {
            Self::Cloud => 0,
            Self::Barret => 1,
            Self::Tifa => 2,
            Self::Aerith => 3,
            Self::RedXiii => 4,
            Self::Yuffie => 5,
            Self::Sonon => 6,
            Self::Unused7 => 7,
            Self::Unused8 => 8,
            Self::NoOne => 9,
            Self::Unknown(v) => v,
        }
    }

    /// Display name.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Cloud => "Cloud",
            Self::Barret => "Barret",
            Self::Tifa => "Tifa",
            Self::Aerith => "Aerith",
            Self::RedXiii => "Red XIII",
            Self::Yuffie => "Yuffie",
            Self::Sonon => "Sonon",
            Self::Unused7 | Self::Unused8 => "(unused)",
            Self::NoOne => "(none)",
            Self::Unknown(_) => "(unknown)",
        }
    }
}

/// Inventory category (spec 03 section 3).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ItemCategory {
    /// Consumable (0).
    Consumable,
    /// Currency such as gil (1).
    Currency,
    /// Key item (2).
    KeyItem,
    /// Armor / bracelet (8).
    Armor,
    /// Accessory (9).
    Accessory,
    /// Music track (10).
    MusicTrack,
    /// Any other value, kept as read.
    Unknown(i32),
}

impl ItemCategory {
    /// Converts a raw value.
    #[must_use]
    pub fn from_raw(v: i32) -> Self {
        match v {
            0 => Self::Consumable,
            1 => Self::Currency,
            2 => Self::KeyItem,
            8 => Self::Armor,
            9 => Self::Accessory,
            10 => Self::MusicTrack,
            other => Self::Unknown(other),
        }
    }

    /// The raw value.
    #[must_use]
    pub fn raw(self) -> i32 {
        match self {
            Self::Consumable => 0,
            Self::Currency => 1,
            Self::KeyItem => 2,
            Self::Armor => 8,
            Self::Accessory => 9,
            Self::MusicTrack => 10,
            Self::Unknown(v) => v,
        }
    }
}

/// Status of a character in the party (spec 03 section 2).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PartyStatus {
    /// Hidden / absent (0).
    Hidden,
    /// In the active party (1).
    Active,
    /// Not in the active party (2).
    Reserve,
    /// Guest (5).
    Guest,
    /// Any other value (3, 4, ...), kept as read.
    Unknown(u32),
}

impl PartyStatus {
    /// Converts a raw value.
    #[must_use]
    pub fn from_raw(v: u32) -> Self {
        match v {
            0 => Self::Hidden,
            1 => Self::Active,
            2 => Self::Reserve,
            5 => Self::Guest,
            other => Self::Unknown(other),
        }
    }

    /// The raw value.
    #[must_use]
    pub fn raw(self) -> u32 {
        match self {
            Self::Hidden => 0,
            Self::Active => 1,
            Self::Reserve => 2,
            Self::Guest => 5,
            Self::Unknown(v) => v,
        }
    }
}

/// Raw item identifier (consumable, key item, weapon, armor, accessory or materia).
///
/// Name tables live in the data files, not in this crate.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ItemId(pub i32);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn character_round_trips_every_small_value() {
        for v in 0..300u32 {
            assert_eq!(CharacterId::from_raw(v).raw(), v);
        }
        assert_eq!(CharacterId::from_raw(0), CharacterId::Cloud);
        assert_eq!(CharacterId::from_raw(9), CharacterId::NoOne);
        assert_eq!(CharacterId::from_raw(77), CharacterId::Unknown(77));
        assert_eq!(CharacterId::from_raw(4).name(), "Red XIII");
    }

    #[test]
    fn category_round_trips_including_negative() {
        for v in -5..50i32 {
            assert_eq!(ItemCategory::from_raw(v).raw(), v);
        }
        assert_eq!(ItemCategory::from_raw(8), ItemCategory::Armor);
        assert_eq!(ItemCategory::from_raw(-1), ItemCategory::Unknown(-1));
    }

    #[test]
    fn party_status_round_trips() {
        for v in 0..20u32 {
            assert_eq!(PartyStatus::from_raw(v).raw(), v);
        }
        assert_eq!(PartyStatus::from_raw(3), PartyStatus::Unknown(3));
        assert_eq!(PartyStatus::from_raw(1), PartyStatus::Active);
    }
}
