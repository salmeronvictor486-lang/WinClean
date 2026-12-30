fn main() {
    // Listing the commands makes Tauri refuse any that the capability file does
    // not allow explicitly.
    let mut attributes =
        tauri_build::Attributes::new().app_manifest(tauri_build::AppManifest::new().commands(&[
            "app_info",
            "overview",
            "apply_settings",
            "undo_settings",
            "create_restore_point",
            "scan_cleanup",
            "clean",
            "programs",
            "program_icons",
            "program_sizes",
            "open_program_folder",
            "window_program",
            "uninstall",
            "force_uninstall",
            "uninstall_finished",
            "find_leftovers",
            "remove_leftovers",
            "restore_registry",
            "switch_startup",
            "open_settings_page",
            "check_update",
            "install_update",
        ]));

    // Release builds ask Windows for administrator rights (UAC prompt) through
    // an embedded manifest. Debug builds and tests do not, so `cargo test` and
    // `cargo clippy` run fine without elevation.
    if std::env::var("PROFILE").as_deref() == Ok("release") {
        attributes = attributes.windows_attributes(
            tauri_build::WindowsAttributes::new()
                .app_manifest(include_str!("windows/app.manifest")),
        );
    }

    tauri_build::try_build(attributes).expect("failed to run tauri-build");
}
