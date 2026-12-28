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
    AppInfo, Check, Cleaned, Found, Leftover, Outcome, Overview, Pointed, Program, Removed,
    RestorePoint, SettingsPage, Started, UninstallProblem, UpdateProblem,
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

/// What the folders of some programs of that list take up. Read-only.
#[tauri::command(async)]
fn program_sizes(ids: Vec<String>) -> HashMap<String, u64> {
    winclean_core::program_sizes(&ids)
}

/// Opens the folder of a program of that list on the user's desktop.
#[tauri::command(async)]
fn open_program_folder(id: String) -> bool {
    winclean_core::open_program_folder(&id)
}

/// Waits a few seconds for the user to open a window and says which program of
/// that list it belongs to. Read-only.
#[tauri::command(async)]
fn window_program() -> Pointed {
    winclean_core::window_program()
}

/// Opens the uninstaller of a program of that list, with the user's rights.
/// `quiet`: without questions, if the program has a way.
#[tauri::command(async)]
fn uninstall(id: String, quiet: bool) -> Result<Started, UninstallProblem> {
    winclean_core::uninstall(&id, quiet)
}

/// Prepares to remove a program of that list without its uninstaller. Changes
/// nothing yet: `find_leftovers` shows what would go.
#[tauri::command(async)]
fn force_uninstall(id: String) -> Result<(), UninstallProblem> {
    winclean_core::force_uninstall(&id)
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

/// WRITES: decides whether a program of the startup list starts with Windows.
/// Its value is copied before deleting it.
#[tauri::command(async)]
fn switch_startup(id: String, on: bool) -> bool {
    winclean_core::switch_startup(&id, on)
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
            program_sizes,
            open_program_folder,
            window_program,
            uninstall,
            force_uninstall,
            uninstall_finished,
            find_leftovers,
            remove_leftovers,
            restore_registry,
            switch_startup,
            open_settings_page,
            check_update,
            install_update
        ])
        .run(tauri::generate_context!())
        .expect("error while running WinClean");
}
