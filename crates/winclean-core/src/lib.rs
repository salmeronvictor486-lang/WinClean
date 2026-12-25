//! WinClean core.
//!
//! Pure logic without any UI. The Tauri app (`src-tauri`) only calls into
//! this crate. Everything that touches Windows lives behind `cfg(windows)`
//! so the rest can be tested on any OS.

pub mod catalog;
mod category;
pub mod engine;
pub mod platform;
pub mod registry;
pub mod restore_point;
mod user;

pub use category::Category;
pub use engine::{Outcome, Problem, SettingView};
pub use platform::{Edition, WindowsGeneration};
pub use restore_point::RestorePoint;

use serde::Serialize;
use std::sync::{Mutex, MutexGuard, PoisonError};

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
    pub edition: Edition,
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
        edition: platform::current_edition(),
        is_elevated: platform::is_elevated(),
    }
}

/// Only one operation at a time touches the registry.
fn turn() -> MutexGuard<'static, ()> {
    static TURN: Mutex<()> = Mutex::new(());
    TURN.lock().unwrap_or_else(PoisonError::into_inner)
}

#[cfg(windows)]
fn this_pc() -> engine::Engine<impl registry::Registry> {
    engine::Engine {
        registry: registry::WindowsRegistry,
        machine: engine::Machine {
            build: platform::current_build(),
            edition: platform::current_edition(),
            user: user::session_user_sid(),
        },
    }
}

/// Outside Windows there is nothing to change: every setting is unavailable.
#[cfg(not(windows))]
fn this_pc() -> engine::Engine<impl registry::Registry> {
    engine::Engine {
        registry: registry::MemoryRegistry::default(),
        machine: engine::Machine {
            build: None,
            edition: Edition::Other,
            user: None,
        },
    }
}

/// Every setting with its current state. Read-only.
pub fn settings() -> Vec<SettingView> {
    let _turn = turn();
    this_pc().settings()
}

/// Applies settings of the catalog, saving their previous values first.
pub fn apply(ids: &[String]) -> Vec<Outcome> {
    let _turn = turn();
    if !platform::is_elevated() {
        return engine::refuse(ids, Problem::NotAdmin);
    }
    this_pc().apply(ids)
}

/// Brings back the exact values from before.
pub fn undo(ids: &[String]) -> Vec<Outcome> {
    let _turn = turn();
    if !platform::is_elevated() {
        return engine::refuse(ids, Problem::NotAdmin);
    }
    this_pc().undo(ids)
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
            "edition",
            "isElevated",
        ] {
            assert!(value.get(key).is_some(), "missing key {key}");
        }
    }
}
