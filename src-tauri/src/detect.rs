//! Detection of the game's save folders under `Documents\My Games`.

use std::path::{Path, PathBuf};

use serde::Serialize;

use crate::access::AllowList;

/// One detected save file.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SaveFileEntry {
    /// Opaque handle to pass to `open_save`.
    pub handle: u32,
    /// File name only.
    pub name: String,
    /// Size in bytes.
    pub size: u64,
}

/// A save folder of one account on one store.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SaveLocation {
    /// `steam`, `epic`, `gog` or `other`.
    pub store: String,
    /// Masked account folder name (never the real ID).
    pub account: String,
    /// The `.sav` files found.
    pub files: Vec<SaveFileEntry>,
}

const GAME_DIR: &str = "FINAL FANTASY VII REMAKE";

fn store_of(dir_name: &str) -> Option<(&'static str, &'static str)> {
    let lower = dir_name.to_ascii_lowercase();
    if lower == "steam" {
        Some(("steam", "<SteamID64>"))
    } else if lower.starts_with("epic") || lower == "egs" {
        Some(("epic", "<AccountID>"))
    } else if lower.starts_with("gog") {
        Some(("gog", "<AccountID>"))
    } else {
        None
    }
}

/// Scans `documents` and registers every `.sav` found in `allow`.
///
/// Only direct children of `<documents>/My Games/<game>/<store>/<account>` are read.
pub fn scan(documents: &Path, allow: &mut AllowList) -> Vec<SaveLocation> {
    let root: PathBuf = documents.join("My Games").join(GAME_DIR);
    let mut out = Vec::new();
    for store_dir in sorted_dirs(&root) {
        let Some(store_name) = store_dir.file_name().and_then(|n| n.to_str()) else {
            continue;
        };
        let Some((store, mask)) = store_of(store_name) else {
            continue;
        };
        for account_dir in sorted_dirs(&store_dir) {
            let files = save_files(&account_dir, allow);
            if !files.is_empty() {
                out.push(SaveLocation {
                    store: store.to_owned(),
                    account: mask.to_owned(),
                    files,
                });
            }
        }
    }
    out
}

fn sorted_dirs(dir: &Path) -> Vec<PathBuf> {
    let mut dirs: Vec<PathBuf> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.file_type().is_ok_and(|t| t.is_dir()))
        .map(|e| e.path())
        .collect();
    dirs.sort();
    dirs
}

fn save_files(dir: &Path, allow: &mut AllowList) -> Vec<SaveFileEntry> {
    let Ok(canonical_dir) = dir.canonicalize() else {
        return Vec::new();
    };
    let mut paths: Vec<PathBuf> = std::fs::read_dir(&canonical_dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .collect();
    paths.sort();
    let mut files = Vec::new();
    for path in paths {
        let Ok((handle, canonical)) = allow.authorize(&path) else {
            continue;
        };
        // A link leading out of the folder is not a detected save.
        if canonical.parent() != Some(canonical_dir.as_path()) {
            continue;
        }
        let name = canonical
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or_default()
            .to_owned();
        let size = std::fs::metadata(&canonical).map_or(0, |m| m.len());
        files.push(SaveFileEntry { handle, name, size });
    }
    files
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_steam_saves_and_masks_account() {
        let docs = std::env::temp_dir().join(format!("ff7r-ui-detect-{}", std::process::id()));
        let acc = docs
            .join("My Games")
            .join(GAME_DIR)
            .join("Steam")
            .join("76561190000000000");
        std::fs::create_dir_all(&acc).unwrap();
        std::fs::write(acc.join("ff7remake000.sav"), b"x").unwrap();
        std::fs::write(acc.join("steam_autocloud.vdf"), b"x").unwrap();
        let mut allow = AllowList::default();
        let found = scan(&docs, &mut allow);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].store, "steam");
        assert_eq!(found[0].account, "<SteamID64>");
        assert_eq!(found[0].files.len(), 1);
        assert_eq!(found[0].files[0].name, "ff7remake000.sav");
        assert!(!format!("{found:?}").contains("76561190000000000"));
    }

    #[test]
    fn missing_folder_gives_empty_list() {
        let mut allow = AllowList::default();
        assert!(scan(Path::new("Z:/does/not/exist"), &mut allow).is_empty());
    }
}
