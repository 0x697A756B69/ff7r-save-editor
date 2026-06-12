//! Block chain parser and validator (rules R1..R12 of the format specification).

use std::ops::Range;

use crate::bytes::{i32_at, slice, u8_at, u32_at};
use crate::error::{Rule, SaveError};

/// Exact size of a slot save file (`ff7remakeNNN.sav`).
pub const SLOT_SIZE: usize = 0x8F_F680;
/// Exact size of a settings file (`ff7remakecommon.sav`, `ff7remakedevice.sav`).
pub const SETTINGS_SIZE: usize = 0x420;

const BLOCK_HEADER_LEN: usize = 0x10;
const CONTENT_HEADER_LEN: usize = 0x18;
const BODY_START: usize = 0x28;
const EMPTY_BLOCK_LEN: usize = 0x6_6110;
const SLOT_BLOCKS: usize = 24;
const SETTINGS_BLOCKS: usize = 2;
const TERMINAL: [u8; 16] = [4, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];

/// Kind of save file, deduced from its size and first block.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileKind {
    /// A game slot (`ff7remakeNNN.sav`).
    Slot,
    /// A settings file (`ff7remakecommon.sav` or `ff7remakedevice.sav`).
    Settings,
}

/// Content tag of a filled block.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tag {
    /// Global game state.
    Resd,
    /// Chapter / area state.
    Losd,
    /// Settings.
    Cosd,
}

impl Tag {
    fn from_repeated(b: &[u8]) -> Option<Self> {
        let first = b.get(..4)?;
        let tag = match first {
            b"RESD" => Self::Resd,
            b"LOSD" => Self::Losd,
            b"COSD" => Self::Cosd,
            _ => return None,
        };
        (b.len() == 16 && b.chunks(4).all(|c| c == first)).then_some(tag)
    }

    /// The four ASCII letters of the tag.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Resd => "RESD",
            Self::Losd => "LOSD",
            Self::Cosd => "COSD",
        }
    }

    /// Size in bytes of the block body for this tag.
    #[must_use]
    pub fn body_len(self) -> usize {
        match self {
            Self::Resd => 0x4_FFE8,
            Self::Losd => 0x6_60E8,
            Self::Cosd => 0x3E8,
        }
    }

    /// The `format_version` the specification documents for this tag.
    #[must_use]
    pub fn expected_version(self) -> i32 {
        match self {
            Self::Resd => 7,
            Self::Losd => 13,
            Self::Cosd => 1,
        }
    }

    fn footer_offset(self) -> usize {
        match self {
            Self::Resd => 0x4_FFD4,
            Self::Losd | Self::Cosd => self.body_len().saturating_sub(16),
        }
    }
}

/// What a block contains.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Content {
    /// The 16-byte terminal block.
    Terminal,
    /// A chapter-sized block that is all zeros.
    Empty,
    /// A block with a tag and a body.
    Filled {
        /// Content tag.
        tag: Tag,
        /// Value of the `format_version` field.
        format_version: i32,
    },
}

/// A validated block of the chain.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Block {
    /// Absolute offset of the block header.
    pub offset: usize,
    /// Absolute offset just past the block.
    pub end: usize,
    /// `block_group` header byte.
    pub group: u8,
    /// `block_index` header byte.
    pub rank: u8,
    /// `block_flag` header byte (meaning unknown).
    pub flag: u8,
    /// What the block contains.
    pub content: Content,
}

impl Block {
    /// Absolute range of the body, for filled blocks only.
    #[must_use]
    pub fn body_range(&self) -> Option<Range<usize>> {
        match self.content {
            Content::Filled { tag, .. } => {
                let start = self.offset.checked_add(BODY_START)?;
                Some(start..start.checked_add(tag.body_len())?)
            }
            _ => None,
        }
    }
}

/// A non-fatal finding: the file can be read but should not be written.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Warning {
    /// `format_version` differs from the documented value.
    UnexpectedVersion {
        /// Block position in the chain.
        block: usize,
        /// The block tag.
        tag: Tag,
        /// The value found.
        found: i32,
    },
    /// The block breaks a layout rule (R10a..R10d).
    UnexpectedLayout {
        /// Block position in the chain.
        block: usize,
    },
    /// The chapter blocks follow rules R10a..R10d but not a layout seen in real saves
    /// (main game or Intermission): readable, not writable.
    UnknownChapterLayout,
}

/// Result of parsing a file: its kind, its blocks, and any warnings.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Chain {
    /// Kind of file.
    pub kind: FileKind,
    /// Blocks in file order; the last one is the terminal block.
    pub blocks: Vec<Block>,
    /// Non-fatal findings.
    pub warnings: Vec<Warning>,
}

fn fail<T>(rule: Rule, offset: usize) -> Result<T, SaveError> {
    Err(SaveError::Structure { rule, offset })
}

fn settings_layout_ok(i: usize, b: &Block) -> bool {
    match i {
        0 => {
            b.group == 5
                && b.rank == 0
                && matches!(b.content, Content::Filled { tag: Tag::Cosd, .. })
        }
        _ => b.content == Content::Terminal,
    }
}

fn is_chapter_like(c: Content) -> bool {
    matches!(c, Content::Empty | Content::Filled { tag: Tag::Losd, .. })
}

/// Highest `block_index` (exclusive) a chapter block may carry: 0..=17 main game, 18..=19
/// Intermission (spec 00 section 4.1).
const CHAPTER_RANKS: u8 = 20;

/// Rule R10c: the first body byte of a LOSD block repeats the `block_index` of its header.
fn body_index_matches(bytes: &[u8], b: &Block) -> bool {
    b.body_range()
        .and_then(|r| r.start.checked_add(1))
        .and_then(|at| u8_at(bytes, at))
        .is_some_and(|v| v == b.rank)
}

/// Rules R10 / R10a..R10e for a slot file; pushes one warning per offending block.
fn check_slot_layout(bytes: &[u8], blocks: &[Block], warnings: &mut Vec<Warning>) {
    let mut seen = std::collections::BTreeSet::new();
    let mut main_game = true;
    let mut intermission = true;
    let mut gap = false;
    for (i, b) in blocks.iter().enumerate() {
        let is_resd = matches!(b.content, Content::Filled { tag: Tag::Resd, .. });
        let filled = matches!(b.content, Content::Filled { .. });
        let ok = match i {
            0 => b.group == 0 && is_resd,
            // Group 1: the contents are found by `block_index`, never by position.
            1..=18 => {
                b.group == 1
                    && is_chapter_like(b.content)
                    && if filled {
                        b.rank < CHAPTER_RANKS
                            && seen.insert(b.rank)
                            && body_index_matches(bytes, b)
                    } else {
                        usize::from(b.rank) == i.saturating_sub(1)
                    }
            }
            // Block 19 is an earlier state, not a mirror of block 0 (R10e).
            19 => b.group == 2 && is_resd,
            20..=22 => {
                b.group == 3
                    && is_chapter_like(b.content)
                    && if filled {
                        b.rank < CHAPTER_RANKS && body_index_matches(bytes, b)
                    } else {
                        b.rank == 0
                    }
            }
            _ => b.content == Content::Terminal,
        };
        if !ok {
            warnings.push(Warning::UnexpectedLayout { block: i });
        }
        if (1..=18).contains(&i) {
            if filled {
                main_game &= usize::from(b.rank) == i.saturating_sub(1);
                intermission &= !gap && usize::from(b.rank) == i.saturating_add(17);
            } else {
                gap = true;
            }
        }
    }
    if !main_game && !intermission {
        warnings.push(Warning::UnknownChapterLayout);
    }
}

/// Parses and validates the block chain of `bytes` (rules R1..R12).
///
/// # Errors
/// Returns [`SaveError::Structure`] on the first violated rule.
pub fn parse_chain(bytes: &[u8]) -> Result<Chain, SaveError> {
    let (kind, first_tag, max_blocks) = match bytes.len() {
        SLOT_SIZE => (FileKind::Slot, Tag::Resd, SLOT_BLOCKS),
        SETTINGS_SIZE => (FileKind::Settings, Tag::Cosd, SETTINGS_BLOCKS),
        _ => return fail(Rule::Size, 0),
    };
    if slice(bytes, 0x10, 16).and_then(Tag::from_repeated) != Some(first_tag) {
        return fail(Rule::FirstTag, 0x10);
    }

    let mut blocks: Vec<Block> = Vec::new();
    let mut warnings = Vec::new();
    let mut offset = 0usize;
    loop {
        if blocks.len() >= max_blocks {
            return fail(Rule::TooManyBlocks, offset);
        }
        let block = parse_block(bytes, offset)?;
        let index = blocks.len();
        if let Content::Filled {
            tag,
            format_version,
        } = block.content
        {
            if format_version != tag.expected_version() {
                warnings.push(Warning::UnexpectedVersion {
                    block: index,
                    tag,
                    found: format_version,
                });
            }
        }
        if kind == FileKind::Settings && !settings_layout_ok(index, &block) {
            warnings.push(Warning::UnexpectedLayout { block: index });
        }
        let done = block.content == Content::Terminal;
        offset = block.end;
        blocks.push(block);
        if done {
            break;
        }
    }
    if offset != bytes.len() {
        return fail(Rule::Terminal, offset);
    }
    if kind == FileKind::Slot {
        check_slot_layout(bytes, &blocks, &mut warnings);
    }
    if blocks.len() != max_blocks {
        warnings.push(Warning::UnexpectedLayout {
            block: blocks.len(),
        });
    }
    Ok(Chain {
        kind,
        blocks,
        warnings,
    })
}

fn parse_block(bytes: &[u8], offset: usize) -> Result<Block, SaveError> {
    let Some(head) = slice(bytes, offset, BLOCK_HEADER_LEN) else {
        return fail(Rule::Truncated, offset);
    };
    let group = u8_at(head, 0).unwrap_or(0);
    let rank = u8_at(head, 1).unwrap_or(0);
    let flag = u8_at(head, 2).unwrap_or(0);

    if group == 4 {
        if head != TERMINAL {
            return fail(Rule::Terminal, offset);
        }
        let end = offset.checked_add(BLOCK_HEADER_LEN);
        return match end {
            Some(end) => Ok(Block {
                offset,
                end,
                group,
                rank,
                flag,
                content: Content::Terminal,
            }),
            None => fail(Rule::Terminal, offset),
        };
    }

    let reserved_ok =
        u8_at(head, 3) == Some(0) && slice(head, 8, 8).is_some_and(|r| r.iter().all(|&b| b == 0));
    if !reserved_ok {
        return fail(Rule::Reserved, offset);
    }
    if slice(bytes, offset, BODY_START).is_none() {
        return fail(Rule::Truncated, offset);
    }
    let next = match i32_at(head, 4).map(usize::try_from) {
        Some(Ok(n)) if n > offset && n <= bytes.len() => n,
        _ => return fail(Rule::Chain, offset),
    };
    let size = next.saturating_sub(offset);

    let tag_pos = offset.saturating_add(BLOCK_HEADER_LEN);
    let tag_bytes = slice(bytes, tag_pos, 16).unwrap_or(&[]);
    if tag_bytes.iter().all(|&b| b == 0) {
        // Empty block: fixed size, entirely zero after the block header.
        if size != EMPTY_BLOCK_LEN {
            return fail(Rule::Length, offset);
        }
        let rest = slice(bytes, tag_pos, size.saturating_sub(BLOCK_HEADER_LEN));
        if !rest.is_some_and(|r| r.iter().all(|&b| b == 0)) {
            return fail(Rule::EmptyNotZero, offset);
        }
        return Ok(Block {
            offset,
            end: next,
            group,
            rank,
            flag,
            content: Content::Empty,
        });
    }
    let Some(tag) = Tag::from_repeated(tag_bytes) else {
        return fail(Rule::Tag, tag_pos);
    };
    let version_pos = offset.saturating_add(0x20);
    let length_pos = offset.saturating_add(0x24);
    let format_version = i32_at(bytes, version_pos).unwrap_or(0);
    let content_length = u32_at(bytes, length_pos);
    let expected_length = tag.body_len().checked_add(CONTENT_HEADER_LEN);
    let expected_size = expected_length.and_then(|l| l.checked_add(BLOCK_HEADER_LEN));
    if content_length.and_then(|l| usize::try_from(l).ok()) != expected_length
        || expected_size != Some(size)
    {
        return fail(Rule::Length, offset);
    }
    let footer_pos = offset
        .checked_add(BODY_START)
        .and_then(|b| b.checked_add(tag.footer_offset()));
    let footer_ok = footer_pos
        .and_then(|p| slice(bytes, p, 16))
        .is_some_and(|f| Tag::from_repeated(f) == Some(tag));
    if !footer_ok {
        return fail(Rule::Footer, footer_pos.unwrap_or(offset));
    }
    Ok(Block {
        offset,
        end: next,
        group,
        rank,
        flag,
        content: Content::Filled {
            tag,
            format_version,
        },
    })
}

#[cfg(test)]
#[allow(clippy::indexing_slicing, clippy::arithmetic_side_effects)]
mod tests {
    use super::*;
    use crate::testutil as t;

    fn parse(img: &[u8]) -> Result<Chain, SaveError> {
        parse_chain(img)
    }

    fn rule(img: &[u8]) -> Rule {
        match parse(img) {
            Err(SaveError::Structure { rule, .. }) => rule,
            other => panic!("expected structure error, got {other:?}"),
        }
    }

    #[test]
    fn parses_slot_layout() {
        let c = parse(&t::slot(2)).unwrap();
        assert_eq!(c.kind, FileKind::Slot);
        assert_eq!(c.blocks.len(), 24);
        assert!(c.warnings.is_empty());
        assert_eq!(
            c.blocks[0].content,
            Content::Filled {
                tag: Tag::Resd,
                format_version: 7
            }
        );
        assert_eq!(c.blocks[1].offset, 0x5_0010);
        assert_eq!(c.blocks[3].content, Content::Empty);
        assert_eq!(c.blocks[19].offset, 0x77_D330);
        assert_eq!(c.blocks[23].content, Content::Terminal);
    }

    #[test]
    fn parses_settings_layout() {
        let c = parse(&t::settings()).unwrap();
        assert_eq!(c.kind, FileKind::Settings);
        assert_eq!(c.blocks.len(), 2);
        assert_eq!(c.blocks[0].group, 5);
    }

    #[test]
    fn body_range_of_global_block() {
        let c = parse(&t::slot(1)).unwrap();
        assert_eq!(c.blocks[0].body_range(), Some(0x28..0x28 + 0x4FFE8));
        assert_eq!(c.blocks[3].body_range(), None);
    }

    #[test]
    fn rejects_wrong_size() {
        assert_eq!(rule(&[0; 100]), Rule::Size);
        let mut img = t::slot(1);
        img.push(0);
        assert_eq!(rule(&img), Rule::Size);
        assert_eq!(rule(&[]), Rule::Size);
    }

    #[test]
    fn rejects_wrong_first_tag() {
        let mut img = t::slot(1);
        img[0x10..0x14].copy_from_slice(b"LOSD");
        assert_eq!(rule(&img), Rule::FirstTag);
    }

    #[test]
    fn rejects_backward_or_oversized_next_offset() {
        let mut img = t::slot(1);
        t::put_i32(&mut img, 4, 0);
        assert_eq!(rule(&img), Rule::Chain);
        t::put_i32(&mut img, 4, -5);
        assert_eq!(rule(&img), Rule::Chain);
        t::put_i32(&mut img, 4, i32::MAX);
        assert_eq!(rule(&img), Rule::Chain);
    }

    #[test]
    fn rejects_misaligned_chain() {
        let mut img = t::slot(1);
        let next = 0x50010 + 1;
        t::put_i32(&mut img, 4, next);
        assert_eq!(rule(&img), Rule::Length);
    }

    #[test]
    fn rejects_bad_content_length() {
        let mut img = t::slot(1);
        t::put_u32(&mut img, 0x24, 0x4FFFF);
        assert_eq!(rule(&img), Rule::Length);
        t::put_u32(&mut img, 0x24, u32::MAX);
        assert_eq!(rule(&img), Rule::Length);
    }

    #[test]
    fn rejects_unknown_tag() {
        let mut img = t::slot(2);
        let off = 0x5_0010 + 0x10;
        img[off..off + 16].copy_from_slice(&b"XXXX".repeat(4));
        assert_eq!(rule(&img), Rule::Tag);
    }

    #[test]
    fn rejects_nonzero_empty_block() {
        let mut img = t::slot(1);
        img[0x5_0010 + 0x6_6110 + 0x1000] = 1;
        assert_eq!(rule(&img), Rule::EmptyNotZero);
    }

    #[test]
    fn rejects_bad_footer() {
        let mut img = t::slot(1);
        img[0x28 + 0x4FFD4] = b'X';
        assert_eq!(rule(&img), Rule::Footer);
    }

    #[test]
    fn rejects_bad_terminal() {
        let mut img = t::slot(1);
        let n = img.len();
        img[n - 16] = 4;
        img[n - 14] = 0;
        assert_eq!(rule(&img), Rule::Terminal);
    }

    #[test]
    fn rejects_reserved_fields() {
        let mut img = t::slot(1);
        img[3] = 1;
        assert_eq!(rule(&img), Rule::Reserved);
        let mut img = t::slot(1);
        img[8] = 1;
        assert_eq!(rule(&img), Rule::Reserved);
    }

    #[test]
    fn unexpected_version_is_a_warning() {
        let mut img = t::slot(1);
        t::put_i32(&mut img, 0x20, 8);
        let c = parse(&img).unwrap();
        assert!(matches!(
            c.warnings.as_slice(),
            [Warning::UnexpectedVersion {
                block: 0,
                found: 8,
                ..
            }]
        ));
    }

    #[test]
    fn unexpected_layout_is_a_warning() {
        let mut img = t::slot(1);
        img[0x5_0010 + 1] = 9; // wrong block_index in group 1
        let c = parse(&img).unwrap();
        assert!(c.warnings.contains(&Warning::UnexpectedLayout { block: 1 }));
    }

    fn layout(chapters: &[(usize, u8)], previous: [Option<u8>; 3]) -> Vec<u8> {
        let mut c = [None; 18];
        for &(pos, rank) in chapters {
            c[pos - 1] = Some(rank);
        }
        t::slot_layout(c, previous)
    }

    fn warnings(img: &[u8]) -> Vec<Warning> {
        parse(img).unwrap().warnings
    }

    #[test]
    fn intermission_layout_is_known() {
        let img = layout(&[(1, 18), (2, 19)], [Some(19), None, None]);
        assert!(warnings(&img).is_empty());
    }

    #[test]
    fn sparse_main_layout_is_known() {
        let img = layout(&[(1, 0), (3, 2), (17, 16)], [Some(13), None, None]);
        assert!(warnings(&img).is_empty());
    }

    #[test]
    fn block_19_may_differ_from_block_0() {
        let mut img = t::slot(2);
        let b19 = t::block19_offset(&img);
        img[b19 + 0x28 + 0x288] ^= 0x55;
        assert!(warnings(&img).is_empty());
    }

    #[test]
    fn coherent_but_unknown_layout_is_readable_with_one_warning() {
        let img = layout(&[(1, 5)], [Some(1), None, None]);
        assert_eq!(warnings(&img), [Warning::UnknownChapterLayout]);
    }

    #[test]
    fn duplicate_or_large_block_index_is_flagged() {
        let img = layout(&[(1, 0), (2, 0)], [Some(1), None, None]);
        assert!(warnings(&img).contains(&Warning::UnexpectedLayout { block: 2 }));
        let img = layout(&[(1, 20)], [Some(1), None, None]);
        assert!(warnings(&img).contains(&Warning::UnexpectedLayout { block: 1 }));
    }

    #[test]
    fn body_index_must_match_header() {
        let mut img = t::slot(2);
        img[0x5_0010 + 0x6_6110 + 0x28 + 1] = 9;
        assert_eq!(warnings(&img), [Warning::UnexpectedLayout { block: 2 }]);
    }

    #[test]
    fn empty_blocks_keep_position_based_index() {
        let mut img = t::slot(1);
        img[0x5_0010 + 0x6_6110 + 1] = 7; // empty block at position 2
        assert!(warnings(&img).contains(&Warning::UnexpectedLayout { block: 2 }));
    }

    #[test]
    fn previous_state_blocks_follow_r10d() {
        let img = layout(&[(1, 0), (2, 1)], [Some(20), None, None]);
        assert!(warnings(&img).contains(&Warning::UnexpectedLayout { block: 20 }));
        let mut img = t::slot(2);
        let b21 = 0x7C_D340 + 0x6_6110;
        img[b21 + 1] = 3;
        assert!(warnings(&img).contains(&Warning::UnexpectedLayout { block: 21 }));
        // a previous-state block needs not equal any group 1 block
        let img = layout(&[(1, 0), (2, 1)], [Some(13), Some(8), None]);
        assert!(warnings(&img).is_empty());
    }

    #[test]
    fn never_panics_on_truncated_inputs() {
        let img = t::settings();
        for n in 0..img.len() {
            let _ = parse(&img[..n]);
        }
    }
}
