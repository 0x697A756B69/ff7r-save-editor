//! Tauri backend of the unofficial FF7 Remake save editor (read-only, milestone M4).
//!
//! No command writes anything. Files are opened only through paths the backend
//! itself obtained: the native dialog or the detected save folder.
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
mod portraits;

use std::path::Path;
use std::sync::Mutex;

use ff7r_save::SaveFile;
use tauri::{Manager, State};
use tauri_plugin_dialog::DialogExt;

use access::{AllowList, AppError};
use detect::SaveLocation;
use dto::SaveDto;
use portraits::PortraitDto;

/// Shared state: the paths the UI is allowed to open.
#[derive(Default)]
struct AppState {
    allowed: Mutex<AllowList>,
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
    load(&path)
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
    let (_, canonical) = lock(&state)?.authorize(&path)?;
    load(&canonical).map(Some)
}

/// Folder holding the user's own portrait images: `portraits/` at the repository
/// root in development, the application data folder in production.
fn portraits_dir(app: &tauri::AppHandle) -> Option<std::path::PathBuf> {
    if cfg!(debug_assertions) {
        Some(
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("..")
                .join("portraits"),
        )
    } else {
        app.path().app_data_dir().ok().map(|d| d.join("portraits"))
    }
}

/// Reads the optional user-supplied portraits from the fixed portraits folder.
/// Takes no argument from the UI.
#[tauri::command]
fn load_portraits(app: tauri::AppHandle) -> Vec<PortraitDto> {
    portraits_dir(&app).map_or_else(Vec::new, |d| portraits::load_dir(&d))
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
            load_portraits
        ])
        .run(tauri::generate_context!());
    if let Err(e) = result {
        eprintln!("failed to start: {e}");
        std::process::exit(1);
    }
}
