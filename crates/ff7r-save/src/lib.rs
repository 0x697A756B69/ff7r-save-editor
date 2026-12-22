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
pub mod character_edit;
mod date;
mod edit;
mod error;
mod ids;
pub mod inventory_edit;
pub mod materia_edit;
mod model;
mod save;
pub mod socket_edit;
#[cfg(any(test, feature = "test-fixtures"))]
mod testutil;
pub mod weapon_edit;
/// Synthetic save images for tests of this workspace (feature `test-fixtures`).
#[cfg(feature = "test-fixtures")]
pub mod fixtures {
    /// A valid, consistent synthetic slot file (chapter 2, gil 350, item 1 x22).
    #[must_use]
    pub fn consistent_slot() -> Vec<u8> {
        crate::testutil::consistent_slot()
    }
}
mod write;

pub use blocks::{
    Block, Chain, Content, FileKind, SETTINGS_SIZE, SLOT_SIZE, Tag, Warning, parse_chain,
};
pub use character_edit::{CharacterEdit, set_character};
pub use date::DateTimeUtc;
pub use edit::{EditError, GIL_RANGE, QUANTITY_RANGE};
pub use error::{AppError, Rule, SaveError};
pub use ids::{CharacterId, ItemCategory, ItemId, PartyStatus};
pub use model::{
    ChapterState, Character, Equipment, GIL_ITEM_ID, InventoryEntry, Issue, MateriaEntry, Progress,
    SlotData, SocketedMateria, WeaponEntry,
};
pub use save::{MAX_FILE_LEN, SaveFile};
pub use write::{
    GAME_PROCESS_NAMES, ProcessProbe, Step, SystemProbe, WriteError, WriteReport, write_safely,
    write_with_probe,
};
