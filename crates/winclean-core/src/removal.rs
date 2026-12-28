//! Uninstalls one program, from choosing it to deleting what it leaves. The UI
//! goes through these steps in order and only sends ids; what they mean is kept
//! here.

use crate::leftovers::{Leftover, Removed};
use crate::programs::{self, Installed, Program, Source};
use serde::Serialize;
use std::collections::HashMap;
use std::path::{Path, PathBuf};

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
    use crate::icons;
    use crate::journal::{self, Kind};
    use crate::leftovers::{self, Names, Other, Removal, Target, Trail};
    use crate::registry::{Hive, Registry, WindowsRegistry};
    use crate::{explorer, platform, this_pc, turn};
    use std::sync::{LazyLock, Mutex, MutexGuard, PoisonError};

    struct Current {
        source: Source,
        removal: Removal,
        recorded: bool,
    }

    /// The folder of a program, if it is of that program only.
    fn trail(program: &Program, source: &Source) -> Trail {
        let folder = match source {
            Source::Registry { folder, .. } => folder.as_deref(),
            Source::Store(_) => None,
        };
        let places = leftovers::places();
        Trail::new(&program.name, &program.publisher, folder, &places)
    }

    impl Current {
        fn new(program: Program, source: Source, recorded: bool) -> Self {
            let trail = trail(&program, &source);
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

        fn is_gone(&self) -> bool {
            self.removal.trail.forced || is_gone(&self.source)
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

    /// The last list, by id of the program.
    type Seen = HashMap<String, Installed>;

    fn seen() -> MutexGuard<'static, Seen> {
        static SEEN: LazyLock<Mutex<Seen>> = LazyLock::new(Mutex::default);
        SEEN.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Everything installed that can be uninstalled.
    pub fn programs() -> Vec<Program> {
        let list = list();
        *seen() = list
            .iter()
            .map(|p| (p.program.id.clone(), p.clone()))
            .collect();
        list.into_iter().map(|p| p.program).collect()
    }

    /// The icons of some programs of the last list, ready to show. Those without
    /// one are left out.
    pub fn program_icons(ids: &[String]) -> HashMap<String, String> {
        ids.iter()
            .filter_map(|id| {
                let places = seen().get(id)?.icons.clone();
                Some((id.clone(), icons::load(&places)?))
            })
            .collect()
    }

    /// What the folders of some programs of the last list take up. Only looks.
    pub fn program_sizes(ids: &[String]) -> HashMap<String, u64> {
        ids.iter()
            .filter_map(|id| {
                let found = seen().get(id)?.clone();
                let folder = found
                    .store_folder
                    .or_else(|| trail(&found.program, &found.source).folder)?;
                let bytes = leftovers::measure(&folder).bytes;
                (bytes > 0).then(|| (id.clone(), bytes))
            })
            .collect()
    }

    /// Opens the folder of a program of the last list on the user's desktop.
    pub fn open_program_folder(id: &str) -> bool {
        let folder = seen().get(id).and_then(|p| match &p.source {
            Source::Registry { folder, .. } => folder.clone(),
            Source::Store(_) => None,
        });
        let explorer = programs::parent(&programs::system_folder())
            .map(|windows| programs::join(&windows, "explorer.exe"));
        let (Some(folder), Some(explorer)) = (folder, explorer) else {
            return false;
        };
        // Never a file: that would run it.
        programs::is_plain(&folder)
            && std::fs::symlink_metadata(&folder).is_ok_and(|m| m.is_dir())
            && explorer::open_as_user(&explorer, &format!("\"{}\"", folder.display())).is_ok()
    }

    /// Waits for the user to open the window of a program and says which one it
    /// is. Only looks.
    pub fn window_program() -> Pointed {
        let list = list();
        let Some(file) = crate::windows_open::wait_for_another() else {
            return Pointed::Nothing;
        };
        let folder = |p: &Installed| trail(&p.program, &p.source).folder;
        match owner(&list, &file, &folder) {
            Some(program) => Pointed::Program {
                id: program.id.clone(),
            },
            None => Pointed::Unknown {
                name: programs::file_name(&file),
            },
        }
    }

    fn list() -> Vec<Installed> {
        let machine = this_pc().machine;
        programs::list(machine.user.as_deref(), machine.runs_as_user)
    }

    /// Opens the uninstaller of a program, with the rights of the user. `quiet`:
    /// without questions, if the program has a way.
    pub fn uninstall(id: &str, quiet: bool) -> Result<Started, UninstallProblem> {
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
            Source::Registry {
                command,
                quiet: without_questions,
                ..
            } => {
                let command = without_questions
                    .as_ref()
                    .filter(|_| quiet)
                    .unwrap_or(command);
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

    /// Prepares to remove a program without its uninstaller. Changes nothing:
    /// [`find_leftovers`] then shows what would go.
    pub fn force_uninstall(id: &str) -> Result<(), UninstallProblem> {
        let _turn = turn();
        if !platform::is_elevated() {
            return Err(UninstallProblem::NotAdmin);
        }
        let found = list().into_iter().find(|p| p.program.id == id);
        let found = found
            .filter(|p| p.program.force)
            .ok_or(UninstallProblem::NotFound)?;
        let mut forced = Current::new(found.program, found.source, true);
        forced.removal.trail.forced = true;
        *current() = Some(forced);
        Ok(())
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
        current().as_ref().is_some_and(Current::is_gone) && !programs::installer_is_busy()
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
        if !current.is_gone() {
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
        if !current.is_gone() {
            return Err(UninstallProblem::StillInstalled);
        }
        let machine = this_pc().machine;
        let sid = own_account(&machine)?;
        let forced = current.removal.trail.forced;
        // Each list serves once.
        let (picked, _): (Vec<_>, Vec<_>) = std::mem::take(&mut current.removal.items)
            .into_iter()
            .partition(|(view, _)| ids.contains(&view.id));
        let id = format!("removed-{}", journal::now());
        let mut removed = Removed::default();
        if forced {
            // If its files are in use, it must stay in the list of programs.
            use leftovers::Kind::{Background, Program};
            let (first, rest): (Vec<_>, Vec<_>) =
                picked.into_iter().partition(|(v, _)| v.kind == Background);
            let (files, rest): (Vec<_>, Vec<_>) =
                rest.into_iter().partition(|(v, _)| v.kind == Program);
            for part in [first, files, rest] {
                if removed.kept.is_empty() {
                    let now = leftovers::remove(&part, sid, &id);
                    removed.done.extend(now.done);
                    removed.kept.extend(now.kept);
                } else {
                    removed.kept.extend(part.into_iter().map(|(view, _)| view));
                }
            }
            // The user may have chosen only a part.
            if is_gone(&current.source) {
                let _ = record(Kind::Uninstall, "uninstall", &current.removal.program, None);
            }
        } else {
            removed = leftovers::remove(&picked, sid, &id);
        }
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

/// What the user pointed at with [`window_program`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "status", rename_all = "kebab-case")]
pub enum Pointed {
    /// Id of a program of the list.
    Program { id: String },
    /// A file that belongs to nothing in the list.
    Unknown { name: String },
    /// No other window was opened in time.
    Nothing,
}

/// Program of the list that a running file belongs to. `folder` gives the one
/// that is only of that program.
#[cfg_attr(not(windows), allow(dead_code))]
fn owner<'a>(
    list: &'a [Installed],
    file: &Path,
    folder: &dyn Fn(&Installed) -> Option<PathBuf>,
) -> Option<&'a Program> {
    // ...\WindowsApps\Name_1.0.0.0_x64__publisher\app.exe
    let family = || {
        let text = file.to_string_lossy();
        let mut parts = text
            .split('\\')
            .skip_while(|p| !p.eq_ignore_ascii_case("WindowsApps"));
        let (name, rest) = parts.nth(1)?.split_once('_')?;
        Some(format!("{name}_{}", rest.rsplit('_').next()?))
    };
    let family = family();
    list.iter()
        .filter_map(|p| match &p.source {
            Source::Store(own) => (family.as_ref() == Some(own)).then_some((usize::MAX, p)),
            Source::Registry { .. } => folder(p)
                .filter(|f| programs::inside(file, f))
                .map(|f| (f.as_os_str().len(), p)),
        })
        // The narrowest folder and, among those, the first one.
        .rev()
        .max_by_key(|(length, _)| *length)
        .map(|(_, p)| &p.program)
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
    pub fn program_sizes(_ids: &[String]) -> HashMap<String, u64> {
        HashMap::new()
    }
    pub fn open_program_folder(_id: &str) -> bool {
        false
    }
    pub fn window_program() -> Pointed {
        Pointed::Nothing
    }
    pub fn force_uninstall(_id: &str) -> Result<(), UninstallProblem> {
        Err(UninstallProblem::NotFound)
    }
    pub fn uninstall(_id: &str, _quiet: bool) -> Result<Started, UninstallProblem> {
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::registry::Hive;

    #[test]
    fn a_window_belongs_to_the_narrowest_folder() {
        let program = |id: &str, source: Source| Installed {
            program: Program {
                id: id.into(),
                name: id.into(),
                publisher: String::new(),
                version: String::new(),
                bytes: None,
                installed: None,
                store: matches!(source, Source::Store(_)),
                shared: false,
                broken: false,
                quiet: false,
                force: false,
                folder: None,
            },
            source,
            icons: Vec::new(),
            store_folder: None,
        };
        let normal = |id: &str, folder: &str| {
            let source = Source::Registry {
                hive: Hive::Machine,
                key: id.into(),
                command: programs::Command {
                    program: PathBuf::new(),
                    arguments: String::new(),
                },
                quiet: None,
                folder: Some(folder.into()),
            };
            program(id, source)
        };
        let list = [
            normal("steam", r"C:\Steam"),
            normal("game", r"C:\Steam\common\Game"),
            normal("game extra", r"C:\Steam\common\Game"),
            program("notes", Source::Store("Maker.Notes_8wekyb3d8bbwe".into())),
        ];
        let folder = |p: &Installed| match &p.source {
            Source::Registry { folder, .. } => folder.clone(),
            Source::Store(_) => None,
        };
        let find = |file: &str| owner(&list, Path::new(file), &folder).map(|p| p.id.as_str());
        assert_eq!(find(r"c:\steam\steam.exe"), Some("steam"));
        assert_eq!(find(r"C:\Steam\common\game\bin\g.exe"), Some("game"));
        assert_eq!(find(r"C:\Steamer\a.exe"), None);
        let app = r"C:\Program Files\WindowsApps\Maker.Notes_1.2.0.0_x64__8wekyb3d8bbwe\n.exe";
        assert_eq!(find(app), Some("notes"));
        assert_eq!(find(r"C:\Program Files\WindowsApps\n.exe"), None);
    }
}
