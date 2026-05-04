//! Unofficial library to read and write FF7 Remake Intergrade save files.
//!
//! Not affiliated with Square Enix.
#![cfg_attr(
    test,
    allow(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::indexing_slicing,
        clippy::arithmetic_side_effects
    )
)]

mod blocks;
mod bytes;
mod date;
mod error;
mod ids;
mod model;
mod save;
#[cfg(test)]
mod testutil;
mod write;

pub use blocks::{
    Block, Chain, Content, FileKind, SETTINGS_SIZE, SLOT_SIZE, Tag, Warning, parse_chain,
};
pub use date::DateTimeUtc;
pub use error::{Rule, SaveError};
pub use ids::{CharacterId, ItemCategory, ItemId, PartyStatus};
pub use model::{
    ChapterState, Character, Equipment, GIL_ITEM_ID, InventoryEntry, MateriaEntry, Progress,
    SlotData, WeaponEntry,
};
pub use save::{MAX_FILE_LEN, SaveFile};
pub use write::{
    GAME_PROCESS_NAME, ProcessProbe, Step, SystemProbe, WriteError, WriteReport, write_safely,
};
