//! Tauri shell. The UI can only call the commands below, and only sends ids of
//! the built-in catalog, or of a list that this side has just made: never paths,
//! values or commands.
//! Only `check_update` and `install_update` use the network: see
//! `winclean_core::update`.
//!
//! Every command must also be listed in `build.rs` and allowed in
//! `capabilities/default.json`; Tauri refuses the rest.

use std::collections::HashMap;
use winclean_core::{
    AppInfo, Check, Cleaned, Found, Leftover, Outcome, Overview, Program, Removed, RestorePoint,
    SettingsPage, Started, UninstallProblem, UpdateProblem,
};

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

/// How much could be deleted. Read-only.
#[tauri::command(async)]
fn scan_cleanup() -> Vec<Found> {
    winclean_core::scan_cleanup()
}

/// DELETES FOR GOOD: old temporary files and the other places of the built-in
/// list, by id.
#[tauri::command(async)]
fn clean(ids: Vec<String>) -> Vec<Cleaned> {
    winclean_core::clean(&ids)
}

/// The programs installed on this PC. Read-only.
#[tauri::command(async)]
fn programs() -> Vec<Program> {
    winclean_core::programs()
}

/// The icons of some programs of that list, as images. Read-only.
#[tauri::command(async)]
fn program_icons(ids: Vec<String>) -> HashMap<String, String> {
    winclean_core::program_icons(&ids)
}

/// Opens the uninstaller of a program of that list, with the user's rights.
#[tauri::command(async)]
fn uninstall(id: String) -> Result<Started, UninstallProblem> {
    winclean_core::uninstall(&id)
}

/// Whether that uninstaller has finished. Read-only.
#[tauri::command(async)]
fn uninstall_finished() -> bool {
    winclean_core::uninstall_finished()
}

/// What the program just uninstalled left behind. Read-only.
#[tauri::command(async)]
fn find_leftovers() -> Result<Vec<Leftover>, UninstallProblem> {
    winclean_core::find_leftovers()
}

/// WRITES: files of that list go to the Recycle Bin; registry keys are deleted
/// after copying them.
#[tauri::command(async)]
fn remove_leftovers(ids: Vec<usize>) -> Result<Removed, UninstallProblem> {
    winclean_core::remove_leftovers(&ids)
}

/// WRITES: brings back the registry keys of one uninstall.
#[tauri::command(async)]
fn restore_registry(id: String) -> bool {
    winclean_core::restore_registry(&id)
}

/// Opens a page of the Settings app, out of a fixed list.
#[tauri::command(async)]
fn open_settings_page(page: SettingsPage) -> bool {
    page.open()
}

/// Asks GitHub whether there is a newer version. Sends nothing about the PC.
#[tauri::command(async)]
fn check_update() -> Check {
    winclean_core::check_update()
}

/// Downloads the latest version, opens its installer and closes WinClean.
#[tauri::command(async)]
fn install_update(app: tauri::AppHandle) -> Result<(), UpdateProblem> {
    winclean_core::install_update()?;
    app.exit(0);
    Ok(())
}

pub fn run() {
    winclean_core::update::forget_installer();
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            app_info,
            overview,
            apply_settings,
            undo_settings,
            create_restore_point,
            scan_cleanup,
            clean,
            programs,
            program_icons,
            uninstall,
            uninstall_finished,
            find_leftovers,
            remove_leftovers,
            restore_registry,
            open_settings_page,
            check_update,
            install_update
        ])
        .run(tauri::generate_context!())
        .expect("error while running WinClean");
}
