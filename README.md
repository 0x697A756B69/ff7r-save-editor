# FF7R Save Editor

An unofficial save editor for **Final Fantasy VII Remake Intergrade** on Windows PC, with a menu in the style of the game, in French or English.

**Not affiliated with Square Enix.** For single-player saves. It works offline: no network access, no telemetry, no updater.

![Characters screen](screenshots/characters.png)

## What you can do

| | Edit | Checked in game |
| --- | --- | --- |
| **Gil** | 0 to 9,999,999 | yes |
| **Items** | change quantities (1 to 99), add or remove consumables, key items and music tracks | yes |
| **Materia** | change level and AP, add or remove | yes |
| **Weapons** | add or remove, place materia in sockets | yes |
| **Characters** | level, HP, MP, experience | yes |

You can also browse your equipment, party and progress, and search across everything.

Checked with the Steam version. Keep a copy of your save all the same.

## Tested with

The Steam version. The Epic Games version should work but has not been tested.

## Install

**[Download the latest release](https://github.com/0x697A756B69/ff7r-save-editor/releases/latest)**: run the `setup.exe` file. You can also build the installer from source (see **For developers** below).

The installer is for the current user only (no administrator rights) and needs WebView2, which is part of Windows 11. It is not code-signed, so Windows SmartScreen will warn you. Each release comes with a `SHA256SUMS.txt` file that you can compare with `Get-FileHash <file>`.

## How to use it

1. **Close the game.** The editor refuses to write while it is running.
2. Start the editor. It finds the saves of the Steam and Epic versions, or you can open a `.sav` file yourself.
3. To change something, click the read-only button at the top and confirm. **Write mode is off at every launch.**
4. Make your change. It is written immediately: there is no save button.

To replace the included character portraits with your own, put images named `cloud`, `barret`, `tifa`, `aerith`, `redxiii`, `yuffie` or `sonon` (`.png`, `.jpg` or `.webp`, 5 MiB at most) in `%APPDATA%\dev.ff7r-save-editor.app\portraits`.

## Your saves

Before each change, the editor copies the save to `%APPDATA%\dev.ff7r-save-editor.app\backups`. It then writes a temporary file, checks it, and only then replaces your save. Backups are never deleted automatically.

To go back, close the game and copy a backup over your save, giving it the original name (`ff7remakeNNN.sav`).

- **Keep your own copy too** before the first edit.
- Steam Cloud may overwrite an edited file. This has not been tested.
- Do not use edited saves online.
- Use at your own risk: the save format was reverse-engineered.

## Credits and license

The code is under [Apache-2.0](LICENSE). The character portraits, item icons and equipment descriptions come from the game: they belong to Square Enix and are not covered by that license. FINAL FANTASY and FF7 are trademarks of Square Enix. Third-party licenses are listed in [THIRD-PARTY-NOTICES.txt](THIRD-PARTY-NOTICES.txt).

The save format description comes from observing save files and from factual notes on a third-party GPL-3.0 tool; no code or names were reused. This is not a strict clean-room process.

Some of the tooling (the small conversion and release scripts) was written with Claude, and the security audit was carried out by Claude. An AI audit does not replace an independent review.

<details>
<summary><b>For developers</b></summary>

```mermaid
flowchart TD
    ui["<b>ui/</b> Svelte 5<br/>screens, search, FR/EN"]
    tauri["<b>src-tauri/</b> Tauri commands<br/>write mode, path allow list"]
    cli["<b>ff7r-save-cli</b><br/>inspection tool"]
    lib["<b>crates/ff7r-save</b><br/>parse, edit, safe write"]
    sav[("game save<br/>.sav")]
    bak[("backups/")]
    data[/"data/*.json<br/>names"/]
    game[/"extracted game files"/]
    scripts["<b>scripts/</b><br/>build_icons.py, build_gamedata.py"]

    ui -- "invoke: file handle, never a path" --> tauri
    tauri --> lib
    cli --> lib
    lib -- read --> sav
    lib -- "1. copy" --> bak
    lib -- "2. temp file, check, rename" --> sav
    data --> ui
    game --> scripts
    scripts -- "icons, gear stats" --> ui
```

| Path | Content |
| --- | --- |
| `crates/ff7r-save` | Library: parse, model, typed edits, safe write |
| `crates/ff7r-save-cli` | Command-line inspection tool |
| `src-tauri` | Tauri backend ([README](src-tauri/README.md)) |
| `ui` | Svelte 5 front end |
| `data` | Name tables ([README](data/README.md)) |
| `fuzz` | Fuzz targets |

To build the installer you need Windows with WebView2, Rust (MSVC) with the Visual Studio C++ build tools, Node.js, pnpm, Python and the Tauri CLI (`cargo install tauri-cli --version "^2"`). Run `pnpm --dir ui install` once, then `powershell -File scripts/release.ps1`. The result is in `target/release/bundle/nsis/`.

Local checks: `powershell -File scripts/ci.ps1` (format, lints, tests, and audit/deny if installed).

</details>
