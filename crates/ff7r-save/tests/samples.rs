//! Round-trip tests on the real save samples (skipped when `samples/` is absent).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::path::PathBuf;

use ff7r_save::SaveFile;

fn sample_files() -> Vec<PathBuf> {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../samples");
    let Ok(rd) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut v: Vec<PathBuf> = rd
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|e| e == "sav"))
        .collect();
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
