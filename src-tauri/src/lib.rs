//! Tauri backend of the unofficial FF7 Remake save editor.
//!
//! Files are opened only through paths the backend itself obtained: the native dialog or the
//! detected save folder. Edit commands refuse to run until the UI has unlocked write mode, and
//! every write goes through the library's safe path (see `editing`).
#![cfg_attr(
    test,
    allow(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::indexing_slicing,
        clippy::arithmetic_side_effects
    )
)]

mod access;
mod detect;
mod dto;
mod editing;
mod folders;
mod portraits;

use std::path::Path;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

use ff7r_save::{CharacterEdit, SaveFile, SystemProbe};
use tauri::{Manager, State};
use tauri_plugin_dialog::{DialogExt, MessageDialogButtons, MessageDialogKind};

use access::{AllowList, AppError};
use detect::SaveLocation;
use dto::SaveDto;
use editing::EditOutcome;
use portraits::PortraitDto;

/// Shared state: the paths the UI is allowed to open.
#[derive(Default)]
struct AppState {
    allowed: Mutex<AllowList>,
    /// Set after the user confirmed the native dialog; edit commands refuse while it is false.
    write_enabled: AtomicBool,
    /// Held for the whole of an edit: two writes never read the same original.
    writing: Mutex<()>,
}

/// Refuses while write mode is off, else waits for any edit in progress.
fn begin_write(state: &AppState) -> Result<std::sync::MutexGuard<'_, ()>, AppError> {
    if !state.write_enabled.load(Ordering::SeqCst) {
        return Err(AppError::new("write_locked", "write mode is off"));
    }
    state
        .writing
        .lock()
        .map_err(|_| AppError::new("internal", "state poisoned"))
}

fn lock(state: &AppState) -> Result<std::sync::MutexGuard<'_, AllowList>, AppError> {
    state
        .allowed
        .lock()
        .map_err(|_| AppError::new("internal", "state poisoned"))
}

fn load(path: &Path) -> Result<SaveDto, AppError> {
    let save = SaveFile::read(path).map_err(|e| AppError::new("invalid_save", e.to_string()))?;
    let name = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("save.sav")
        .to_owned();
    SaveDto::from_save(name, &save).map_err(|e| AppError::new("invalid_save", e))
}

/// Lists the save files found in the game's save folders (Steam, Epic).
#[tauri::command]
fn detect_saves(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
) -> Result<Vec<SaveLocation>, AppError> {
    let Ok(documents) = app.path().document_dir() else {
        return Ok(Vec::new());
    };
    let mut allowed = lock(&state)?;
    Ok(detect::scan(&documents, &mut allowed))
}

/// Opens a file detected earlier, designated by its opaque handle.
#[tauri::command]
fn open_save(handle: u32, state: State<'_, AppState>) -> Result<SaveDto, AppError> {
    let path = lock(&state)?.resolve(handle)?;
    load(&path).map(|d| d.with_handle(handle))
}

/// Asks the user for a file with the native dialog, then opens it.
/// Returns `None` if the dialog is cancelled.
#[tauri::command]
async fn pick_save(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
) -> Result<Option<SaveDto>, AppError> {
    let picked = app
        .dialog()
        .file()
        .add_filter("FF7 Remake save", &["sav"])
        .blocking_pick_file();
    let Some(file) = picked else {
        return Ok(None);
    };
    let path = file
        .into_path()
        .map_err(|_| AppError::new("not_allowed", "not a local path"))?;
    let (handle, canonical) = lock(&state)?.authorize(&path)?;
    load(&canonical).map(|d| Some(d.with_handle(handle)))
}

/// A sub-folder of the application data folder. In a debug build, the matching folder at the
/// repository root is used when it exists (its path comes from the build machine, so a debug
/// binary moved elsewhere falls back to the application data folder).
fn data_sub_dir(app: &tauri::AppHandle, name: &str) -> Option<std::path::PathBuf> {
    if cfg!(debug_assertions) {
        let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join(name);
        if repo.is_dir() {
            return Some(repo);
        }
    }
    app.path().app_data_dir().ok().map(|d| d.join(name))
}

/// Folder holding the user's own portrait images: `portraits/` at the repository
/// root in development, the application data folder in production.
fn portraits_dir(app: &tauri::AppHandle) -> Option<std::path::PathBuf> {
    data_sub_dir(app, "portraits")
}

/// Reads the optional user-supplied portraits from the fixed portraits folder.
/// Takes no argument from the UI.
#[tauri::command]
fn load_portraits(app: tauri::AppHandle) -> Vec<PortraitDto> {
    portraits_dir(&app).map_or_else(Vec::new, |d| portraits::load_dir(&d))
}

/// Folder receiving the backups made before each write: `backups/` at the repository root in
/// development, the application data folder in production.
fn backups_dir(app: &tauri::AppHandle) -> Option<std::path::PathBuf> {
    data_sub_dir(app, "backups")
}

/// Unlocks or locks write mode. Unlocking asks the user with a native dialog, so that code in the
/// webview cannot do it alone. The state is not persisted: the app starts read-only.
#[tauri::command]
async fn set_write_mode(
    enabled: bool,
    lang: String,
    app: tauri::AppHandle,
    state: State<'_, AppState>,
) -> Result<bool, AppError> {
    let allowed = enabled && confirm_write(&app, &lang);
    state.write_enabled.store(allowed, Ordering::SeqCst);
    Ok(allowed)
}

fn confirm_write(app: &tauri::AppHandle, lang: &str) -> bool {
    let (title, text, ok, cancel) = if lang == "fr" {
        (
            "Autoriser l’écriture ?",
            "L’éditeur pourra modifier la sauvegarde ouverte. Avant chaque écriture, une copie de secours est enregistrée, et rien n’est écrit si le jeu est ouvert. Fermez le jeu avant de modifier.",
            "Autoriser",
            "Annuler",
        )
    } else {
        (
            "Allow writing?",
            "The editor will be able to modify the open save. A backup is made before each write, and nothing is written while the game is running. Close the game before editing.",
            "Allow",
            "Cancel",
        )
    };
    app.dialog()
        .message(text)
        .title(title)
        .kind(MessageDialogKind::Warning)
        .buttons(MessageDialogButtons::OkCancelCustom(
            ok.into(),
            cancel.into(),
        ))
        .blocking_show()
}

/// Sets the gil of an opened save and writes it back with a backup.
#[tauri::command]
fn edit_gil(
    handle: u32,
    value: i32,
    app: tauri::AppHandle,
    state: State<'_, AppState>,
) -> Result<EditOutcome, AppError> {
    let _writing = begin_write(&state)?;
    let path = lock(&state)?.resolve(handle)?;
    let backups = backups_dir(&app).ok_or_else(|| AppError::new("io", "no backup folder"))?;
    editing::edit_gil(&path, value, &backups, &SystemProbe).map(|mut o| {
        o.save.handle = handle;
        o
    })
}

/// Sets the quantity of a non-gil item of an opened save and writes it back with a backup.
#[tauri::command]
fn edit_item_quantity(
    handle: u32,
    item_id: i32,
    value: i32,
    app: tauri::AppHandle,
    state: State<'_, AppState>,
) -> Result<EditOutcome, AppError> {
    let _writing = begin_write(&state)?;
    let path = lock(&state)?.resolve(handle)?;
    let backups = backups_dir(&app).ok_or_else(|| AppError::new("io", "no backup folder"))?;
    editing::edit_item_quantity(&path, item_id, value, &backups, &SystemProbe).map(|mut o| {
        o.save.handle = handle;
        o
    })
}

/// Adds a consumable, key item or music track to an opened save and writes it back with a backup.
#[tauri::command]
fn add_item(
    handle: u32,
    item_id: i32,
    quantity: i32,
    app: tauri::AppHandle,
    state: State<'_, AppState>,
) -> Result<EditOutcome, AppError> {
    let _writing = begin_write(&state)?;
    let path = lock(&state)?.resolve(handle)?;
    let backups = backups_dir(&app).ok_or_else(|| AppError::new("io", "no backup folder"))?;
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .ok()
        .and_then(|d| u32::try_from(d.as_secs()).ok())
        .ok_or_else(|| AppError::new("edit_failed", "clock"))?;
    editing::add_item(&path, item_id, quantity, now, &backups, &SystemProbe).map(|mut o| {
        o.save.handle = handle;
        o
    })
}

/// Removes the inventory entry at index `slot` of an opened save and writes it back with a backup.
#[tauri::command]
fn remove_item(
    handle: u32,
    slot: usize,
    app: tauri::AppHandle,
    state: State<'_, AppState>,
) -> Result<EditOutcome, AppError> {
    let _writing = begin_write(&state)?;
    let path = lock(&state)?.resolve(handle)?;
    let backups = backups_dir(&app).ok_or_else(|| AppError::new("io", "no backup folder"))?;
    editing::remove_item(&path, slot, &backups, &SystemProbe).map(|mut o| {
        o.save.handle = handle;
        o
    })
}

/// Sets the level and/or AP of a materia (table index `slot`) of an opened save and writes it
/// back with a backup.
#[tauri::command]
fn edit_materia(
    handle: u32,
    slot: usize,
    level: Option<i32>,
    ap: Option<i32>,
    app: tauri::AppHandle,
    state: State<'_, AppState>,
) -> Result<EditOutcome, AppError> {
    let _writing = begin_write(&state)?;
    let path = lock(&state)?.resolve(handle)?;
    let backups = backups_dir(&app).ok_or_else(|| AppError::new("io", "no backup folder"))?;
    editing::edit_materia(&path, slot, level, ap, &backups, &SystemProbe).map(|mut o| {
        o.save.handle = handle;
        o
    })
}

/// Adds a new materia (level 1, 0 AP, owner 9) to an opened save and writes it back with a backup.
#[tauri::command]
fn add_materia(
    handle: u32,
    item_id: i32,
    app: tauri::AppHandle,
    state: State<'_, AppState>,
) -> Result<EditOutcome, AppError> {
    let _writing = begin_write(&state)?;
    let path = lock(&state)?.resolve(handle)?;
    let backups = backups_dir(&app).ok_or_else(|| AppError::new("io", "no backup folder"))?;
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .ok()
        .and_then(|d| u32::try_from(d.as_secs()).ok())
        .ok_or_else(|| AppError::new("edit_failed", "clock"))?;
    editing::add_materia(&path, item_id, now, &backups, &SystemProbe).map(|mut o| {
        o.save.handle = handle;
        o
    })
}

/// Removes the unused materia at table index `slot` of an opened save and writes it back with a
/// backup.
#[tauri::command]
fn remove_materia(
    handle: u32,
    slot: usize,
    app: tauri::AppHandle,
    state: State<'_, AppState>,
) -> Result<EditOutcome, AppError> {
    let _writing = begin_write(&state)?;
    let path = lock(&state)?.resolve(handle)?;
    let backups = backups_dir(&app).ok_or_else(|| AppError::new("io", "no backup folder"))?;
    editing::remove_materia(&path, slot, &backups, &SystemProbe).map(|mut o| {
        o.save.handle = handle;
        o
    })
}

/// Sets level, HP, MP and/or experience of a character of an opened save and writes it back
/// with a backup.
#[tauri::command]
fn edit_character(
    handle: u32,
    character: usize,
    changes: CharacterEdit,
    app: tauri::AppHandle,
    state: State<'_, AppState>,
) -> Result<EditOutcome, AppError> {
    let _writing = begin_write(&state)?;
    let path = lock(&state)?.resolve(handle)?;
    let backups = backups_dir(&app).ok_or_else(|| AppError::new("io", "no backup folder"))?;
    editing::edit_character(&path, character, changes, &backups, &SystemProbe).map(|mut o| {
        o.save.handle = handle;
        o
    })
}

/// Places a materia in (or removes it from) a weapon socket of an opened save and writes it back
/// with a backup. `materia` is a materia table index, or absent to empty the socket.
#[tauri::command]
fn edit_weapon_socket(
    handle: u32,
    weapon: usize,
    position: usize,
    materia: Option<usize>,
    app: tauri::AppHandle,
    state: State<'_, AppState>,
) -> Result<EditOutcome, AppError> {
    let _writing = begin_write(&state)?;
    let path = lock(&state)?.resolve(handle)?;
    let backups = backups_dir(&app).ok_or_else(|| AppError::new("io", "no backup folder"))?;
    editing::edit_weapon_socket(&path, weapon, position, materia, &backups, &SystemProbe).map(
        |mut o| {
            o.save.handle = handle;
            o
        },
    )
}

/// Adds an owned weapon (new, unupgraded, empty sockets) to an opened save and writes it back
/// with a backup. Not verified in game.
#[tauri::command]
fn add_weapon(
    handle: u32,
    item_id: i32,
    app: tauri::AppHandle,
    state: State<'_, AppState>,
) -> Result<EditOutcome, AppError> {
    let _writing = begin_write(&state)?;
    let path = lock(&state)?.resolve(handle)?;
    let backups = backups_dir(&app).ok_or_else(|| AppError::new("io", "no backup folder"))?;
    editing::add_weapon(&path, item_id, &backups, &SystemProbe).map(|mut o| {
        o.save.handle = handle;
        o
    })
}

/// Removes the last owned weapon (table index `weapon`) of an opened save and writes it back with
/// a backup. Not verified in game.
#[tauri::command]
fn remove_weapon(
    handle: u32,
    weapon: usize,
    app: tauri::AppHandle,
    state: State<'_, AppState>,
) -> Result<EditOutcome, AppError> {
    let _writing = begin_write(&state)?;
    let path = lock(&state)?.resolve(handle)?;
    let backups = backups_dir(&app).ok_or_else(|| AppError::new("io", "no backup folder"))?;
    editing::remove_weapon(&path, weapon, &backups, &SystemProbe).map(|mut o| {
        o.save.handle = handle;
        o
    })
}

/// Opens the saves folder (of the file behind `handle`, else the detected game folder) or the
/// backups folder in the system file manager. The UI sends a kind, never a path.
#[tauri::command]
fn open_folder(
    kind: String,
    handle: Option<u32>,
    app: tauri::AppHandle,
    state: State<'_, AppState>,
) -> Result<(), AppError> {
    let saves = if kind == "saves" {
        match handle {
            Some(h) => lock(&state)?
                .resolve(h)?
                .parent()
                .map(std::path::Path::to_path_buf),
            None => app
                .path()
                .document_dir()
                .ok()
                .and_then(|d| folders::game_save_dir(&d)),
        }
    } else {
        None
    };
    let backups = if kind == "backups" {
        let dir = backups_dir(&app).ok_or_else(|| AppError::new("io", "no backup folder"))?;
        std::fs::create_dir_all(&dir).map_err(|e| AppError::new("io", e.kind().to_string()))?;
        Some(dir)
    } else {
        None
    };
    let dir = folders::resolve_folder(&kind, saves.as_deref(), backups.as_deref())?;
    folders::open_dir(&dir)
}

/// Starts the application.
///
/// # Panics
/// Never by design; a startup failure is reported on stderr and ends the process.
pub fn run() {
    let result = tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(AppState::default())
        .invoke_handler(tauri::generate_handler![
            detect_saves,
            open_save,
            pick_save,
            load_portraits,
            set_write_mode,
            edit_gil,
            edit_item_quantity,
            add_item,
            remove_item,
            edit_materia,
            add_materia,
            remove_materia,
            edit_character,
            edit_weapon_socket,
            add_weapon,
            remove_weapon,
            open_folder
        ])
        .run(tauri::generate_context!());
    if let Err(e) = result {
        eprintln!("failed to start: {e}");
        std::process::exit(1);
    }
}
