# src-tauri (read-only backend, milestone M4)

Unofficial Tauri v2 shell around the `ff7r-save` library. Not affiliated with Square Enix.

## Commands (all read-only)

| Command | Role |
| --- | --- |
| `detect_saves` | Scans `Documents\My Games\FINAL FANTASY VII REMAKE\{Steam,Epic*}\<account>` and returns the `.sav` files as opaque handles. The account folder name (SteamID64) is never sent to the UI; it is masked as `<SteamID64>`. |
| `open_save(handle)` | Opens a file previously returned by `detect_saves` or `pick_save`. |
| `pick_save` | Native open dialog (driven from Rust), then opens the chosen file. |
| `load_portraits` | Optional. Reads the user's own character images from one fixed folder and returns them as data URLs. Takes no argument. |

No command writes a file. The UI never sends a path: it sends a handle.

## Path rules (`src/access.rs`)

- Only paths the backend obtained itself (dialog or detected folder) are registered in an allow list.
- Every path is canonicalized; a `..` component is refused; only regular `.sav` files are accepted.
- Files over 16 MiB are refused (checked before reading, and again by the library).
- A handle is re-validated each time it is used.
- Errors reach the UI as `{ code, detail }`; `detail` carries no profile path.

## Tauri hardening

- Capability `capabilities/default.json`: `dialog:allow-open` only, window `main`. No `fs`, `shell`, `http`, `updater` or `opener` plugin is installed.
- CSP (`tauri.conf.json`): `default-src 'self'`, no `eval`, no remote origin, `object-src 'none'`. `style-src` allows `'unsafe-inline'` because Svelte applies inline style attributes; scripts stay `'self'` only. The dev CSP additionally allows the local Vite server and its websocket.
- `withGlobalTauri` is off; there is no updater and no telemetry; fonts and icons are bundled.

## Portraits (optional, user supplied)

The application ships no image from the game. To show portraits instead of the built-in emblems, put your own images in the portraits folder:

- development (`cargo tauri dev`): `portraits\` at the repository root (git-ignored, never committed);
- production: `portraits\` inside the application data folder (`%APPDATA%\dev.ff7r-save-editor.app\portraits`).

File names: `cloud`, `barret`, `tifa`, `aerith`, `redxiii`, `yuffie`, `sonon`, with extension `.png`, `.jpg`, `.jpeg` or `.webp` (at most 5 MiB each). A missing or invalid file falls back to the built-in emblem.

`load_portraits` reads only that folder. File names come from a whitelist (no path from the UI, no separator or `..`), symlinks are refused, size and magic bytes are checked and the extension must match the content. `img-src` stays `'self' data:`; the capability stays `dialog:allow-open`.
