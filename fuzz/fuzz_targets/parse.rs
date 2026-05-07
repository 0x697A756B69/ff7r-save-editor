//! Arbitrary bytes must never make the parser or the typed reader panic.
#![no_main]

use ff7r_save::SaveFile;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    if let Ok(save) = SaveFile::from_bytes(data.to_vec()) {
        assert_eq!(save.to_bytes(), data);
        if let Ok(slot) = save.slot() {
            let _ = slot.check();
            let _ = slot.gil();
        }
    }
});
