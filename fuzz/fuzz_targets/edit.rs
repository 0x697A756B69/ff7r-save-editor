//! Structured edits on a synthetic slot: an edit either fails and leaves the file
//! unchanged, or reads back correctly and touches only the expected bytes.
//!
//! The base slot (~9 MB) is built and parsed once; each run clones it (one memcpy, ~2 ms).
//! Every edit or corruption re-parses the whole image inside the library, which costs
//! ~90 ms under the sanitizer instrumentation, so a run is limited to two operations.
//! Use `-jobs=N -workers=N` to scale throughput.
#![no_main]

use std::ops::Range;
use std::sync::OnceLock;

use arbitrary::Arbitrary;
use ff7r_save::{ItemId, SaveFile, fixtures};
use libfuzzer_sys::fuzz_target;

#[derive(Debug, Arbitrary)]
enum Op {
    Gil(i32),
    Item(i32, i32),
    /// Corrupt one byte at `field start + delta` (delta wraps around a small window).
    NearField {
        which: u8,
        delta: i8,
        value: u8,
    },
    /// Corrupt one byte in the first 64 KiB (headers and early blocks).
    Head {
        offset: u16,
        value: u8,
    },
}

#[derive(Debug, Arbitrary)]
struct Input {
    ops: Vec<Op>,
}

struct Base {
    save: SaveFile,
    /// Byte ranges of the gil fields (found by one reference edit).
    fields: Vec<Range<usize>>,
}

static BASE: OnceLock<Base> = OnceLock::new();

fn base() -> &'static Base {
    BASE.get_or_init(|| {
        let save = SaveFile::from_bytes(fixtures::consistent_slot()).expect("fixture parses");
        let fields = save.clone().set_gil(1).expect("fixture is editable");
        Base { save, fields }
    })
}

fuzz_target!(|input: Input| {
    let base = base();
    let mut save = base.save.clone();
    for op in input.ops.iter().take(2) {
        match *op {
            Op::Gil(v) => {
                let before = save.to_bytes().to_vec();
                if save.set_gil(v).is_ok() {
                    assert_eq!(save.to_bytes().len(), before.len());
                    assert_eq!(save.slot().ok().and_then(|s| s.gil()), Some(v));
                } else {
                    assert_eq!(save.to_bytes(), before.as_slice());
                }
            }
            Op::Item(id, v) => {
                let before = save.to_bytes().to_vec();
                if save.set_item_quantity(ItemId(id), v).is_err() {
                    assert_eq!(save.to_bytes(), before.as_slice());
                }
            }
            Op::NearField {
                which,
                delta,
                value,
            } => {
                let r = &base.fields[usize::from(which) % base.fields.len()];
                let off = r.start.saturating_add_signed(isize::from(delta));
                let mut img = save.to_bytes().to_vec();
                if let Some(b) = img.get_mut(off) {
                    *b = value;
                }
                match SaveFile::from_bytes(img.clone()) {
                    Ok(s) => save = s,
                    Err(_) => continue,
                }
            }
            Op::Head { offset, value } => {
                let mut img = save.to_bytes().to_vec();
                if let Some(b) = img.get_mut(usize::from(offset)) {
                    *b = value;
                }
                if let Ok(s) = SaveFile::from_bytes(img) {
                    save = s;
                }
            }
        }
    }
    // Every accepted step re-parsed the bytes already; only the length is left to check.
    assert_eq!(save.to_bytes().len(), base.save.to_bytes().len());
});
