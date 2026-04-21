//! Synthetic save images for tests (the real samples are optional).
#![allow(clippy::indexing_slicing, clippy::arithmetic_side_effects)]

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
    let global = filled(0, 0, b"RESD", 7, RESD_BODY);
    let mut blocks = vec![global.clone()];
    for i in 0..18 {
        if i < filled_chapters {
            blocks.push(filled(1, i as u8, b"LOSD", 13, LOSD_BODY));
        } else {
            blocks.push(empty(1, i as u8, 0));
        }
    }
    let mut copy = global;
    copy[0] = 2;
    blocks.push(copy);
    blocks.push(filled(3, 1, b"LOSD", 13, LOSD_BODY));
    blocks.push(empty(3, 0, 1));
    blocks.push(empty(3, 0, 1));
    blocks.push(terminal());
    chain(blocks)
}

/// A valid common/device file.
pub(crate) fn settings() -> Vec<u8> {
    chain(vec![filled(5, 0, b"COSD", 1, COSD_BODY), terminal()])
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
