//! Synthetic save images for tests (the real samples are optional).
#![allow(clippy::indexing_slicing, clippy::arithmetic_side_effects, dead_code)]

pub(crate) const RESD_BODY: usize = 0x4FFE8;
pub(crate) const LOSD_BODY: usize = 0x660E8;
pub(crate) const COSD_BODY: usize = 0x3E8;

fn header(group: u8, rank: u8, flag: u8, next: usize) -> Vec<u8> {
    let mut h = vec![group, rank, flag, 0];
    h.extend_from_slice(&(next as i32).to_le_bytes());
    h.extend_from_slice(&[0; 8]);
    h
}

/// A filled block: header, tag x4, version, content length, body, footer.
pub(crate) fn filled(group: u8, rank: u8, tag: &[u8; 4], version: i32, body: usize) -> Vec<u8> {
    let total = 0x28 + body;
    let mut b = header(group, rank, 1, 0);
    b.extend_from_slice(&tag.repeat(4));
    b.extend_from_slice(&version.to_le_bytes());
    b.extend_from_slice(&((body + 0x18) as u32).to_le_bytes());
    b.resize(total, 0);
    if tag == b"LOSD" {
        // Spec 02 section B: body byte 0x001 repeats the block_index of the header.
        b[0x29] = rank;
    }
    let foot = if tag == b"RESD" {
        body - 0x14
    } else {
        body - 16
    };
    b[0x28 + foot..0x28 + foot + 16].copy_from_slice(&tag.repeat(4));
    b
}

pub(crate) fn empty(group: u8, rank: u8, flag: u8) -> Vec<u8> {
    let mut b = header(group, rank, flag, 0);
    b.resize(0x66110, 0);
    b
}

pub(crate) fn terminal() -> Vec<u8> {
    let mut b = header(4, 0, 1, 0);
    b.truncate(16);
    b
}

/// Concatenates blocks and patches every `next_block_offset`.
pub(crate) fn chain(blocks: Vec<Vec<u8>>) -> Vec<u8> {
    let mut out = Vec::new();
    let n = blocks.len();
    for (i, mut b) in blocks.into_iter().enumerate() {
        let start = out.len();
        if i + 1 < n {
            let next = (start + b.len()) as i32;
            b[4..8].copy_from_slice(&next.to_le_bytes());
        }
        out.extend_from_slice(&b);
    }
    out
}

/// A valid 24-block slot file. Chapter blocks 0..`filled_chapters` are LOSD.
pub(crate) fn slot(filled_chapters: usize) -> Vec<u8> {
    let mut chapters = [None; 18];
    for (i, c) in chapters.iter_mut().enumerate() {
        if i < filled_chapters {
            *c = Some(i as u8);
        }
    }
    slot_layout(chapters, [Some(1), None, None])
}

/// A valid 24-block slot file with an explicit layout: `chapters[i]` is the `block_index` of the
/// LOSD block at position `i + 1` (or `None` for an empty block); `previous` is the same for the
/// three blocks of group 3.
pub(crate) fn slot_layout(chapters: [Option<u8>; 18], previous: [Option<u8>; 3]) -> Vec<u8> {
    let global = filled(0, 0, b"RESD", 7, RESD_BODY);
    let mut blocks = vec![global.clone()];
    for (i, c) in chapters.iter().enumerate() {
        blocks.push(match c {
            Some(rank) => filled(1, *rank, b"LOSD", 13, LOSD_BODY),
            None => empty(1, i as u8, 0),
        });
    }
    let mut copy = global;
    copy[0] = 2;
    blocks.push(copy);
    for (i, c) in previous.iter().enumerate() {
        blocks.push(match c {
            Some(rank) => filled(3, *rank, b"LOSD", 13, LOSD_BODY),
            None => empty(3, 0, u8::from(i > 0)),
        });
    }
    blocks.push(terminal());
    chain(blocks)
}

/// A valid common/device file.
pub(crate) fn settings() -> Vec<u8> {
    chain(vec![filled(5, 0, b"COSD", 1, COSD_BODY), terminal()])
}

/// Body offset of the inventory table in the global block.
pub(crate) const INV: usize = 0x3_4DA8;
/// Absolute offset of the global block body.
pub(crate) const G: usize = 0x28;

/// A slot with consistent data: chapter 2, no equipment, inventory with gil (350, slot 0)
/// and one consumable (item 1, x22, slot 1). Block 19 is an exact copy of block 0's body.
pub(crate) fn consistent_slot() -> Vec<u8> {
    let mut img = slot(2);
    img[G] = 1;
    img[G + 6] = 1;
    img[G + 7] = 1;
    img[G + 0x42F5D] = 2;
    for n in 0..8 {
        for k in 0..3 {
            put_i32(&mut img, G + 0x1718 + n * 0x20 + k * 4, -1);
        }
    }
    for n in 0..8 {
        for k in 0..8 {
            put_i32(&mut img, G + 0x4_0DA8 + n * 0x30 + 0x10 + k * 4, -1);
        }
    }
    for n in 0..8 {
        put_i32(&mut img, G + 0x4_4EAC + n * 4, -1);
    }
    for i in 0..0x800 {
        put_i32(&mut img, G + INV + i * 0x18 + 8, -1);
    }
    for (i, (id, qty, cat)) in [(20, 350, 1), (1, 22, 0)].into_iter().enumerate() {
        let e = G + INV + i * 0x18;
        put_i32(&mut img, e + 8, id);
        put_i32(&mut img, e + 0xC, qty);
        put_i32(&mut img, e + 0x10, cat);
    }
    let body = RESD_BODY;
    let copy_at = block19_offset(&img) + 0x28;
    let (head, tail) = img.split_at_mut(copy_at);
    tail[..body].copy_from_slice(&head[G..G + body]);
    img
}

/// Absolute offset of block 19 (the global copy) in a synthetic slot.
pub(crate) fn block19_offset(img: &[u8]) -> usize {
    let mut off = 0;
    for _ in 0..19 {
        off = i32::from_le_bytes([img[off + 4], img[off + 5], img[off + 6], img[off + 7]]) as usize;
    }
    off
}

pub(crate) fn put_i32(img: &mut [u8], off: usize, v: i32) {
    img[off..off + 4].copy_from_slice(&v.to_le_bytes());
}
pub(crate) fn put_u32(img: &mut [u8], off: usize, v: u32) {
    img[off..off + 4].copy_from_slice(&v.to_le_bytes());
}

pub(crate) fn put_u64(img: &mut [u8], off: usize, v: u64) {
    img[off..off + 8].copy_from_slice(&v.to_le_bytes());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fixture_sizes_match_spec() {
        assert_eq!(slot(2).len(), 0x8F_F680);
        assert_eq!(settings().len(), 0x420);
    }
}
