//! Error types.

use std::fmt;

use serde::Serialize;

/// A structural rule of the save format that a file violated.
///
/// The `R*` names refer to the validation rules of the format specification.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum Rule {
    /// R1: the file size is not one of the known sizes.
    #[error("unexpected file size")]
    Size,
    /// R2: the first block tag does not match the file kind.
    #[error("first block tag is not valid for this file size")]
    FirstTag,
    /// R3: the next-block offset is not strictly forward or exceeds the file.
    #[error("block chain offset is invalid")]
    Chain,
    /// R3: more blocks than any known layout contains.
    #[error("too many blocks")]
    TooManyBlocks,
    /// R4: not enough bytes left for a block header.
    #[error("truncated block header")]
    Truncated,
    /// R5: the block tag is neither a known tag repeated four times nor all zeros.
    #[error("unknown block tag")]
    Tag,
    /// R6: content length or block size does not match the tag.
    #[error("content length mismatch")]
    Length,
    /// R7: an empty block contains non-zero bytes.
    #[error("empty block is not zero-filled")]
    EmptyNotZero,
    /// R8: the footer tag is missing or wrong.
    #[error("block footer tag mismatch")]
    Footer,
    /// R9: the terminal block is malformed or not at the very end of the file.
    #[error("terminal block malformed")]
    Terminal,
    /// R12: a reserved header field is not zero.
    #[error("reserved header field is not zero")]
    Reserved,
}

/// Errors returned by the save library.
#[derive(Debug, thiserror::Error)]
pub enum SaveError {
    /// The file violates a structural rule at the given absolute offset.
    #[error("invalid save file: {rule} (offset {offset:#x})")]
    Structure {
        /// The violated rule.
        rule: Rule,
        /// Absolute offset in the file where the violation was detected.
        offset: usize,
    },
    /// The file on disk is larger than any valid save file; it was not read.
    #[error("file too large ({len} bytes)")]
    FileTooLarge {
        /// Size reported by the file system.
        len: u64,
    },
    /// An I/O error occurred while reading the file.
    #[error("i/o error: {0}")]
    Io(#[from] std::io::Error),
    /// The operation needs a slot file (`ff7remakeNNN.sav`).
    #[error("this operation requires a slot save file")]
    NotASlot,
    /// A block that must exist and be filled is missing or empty.
    #[error("required block {index} is missing or empty")]
    MissingBlock {
        /// Block position in the chain.
        index: usize,
    },
    /// A field lies outside its block body (should not happen on a validated file).
    #[error("field at body offset {offset:#x} is out of bounds")]
    OutOfBounds {
        /// Offset relative to the block body.
        offset: usize,
    },
}

/// Error sent to the UI: a stable `code` the UI translates, plus a technical `detail`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct AppError {
    /// Stable machine-readable code.
    pub code: &'static str,
    /// Technical detail (never contains the user's profile path).
    pub detail: String,
}

impl AppError {
    /// Builds an error.
    pub fn new(code: &'static str, detail: impl Into<String>) -> Self {
        Self {
            code,
            detail: detail.into(),
        }
    }
}

impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.code, self.detail)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn structure_error_displays_rule_and_offset() {
        let e = SaveError::Structure {
            rule: Rule::Chain,
            offset: 0x10,
        };
        assert_eq!(
            e.to_string(),
            "invalid save file: block chain offset is invalid (offset 0x10)"
        );
    }
}
