//! Command implementations. Output goes to the given writers so it can be tested.

use std::error::Error;
use std::io::Write;
use std::path::Path;

use ff7r_save::{Content, FileKind, ItemCategory, PartyStatus, SaveFile, SlotData, Warning};

/// Exit code: success.
pub const OK: u8 = 0;
/// Exit code: the file is invalid or unreadable.
pub const INVALID: u8 = 1;
/// Exit code: wrong command line.
pub const USAGE: u8 = 2;
/// Exit code: the file is readable but has warnings or data inconsistencies.
pub const WARNINGS: u8 = 3;

type CmdResult = Result<u8, Box<dyn Error>>;

const HELP: &str = "usage: ff7r-save-cli <command> <file>\n\
commands:\n  dump <file>       print a readable summary\n  \
validate <file>   check structure and data consistency\n  \
roundtrip <file>  re-serialize in memory and compare (never writes)\n";

/// Runs the CLI with the given arguments (without the program name).
pub fn run(args: &[String], out: &mut dyn Write, err: &mut dyn Write) -> u8 {
    let (Some(cmd), Some(path), None) = (args.first(), args.get(1), args.get(2)) else {
        let _ = err.write_all(HELP.as_bytes());
        return USAGE;
    };
    let path = Path::new(path);
    let result = match cmd.as_str() {
        "dump" => dump(path, out),
        "validate" => validate(path, out),
        "roundtrip" => roundtrip(path, out),
        _ => {
            let _ = err.write_all(HELP.as_bytes());
            return USAGE;
        }
    };
    match result {
        Ok(code) => code,
        Err(e) => {
            let _ = writeln!(err, "error: {e}");
            INVALID
        }
    }
}

/// File name only: the full path is never printed.
fn display_name(path: &Path) -> String {
    path.file_name()
        .map_or_else(|| "(file)".to_owned(), |n| n.to_string_lossy().into_owned())
}

fn describe(c: &Content) -> String {
    match c {
        Content::Terminal => "terminal".to_owned(),
        Content::Empty => "empty".to_owned(),
        Content::Filled {
            tag,
            format_version,
        } => format!("{} v{format_version}", tag.name()),
    }
}

fn describe_warning(w: &Warning) -> String {
    match w {
        Warning::UnexpectedVersion { block, tag, found } => format!(
            "block {block}: {} has unexpected format version {found} (expected {})",
            tag.name(),
            tag.expected_version()
        ),
        Warning::UnexpectedLayout { block } => {
            format!("block {block}: does not match the documented layout")
        }
    }
}

fn dump(path: &Path, out: &mut dyn Write) -> CmdResult {
    let save = SaveFile::read(path)?;
    writeln!(out, "file: {}", display_name(path))?;
    writeln!(
        out,
        "kind: {}, {} bytes, {} blocks",
        match save.kind() {
            FileKind::Slot => "slot",
            FileKind::Settings => "settings",
        },
        save.to_bytes().len(),
        save.blocks().len()
    )?;
    writeln!(out, "blocks:")?;
    for (i, b) in save.blocks().iter().enumerate() {
        writeln!(
            out,
            "  {i:2}  0x{:06X}  group {} rank {:2} flag {}  {}",
            b.offset,
            b.group,
            b.rank,
            b.flag,
            describe(&b.content)
        )?;
    }
    for w in save.warnings() {
        writeln!(out, "warning: {}", describe_warning(w))?;
    }
    if save.kind() == FileKind::Slot {
        dump_slot(&save.slot()?, out)?;
    }
    Ok(OK)
}

fn dump_slot(d: &SlotData, out: &mut dyn Write) -> Result<(), Box<dyn Error>> {
    let p = &d.progress;
    writeln!(
        out,
        "chapter: {} (slot {}, id {})",
        p.chapter_number, p.current_chapter_slot, p.current_chapter_id
    )?;
    let t = p.play_time_seconds;
    writeln!(
        out,
        "play time: {}h{:02}m{:02}s ({t} s)",
        t / 3600,
        t % 3600 / 60,
        t % 60
    )?;
    writeln!(out, "saved at: {} UTC", p.saved_at)?;
    if let Some(z) = &p.zone_name {
        writeln!(out, "zone: {z}")?;
    }
    writeln!(out, "controlled: {}", p.controlled_character.name())?;
    match d.gil() {
        Some(g) => writeln!(out, "gil: {g}")?,
        None => writeln!(out, "gil: (no gil entry)")?,
    }
    if let Some(ch) = &d.chapter {
        write!(out, "party:")?;
        for (i, s) in ch.party_status.iter().enumerate() {
            if *s != PartyStatus::Hidden {
                let who = d.characters.get(i).map_or("?", |c| c.id.name());
                write!(out, " {who}={s:?}")?;
            }
        }
        writeln!(out)?;
    }
    writeln!(out, "characters:")?;
    for c in d.characters.iter().filter(|c| c.is_available()) {
        writeln!(
            out,
            "  {:<8} lvl {:2}  HP {}/{}  MP {}/{}  XP {}",
            c.id.name(),
            c.level,
            c.hp_current,
            c.hp_max,
            c.mp_current,
            c.mp_max,
            c.experience
        )?;
    }
    writeln!(out, "equipment (references):")?;
    for (e, c) in d
        .equipment
        .iter()
        .zip(&d.characters)
        .filter(|(_, c)| c.is_available())
    {
        writeln!(
            out,
            "  {:<8} weapon {}  armor {}  accessory {}",
            c.id.name(),
            e.weapon_ref,
            e.armor_ref,
            e.accessory_ref
        )?;
    }
    writeln!(out, "weapons: {}", d.weapons.len())?;
    for w in &d.weapons {
        writeln!(
            out,
            "  #{:<3} item {}  uid {}  sockets {:?}",
            w.slot, w.item_id.0, w.equipment_uid, w.materia_slot_refs
        )?;
    }
    writeln!(out, "inventory: {} entries", d.inventory.len())?;
    for i in &d.inventory {
        let cat = match i.category {
            ItemCategory::Unknown(v) => format!("category {v}"),
            c => format!("{c:?}"),
        };
        writeln!(
            out,
            "  #{:<4} item {:<6} x{:<6} {cat}",
            i.slot, i.item_id.0, i.quantity
        )?;
    }
    writeln!(out, "materia: {}", d.materia.len())?;
    for m in &d.materia {
        writeln!(
            out,
            "  uid {:<3} item {}  lvl {}  owner {}  ap {}",
            m.materia_uid,
            m.item_id.0,
            m.level,
            m.owner.name(),
            m.ap
        )?;
    }
    for issue in d.check() {
        writeln!(out, "issue: {issue}")?;
    }
    Ok(())
}

fn validate(path: &Path, out: &mut dyn Write) -> CmdResult {
    let save = SaveFile::read(path)?;
    let mut problems = 0usize;
    for w in save.warnings() {
        writeln!(out, "warning: {}", describe_warning(w))?;
        problems = problems.saturating_add(1);
    }
    if save.kind() == FileKind::Slot {
        for issue in save.slot()?.check() {
            writeln!(out, "issue: {issue}")?;
            problems = problems.saturating_add(1);
        }
    }
    if problems == 0 {
        writeln!(out, "{}: valid", display_name(path))?;
        Ok(OK)
    } else {
        writeln!(
            out,
            "{}: readable, {problems} finding(s); do not write",
            display_name(path)
        )?;
        Ok(WARNINGS)
    }
}

fn roundtrip(path: &Path, out: &mut dyn Write) -> CmdResult {
    let original = std::fs::read(path)?;
    let save = SaveFile::from_bytes(original.clone())?;
    let rebuilt = save.to_bytes();
    let reparsed = SaveFile::from_bytes(rebuilt.to_vec())?;
    if rebuilt == original.as_slice() && reparsed.to_bytes() == original.as_slice() {
        writeln!(
            out,
            "{}: identical ({} bytes)",
            display_name(path),
            original.len()
        )?;
        Ok(OK)
    } else {
        writeln!(out, "{}: DIFFERENT after round trip", display_name(path))?;
        Ok(INVALID)
    }
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests {
    use super::*;

    fn run_args(args: &[&str]) -> (u8, String, String) {
        let args: Vec<String> = args.iter().map(|s| (*s).to_owned()).collect();
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let code = run(&args, &mut out, &mut err);
        (
            code,
            String::from_utf8(out).unwrap(),
            String::from_utf8(err).unwrap(),
        )
    }

    /// Minimal valid settings file: COSD block then terminal.
    fn settings_image() -> Vec<u8> {
        let mut v = vec![0u8; 0x420];
        v[0] = 5;
        v[2] = 1;
        v[4..8].copy_from_slice(&0x410i32.to_le_bytes());
        v[0x10..0x20].copy_from_slice(&b"COSD".repeat(4));
        v[0x20..0x24].copy_from_slice(&1i32.to_le_bytes());
        v[0x24..0x28].copy_from_slice(&0x400u32.to_le_bytes());
        v[0x410 - 16..0x410].copy_from_slice(&b"COSD".repeat(4));
        v[0x410] = 4;
        v[0x412] = 1;
        v
    }

    fn temp_file(name: &str, bytes: &[u8]) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join("ff7r_save_cli_tests");
        std::fs::create_dir_all(&dir).unwrap();
        let p = dir.join(name);
        std::fs::write(&p, bytes).unwrap();
        p
    }

    #[test]
    fn usage_errors() {
        assert_eq!(run_args(&[]).0, USAGE);
        assert_eq!(run_args(&["dump"]).0, USAGE);
        assert_eq!(run_args(&["bogus", "x"]).0, USAGE);
        assert_eq!(run_args(&["dump", "a", "b"]).0, USAGE);
    }

    #[test]
    fn missing_file_is_an_error() {
        let (code, _, err) = run_args(&["dump", "definitely_missing.sav"]);
        assert_eq!(code, INVALID);
        assert!(err.starts_with("error:"));
    }

    #[test]
    fn dump_settings_hides_full_path() {
        let p = temp_file("settings_dump.sav", &settings_image());
        let (code, out, _) = run_args(&["dump", p.to_str().unwrap()]);
        assert_eq!(code, OK);
        assert!(out.contains("file: settings_dump.sav"));
        assert!(out.contains("kind: settings, 1056 bytes, 2 blocks"));
        assert!(out.contains("COSD v1"));
        assert!(!out.contains("ff7r_save_cli_tests"));
    }

    #[test]
    fn validate_and_roundtrip_settings() {
        let p = temp_file("settings_validate.sav", &settings_image());
        let path = p.to_str().unwrap();
        assert_eq!(run_args(&["validate", path]).0, OK);
        let (code, out, _) = run_args(&["roundtrip", path]);
        assert_eq!(code, OK);
        assert!(out.contains("identical (1056 bytes)"));
        // roundtrip never modifies the file
        assert_eq!(std::fs::read(&p).unwrap(), settings_image());
    }

    #[test]
    fn invalid_file_is_rejected() {
        let p = temp_file("garbage.sav", &[1, 2, 3]);
        assert_eq!(run_args(&["validate", p.to_str().unwrap()]).0, INVALID);
        assert_eq!(run_args(&["roundtrip", p.to_str().unwrap()]).0, INVALID);
    }

    #[test]
    fn unexpected_version_gives_warning_exit_code() {
        let mut img = settings_image();
        img[0x20] = 9;
        let p = temp_file("settings_v9.sav", &img);
        let (code, out, _) = run_args(&["validate", p.to_str().unwrap()]);
        assert_eq!(code, WARNINGS);
        assert!(out.contains("unexpected format version 9"));
    }
}
