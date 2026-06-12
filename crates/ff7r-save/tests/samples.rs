//! Round-trip tests on the real save samples (skipped when `samples/` is absent).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::path::PathBuf;

use ff7r_save::{CharacterId, SaveFile};

fn sample_files() -> Vec<PathBuf> {
    // The game's own files, then the untrusted community saves (read-only fixtures).
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../samples");
    let mut v: Vec<PathBuf> = Vec::new();
    for dir in [root.clone()] {
        let Ok(rd) = std::fs::read_dir(dir) else {
            continue;
        };
        v.extend(
            rd.filter_map(Result::ok)
                .map(|e| e.path())
                .filter(|p| p.extension().is_some_and(|e| e == "sav")),
        );
    }
    v.sort();
    v
}

#[test]
fn every_sample_round_trips_byte_for_byte() {
    let files = sample_files();
    if files.is_empty() {
        eprintln!("samples/ absent: test skipped");
        return;
    }
    for path in files {
        let original = std::fs::read(&path).unwrap();
        let save = SaveFile::read(&path).unwrap();
        assert_eq!(
            save.to_bytes(),
            original.as_slice(),
            "{:?}",
            path.file_name()
        );
        let again = SaveFile::from_bytes(save.to_bytes().to_vec()).unwrap();
        assert_eq!(again.to_bytes(), original.as_slice());
    }
}

#[test]
fn protection_materia_of_the_first_sample() {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../samples/ff7remake000.sav");
    if !path.exists() {
        eprintln!("samples/ absent: test skipped");
        return;
    }
    let d = SaveFile::read(&path).unwrap().slot().unwrap();
    let uids = |c: CharacterId| -> Vec<(usize, i32)> {
        d.protection_materia(c)
            .iter()
            .map(|m| (m.position, m.materia_uid))
            .collect()
    };
    assert_eq!(uids(CharacterId::Barret), vec![(0, 3)]);
    assert_eq!(uids(CharacterId::Aerith), vec![(0, 6), (1, 7)]);
    assert!(uids(CharacterId::Cloud).is_empty());
    let a = d.protection_materia(CharacterId::Aerith);
    let items: Vec<i32> = a.iter().map(|m| m.item_id.0).collect();
    assert_eq!(items, vec![10005, 13018]);
}

#[test]
fn samples_have_no_consistency_issue() {
    for path in sample_files() {
        let save = SaveFile::read(&path).unwrap();
        if let Ok(d) = save.slot() {
            assert!(d.check().is_empty(), "{path:?}: {:?}", d.check());
        }
    }
}

#[test]
fn samples_have_no_layout_warning() {
    for path in sample_files() {
        let save = SaveFile::read(&path).unwrap();
        assert!(
            save.warnings().is_empty(),
            "{path:?}: {:?}",
            save.warnings()
        );
    }
}

fn community(name: &str) -> Option<ff7r_save::SlotData> {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../samples/community")
        .join(name);
    if !path.exists() {
        eprintln!("{name} absent: test skipped");
        return None;
    }
    Some(SaveFile::read(&path).unwrap().slot().unwrap())
}

#[test]
fn community_saves_resolve_their_active_chapter() {
    for (name, number, slot) in [
        ("ch17_113h.sav", 17, 16),
        ("ch18_96h.sav", 18, 16),
        ("ngplus_ch23_19h.sav", 23, 19),
    ] {
        let Some(d) = community(name) else { continue };
        assert_eq!(d.progress.chapter_number, number, "{name}");
        assert_eq!(d.progress.current_chapter_slot, slot, "{name}");
        let ch = d
            .chapter
            .clone()
            .unwrap_or_else(|| panic!("{name}: no chapter"));
        assert_eq!(ch.chapter_id, slot, "{name}");
        assert!(
            !d.check().iter().any(|i| matches!(
                i,
                ff7r_save::Issue::ChapterSlot(_) | ff7r_save::Issue::ChapterNumber(_)
            )),
            "{name}"
        );
    }
}
