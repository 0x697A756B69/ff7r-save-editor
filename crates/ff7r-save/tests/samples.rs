//! Round-trip tests on the real save samples (skipped when `samples/` is absent).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::path::PathBuf;

use ff7r_save::{CharacterId, SaveFile};

fn sample_files() -> Vec<PathBuf> {
    // The game's own files, then the untrusted community saves (read-only fixtures).
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../samples");
    let mut v: Vec<PathBuf> = Vec::new();
    for dir in [root.clone(), root.join("community")] {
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

#[test]
fn community_materia_references_are_table_indices() {
    let Some(d) = community("ch18_96h.sav") else {
        return;
    };
    // Cloud's Buster Sword (1001), socket 4: index 86 is Prayer, owned by Cloud, uid 119.
    let buster = d.weapons.iter().find(|w| w.item_id.0 == 1001).unwrap();
    assert_eq!(buster.materia_slot_refs.get(4), Some(&86));
    let m = d.materia_at(86).unwrap();
    assert_eq!(
        (m.item_id.0, m.owner, m.materia_uid),
        (12005, CharacterId::Cloud, 119)
    );
    assert!(d.materia.iter().all(|m| m.materia_uid != 87));
    // Cloud's summon: index 75 is Bahamut (14005), also owned by Cloud.
    let s = d.summon_materia(CharacterId::Cloud).unwrap();
    assert_eq!((s.slot, s.item_id.0, s.materia_uid), (75, 14005, 125));
}

#[test]
fn community_protection_materia_resolves_by_index() {
    for name in ["ch18_96h.sav", "ch17_113h.sav"] {
        let Some(d) = community(name) else { continue };
        let mut found = 0;
        for c in d.characters.iter().take(4) {
            for m in d.protection_materia(c.id) {
                assert_eq!(
                    d.materia_at(i32::try_from(m.slot).unwrap()).unwrap().owner,
                    c.id
                );
                found += 1;
            }
        }
        assert!(found > 0, "{name}: no protection materia");
    }
}
