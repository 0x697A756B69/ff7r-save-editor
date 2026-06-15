//! Command implementations. Output goes to the given writers so it can be tested.

use std::error::Error;
use std::io::Write;
use std::path::Path;

use ff7r_save::{
    Content, FileKind, ItemCategory, PartyStatus, SaveFile, SlotData, Tag, Warning, write_safely,
};

/// Exit code: success.
pub const OK: u8 = 0;
/// Exit code: the file is invalid or unreadable.
pub const INVALID: u8 = 1;
/// Exit code: wrong command line.
pub const USAGE: u8 = 2;
/// Exit code: the file is readable but has warnings or data inconsistencies.
pub const WARNINGS: u8 = 3;
/// Exit code: `diff` found differences.
pub const DIFFERS: u8 = 4;

type CmdResult = Result<u8, Box<dyn Error>>;

const HELP: &str = "usage: ff7r-save-cli <command> ...\n\
commands:\n  dump <file>       print a readable summary\n  \
validate <file>   check structure and data consistency\n  \
roundtrip <file>  re-serialize in memory and compare (never writes)\n  \
diff <a> <b>      list the byte ranges that differ (never writes)\n  \
set-gil <source> <output> <value> [--force]\n                    \
write a copy of <source> with the given gil; never touches <source>\n";

/// Runs the CLI with the given arguments (without the program name).
pub fn run(args: &[String], out: &mut dyn Write, err: &mut dyn Write) -> u8 {
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let result = match args.as_slice() {
        ["dump", p] => dump(Path::new(p), out),
        ["validate", p] => validate(Path::new(p), out),
        ["roundtrip", p] => roundtrip(Path::new(p), out),
        ["diff", a, b] => diff(Path::new(a), Path::new(b), out),
        ["set-gil", src, dst, value] => set_gil(src, dst, value, false, out),
        ["set-gil", src, dst, value, "--force"] => set_gil(src, dst, value, true, out),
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
            format!("block {block}: breaks a block layout rule (R10)")
        }
        Warning::UnknownChapterLayout => {
            "chapter blocks follow an unknown layout (readable, not writable)".to_owned()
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
            "  #{:<3} item {}  uid {}  socket indices {:?}",
            w.slot, w.item_id.0, w.equipment_uid, w.materia_slot_refs
        )?;
    }
    writeln!(out, "protection materia (role unconfirmed):")?;
    for c in &d.characters {
        for m in d.protection_materia(c.id) {
            writeln!(
                out,
                "  {:<8} socket {}  index {}  uid {}  item {}  lvl {}  ap {}",
                c.id.name(),
                m.position,
                m.slot,
                m.materia_uid,
                m.item_id.0,
                m.level,
                m.ap
            )?;
        }
    }
    writeln!(out, "summon materia:")?;
    for c in &d.characters {
        if let Some(m) = d.summon_materia(c.id) {
            writeln!(
                out,
                "  {:<8} index {}  uid {}  item {}  lvl {}  ap {}",
                c.id.name(),
                m.slot,
                m.materia_uid,
                m.item_id.0,
                m.level,
                m.ap
            )?;
        }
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
            "  #{:<3} uid {:<3} item {}  lvl {}  owner {}  ap {}",
            m.slot,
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

/// Maximal runs of differing bytes between `a` and `b`; a length difference counts as one
/// extra range covering the tail of the longer input.
fn diff_ranges(a: &[u8], b: &[u8]) -> Vec<std::ops::Range<usize>> {
    let common = a.len().min(b.len());
    let mut out: Vec<std::ops::Range<usize>> = Vec::new();
    for (i, (x, y)) in a.iter().zip(b).enumerate() {
        if x == y {
            continue;
        }
        match out.last_mut() {
            Some(r) if r.end == i => r.end = i.saturating_add(1),
            _ => out.push(i..i.saturating_add(1)),
        }
    }
    if a.len() != b.len() {
        out.push(common..a.len().max(b.len()));
    }
    out
}

fn diff(a: &Path, b: &Path, out: &mut dyn Write) -> CmdResult {
    let (da, db) = (std::fs::read(a)?, std::fs::read(b)?);
    let ranges = diff_ranges(&da, &db);
    if da.len() != db.len() {
        writeln!(out, "sizes differ: {} vs {} bytes", da.len(), db.len())?;
    }
    for r in &ranges {
        writeln!(
            out,
            "0x{:08X}..0x{:08X} ({} byte(s))",
            r.start,
            r.end,
            r.end.saturating_sub(r.start)
        )?;
    }
    if ranges.is_empty() {
        writeln!(out, "identical")?;
        return Ok(OK);
    }
    let total: usize = ranges.iter().map(|r| r.end.saturating_sub(r.start)).sum();
    writeln!(out, "{} range(s), {total} byte(s) differ", ranges.len())?;
    Ok(DIFFERS)
}

/// `true` if `a` and `b` are the same existing file.
fn same_file(a: &Path, b: &Path) -> bool {
    match (a.canonicalize(), b.canonicalize()) {
        (Ok(x), Ok(y)) => x == y,
        _ => a == b,
    }
}

fn set_gil(src: &str, dst: &str, value: &str, force: bool, out: &mut dyn Write) -> CmdResult {
    let (src, dst) = (Path::new(src), Path::new(dst));
    let value: i32 = value
        .parse()
        .map_err(|_| format!("'{value}' is not a valid gil amount"))?;
    if same_file(src, dst) {
        return Err("the output must differ from the source".into());
    }
    if dst.exists() && !force {
        return Err("the output already exists (use --force to replace it)".into());
    }
    let mut save = SaveFile::read(src)?;
    let ranges = save.set_gil(value)?;
    let backups = dst
        .parent()
        .map_or_else(|| Path::new("backups").to_path_buf(), |p| p.join("backups"));
    let report = write_safely(&save, dst, &backups)?;
    writeln!(out, "gil set to {value}: {}", display_name(dst))?;
    for r in &ranges {
        writeln!(out, "modified 0x{:08X}..0x{:08X}", r.start, r.end)?;
    }
    let global_blocks = save
        .blocks()
        .iter()
        .filter(|b| matches!(b.content, Content::Filled { tag: Tag::Resd, .. }))
        .count();
    if ranges.len() < global_blocks {
        writeln!(
            out,
            "block 19 (earlier state) held another value and was left unchanged"
        )?;
    }
    if report.backup.is_some() {
        writeln!(out, "previous output saved in backups/")?;
    }
    Ok(OK)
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

    fn scratch(name: &str) -> std::path::PathBuf {
        let d = std::env::temp_dir().join(format!("ff7r_cli_{name}_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn diff_ranges_merge_adjacent_bytes_and_report_length() {
        assert_eq!(
            diff_ranges(b"abcdef", b"abcdef"),
            Vec::<std::ops::Range<usize>>::new()
        );
        assert_eq!(diff_ranges(b"abcdef", b"aXYdeZ"), vec![1..3, 5..6]);
        assert_eq!(diff_ranges(b"ab", b"abcd"), vec![2..4]);
    }

    #[test]
    fn diff_command_exit_codes() {
        let d = scratch("diff");
        let (a, b) = (d.join("a.bin"), d.join("b.bin"));
        std::fs::write(&a, [1, 2, 3, 4]).unwrap();
        std::fs::write(&b, [1, 2, 3, 4]).unwrap();
        let (code, out, _) = run_args(&["diff", a.to_str().unwrap(), b.to_str().unwrap()]);
        assert_eq!((code, out.trim()), (OK, "identical"));
        std::fs::write(&b, [1, 9, 9, 4]).unwrap();
        let (code, out, _) = run_args(&["diff", a.to_str().unwrap(), b.to_str().unwrap()]);
        assert_eq!(code, DIFFERS);
        assert!(out.contains("0x00000001..0x00000003 (2 byte(s))"), "{out}");
    }

    #[test]
    fn set_gil_writes_new_file_and_never_touches_source() {
        let d = scratch("setgil");
        let src_bytes = ff7r_save::fixtures::consistent_slot();
        let src = d.join("src.sav");
        std::fs::write(&src, &src_bytes).unwrap();
        let dst = d.join("out.sav");
        let (code, out, err) = run_args(&[
            "set-gil",
            src.to_str().unwrap(),
            dst.to_str().unwrap(),
            "777",
        ]);
        assert_eq!(code, OK, "{err}");
        assert!(out.contains("modified 0x"), "{out}");
        assert_eq!(std::fs::read(&src).unwrap(), src_bytes);
        let written = SaveFile::read(&dst).unwrap();
        assert_eq!(written.slot().unwrap().gil(), Some(777));
        let (code, out, _) = run_args(&["diff", src.to_str().unwrap(), dst.to_str().unwrap()]);
        assert_eq!(code, DIFFERS);
        assert!(out.contains("2 range(s)"), "{out}");
    }

    #[test]
    fn set_gil_refuses_same_file_existing_output_and_bad_values() {
        let d = scratch("setgil_refuse");
        let src = d.join("src.sav");
        std::fs::write(&src, ff7r_save::fixtures::consistent_slot()).unwrap();
        let s = src.to_str().unwrap();
        let dst = d.join("out.sav");
        let o = dst.to_str().unwrap();
        assert_eq!(run_args(&["set-gil", s, s, "5"]).0, INVALID);
        assert_eq!(run_args(&["set-gil", s, o, "abc"]).0, INVALID);
        assert_eq!(run_args(&["set-gil", s, o, "10000000"]).0, INVALID);
        assert!(!dst.exists());
        assert_eq!(run_args(&["set-gil", s, o, "5"]).0, OK);
        let first = std::fs::read(&dst).unwrap();
        assert_eq!(run_args(&["set-gil", s, o, "6"]).0, INVALID);
        assert_eq!(std::fs::read(&dst).unwrap(), first);
        assert_eq!(run_args(&["set-gil", s, o, "6", "--force"]).0, OK);
        assert_eq!(SaveFile::read(&dst).unwrap().slot().unwrap().gil(), Some(6));
        let backups: Vec<_> = std::fs::read_dir(d.join("backups")).unwrap().collect();
        assert_eq!(backups.len(), 1);
        assert_eq!(
            std::fs::read(&src).unwrap(),
            ff7r_save::fixtures::consistent_slot()
        );
    }
}
