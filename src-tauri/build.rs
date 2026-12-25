fn main() {
    let mut attributes = tauri_build::Attributes::new();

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
