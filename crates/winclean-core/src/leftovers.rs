//! What a program leaves behind when it is uninstalled.
//!
//! Finding too little is fine; deleting something of another program is not:
//! - Only looks in the few folders and keys where programs keep their things, and
//!   only accepts names that are exactly the program's (see [`Names`]).
//! - Anything that another installed program could be using is left out.
//! - Never inside Windows, nor in Documents, Desktop, Downloads and the like.
//! - Files go to the Recycle Bin and keys are copied first, so both can come back.
//! - What can hold things of the user is never ticked for them.

use crate::cleanup::Size;
use crate::programs::{file_name, inside, is_plain, join, parent, Program};
use crate::registry::Hive;
use serde::Serialize;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Kind {
    /// Files of the program itself.
    Program,
    Shortcut,
    /// It still tries to start with Windows.
    Startup,
    /// A service or scheduled task whose program is gone.
    Background,
    Registry,
    /// Settings, saved games... Never ticked.
    Data,
}

/// One thing left, as the UI shows it. It answers with the id.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Leftover {
    pub id: usize,
    pub kind: Kind,
    pub place: String,
    #[serde(flatten)]
    pub size: Size,
    pub ticked: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Target {
    /// `as_user`: with the user's rights and not as administrator.
    Path {
        path: PathBuf,
        as_user: bool,
    },
    Key {
        hive: Hive,
        key: String,
    },
    Value {
        hive: Hive,
        key: String,
        name: String,
    },
    Service(String),
    /// Whole path of the task.
    Task(String),
}

/// Only letters and numbers, so "Thing-Pro 2" and "thing pro2" are the same.
/// "Notepad++" is not "Notepad".
fn squash(text: &str) -> String {
    text.chars()
        .filter(|c| c.is_alphanumeric() || matches!(c, '+' | '#'))
        .flat_map(char::to_lowercase)
        .collect()
}

/// Names that say nothing about whose folder it is.
const GENERIC: &[&str] = &[
    "allusers",
    "app",
    "appdata",
    "application",
    "applications",
    "apps",
    "backup",
    "bin",
    "bin32",
    "bin64",
    "browser",
    "cache",
    "classes",
    "client",
    "clients",
    "common",
    "commonfiles",
    "config",
    "current",
    "data",
    "default",
    "desktop",
    "documents",
    "downloads",
    "driver",
    "drivers",
    "editor",
    "files",
    "game",
    "games",
    "helper",
    "install",
    "installer",
    "launcher",
    "lib",
    "local",
    "locallow",
    "logs",
    "main",
    "manager",
    "microsoft",
    "music",
    "odbc",
    "packagecache",
    "packages",
    "pictures",
    "player",
    "policies",
    "program",
    "programdata",
    "programfiles",
    "programfilesx86",
    "programs",
    "public",
    "registeredapplications",
    "release",
    "resources",
    "roaming",
    "saves",
    "service",
    "setup",
    "shared",
    "software",
    "startmenu",
    "startup",
    "studio",
    "steamapps",
    "system",
    "system32",
    "temp",
    "tmp",
    "tools",
    "uninstall",
    "uninstaller",
    "update",
    "updater",
    "updates",
    "user",
    "users",
    "videos",
    "win32",
    "win64",
    "windows",
    "wow6432node",
    "x64",
    "x86",
];

/// `false` for what could be anyone's.
fn is_telling(name: &str) -> bool {
    name.chars().count() >= 3 && !name.chars().all(char::is_numeric) && !GENERIC.contains(&name)
}

/// The names a program can give to its folders and keys.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Names {
    own: BTreeSet<String>,
    publisher: BTreeSet<String>,
}

impl Names {
    pub fn new(name: &str, publisher: &str) -> Self {
        // "Thing (64-bit)" and "Thing 2.1.0 x64" are "Thing".
        let mut plain = String::new();
        let mut depth = 0usize;
        for c in name.chars() {
            match c {
                '(' | '[' => depth += 1,
                ')' | ']' => depth = depth.saturating_sub(1),
                _ if depth == 0 => plain.push(c),
                _ => {}
            }
        }
        let mut words: Vec<&str> = plain.split_whitespace().collect();
        while words.len() > 1 && words.last().is_some_and(|w| is_version(w)) {
            words.pop();
        }

        const COMPANY: &[&str] = &[
            "ab",
            "ag",
            "as",
            "bv",
            "co",
            "company",
            "corp",
            "corporation",
            "foundation",
            "gmbh",
            "inc",
            "incorporated",
            "limited",
            "llc",
            "ltd",
            "oy",
            "project",
            "sa",
            "sas",
            "sl",
            "srl",
            "sro",
            "team",
            "the",
        ];
        let all: Vec<&str> = publisher
            .split(|c: char| c.is_whitespace() || c == ',')
            .filter(|w| !w.is_empty())
            .collect();
        let short: String = all
            .iter()
            .map(|w| squash(w))
            .filter(|w| !COMPANY.contains(&w.as_str()))
            .collect();
        let publishers = BTreeSet::from([squash(publisher), short]);

        let mut own = BTreeSet::from([squash(&words.concat())]);
        // "Mozilla Firefox" is also "Firefox" for Mozilla.
        for start in 1..words.len() {
            if publishers.contains(&squash(&words[..start].concat())) {
                own.insert(squash(&words[start..].concat()));
            }
        }
        own.retain(|n| is_telling(n));
        Self {
            own,
            publisher: publishers.into_iter().filter(|n| is_telling(n)).collect(),
        }
    }
}

fn is_version(word: &str) -> bool {
    let word = word.trim_matches(['-', ',']).to_lowercase();
    if [
        "", "version", "x64", "x86", "64-bit", "32-bit", "64bit", "32bit", "arm64",
    ]
    .contains(&word.as_str())
    {
        return true;
    }
    let number = word.strip_prefix('v').unwrap_or(&word);
    number.contains('.')
        && number.starts_with(|c: char| c.is_ascii_digit())
        && number
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || ".-_+".contains(c))
}

/// Another program that is still installed.
#[derive(Debug, Clone, Default)]
pub struct Other {
    pub names: Names,
    pub folder: Option<PathBuf>,
}

/// Folders where programs keep things.
#[derive(Debug, Clone)]
pub struct Base {
    pub path: PathBuf,
    pub kind: Kind,
    pub as_user: bool,
}

#[derive(Debug, Clone, Default)]
pub struct Places {
    pub bases: Vec<Base>,
    /// Folders of Windows and of the user: neither they nor what contains them.
    pub keep: Vec<PathBuf>,
    /// Nor anything inside these.
    pub untouchable: Vec<PathBuf>,
}

impl Places {
    /// Whether a folder can be deleted without taking anything else with it.
    fn is_safe(&self, folder: &Path) -> bool {
        is_plain(folder)
            && !folder.to_string_lossy().contains('~')
            && parent(folder).is_some()
            && !self.keep.iter().any(|keep| inside(keep, folder))
            && !self
                .untouchable
                .iter()
                .any(|no| inside(folder, no) || inside(no, folder))
    }

    /// The folder of `bases` that has it; the narrowest one.
    pub fn base_of(&self, path: &Path) -> Option<&Base> {
        self.bases
            .iter()
            .filter(|base| inside(path, &base.path) && !inside(&base.path, path))
            .max_by_key(|base| base.path.as_os_str().len())
    }
}

/// The program being uninstalled: its names and where it is.
#[derive(Debug, Clone, Default)]
pub struct Trail {
    pub names: Names,
    /// Where Windows said it was, if nobody else can be there.
    pub folder: Option<PathBuf>,
    /// What to delete of that: sometimes the folder above ("Thing\bin").
    whole: Option<(PathBuf, Kind)>,
    /// The program is still there: everything that opens it goes too.
    pub forced: bool,
}

impl Trail {
    pub fn new(name: &str, publisher: &str, folder: Option<&Path>, places: &Places) -> Self {
        let mut names = Names::new(name, publisher);
        let folder = folder.filter(|f| places.is_safe(f)).map(Path::to_owned);
        let whole = folder.clone().and_then(|mut whole| {
            let mut raised = false;
            while !is_telling(&squash(&file_name(&whole))) {
                whole = parent(&whole)?;
                raised = true;
            }
            let leaf = squash(&file_name(&whole));
            let base = places.base_of(&whole);
            let known = names.own.contains(&leaf);
            // "Program Files\Adobe" is not of one program only, and "D:\Things"
            // can have anything.
            let is_its_own = known || !raised && base.is_some() && !names.publisher.contains(&leaf);
            if !is_its_own || !places.is_safe(&whole) {
                return None;
            }
            names.own.insert(leaf);
            // Browsers keep the user's profile next to the program.
            let kind = match base {
                Some(base) if raised && base.as_user => Kind::Data,
                _ => Kind::Program,
            };
            Some((whole, kind))
        });
        Self {
            folder: folder.filter(|_| whole.is_some()),
            names,
            whole,
            forced: false,
        }
    }

    /// Children of a place that are of this program, directly or inside a folder
    /// of its publisher: "Thing" or "Publisher\Thing".
    pub fn walk(
        &self,
        children: &dyn Fn(Option<&str>) -> Vec<String>,
        others: &[Other],
    ) -> Vec<String> {
        let own = |name: &str| {
            let name = squash(name);
            self.names.own.contains(&name) && !others.iter().any(|o| o.names.own.contains(&name))
        };
        let mut found = Vec::new();
        for child in children(None) {
            if own(&child) {
                found.push(child);
            } else if self.names.publisher.contains(&squash(&child)) {
                let inside = children(Some(&child)).into_iter().filter(|c| own(c));
                found.extend(inside.map(|c| format!(r"{child}\{c}")));
            }
        }
        found
    }

    /// Folders left, only in the bases with or without the user's rights.
    /// `children` gives the real folders inside another, without links.
    pub fn folders(
        &self,
        places: &Places,
        as_user: bool,
        others: &[Other],
        children: &dyn Fn(&Path) -> Vec<String>,
    ) -> Vec<(PathBuf, Kind)> {
        let mut found = Vec::new();
        if let Some((whole, kind)) = &self.whole {
            let mine = places.base_of(whole).is_none_or(|b| b.as_user) == as_user;
            let there = || {
                let name = file_name(whole);
                parent(whole)
                    .is_some_and(|p| children(&p).iter().any(|c| c.eq_ignore_ascii_case(&name)))
            };
            if mine && there() {
                found.push((whole.clone(), *kind));
            }
        }
        for base in places.bases.iter().filter(|b| b.as_user == as_user) {
            let list = |child: Option<&str>| match child {
                None => children(&base.path),
                Some(child) => children(&join(&base.path, child)),
            };
            for name in self.walk(&list, others) {
                found.push((join(&base.path, &name), base.kind));
            }
        }
        found.retain(|(path, _)| {
            places.is_safe(path)
                && !others
                    .iter()
                    .any(|o| o.folder.as_deref().is_some_and(|f| inside(f, path)))
        });
        // The same folder twice, or one inside another: the first one wins.
        let mut unique: Vec<(PathBuf, Kind)> = Vec::new();
        for (path, kind) in found {
            if !unique.iter().any(|(u, _)| inside(&path, u)) {
                unique.retain(|(u, _)| !inside(u, &path));
                unique.push((path, kind));
            }
        }
        unique
    }

    /// A file of this program that no longer exists, or that is about to go.
    pub fn is_dangling(&self, file: &Path, exists: &dyn Fn(&Path) -> bool) -> bool {
        is_plain(file)
            && self.folder.as_deref().is_some_and(|f| inside(file, f))
            && (self.forced || !exists(file))
    }
}

/// A program that was uninstalled, and what is left of it.
#[derive(Debug, Clone)]
pub struct Removal {
    pub program: Program,
    pub trail: Trail,
    pub items: Vec<(Leftover, Target)>,
}

/// What happened with what the user ticked.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct Removed {
    pub done: Vec<Leftover>,
    /// In use or protected, so they stay.
    pub kept: Vec<Leftover>,
}

#[cfg(windows)]
pub(crate) use real::measure;
#[cfg(windows)]
pub use real::{find, places, remove, restorable, restore};

#[cfg(windows)]
mod real {
    use super::*;
    use crate::engine::HOME;
    use crate::programs::{on_disk, parse_command, system_folder};
    use crate::user::{known_folder, with_user_rights};
    use crate::{cleanup, explorer, tasks};
    use std::{fs, io};
    use windows::core::GUID;
    use windows::Win32::UI::Shell::*;
    use winreg::enums::*;
    use winreg::RegKey;

    const COPIES: &str = "Removed";
    /// Older copies are forgotten.
    const MAX_COPIES: usize = 50;

    pub fn places() -> Places {
        let get = |ids: &[&GUID]| -> Vec<PathBuf> {
            ids.iter().filter_map(|id| known_folder(id, None)).collect()
        };
        let mut bases = Vec::new();
        for (id, kind, as_user) in [
            (&FOLDERID_ProgramFiles, Kind::Program, false),
            (&FOLDERID_ProgramFilesX86, Kind::Program, false),
            (&FOLDERID_ProgramData, Kind::Data, false),
            (&FOLDERID_LocalAppData, Kind::Data, true),
            (&FOLDERID_LocalAppDataLow, Kind::Data, true),
            (&FOLDERID_RoamingAppData, Kind::Data, true),
        ] {
            bases.extend(known_folder(id, None).map(|path| Base {
                path,
                kind,
                as_user,
            }));
        }
        bases.extend(
            known_folder(&FOLDERID_LocalAppData, None).map(|local| Base {
                path: local.join("Programs"),
                kind: Kind::Program,
                as_user: true,
            }),
        );
        let mut keep = get(&[
            &FOLDERID_ProgramFilesCommon,
            &FOLDERID_ProgramFilesCommonX86,
            &FOLDERID_Profile,
            &FOLDERID_Public,
            &FOLDERID_UserProfiles,
            &FOLDERID_Programs,
            &FOLDERID_CommonPrograms,
        ]);
        keep.extend(bases.iter().map(|b| b.path.clone()));
        keep.extend(std::env::current_exe().ok());
        let mut untouchable = get(&[
            &FOLDERID_Windows,
            &FOLDERID_Desktop,
            &FOLDERID_PublicDesktop,
            &FOLDERID_Documents,
            &FOLDERID_PublicDocuments,
            &FOLDERID_Downloads,
            &FOLDERID_Pictures,
            &FOLDERID_Music,
            &FOLDERID_Videos,
            &FOLDERID_SavedGames,
            &FOLDERID_SkyDrive,
        ]);
        // Of Windows Installer and of Store apps.
        for id in [&FOLDERID_ProgramData, &FOLDERID_LocalAppData] {
            if let Some(base) = known_folder(id, None) {
                untouchable.extend(["Package Cache", "Packages"].map(|name| base.join(name)));
            }
        }
        untouchable
            .extend(known_folder(&FOLDERID_ProgramFiles, None).map(|p| p.join("WindowsApps")));
        Places {
            bases,
            keep,
            untouchable,
        }
    }

    /// Folders inside another. Links do not count.
    fn children(folder: &Path) -> Vec<String> {
        let entries = fs::read_dir(folder).into_iter().flatten().flatten();
        entries
            .filter(|e| e.file_type().is_ok_and(|t| t.is_dir()))
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .collect()
    }

    /// Links are not followed.
    pub(crate) fn measure(path: &Path) -> Size {
        let mut size = Size::default();
        let mut pending = vec![path.to_owned()];
        while let Some(path) = pending.pop() {
            let Ok(meta) = fs::symlink_metadata(&path) else {
                continue;
            };
            if meta.is_dir() {
                pending.extend(
                    fs::read_dir(&path)
                        .into_iter()
                        .flatten()
                        .flatten()
                        .map(|e| e.path()),
                );
            } else {
                size += Size {
                    bytes: meta.len(),
                    files: 1,
                };
            }
        }
        size
    }

    /// Shortcuts of a folder, and of the ones inside if `deep`.
    fn shortcuts(folder: &Path, deep: bool) -> Vec<PathBuf> {
        let mut found = Vec::new();
        let mut pending = vec![folder.to_owned()];
        while let Some(folder) = pending.pop() {
            for entry in fs::read_dir(folder).into_iter().flatten().flatten() {
                let path = entry.path();
                let Ok(kind) = entry.file_type() else {
                    continue;
                };
                let is_shortcut = path
                    .extension()
                    .is_some_and(|e| e.eq_ignore_ascii_case("lnk"));
                if kind.is_dir() && deep {
                    pending.push(path);
                } else if kind.is_file() && is_shortcut {
                    found.push(path);
                }
            }
        }
        found
    }

    fn dangling_shortcuts(trail: &Trail, folders: [Option<PathBuf>; 2]) -> Vec<PathBuf> {
        let [desktop, menu] = folders;
        let mut all = desktop.map(|f| shortcuts(&f, false)).unwrap_or_default();
        all.extend(menu.map(|f| shortcuts(&f, true)).unwrap_or_default());
        explorer::shortcut_targets(all)
            .into_iter()
            .filter(|(_, target)| trail.is_dangling(target, &on_disk))
            .map(|(shortcut, _)| shortcut)
            .collect()
    }

    fn root(hive: &Hive) -> io::Result<RegKey> {
        match hive {
            Hive::Machine => Ok(RegKey::predef(HKEY_LOCAL_MACHINE)),
            Hive::User(sid) => RegKey::predef(HKEY_USERS).open_subkey(sid),
        }
    }

    fn subkeys(root: &RegKey, key: &str) -> Vec<String> {
        root.open_subkey(key)
            .map(|k| k.enum_keys().flatten().collect())
            .unwrap_or_default()
    }

    fn registry(trail: &Trail, sid: &str, others: &[Other]) -> Vec<(Kind, Target)> {
        let mut found = Vec::new();
        let system = system_folder();
        let user = Hive::User(sid.to_owned());
        for (hive, software) in [
            (&Hive::Machine, "SOFTWARE"),
            (&Hive::Machine, r"SOFTWARE\WOW6432Node"),
            (&user, "Software"),
        ] {
            let Ok(root) = root(hive) else {
                continue;
            };
            let list = |child: Option<&str>| match child {
                None => subkeys(&root, software),
                Some(child) => subkeys(&root, &format!(r"{software}\{child}")),
            };
            for name in trail.walk(&list, others) {
                let key = format!(r"{software}\{name}");
                let hive = hive.clone();
                found.push((Kind::Registry, Target::Key { hive, key }));
            }
            let windows = format!(r"{software}\Microsoft\Windows\CurrentVersion");
            // Programs that Windows would try to start and no longer exist.
            let run = format!(r"{windows}\Run");
            if let Ok(open) = root.open_subkey(&run) {
                for (name, _) in open.enum_values().flatten() {
                    let command = open.get_value::<String, _>(&name).unwrap_or_default();
                    let gone = parse_command(&command, &system, &on_disk)
                        .is_some_and(|c| trail.is_dangling(&c.program, &on_disk));
                    if gone {
                        let (hive, key) = (hive.clone(), run.clone());
                        found.push((Kind::Startup, Target::Value { hive, key, name }));
                    }
                }
            }
            let paths = format!(r"{windows}\App Paths");
            for name in subkeys(&root, &paths) {
                let key = format!(r"{paths}\{name}");
                let target = root
                    .open_subkey(&key)
                    .and_then(|k| k.get_value::<String, _>(""))
                    .unwrap_or_default();
                if trail.is_dangling(Path::new(target.trim_matches('"')), &on_disk) {
                    let hive = hive.clone();
                    found.push((Kind::Registry, Target::Key { hive, key }));
                }
            }
        }
        found
    }

    /// Looks for everything left. Deletes nothing. `None` if the user's own
    /// folders cannot be read with their rights.
    pub fn find(
        trail: &Trail,
        list_entry: Option<Target>,
        sid: &str,
        others: &[Other],
    ) -> Option<Vec<(Leftover, Target)>> {
        let places = places();
        let look = |as_user: bool, links: [Option<PathBuf>; 2]| -> Vec<(Kind, Target, Size)> {
            let folders = trail.folders(&places, as_user, others, &children);
            let links = dangling_shortcuts(trail, links);
            folders
                .into_iter()
                .chain(links.into_iter().map(|path| (path, Kind::Shortcut)))
                .map(|(path, kind)| {
                    let size = measure(&path);
                    (kind, Target::Path { path, as_user }, size)
                })
                .collect()
        };
        let known = |id: &GUID| known_folder(id, None);
        let mut found = with_user_rights(sid, |_| {
            look(true, [known(&FOLDERID_Desktop), known(&FOLDERID_Programs)])
        })?;
        let shared = [
            known(&FOLDERID_PublicDesktop),
            known(&FOLDERID_CommonPrograms),
        ];
        // The shell wants a thread of its own.
        found.extend(std::thread::scope(|s| s.spawn(|| look(false, shared)).join()).ok()?);
        let keys = registry(trail, sid, others);
        let entry = list_entry.map(|target| (Kind::Registry, target));
        let gone = |file: &Path| trail.is_dangling(file, &on_disk);
        let services = tasks::dangling_services(&gone)
            .into_iter()
            .map(Target::Service);
        let scheduled = tasks::dangling(&gone).into_iter().map(Target::Task);
        found.extend(
            entry
                .into_iter()
                .chain(keys)
                .chain(services.chain(scheduled).map(|t| (Kind::Background, t)))
                .map(|(k, t)| (k, t, Size::default())),
        );
        found.sort_by_key(|(kind, ..)| *kind);
        Some(
            found
                .into_iter()
                .enumerate()
                .map(|(id, (kind, target, size))| {
                    let place = match &target {
                        Target::Path { path, .. } => path.to_string_lossy().into_owned(),
                        Target::Key { hive, key } => shown(hive, key),
                        Target::Value { hive, key, name } => {
                            format!(r"{} → {name}", shown(hive, key))
                        }
                        Target::Service(name) => {
                            shown(&Hive::Machine, &format!(r"{}\{name}", tasks::SERVICES))
                        }
                        Target::Task(path) => path.clone(),
                    };
                    let ticked = kind != Kind::Data;
                    let view = Leftover {
                        id,
                        kind,
                        place,
                        size,
                        ticked,
                    };
                    (view, target)
                })
                .collect(),
        )
    }

    fn shown(hive: &Hive, key: &str) -> String {
        match hive {
            Hive::Machine => format!(r"HKEY_LOCAL_MACHINE\{key}"),
            Hive::User(_) => format!(r"HKEY_CURRENT_USER\{key}"),
        }
    }

    /// `false` if some folder on the way is a link: someone could have put it
    /// there after looking.
    fn is_still_there(path: &Path, places: &Places) -> bool {
        let check = || -> Option<bool> {
            let text = path.to_string_lossy();
            let base = match places.base_of(path) {
                Some(base) => base.path.to_string_lossy(),
                None => text.get(..3)?.into(),
            };
            let base = base.trim_end_matches('\\');
            let real = fs::canonicalize(format!(r"{base}\")).ok()?;
            let expected = format!(
                r"{}{}",
                real.to_string_lossy().trim_end_matches('\\'),
                text.get(base.len()..)?.trim_end_matches('\\')
            );
            let found = fs::canonicalize(path).ok()?;
            Some(found.to_string_lossy().to_lowercase() == expected.to_lowercase())
        };
        check().unwrap_or(false)
    }

    fn delete_path(path: &Path, places: &Places) -> bool {
        // Some uninstallers go on deleting for a while after finishing.
        if fs::symlink_metadata(path).is_err_and(|e| e.kind() == io::ErrorKind::NotFound) {
            return true;
        }
        if !is_still_there(path, places)
            || cleanup::is_in_use(path)
            || explorer::recycle(path).is_err()
        {
            return false;
        }
        // The publisher's folder, or one of the Start menu, if nothing else is
        // left: Windows only deletes it when empty.
        let above = parent(path).filter(|f| places.is_safe(f) && places.base_of(f).is_some());
        if let Some(folder) = above {
            let _ = fs::remove_dir(folder);
        }
        true
    }

    fn copies() -> io::Result<RegKey> {
        let machine = RegKey::predef(HKEY_LOCAL_MACHINE);
        Ok(machine.create_subkey(format!(r"{HOME}\{COPIES}"))?.0)
    }

    /// Deletes a key, a value, a service or a task, only after its copy is safe.
    fn delete_registry(target: &Target, copy: &RegKey) -> io::Result<()> {
        let (hive, key, name) = match target {
            Target::Key { hive, key } => (hive, key, None),
            Target::Value { hive, key, name } => (hive, key, Some(name)),
            Target::Service(name) => {
                let key = format!(r"{}\{name}", tasks::SERVICES);
                copy.set_value("Key", &key)?;
                let (data, _) = copy.create_subkey("Copy")?;
                root(&Hive::Machine)?.copy_tree(&key, &data)?;
                return tasks::delete_service(name);
            }
            Target::Task(path) => {
                copy.set_value("Task", path)?;
                copy.set_value("Xml", &tasks::copy_of(path)?)?;
                return tasks::delete_task(path);
            }
            Target::Path { .. } => return Err(io::ErrorKind::InvalidInput.into()),
        };
        let root = root(hive)?;
        if let Hive::User(sid) = hive {
            copy.set_value("User", sid)?;
        }
        copy.set_value("Key", key)?;
        let (data, _) = copy.create_subkey("Copy")?;
        match name {
            Some(name) => {
                let place = root.open_subkey_with_flags(key, KEY_READ | KEY_SET_VALUE)?;
                data.set_raw_value(name, &place.get_raw_value(name)?)?;
                copy.set_value("Value", name)?;
                place.delete_value(name)
            }
            None => {
                root.copy_tree(key, &data)?;
                root.delete_subkey_all(key)
            }
        }
    }

    /// Files to the Recycle Bin; keys to a copy that [`restore`] can bring back.
    pub fn remove(items: &[(Leftover, Target)], sid: &str, id: &str) -> Removed {
        let places = places();
        let paths = |mine: bool| -> Vec<(usize, PathBuf)> {
            items
                .iter()
                .filter_map(|(view, target)| match target {
                    Target::Path { path, as_user } if *as_user == mine => {
                        Some((view.id, path.clone()))
                    }
                    _ => None,
                })
                .collect()
        };
        let delete = |list: Vec<(usize, PathBuf)>| -> Vec<usize> {
            list.into_iter()
                .filter(|(_, path)| delete_path(path, &places))
                .map(|(id, _)| id)
                .collect()
        };
        let own = paths(true);
        let mut done = with_user_rights(sid, |_| delete(own)).unwrap_or_default();
        let shared = paths(false);
        done.extend(std::thread::scope(|s| s.spawn(|| delete(shared)).join()).unwrap_or_default());

        if let Ok(copies) = copies() {
            for (view, target) in items {
                if matches!(target, Target::Path { .. }) {
                    continue;
                }
                let place = format!(r"{id}\{}", view.id);
                let result = copies
                    .create_subkey(&place)
                    .and_then(|(copy, _)| delete_registry(target, &copy));
                match result {
                    Ok(()) => done.push(view.id),
                    // Nothing was deleted, or not all of it: the copy only
                    // stays if it can be of use.
                    Err(_) if still_whole(target) => {
                        let _ = copies.delete_subkey_all(&place);
                    }
                    Err(_) => {}
                }
            }
            if subkeys(&copies, id).is_empty() {
                let _ = copies.delete_subkey_all(id);
            }
            let mut all: Vec<String> = copies.enum_keys().flatten().collect();
            all.sort();
            for old in all.iter().rev().skip(MAX_COPIES) {
                let _ = copies.delete_subkey_all(old);
            }
        }
        let (done, kept) = items
            .iter()
            .map(|(view, _)| view.clone())
            .partition(|view| done.contains(&view.id));
        Removed { done, kept }
    }

    fn still_whole(target: &Target) -> bool {
        match target {
            Target::Path { .. } => true,
            Target::Key { hive, key } | Target::Value { hive, key, .. } => {
                root(hive).and_then(|r| r.open_subkey(key)).is_ok()
            }
            // Both are deleted whole or not at all.
            Target::Service(_) | Target::Task(_) => true,
        }
    }

    /// Ids of the copies that can still come back.
    pub fn restorable() -> Vec<String> {
        subkeys(
            &RegKey::predef(HKEY_LOCAL_MACHINE),
            &format!(r"{HOME}\{COPIES}"),
        )
    }

    /// Brings back the keys of one uninstall. What exists again is not touched:
    /// the program may have been installed anew. `false` if something failed.
    pub fn restore(id: &str) -> io::Result<bool> {
        let copies = copies()?;
        if id.is_empty() || !copies.enum_keys().flatten().any(|k| k == id) {
            return Err(io::ErrorKind::NotFound.into());
        }
        let mut whole = true;
        for name in subkeys(&copies, id) {
            let place = format!(r"{id}\{name}");
            let one = || -> io::Result<()> {
                let copy = copies.open_subkey(&place)?;
                if let Ok(task) = copy.get_value::<String, _>("Task") {
                    return if tasks::exists(&task) {
                        Ok(())
                    } else {
                        tasks::create_task(&task, &copy.get_value::<String, _>("Xml")?)
                    };
                }
                let hive = match copy.get_value::<String, _>("User") {
                    Ok(sid) => Hive::User(sid),
                    Err(_) => Hive::Machine,
                };
                let root = root(&hive)?;
                let key: String = copy.get_value("Key")?;
                if let Ok(value) = copy.get_value::<String, _>("Value") {
                    let (key, _) = root.create_subkey(&key)?;
                    if key.get_raw_value(&value).is_err() {
                        let raw = copy.open_subkey("Copy")?.get_raw_value(&value)?;
                        key.set_raw_value(&value, &raw)?;
                    }
                } else if root.open_subkey(&key).is_err() {
                    let (key, _) = root.create_subkey(&key)?;
                    copy.copy_tree("Copy", &key)?;
                }
                Ok(())
            };
            match one() {
                Ok(()) => copies.delete_subkey_all(&place)?,
                Err(_) => whole = false,
            }
        }
        if whole {
            copies.delete_subkey_all(id)?;
        }
        Ok(whole)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PF: &str = r"C:\Program Files";
    const LOCAL: &str = r"C:\Users\me\AppData\Local";
    const ROAMING: &str = r"C:\Users\me\AppData\Roaming";

    fn places() -> Places {
        let base = |path: &str, kind, as_user| Base {
            path: path.into(),
            kind,
            as_user,
        };
        let bases = vec![
            base(PF, Kind::Program, false),
            base(r"C:\ProgramData", Kind::Data, false),
            base(LOCAL, Kind::Data, true),
            base(ROAMING, Kind::Data, true),
        ];
        let mut keep: Vec<PathBuf> = bases.iter().map(|b| b.path.clone()).collect();
        keep.extend([r"C:\Program Files\Common Files", r"C:\Users\me"].map(PathBuf::from));
        Places {
            bases,
            keep,
            untouchable: [r"C:\Windows", r"C:\Users\me\Documents"]
                .map(PathBuf::from)
                .to_vec(),
        }
    }

    /// Pretends that these folders exist and says which ones would be offered.
    fn left(
        program: (&str, &str, Option<&str>),
        disk: &[&str],
        others: &[(&str, &str, Option<&str>)],
    ) -> Vec<(String, Kind)> {
        let places = places();
        let (name, publisher, folder) = program;
        let trail = Trail::new(name, publisher, folder.map(Path::new), &places);
        let others: Vec<Other> = others
            .iter()
            .map(|(name, publisher, folder)| Other {
                names: Names::new(name, publisher),
                folder: folder.map(PathBuf::from),
            })
            .collect();
        let children = |folder: &Path| -> Vec<String> {
            let mut names: Vec<String> = disk
                .iter()
                .map(Path::new)
                .filter(|p| inside(p, folder) && !inside(folder, p))
                .map(|p| {
                    let start = folder.to_string_lossy().trim_end_matches('\\').len() + 1;
                    let rest = p.to_string_lossy()[start..].to_owned();
                    rest.split('\\').next().unwrap().to_owned()
                })
                .collect();
            names.dedup();
            names
        };
        let mut found = trail.folders(&places, false, &others, &children);
        found.extend(trail.folders(&places, true, &others, &children));
        found
            .into_iter()
            .map(|(path, kind)| (path.to_string_lossy().into_owned(), kind))
            .collect()
    }

    fn path(base: &str, rest: &str) -> String {
        format!(r"{base}\{rest}")
    }

    #[test]
    fn finds_the_folders_of_the_program_and_nothing_else() {
        let disk = [
            path(PF, "VideoLAN\\VLC"),
            path(PF, "VideoLAN\\Other"),
            path(ROAMING, "vlc"),
            path(ROAMING, "vlc-notes"),
            path(LOCAL, "Microsoft"),
        ];
        let disk: Vec<&str> = disk.iter().map(String::as_str).collect();
        let vlc = path(PF, "VideoLAN\\VLC");
        let found = left(("VLC media player", "VideoLAN", Some(&vlc)), &disk, &[]);
        assert_eq!(
            found,
            [(vlc, Kind::Program), (path(ROAMING, "vlc"), Kind::Data)]
        );
    }

    #[test]
    fn a_profile_next_to_the_program_counts_as_data() {
        let app = path(LOCAL, "Google\\Chrome\\Application");
        let found = left(
            ("Google Chrome", "Google LLC", Some(&app)),
            &[&app, &path(LOCAL, "Google\\DriveFS")],
            &[],
        );
        assert_eq!(found, [(path(LOCAL, "Google\\Chrome"), Kind::Data)]);
    }

    #[test]
    fn what_another_program_may_use_is_left_alone() {
        let (a, b) = (path(PF, "Thing"), path(PF, "Thing\\plugins\\Other"));
        let thing = ("Thing 2.0", "Someone", Some(a.as_str()));
        assert_eq!(left(thing, &[&a], &[]).len(), 1);
        // Another program lives inside.
        assert!(left(thing, &[&a, &b], &[("Other", "", Some(&b))]).is_empty());
        // Another version, or one with the same name, still installed.
        let data = path(ROAMING, "Thing");
        assert!(left(
            ("Thing 2.0", "", None),
            &[&data],
            &[("Thing 3.1", "", None)]
        )
        .is_empty());
    }

    #[test]
    fn a_wrong_install_folder_never_deletes_more() {
        for folder in [
            r"C:\",
            r"C:\Windows",
            r"C:\Windows\System32\Thing",
            PF,
            r"C:\Program Files\Common Files",
            r"C:\Users",
            r"C:\Users\me",
            r"C:\Users\me\Documents\Thing",
            LOCAL,
            r"D:\",
            r"D:\My things",
            r"D:\Games",
            r"C:\Program Files\Someone",
            r"C:\PROGRA~1\Thing",
            r"\\server\Thing",
            r"C:\Program Files\Thing\..",
        ] {
            let found = left(("Product", "Someone", Some(folder)), &[folder], &[]);
            assert!(found.is_empty(), "{folder}: {found:?}");
        }
        let found = left(
            ("Product", "", Some(r"D:\Games\Product")),
            &[r"D:\Games\Product"],
            &[],
        );
        assert_eq!(found, [(r"D:\Games\Product".to_owned(), Kind::Program)]);
    }

    #[test]
    fn names_that_could_be_anyones_are_ignored() {
        for name in [
            "Microsoft",
            "Windows",
            "Common Files",
            "Data",
            "Update",
            "HP",
            "2024",
            "",
        ] {
            assert!(Names::new(name, name).own.is_empty(), "{name}");
        }
        let disk = [path(LOCAL, "Microsoft\\Teams"), path(LOCAL, "Temp")];
        let disk: Vec<&str> = disk.iter().map(String::as_str).collect();
        assert!(left(("Teams", "Microsoft Corporation", None), &disk, &[]).is_empty());
        assert!(left(("Temp", "Temp", None), &disk, &[]).is_empty());
    }

    #[test]
    fn names_lose_versions_and_the_publisher() {
        let own = |name, publisher| -> Vec<String> {
            Names::new(name, publisher).own.into_iter().collect()
        };
        assert_eq!(
            own("Mozilla Firefox (x64 es-ES)", "Mozilla"),
            ["firefox", "mozillafirefox"]
        );
        assert_eq!(own("7-Zip 24.08 (x64)", "Igor Pavlov"), ["7zip"]);
        assert_eq!(own("OBS Studio", "OBS Project"), ["obsstudio"]);
        assert_eq!(own("Sublime Text 4", ""), ["sublimetext4"]);
        assert_eq!(
            own("Notepad++ (64-bit x64)", "Notepad++ Team"),
            ["notepad++"]
        );
    }

    #[test]
    fn only_missing_files_of_the_program_are_dangling() {
        let places = places();
        let folder = path(PF, "Thing");
        let trail = Trail::new("Thing", "", Some(Path::new(&folder)), &places);
        let gone = |file: &str| trail.is_dangling(Path::new(file), &|_| false);
        assert!(gone(r"C:\Program Files\Thing\a.exe"));
        assert!(!gone(r"C:\Program Files\Thing 2\a.exe"));
        assert!(!gone(r"C:\Program Files\Thing\..\Other\a.exe"));
        assert!(!trail.is_dangling(Path::new(r"C:\Program Files\Thing\a.exe"), &|_| true));
        // If the folder is not trusted, nothing is.
        let trail = Trail::new("Thing", "", Some(Path::new(PF)), &places);
        assert!(!trail.is_dangling(Path::new(r"C:\Program Files\Other\a.exe"), &|_| false));
    }
}
