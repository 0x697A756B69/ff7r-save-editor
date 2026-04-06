//! Unofficial library to read and write FF7 Remake Intergrade save files.
//!
//! Not affiliated with Square Enix.

/// Errors returned by the save library.
#[derive(Debug, thiserror::Error)]
pub enum SaveError {
    /// The input is not a valid save file.
    #[error("invalid save file: {0}")]
    Invalid(&'static str),
}

#[cfg(test)]
mod tests {
    use super::SaveError;

    #[test]
    fn error_displays_reason() {
        let e = SaveError::Invalid("bad header");
        assert_eq!(e.to_string(), "invalid save file: bad header");
    }
}
