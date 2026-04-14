//! The in-memory save file: original bytes plus the validated block chain.

use std::path::Path;

use crate::blocks::{Block, Chain, FileKind, Warning, parse_chain};
use crate::bytes::slice;
use crate::error::SaveError;

/// Largest file the library will read from disk (16 MiB).
pub const MAX_FILE_LEN: u64 = 16 * 1024 * 1024;

/// A save file held in memory.
///
/// The original bytes are kept untouched: unknown zones are never lost and
/// [`SaveFile::to_bytes`] returns exactly what was read.
#[derive(Debug, Clone)]
pub struct SaveFile {
    bytes: Vec<u8>,
    chain: Chain,
}

impl SaveFile {
    /// Parses and validates `bytes`.
    ///
    /// # Errors
    /// Returns [`SaveError::Structure`] if the file violates a structural rule.
    pub fn from_bytes(bytes: Vec<u8>) -> Result<Self, SaveError> {
        let chain = parse_chain(&bytes)?;
        Ok(Self { bytes, chain })
    }

    /// Reads and validates a file. The size is checked before reading it.
    ///
    /// # Errors
    /// Returns [`SaveError::FileTooLarge`], [`SaveError::Io`] or a structure error.
    pub fn read(path: &Path) -> Result<Self, SaveError> {
        let len = std::fs::metadata(path)?.len();
        if len > MAX_FILE_LEN {
            return Err(SaveError::FileTooLarge { len });
        }
        Self::from_bytes(std::fs::read(path)?)
    }

    /// The exact bytes of the file (identical to the input when unmodified).
    #[must_use]
    pub fn to_bytes(&self) -> &[u8] {
        &self.bytes
    }

    /// Kind of file (slot or settings).
    #[must_use]
    pub fn kind(&self) -> FileKind {
        self.chain.kind
    }

    /// The validated blocks, in file order (the last one is the terminal block).
    #[must_use]
    pub fn blocks(&self) -> &[Block] {
        &self.chain.blocks
    }

    /// Non-fatal findings (unknown versions or layout).
    #[must_use]
    pub fn warnings(&self) -> &[Warning] {
        &self.chain.warnings
    }

    /// `true` if the file matches the documented layout and versions exactly.
    ///
    /// Files that do not are readable but must not be written (rules R10, R11).
    #[must_use]
    pub fn is_writable(&self) -> bool {
        self.chain.warnings.is_empty()
    }

    /// Body bytes of block `index`, or `None` for empty/terminal/unknown blocks.
    #[must_use]
    pub fn body(&self, index: usize) -> Option<&[u8]> {
        let range = self.chain.blocks.get(index)?.body_range()?;
        slice(&self.bytes, range.start, range.len())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::blocks::FileKind;
    use crate::testutil as t;

    #[test]
    fn to_bytes_returns_original_bytes() {
        let img = t::slot(2);
        let save = SaveFile::from_bytes(img.clone()).unwrap();
        assert_eq!(save.to_bytes(), img.as_slice());
        assert_eq!(save.kind(), FileKind::Slot);
        assert!(save.is_writable());
    }

    #[test]
    fn rejects_invalid_bytes() {
        assert!(SaveFile::from_bytes(vec![1, 2, 3]).is_err());
    }

    #[test]
    fn warnings_make_file_read_only() {
        let mut img = t::slot(1);
        t::put_i32(&mut img, 0x20, 99);
        let save = SaveFile::from_bytes(img).unwrap();
        assert!(!save.is_writable());
        assert_eq!(save.warnings().len(), 1);
    }

    #[test]
    fn read_refuses_oversized_files_without_reading_them() {
        let dir = std::env::temp_dir().join("ff7r_save_oversize_test");
        std::fs::create_dir_all(&dir).unwrap();
        let p = dir.join("big.sav");
        let f = std::fs::File::create(&p).unwrap();
        f.set_len(17 * 1024 * 1024).unwrap();
        let err = SaveFile::read(&p).unwrap_err();
        assert!(matches!(err, SaveError::FileTooLarge { .. }));
        let _ = std::fs::remove_file(&p);
    }

    #[test]
    fn body_of_blocks() {
        let save = SaveFile::from_bytes(t::slot(1)).unwrap();
        assert_eq!(save.body(0).unwrap().len(), 0x4FFE8);
        assert!(save.body(2).is_none());
        assert!(save.body(99).is_none());
    }
}
