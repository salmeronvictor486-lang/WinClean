//! Tauri shell. The UI can only call the commands below, and only sends ids of
//! the built-in catalog: never paths, values or commands.
//! There is intentionally no code here that talks to the network.
//!
//! Every command must also be listed in `build.rs` and allowed in
//! `capabilities/default.json`; Tauri refuses the rest.

use winclean_core::{AppInfo, Outcome, Overview, RestorePoint};

/// Basic info for the UI header (version, Windows build, admin or not).
#[tauri::command]
fn app_info() -> AppInfo {
    winclean_core::app_info()
}

/// The catalog with the current state of each setting, the history and the
/// measurements. Read-only.
#[tauri::command(async)]
fn overview() -> Overview {
    winclean_core::overview()
}

/// WRITES: applies the given settings, saving their previous values first.
#[tauri::command(async)]
fn apply_settings(ids: Vec<String>) -> Vec<Outcome> {
    winclean_core::apply(&ids)
}

/// WRITES: brings back the saved values of the given settings.
#[tauri::command(async)]
fn undo_settings(ids: Vec<String>) -> Vec<Outcome> {
    winclean_core::undo(&ids)
}

/// WRITES: asks Windows for a restore point.
#[tauri::command(async)]
fn create_restore_point() -> RestorePoint {
    winclean_core::restore_point::create()
}

pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            app_info,
            overview,
            apply_settings,
            undo_settings,
            create_restore_point
        ])
        .run(tauri::generate_context!())
        .expect("error while running WinClean");
}
