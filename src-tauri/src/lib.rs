//! Tauri shell. It only exposes read-only commands to the UI.
//! There is intentionally no code here that talks to the network.

use winclean_core::AppInfo;

/// Basic info for the UI header (version, Windows build, admin or not).
#[tauri::command]
fn app_info() -> AppInfo {
    winclean_core::app_info()
}

pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![app_info])
        .run(tauri::generate_context!())
        .expect("error while running WinClean");
}
