//! WinClean core.
//!
//! Pure logic without any UI. The Tauri app (`src-tauri`) only calls into
//! this crate. Everything that touches Windows lives behind `cfg(windows)`
//! so the rest can be tested on any OS.

pub mod catalog;
mod category;
pub mod cleanup;
pub mod disk;
pub mod display;
pub mod engine;
pub mod explorer;
pub mod icons;
pub mod journal;
pub mod leftovers;
pub mod packages;
pub mod platform;
pub mod power;
pub mod programs;
pub mod registry;
mod removal;
pub mod restore_point;
pub mod shell;
pub mod single;
pub mod startup;
pub mod tasks;
pub mod update;
mod usage;
mod user;
mod windows_open;

pub use category::Category;
pub use cleanup::{Cleaned, Found};
pub use engine::{Outcome, Problem, SettingView};
pub use leftovers::{Leftover, Removed};
pub use platform::{Edition, WindowsGeneration};
pub use programs::Program;
pub use removal::{
    find_leftovers, force_uninstall, open_program_folder, program_icons, program_sizes, programs,
    remove_leftovers, restore_registry, uninstall, uninstall_finished, window_program, Pointed,
    Started, UninstallProblem,
};
pub use restore_point::RestorePoint;
pub use shell::SettingsPage;
pub use update::{Check, UpdateProblem};
pub use usage::Usage;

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

/// Only one operation at a time changes the PC.
fn turn() -> MutexGuard<'static, ()> {
    static TURN: Mutex<()> = Mutex::new(());
    TURN.lock().unwrap_or_else(PoisonError::into_inner)
}

#[cfg(windows)]
type ThisPc =
    engine::Engine<registry::WindowsRegistry, packages::WindowsPackages, power::WindowsPowerPlans>;

#[cfg(windows)]
fn this_pc() -> ThisPc {
    let user = user::session_user_sid();
    engine::Engine {
        registry: registry::WindowsRegistry,
        packages: packages::WindowsPackages,
        power: power::WindowsPowerPlans,
        machine: engine::Machine {
            build: platform::current_build(),
            edition: platform::current_edition(),
            runs_as_user: user.is_some() && user == user::process_user_sid(),
            user,
        },
    }
}

#[cfg(not(windows))]
type ThisPc =
    engine::Engine<registry::MemoryRegistry, packages::MemoryPackages, power::MemoryPowerPlans>;

/// Outside Windows there is nothing to change: every setting is unavailable.
#[cfg(not(windows))]
fn this_pc() -> ThisPc {
    engine::Engine {
        registry: registry::MemoryRegistry::default(),
        packages: packages::MemoryPackages::default(),
        power: power::MemoryPowerPlans::default(),
        machine: engine::Machine {
            build: None,
            edition: Edition::Other,
            user: None,
            runs_as_user: false,
        },
    }
}

/// Everything the UI shows about this PC.
#[derive(Debug, Clone, Serialize)]
pub struct Overview {
    pub settings: Vec<SettingView>,
    /// Newest first.
    pub history: Vec<journal::Entry>,
    /// Measured just before the first change that is still active.
    pub before: Option<journal::Baseline>,
    pub now: Option<Usage>,
    /// What can be cleaned, before looking at how much there is.
    pub cleanup: Vec<cleanup::ItemView>,
    pub display: Option<display::Display>,
    pub disk: Option<disk::Disk>,
    pub startup: Vec<startup::StartupProgram>,
    /// Entries of the history whose registry keys can still come back.
    pub restorable: Vec<String>,
    /// A program uninstalled before WinClean could look for its leftovers, as
    /// when its uninstaller restarts the PC.
    pub unfinished: Option<String>,
}

/// Every setting with its current state, history and measurements. Changes no
/// setting; it only tidies WinClean's own notes.
pub fn overview() -> Overview {
    let _turn = turn();
    let pc = this_pc();
    if platform::is_elevated() {
        pc.forget_returned_apps();
    }
    Overview {
        settings: pc.settings(),
        history: journal::history(&pc.registry),
        before: journal::baseline(&pc.registry),
        now: usage::measure(pc.machine.user.as_deref()),
        cleanup: cleanup::items(),
        display: display::main_screen(),
        disk: disk::system_drive(),
        startup: startup::programs(&pc.registry, pc.machine.user.as_deref()),
        restorable: removal::restorable(),
        unfinished: removal::unfinished(),
    }
}

/// How much could be deleted. Only looks.
pub fn scan_cleanup() -> Vec<Found> {
    cleanup::scan(&this_pc().machine)
}

/// Deletes files for good. Only the places listed in [`cleanup::ITEMS`].
pub fn clean(ids: &[String]) -> Vec<Cleaned> {
    let _turn = turn();
    if !platform::is_elevated() {
        return ids
            .iter()
            .map(|id| cleanup::refused(id, Problem::NotAdmin))
            .collect();
    }
    let pc = this_pc();
    let cleaned = cleanup::clean(ids, &pc.machine);
    let _ = journal::record_clean(&pc.registry, &cleaned, journal::now());
    cleaned
}

/// Applies settings of the catalog, saving their previous values first.
pub fn apply(ids: &[String]) -> Vec<Outcome> {
    let _turn = turn();
    if !platform::is_elevated() {
        return engine::refuse(ids, Problem::NotAdmin);
    }
    let pc = this_pc();
    let at = journal::now();
    let before = (!anything_active(&pc))
        .then(|| usage::measure(pc.machine.user.as_deref()))
        .flatten()
        .map(|usage| journal::Baseline { at, usage });
    let outcomes = pc.apply(ids);
    // Losing the history or the measurement must not hide the real result.
    if before.is_some() && outcomes.iter().any(|o| o.changed) {
        let _ = journal::set_baseline(&pc.registry, before.as_ref());
    }
    let _ = journal::record(&pc.registry, journal::Kind::Apply, &outcomes, at);
    outcomes
}

/// Brings back the exact values from before.
pub fn undo(ids: &[String]) -> Vec<Outcome> {
    let _turn = turn();
    if !platform::is_elevated() {
        return engine::refuse(ids, Problem::NotAdmin);
    }
    let pc = this_pc();
    let outcomes = pc.undo(ids);
    if !anything_active(&pc) {
        let _ = journal::set_baseline(&pc.registry, None);
    }
    let _ = journal::record(&pc.registry, journal::Kind::Undo, &outcomes, journal::now());
    outcomes
}

/// Asks GitHub for the latest version. Changes nothing.
pub fn check_update() -> Check {
    update::check(env!("CARGO_PKG_VERSION"))
}

/// Opens the installer of the latest version. After `Ok` WinClean must close.
pub fn install_update() -> Result<(), UpdateProblem> {
    // Never in the middle of a change.
    let _turn = turn();
    if !platform::is_elevated() {
        return Err(UpdateProblem::NotAdmin);
    }
    update::install(env!("CARGO_PKG_VERSION"))
}

/// Decides whether a program starts with Windows. `false` if nothing changed.
pub fn switch_startup(id: &str, on: bool) -> bool {
    let _turn = turn();
    if !platform::is_elevated() {
        return false;
    }
    let pc = this_pc();
    let list = startup::programs(&pc.registry, pc.machine.user.as_deref());
    let Some(program) = list.iter().find(|p| p.id == id && !p.fixed && p.on != on) else {
        return false;
    };
    let changed = startup::switch(&pc.registry, pc.machine.user.as_deref(), program, on).is_ok();
    if changed {
        let kind = if on {
            journal::Kind::StartupOn
        } else {
            journal::Kind::StartupOff
        };
        let _ = journal::record_program(&pc.registry, kind, id, &program.name, None);
    }
    changed
}

fn anything_active(pc: &ThisPc) -> bool {
    pc.settings().iter().any(|s| s.can_undo)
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
