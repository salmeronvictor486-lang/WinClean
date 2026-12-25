// Hides the extra console window on Windows release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use winclean_core::restore_point;

fn main() {
    // Helper copy of WinClean that only creates a restore point (no window).
    if std::env::args().nth(1).as_deref() == Some(restore_point::FLAG) {
        std::process::exit(restore_point::helper_main());
    }
    if !winclean_core::single::only_one() {
        return;
    }
    winclean_lib::run();
}
