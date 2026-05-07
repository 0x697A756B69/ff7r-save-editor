//! Field edits on corrupted synthetic slots must never panic and must read back.
//!
//! Input: 4 bytes gil, 4 bytes quantity, then 5-byte records (u32 offset, u8 value) that
//! corrupt a valid synthetic slot before the edits are applied.
#![no_main]

use std::sync::OnceLock;

use ff7r_save::{ItemId, SaveFile, fixtures};
use libfuzzer_sys::fuzz_target;

static BASE: OnceLock<Vec<u8>> = OnceLock::new();

fuzz_target!(|data: &[u8]| {
    let (Some(g), Some(q), Some(rest)) = (data.get(0..4), data.get(4..8), data.get(8..)) else {
        return;
    };
    let gil = i32::from_le_bytes([g[0], g[1], g[2], g[3]]);
    let qty = i32::from_le_bytes([q[0], q[1], q[2], q[3]]);
    let mut img = BASE.get_or_init(fixtures::consistent_slot).clone();
    for rec in rest.chunks_exact(5) {
        let off = u32::from_le_bytes([rec[0], rec[1], rec[2], rec[3]]) as usize % img.len();
        img[off] = rec[4];
    }
    let Ok(mut save) = SaveFile::from_bytes(img.clone()) else {
        return;
    };
    if save.set_gil(gil).is_ok() {
        assert_eq!(save.to_bytes().len(), img.len());
        assert_eq!(save.slot().unwrap().gil(), Some(gil));
    } else {
        assert_eq!(save.to_bytes(), img.as_slice());
    }
    let _ = save.set_item_quantity(ItemId(1), qty);
    assert!(SaveFile::from_bytes(save.to_bytes().to_vec()).is_ok());
});
