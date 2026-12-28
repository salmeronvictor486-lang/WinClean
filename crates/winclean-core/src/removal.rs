//! Uninstalls one program, from choosing it to deleting what it leaves. The UI
//! goes through these steps in order and only sends ids; what they mean is kept
//! here.

use crate::leftovers::{Leftover, Removed};
use crate::programs::Program;
use serde::Serialize;
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Started {
    /// Its own uninstaller is open: the user goes on there.
    Open,
    /// Already uninstalled. Windows deletes the data of Store apps too.
    Done,
    /// It has no uninstaller any more, so go on to the leftovers.
    NoUninstaller,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum UninstallProblem {
    NotAdmin,
    /// It is not in the list any more.
    NotFound,
    /// Windows could not open its uninstaller.
    StartFailed,
    /// Windows could not remove the Store app.
    RemoveFailed,
    StillInstalled,
    /// WinClean runs as another account, or the user is not known.
    OtherAccount,
    ReadFailed,
}

#[cfg(windows)]
pub use real::*;

#[cfg(windows)]
mod real {
    use super::*;
    use crate::engine::HOME;
    use crate::icons::{self, Place};
    use crate::journal::{self, Kind};
    use crate::leftovers::{self, Names, Other, Removal, Target, Trail};
    use crate::programs::{self, Installed, Source};
    use crate::registry::{Hive, Registry, WindowsRegistry};
    use crate::{explorer, platform, this_pc, turn};
    use std::path::{Path, PathBuf};
    use std::sync::{LazyLock, Mutex, MutexGuard, PoisonError};

    struct Current {
        source: Source,
        removal: Removal,
        recorded: bool,
    }

    impl Current {
        fn new(program: Program, source: Source, recorded: bool) -> Self {
            let folder = match &source {
                Source::Registry { folder, .. } => folder.as_deref(),
                Source::Store(_) => None,
            };
            let trail = Trail::new(
                &program.name,
                &program.publisher,
                folder,
                &leftovers::places(),
            );
            Self {
                source,
                recorded,
                removal: Removal {
                    program,
                    trail,
                    items: Vec::new(),
                },
            }
        }
    }

    /// Kept on disk while an uninstaller is open: many restart the PC.
    const OPEN: &str = "Uninstalling";

    fn forget_open() {
        let _ = WindowsRegistry.delete(&Hive::Machine, HOME, OPEN);
    }

    fn left_open() -> Option<(Program, Source)> {
        journal::load(&WindowsRegistry, OPEN).filter(|(_, source)| is_gone(source))
    }

    /// Name of the program whose leftovers nobody has looked for yet.
    pub(crate) fn unfinished() -> Option<String> {
        left_open().map(|(program, _)| program.name)
    }

    fn current() -> MutexGuard<'static, Option<Current>> {
        static CURRENT: Mutex<Option<Current>> = Mutex::new(None);
        CURRENT.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Where the icons of the last list are, by id of the program.
    type Places = HashMap<String, Vec<Place>>;

    fn icon_places() -> MutexGuard<'static, Places> {
        static PLACES: LazyLock<Mutex<Places>> = LazyLock::new(Mutex::default);
        PLACES.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Everything installed that can be uninstalled.
    pub fn programs() -> Vec<Program> {
        let list = list();
        *icon_places() = list
            .iter()
            .map(|p| (p.program.id.clone(), p.icons.clone()))
            .collect();
        list.into_iter().map(|p| p.program).collect()
    }

    /// The icons of some programs of the last list, ready to show. Those without
    /// one are left out.
    pub fn program_icons(ids: &[String]) -> HashMap<String, String> {
        ids.iter()
            .filter_map(|id| {
                let places = icon_places().get(id)?.clone();
                Some((id.clone(), icons::load(&places)?))
            })
            .collect()
    }

    fn list() -> Vec<Installed> {
        let machine = this_pc().machine;
        programs::list(machine.user.as_deref(), machine.runs_as_user)
    }

    /// Opens the uninstaller of a program, with the rights of the user.
    pub fn uninstall(id: &str) -> Result<Started, UninstallProblem> {
        let _turn = turn();
        if !platform::is_elevated() {
            return Err(UninstallProblem::NotAdmin);
        }
        let found = list().into_iter().find(|p| p.program.id == id);
        let Installed {
            program, source, ..
        } = found.ok_or(UninstallProblem::NotFound)?;
        let started = match &source {
            Source::Store(family) => {
                programs::remove_store_app(family).map_err(|_| UninstallProblem::RemoveFailed)?;
                let _ = record(Kind::Uninstall, "uninstall", &program, None);
                Started::Done
            }
            _ if program.broken => Started::NoUninstaller,
            Source::Registry { command, .. } => {
                explorer::open_as_user(&command.program, &command.arguments)
                    .inspect_err(|e| eprintln!("the desktop did not open it: {e}"))
                    .map_err(|_| UninstallProblem::StartFailed)?;
                let _ = journal::store(&WindowsRegistry, OPEN, &(&program, &source));
                Started::Open
            }
        };
        *current() = Some(Current::new(program, source, started == Started::Done));
        Ok(started)
    }

    fn record(kind: Kind, id: &str, program: &Program, bytes: Option<u64>) -> std::io::Result<()> {
        journal::record_program(&WindowsRegistry, kind, id, &program.name, bytes)
    }

    /// Windows no longer has it in its list, or its uninstaller is gone.
    fn is_gone(source: &Source) -> bool {
        match source {
            Source::Store(_) => true,
            Source::Registry {
                hive, key, command, ..
            } => {
                matches!(WindowsRegistry.key_exists(hive, key), Ok(false))
                    || !programs::on_disk(&command.program)
            }
        }
    }

    /// Whether the uninstaller that was opened has done its work.
    pub fn uninstall_finished() -> bool {
        current().as_ref().is_some_and(|c| is_gone(&c.source))
    }

    /// Everything else that is installed, also what the list does not show.
    fn others(user: Option<&str>, source: &Source) -> Vec<Other> {
        let own = match source {
            Source::Registry { hive, key, .. } => Some((hive, key)),
            Source::Store(_) => None,
        };
        let text = |raw: &programs::Raw, name: &str| {
            raw.values.get(name).map_or("", |v| v.trim()).to_owned()
        };
        let mut found: Vec<Other> = programs::raw_list(user)
            .iter()
            .filter(|raw| own != Some((&raw.hive, &raw.key)))
            .map(|raw| Other {
                names: Names::new(&text(raw, "DisplayName"), &text(raw, "Publisher")),
                folder: Some(text(raw, "InstallLocation").trim_matches('"').to_owned())
                    .filter(|t| programs::is_plain(Path::new(t)))
                    .map(PathBuf::from),
            })
            .collect();
        found.extend(
            list()
                .into_iter()
                .filter(|p| p.source != *source)
                .map(|p| Other {
                    names: Names::new(&p.program.name, &p.program.publisher),
                    folder: match p.source {
                        Source::Registry { folder, .. } => folder,
                        Source::Store(_) => None,
                    },
                }),
        );
        found
    }

    /// Looks for what the program left. Deletes nothing. If none was uninstalled
    /// since WinClean opened, goes on with the one left open before.
    pub fn find_leftovers() -> Result<Vec<Leftover>, UninstallProblem> {
        let _turn = turn();
        let mut current = current();
        // Windows removes Store apps whole, so there is nothing to look for.
        if !matches!(&*current, Some(c) if matches!(c.source, Source::Registry { .. })) {
            if let Some((program, source)) = left_open() {
                *current = Some(Current::new(program, source, false));
            }
        }
        let current = current.as_mut().ok_or(UninstallProblem::NotFound)?;
        if !is_gone(&current.source) {
            return Err(UninstallProblem::StillInstalled);
        }
        if !current.recorded {
            let _ = record(Kind::Uninstall, "uninstall", &current.removal.program, None);
            current.recorded = true;
        }
        let entry = match &current.source {
            Source::Store(_) => return Ok(Vec::new()),
            Source::Registry { hive, key, .. } => {
                let (hive, key) = (hive.clone(), key.clone());
                matches!(WindowsRegistry.key_exists(&hive, &key), Ok(true))
                    .then_some(Target::Key { hive, key })
            }
        };
        let machine = this_pc().machine;
        let sid = own_account(&machine)?;
        let others = others(Some(sid), &current.source);
        let items = leftovers::find(&current.removal.trail, entry, sid, &others)
            .ok_or(UninstallProblem::ReadFailed)?;
        current.removal.items = items;
        forget_open();
        Ok(current
            .removal
            .items
            .iter()
            .map(|(view, _)| view.clone())
            .collect())
    }

    /// The Recycle Bin and the folders must be those of the person looking.
    fn own_account(machine: &crate::engine::Machine) -> Result<&str, UninstallProblem> {
        machine
            .user
            .as_deref()
            .filter(|_| machine.runs_as_user)
            .ok_or(UninstallProblem::OtherAccount)
    }

    /// Removes some of the things that [`find_leftovers`] just found. With none,
    /// forgets the program left open before.
    pub fn remove_leftovers(ids: &[usize]) -> Result<Removed, UninstallProblem> {
        let _turn = turn();
        if !platform::is_elevated() {
            return Err(UninstallProblem::NotAdmin);
        }
        if ids.is_empty() {
            forget_open();
            return Ok(Removed::default());
        }
        let mut current = current();
        let current = current.as_mut().ok_or(UninstallProblem::NotFound)?;
        if !is_gone(&current.source) {
            return Err(UninstallProblem::StillInstalled);
        }
        let machine = this_pc().machine;
        let sid = own_account(&machine)?;
        // Each list serves once.
        let (picked, _): (Vec<_>, Vec<_>) = std::mem::take(&mut current.removal.items)
            .into_iter()
            .partition(|(view, _)| ids.contains(&view.id));
        let id = format!("removed-{}", journal::now());
        let removed = leftovers::remove(&picked, sid, &id);
        if !removed.done.is_empty() {
            let bytes = removed.done.iter().map(|l| l.size.bytes).sum();
            let _ = record(Kind::Leftovers, &id, &current.removal.program, Some(bytes));
        }
        Ok(removed)
    }

    /// Brings back the registry keys of one entry of the history.
    pub fn restore_registry(id: &str) -> bool {
        let _turn = turn();
        platform::is_elevated() && leftovers::restore(id).unwrap_or(false)
    }

    pub(crate) fn restorable() -> Vec<String> {
        leftovers::restorable()
    }
}

/// Outside Windows there is nothing installed.
#[cfg(not(windows))]
mod nothing {
    use super::*;

    pub fn programs() -> Vec<Program> {
        Vec::new()
    }
    pub fn program_icons(_ids: &[String]) -> HashMap<String, String> {
        HashMap::new()
    }
    pub fn uninstall(_id: &str) -> Result<Started, UninstallProblem> {
        Err(UninstallProblem::NotFound)
    }
    pub fn uninstall_finished() -> bool {
        false
    }
    pub fn find_leftovers() -> Result<Vec<Leftover>, UninstallProblem> {
        Err(UninstallProblem::NotFound)
    }
    pub fn remove_leftovers(_ids: &[usize]) -> Result<Removed, UninstallProblem> {
        Err(UninstallProblem::NotFound)
    }
    pub fn restore_registry(_id: &str) -> bool {
        false
    }
    pub(crate) fn restorable() -> Vec<String> {
        Vec::new()
    }
    pub(crate) fn unfinished() -> Option<String> {
        None
    }
}
#[cfg(not(windows))]
pub use nothing::*;
