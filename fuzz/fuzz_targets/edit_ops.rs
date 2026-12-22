//! Edit modules on a synthetic slot: each add/remove/set either fails and leaves the image
//! byte-identical, or succeeds and leaves the slot consistent (`check()` reports no issue).
//!
//! The base slot (~9 MB) is built and parsed once; each run clones it. Every edit re-parses the
//! whole image inside the library, so a run is limited to a few operations. Use
//! `-jobs=N -workers=N` to scale throughput.
#![no_main]

use std::sync::OnceLock;

use arbitrary::Arbitrary;
use ff7r_save::{
    AppError, CharacterEdit, SaveFile,
    character_edit::set_character,
    fixtures,
    inventory_edit::{add_item, remove_item},
    materia_edit::{add_materia, remove_materia, set_materia},
    socket_edit::set_weapon_socket,
    weapon_edit::{add_weapon, remove_weapon},
};
use libfuzzer_sys::fuzz_target;

#[derive(Debug, Arbitrary)]
enum Op {
    AddItem {
        item: i32,
        quantity: i32,
        acquired_at: u32,
    },
    RemoveItem {
        slot: usize,
    },
    SetMateria {
        slot: usize,
        level: i32,
        ap: i32,
        set_level: bool,
        set_ap: bool,
    },
    AddMateria {
        id: i32,
        acquired_at: u32,
    },
    RemoveMateria {
        slot: usize,
    },
    SetCharacter {
        id: usize,
        level: i32,
        hp_current: i32,
        hp_max: i32,
        mp_current: i32,
        mp_max: i32,
        experience: i32,
        use_level: bool,
        use_hp: bool,
        use_mp: bool,
    },
    SetSocket {
        weapon: usize,
        position: usize,
        materia: Option<usize>,
    },
    AddWeapon {
        id: i32,
    },
    RemoveWeapon {
        index: usize,
    },
}

#[derive(Debug, Arbitrary)]
struct Input {
    ops: Vec<Op>,
}

static BASE: OnceLock<SaveFile> = OnceLock::new();

fn base() -> &'static SaveFile {
    BASE.get_or_init(|| {
        let save = SaveFile::from_bytes(fixtures::consistent_slot()).expect("fixture parses");
        assert!(save.slot().expect("fixture is a slot").check().is_empty());
        save
    })
}

fn apply(save: &mut SaveFile, op: &Op) {
    let before = save.to_bytes().to_vec();
    let result: Result<SaveFile, AppError> = match *op {
        Op::AddItem {
            item,
            quantity,
            acquired_at,
        } => add_item(save, item, quantity, acquired_at),
        Op::RemoveItem { slot } => remove_item(save, slot),
        Op::SetMateria {
            slot,
            level,
            ap,
            set_level,
            set_ap,
        } => set_materia(save, slot, set_level.then_some(level), set_ap.then_some(ap)),
        Op::AddMateria { id, acquired_at } => add_materia(save, id, acquired_at),
        Op::RemoveMateria { slot } => remove_materia(save, slot),
        Op::SetCharacter {
            id,
            level,
            hp_current,
            hp_max,
            mp_current,
            mp_max,
            experience,
            use_level,
            use_hp,
            use_mp,
        } => {
            let edit = CharacterEdit {
                level: use_level.then_some(level),
                hp_current: use_hp.then_some(hp_current),
                hp_max: use_hp.then_some(hp_max),
                mp_current: use_mp.then_some(mp_current),
                mp_max: use_mp.then_some(mp_max),
                experience: use_level.then_some(experience),
            };
            set_character(save, id, edit)
        }
        Op::SetSocket {
            weapon,
            position,
            materia,
        } => set_weapon_socket(save, weapon, position, materia),
        Op::AddWeapon { id } => add_weapon(save, id),
        Op::RemoveWeapon { index } => remove_weapon(save, index),
    };
    match result {
        Ok(next) => {
            assert_eq!(next.to_bytes().len(), before.len());
            assert!(
                next.slot()
                    .expect("edited save is a slot")
                    .check()
                    .is_empty(),
                "successful edit left an inconsistent slot"
            );
            *save = next;
        }
        Err(_) => assert_eq!(save.to_bytes(), before.as_slice()),
    }
}

fuzz_target!(|input: Input| {
    let mut save = base().clone();
    for op in input.ops.iter().take(4) {
        apply(&mut save, op);
    }
    assert_eq!(save.to_bytes().len(), base().to_bytes().len());
    assert!(save.slot().expect("slot still parses").check().is_empty());
});
