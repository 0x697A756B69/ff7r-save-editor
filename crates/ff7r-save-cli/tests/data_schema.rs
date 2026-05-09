//! Validates the versioned JSON data files in `data/` against the envelope rules
//! documented in `data/schema/entry.schema.json`.

#![allow(clippy::panic, clippy::unwrap_used, clippy::indexing_slicing)]

use std::collections::HashSet;
use std::path::PathBuf;

use serde_json::Value;

const FILES: &[(&str, &str)] = &[
    ("items.json", "items"),
    ("materia.json", "materia"),
    ("weapons.json", "weapons"),
    ("armor.json", "armor"),
    ("accessories.json", "accessories"),
    ("characters.json", "characters"),
    ("chapters.json", "chapters"),
    ("party_status.json", "party_status"),
    ("item_categories.json", "item_categories"),
];

fn data_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data")
}

#[test]
fn data_files_follow_the_envelope() {
    for (file, kind) in FILES {
        let path = data_dir().join(file);
        let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{file}: {e}"));
        let v: Value = serde_json::from_str(&text).unwrap_or_else(|e| panic!("{file}: {e}"));
        assert_eq!(v["schema_version"], 1, "{file}: schema_version");
        assert_eq!(v["kind"], *kind, "{file}: kind");
        let entries = v["entries"]
            .as_array()
            .unwrap_or_else(|| panic!("{file}: entries must be an array"));
        assert!(!entries.is_empty(), "{file}: no entries");
        let mut ids = HashSet::new();
        for e in entries {
            let id = e["id"]
                .as_i64()
                .unwrap_or_else(|| panic!("{file}: id must be an integer: {e}"));
            assert!(ids.insert(id), "{file}: duplicate id {id}");
            let en = e["name"]["en"].as_str().unwrap_or("");
            assert!(!en.trim().is_empty(), "{file}: empty en name for id {id}");
            for (lang, n) in e["name"].as_object().unwrap() {
                assert!(
                    n.as_str().is_some_and(|s| !s.trim().is_empty()),
                    "{file}: empty {lang} name for id {id}"
                );
            }
            for key in ["category", "notes"] {
                if let Some(x) = e.get(key) {
                    assert!(x.is_string(), "{file}: {key} must be a string for id {id}");
                }
            }
        }
    }
}
