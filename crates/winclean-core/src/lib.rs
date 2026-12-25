//! WinClean core.
//!
//! Pure logic without any UI. The Tauri app (`src-tauri`) only calls into
//! this crate. Everything that touches Windows lives behind `cfg(windows)`
//! so the rest can be tested on any OS.

mod category;
pub mod platform;

pub use category::Category;
pub use platform::WindowsGeneration;

use serde::Serialize;

/// Basic facts about the app and the machine it runs on, shown in the UI header.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppInfo {
    /// Version of WinClean itself.
    pub version: String,
    /// `true` when running on Windows (the app is only useful there).
    pub is_windows: bool,
    /// Windows build number (e.g. 22631), if it could be read.
    pub windows_build: Option<u32>,
    /// Windows 10, Windows 11 or something we do not support.
    pub windows_generation: WindowsGeneration,
    /// `true` when the process runs with administrator rights.
    pub is_elevated: bool,
}

/// Collects [`AppInfo`] for the current machine. Read-only: changes nothing.
pub fn app_info() -> AppInfo {
    let windows_build = platform::current_build();
    AppInfo {
        version: env!("CARGO_PKG_VERSION").to_owned(),
        is_windows: cfg!(windows),
        windows_build,
        windows_generation: WindowsGeneration::from_build(windows_build),
        is_elevated: platform::is_elevated(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn app_info_reports_crate_version() {
        let info = app_info();
        assert_eq!(info.version, env!("CARGO_PKG_VERSION"));
        assert_eq!(info.is_windows, cfg!(windows));
    }

    #[test]
    fn app_info_uses_camel_case_keys_for_the_frontend() {
        let value = serde_json::to_value(app_info()).expect("serialize");
        for key in [
            "version",
            "isWindows",
            "windowsBuild",
            "windowsGeneration",
            "isElevated",
        ] {
            assert!(value.get(key).is_some(), "missing key {key}");
        }
    }
}
