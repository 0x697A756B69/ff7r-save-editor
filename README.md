# FF7R Save Editor (working title)

Unofficial save editor for Final Fantasy VII Remake Intergrade (PC, Windows).
**Not official, not affiliated with Square Enix.** Single-player use only; no network features.

License: Apache-2.0. The clean-room method reduces derivation risk but is not legal advice.

## Status

- M0-M4 done: reading, decryption check (the files are neither encrypted nor compressed), integrity, data model, read-only desktop app (Tauri v2 + Svelte 5) in an FF7R-style menu look, French and English UI.
- M5 in progress (editing):
  - gil: range 0..9 999 999, the maximum is **verified in game**;
  - consumable quantity: range 1..99, **the 99 cap is NOT verified in game**;
  - saves and backups folders can be opened from the UI;
  - materia level/AP (per-materia maximum level and AP thresholds from `ui/src/lib/materia-levels.json`; AP is the progress inside the current level): **table not verified in game** (spec 05, Q30); character level/HP/MP/experience (level 1..50, max HP 1..9 999, max MP 0..152, XP 0..1 503 489, current <= max): ranges are the **maxima observed in the samples, NOT verified in game** (spec 05, Q31).
  - weapon sockets (narrow scope: place or unequip a free materia in a weapon socket; no weapon swap, no armor, no socket count change): only sockets the weapon really has (base plus bought MATERIA_UP upgrade nodes, capped at 8; weapons outside the table keep the old base-or-used rule) or already uses, only a materia referenced nowhere else; **NOT verified in game** (spec 05, Q32).
  - adding and removing inventory entries (consumables 1..99, key items and music tracks quantity 1; observed ids only; removal keeps the used entries contiguous): **NOT verified in game** (spec 05, Q33).
  - adding and removing a materia (new materia: level 1, 0 AP, no owner, in a never-used or zeroed table entry; observed ids only; a summon materia once per id; only an unused materia can be removed, which writes 32 zero bytes like the game): **NOT verified in game** (spec 05, Q34).
  - adding and removing a weapon (gear screen: new unupgraded weapon with empty sockets in the first free table entry, its upgrade sheet marked owned; only the last, unworn, empty, unupgraded weapon can be removed): **UNVERIFIED in game** (spec 05, Q35).
- Planned: the M6 audit and an installer.

## Usage

1. Close the game (the editor refuses to write while `ff7remake_` runs).
2. Start the app. It detects `Documents\My Games\FINAL FANTASY VII REMAKE\{Steam,Epic*}\<account>`, or use "open a file" (native dialog).
3. Browse items, materia, weapons, characters and progress; global search is available.
4. To edit, enable write mode and confirm the dialog. **Write mode is off at every launch.**
5. Each edit makes a backup in `backups\` (timestamped `<file>.<YYYYMMDD-HHMMSS>.bak`, never purged), writes a temporary file, reads it back and validates it, then renames it over the save. On any failure the original is left untouched.

## Warnings

- **Back up your saves yourself** before using the editor, in addition to its automatic backups.
- **Keep the game closed** while editing. Steam Cloud may overwrite a modified file (behavior not verified).
- **Use at your own risk.** The format is reverse-engineered; unverified values (see `docs/spec/05-open-questions.md`) may corrupt a save or be rejected by the game.
- Offline, single-player only. Do not use edited saves online.

## Layout

| Path | Content |
| --- | --- |
| `crates/ff7r-save` | Library: parse, model, typed edits, safe write |
| `crates/ff7r-save-cli` | Command-line inspection tool |
| `src-tauri` | Tauri backend (see its README) |
| `ui` | Svelte 5 front end |
| `data` | JSON name tables (see its README) |
| `docs/spec` | Format specification and open questions |
| `docs/adr` | Architecture decisions |
| `fuzz` | Fuzz targets |

Local checks: `powershell -File scripts/ci.ps1` (fmt, clippy, tests, audit/deny if installed).
