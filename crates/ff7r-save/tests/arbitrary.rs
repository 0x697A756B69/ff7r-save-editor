//! Property tests: arbitrary or corrupted input must never panic.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
#![allow(clippy::indexing_slicing, clippy::arithmetic_side_effects)]

use ff7r_save::{SETTINGS_SIZE, SLOT_SIZE, SaveFile, parse_chain};
use proptest::prelude::*;

/// Builds a minimal valid settings file (COSD block + terminal block).
fn settings_image() -> Vec<u8> {
    let mut v = vec![0u8; SETTINGS_SIZE];
    v[0] = 5;
    v[2] = 1;
    v[4..8].copy_from_slice(&0x410i32.to_le_bytes());
    v[0x10..0x20].copy_from_slice(&b"COSD".repeat(4));
    v[0x20..0x24].copy_from_slice(&1i32.to_le_bytes());
    v[0x24..0x28].copy_from_slice(&0x400u32.to_le_bytes());
    v[0x410 - 16..0x410].copy_from_slice(&b"COSD".repeat(4));
    v[0x410] = 4;
    v[0x412] = 1;
    v
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(256))]

    #[test]
    fn arbitrary_bytes_never_panic(data in proptest::collection::vec(any::<u8>(), 0..2048)) {
        let _ = parse_chain(&data);
        let _ = SaveFile::from_bytes(data);
    }

    #[test]
    fn corrupted_settings_never_panic(edits in proptest::collection::vec((0..SETTINGS_SIZE, any::<u8>()), 1..16)) {
        let mut img = settings_image();
        prop_assert!(SaveFile::from_bytes(img.clone()).is_ok());
        for (i, b) in edits {
            img[i] = b;
        }
        if let Ok(save) = SaveFile::from_bytes(img.clone()) {
            prop_assert_eq!(save.to_bytes(), img.as_slice());
            let _ = save.slot();
        }
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(8))]

    /// Header-sized corruptions of a slot-sized file (all zeros but a tag) must be rejected cleanly.
    #[test]
    fn slot_sized_garbage_never_panics(edits in proptest::collection::vec((0..0x60usize, any::<u8>()), 1..8)) {
        let mut img = vec![0u8; SLOT_SIZE];
        img[0x10..0x20].copy_from_slice(&b"RESD".repeat(4));
        for (i, b) in edits {
            img[i] = b;
        }
        if let Ok(save) = SaveFile::from_bytes(img) {
            let _ = save.slot();
        }
    }
}
