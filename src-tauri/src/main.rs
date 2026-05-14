//! Entry point of the desktop app.
// Hides the console window in release builds on Windows.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    ff7r_save_editor_lib::run();
}
