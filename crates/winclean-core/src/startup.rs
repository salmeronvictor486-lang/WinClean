//! Programs that start with Windows, and how to switch them off.
//!
//! Microsoft does not document how Task Manager stores that one is switched
//! off, but it does document the keys where programs ask to start: see
//! <https://learn.microsoft.com/en-us/windows/win32/setupapi/run-and-runonce-registry-keys>.
//! WinClean keeps an exact copy of that value and deletes it; to switch it on
//! again, it puts the same value back. For shortcuts and for what opens a
//! program of Windows itself, it only opens the page of Settings.

use crate::engine::HOME;
use crate::journal;
use crate::registry::{Hive, RawValue, Registry};
use serde::{Deserialize, Serialize};
use std::io;

const RUN: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const RUN_32: &str = r"Software\WOW6432Node\Microsoft\Windows\CurrentVersion\Run";
/// Where the values of what is switched off are kept. WinClean's uninstaller
/// looks for this name, so it only exists while there is something in it.
const OFF: &str = "StartupOff";

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub struct StartupProgram {
    pub id: String,
    pub name: String,
    /// What Windows runs, or the name of the shortcut.
    pub command: String,
    /// `false`: only for the person using the session.
    pub everyone: bool,
    /// `false`: WinClean switched it off.
    pub on: bool,
    /// WinClean does not switch it.
    pub fixed: bool,
}

/// A value that was deleted, as it was.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct Off {
    list: String,
    hive: Hive,
    name: String,
    command: String,
    value: RawValue,
}

fn id(list: &str, name: &str) -> String {
    format!("{list}:{name}")
}

/// The keys where programs ask to start.
fn lists(user: Option<&str>) -> Vec<(&'static str, Hive, &'static str)> {
    let mut all = vec![("pc", Hive::Machine, RUN), ("pc32", Hive::Machine, RUN_32)];
    all.extend(user.map(|sid| ("user", Hive::User(sid.to_owned()), RUN)));
    all
}

#[cfg_attr(not(windows), allow(dead_code))]
fn switched_off(registry: &impl Registry) -> Vec<Off> {
    journal::load(registry, OFF).unwrap_or_default()
}

/// Adds what is switched off, unless the program asked to start again.
#[cfg_attr(not(windows), allow(dead_code))]
fn with_switched_off(
    mut found: Vec<StartupProgram>,
    off: Vec<Off>,
    user: Option<&str>,
) -> Vec<StartupProgram> {
    for one in off {
        let everyone = match &one.hive {
            Hive::Machine => true,
            Hive::User(sid) if Some(sid.as_str()) == user => false,
            Hive::User(_) => continue,
        };
        let id = id(&one.list, &one.name);
        if !found.iter().any(|p| p.id == id) {
            found.push(StartupProgram {
                id,
                name: one.name,
                command: one.command,
                everyone,
                on: false,
                fixed: false,
            });
        }
    }
    found.sort_by_key(|p| (p.name.to_lowercase(), p.command.to_lowercase(), !p.everyone));
    found
}

/// Saves the value before deleting it, or puts it back before forgetting it.
pub fn switch(
    registry: &impl Registry,
    user: Option<&str>,
    program: &StartupProgram,
    on: bool,
) -> io::Result<()> {
    let missing = || io::Error::from(io::ErrorKind::NotFound);
    let (list, hive, key) = lists(user)
        .into_iter()
        .find(|(list, ..)| id(list, &program.name) == program.id)
        .ok_or_else(missing)?;
    // What cannot be read is not overwritten: it holds the only copies.
    let mut all = match registry.read(&Hive::Machine, HOME, OFF)? {
        Some(_) => journal::load(registry, OFF).ok_or(io::ErrorKind::InvalidData)?,
        None => Vec::new(),
    };
    let is_this = |o: &Off| o.list == list && o.hive == hive && o.name == program.name;
    let now = registry.read(&hive, key, &program.name)?;
    if on {
        let saved = all.iter().find(|o| is_this(o)).ok_or_else(missing)?;
        // If the program asked to start again, what it wrote is newer.
        if now.is_none() {
            registry.write(&hive, key, &program.name, &saved.value)?;
        }
        all.retain(|o| !is_this(o));
        if all.is_empty() {
            registry.delete(&Hive::Machine, HOME, OFF)
        } else {
            journal::store(registry, OFF, &all)
        }
    } else {
        let value = now.ok_or_else(missing)?;
        all.retain(|o| !is_this(o));
        all.push(Off {
            list: list.to_owned(),
            hive: hive.clone(),
            name: program.name.clone(),
            command: program.command.clone(),
            value,
        });
        journal::store(registry, OFF, &all)?;
        registry.delete(&hive, key, &program.name)
    }
}

/// Those of the `Run` keys and of the two Startup folders.
#[cfg(windows)]
pub fn programs(registry: &impl Registry, user: Option<&str>) -> Vec<StartupProgram> {
    use crate::programs::{expand, inside, on_disk, parent, parse_command, system_folder};
    use windows::Win32::UI::Shell::{FOLDERID_CommonStartup, FOLDERID_Startup};
    use winreg::enums::{HKEY_LOCAL_MACHINE, HKEY_USERS};
    use winreg::RegKey;

    let system = system_folder();
    let windows = parent(&system).unwrap_or_else(|| system.clone());
    // The icon of Windows Security, the sound of the PC...
    let is_of_windows = |command: &str| {
        parse_command(&expand(command), &system, &on_disk)
            .is_none_or(|c| inside(&c.program, &windows))
    };
    let mut found = Vec::new();
    for (list, hive, key) in lists(user) {
        let open = match &hive {
            Hive::Machine => RegKey::predef(HKEY_LOCAL_MACHINE).open_subkey(key),
            Hive::User(sid) => RegKey::predef(HKEY_USERS).open_subkey(format!(r"{sid}\{key}")),
        };
        let Ok(open) = open else {
            continue;
        };
        for name in open.enum_values().flatten().map(|(name, _)| name) {
            let command = open.get_value::<String, _>(&name).unwrap_or_default();
            // An empty value starts nothing.
            if !command.trim().is_empty() {
                found.push(StartupProgram {
                    id: id(list, &name),
                    fixed: name.is_empty() || is_of_windows(&command),
                    name,
                    command,
                    everyone: hive == Hive::Machine,
                    on: true,
                });
            }
        }
    }

    let common = crate::user::known_folder(&FOLDERID_CommonStartup, None);
    // Without the user's own rights there is no reliable way to find theirs.
    let own = user.and_then(|sid| {
        crate::user::with_user_rights(sid, |token| {
            crate::user::known_folder(&FOLDERID_Startup, Some(token)).map(|f| shortcuts(&f, false))
        })
        .flatten()
    });
    found.extend(common.map(|f| shortcuts(&f, true)).unwrap_or_default());
    found.extend(own.unwrap_or_default());
    with_switched_off(found, switched_off(registry), user)
}

#[cfg(not(windows))]
pub fn programs(_registry: &impl Registry, _user: Option<&str>) -> Vec<StartupProgram> {
    Vec::new()
}

#[cfg_attr(not(windows), allow(dead_code))]
fn shortcuts(folder: &std::path::Path, everyone: bool) -> Vec<StartupProgram> {
    let entries = std::fs::read_dir(folder).into_iter().flatten().flatten();
    entries
        .filter_map(|entry| {
            let path = entry.path();
            let command = entry.file_name().to_string_lossy().into_owned();
            // Windows keeps the name of the folder in this file.
            (!command.eq_ignore_ascii_case("desktop.ini")).then(|| StartupProgram {
                id: id(if everyone { "link-pc" } else { "link" }, &command),
                name: path
                    .file_stem()
                    .map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_default(),
                command,
                everyone,
                on: true,
                fixed: true,
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::registry::MemoryRegistry;

    const ME: Option<&str> = Some("S-1-5-21-1");

    fn program(list: &str, name: &str, command: &str, on: bool) -> StartupProgram {
        StartupProgram {
            id: id(list, name),
            name: name.to_owned(),
            command: command.to_owned(),
            everyone: list != "user",
            on,
            fixed: false,
        }
    }

    #[test]
    fn switching_off_and_on_brings_back_the_exact_value() {
        let registry = MemoryRegistry::default();
        let me = Hive::User("S-1-5-21-1".into());
        // REG_EXPAND_SZ, with a strange ending.
        let value = RawValue {
            kind: 2,
            data: vec![37, 0, 65, 0, 0, 0, 7],
        };
        registry.write(&me, RUN, "Chat", &value).unwrap();
        let chat = program("user", "Chat", "%A", true);

        switch(&registry, ME, &chat, false).unwrap();
        assert_eq!(registry.read(&me, RUN, "Chat").unwrap(), None);
        let list = with_switched_off(Vec::new(), switched_off(&registry), ME);
        assert_eq!(list, [program("user", "Chat", "%A", false)]);
        // Another person does not see it.
        assert!(with_switched_off(Vec::new(), switched_off(&registry), None).is_empty());

        switch(&registry, ME, &list[0], true).unwrap();
        assert_eq!(registry.read(&me, RUN, "Chat").unwrap(), Some(value));
        assert_eq!(registry.read(&Hive::Machine, HOME, OFF).unwrap(), None);
        assert!(switch(&registry, ME, &chat, true).is_err());
    }

    #[test]
    fn copies_that_cannot_be_read_are_not_overwritten() {
        let registry = MemoryRegistry::default();
        let (me, strange) = (Hive::User("S-1-5-21-1".into()), RawValue::string("?"));
        registry.write(&me, RUN, "Chat", &strange).unwrap();
        registry.write(&Hive::Machine, HOME, OFF, &strange).unwrap();
        let chat = program("user", "Chat", "?", true);
        assert!(switch(&registry, ME, &chat, false).is_err());
        assert_eq!(registry.read(&me, RUN, "Chat").unwrap(), Some(strange));
    }

    #[test]
    fn what_the_program_writes_later_wins() {
        let registry = MemoryRegistry::default();
        let (old, new) = (RawValue::string("old.exe"), RawValue::string("new.exe"));
        registry
            .write(&Hive::Machine, RUN_32, "Sync", &old)
            .unwrap();
        let sync = program("pc32", "Sync", "old.exe", true);
        switch(&registry, ME, &sync, false).unwrap();
        registry
            .write(&Hive::Machine, RUN_32, "Sync", &new)
            .unwrap();
        // It shows once, as it is now.
        let now = vec![program("pc32", "Sync", "new.exe", true)];
        assert_eq!(
            with_switched_off(now.clone(), switched_off(&registry), ME),
            now
        );
        switch(&registry, ME, &sync, true).unwrap();
        let kept = registry.read(&Hive::Machine, RUN_32, "Sync").unwrap();
        assert_eq!(kept, Some(new));
    }

    #[test]
    fn startup_folders_give_the_name_of_each_shortcut() {
        let folder = std::env::temp_dir().join(format!("winclean-startup-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        for name in ["desktop.ini", "My app.lnk"] {
            std::fs::write(folder.join(name), "").unwrap();
        }
        let found = shortcuts(&folder, true);
        std::fs::remove_dir_all(&folder).unwrap();
        let mut expected = program("link-pc", "My app", "My app.lnk", true);
        expected.id = "link-pc:My app.lnk".into();
        expected.fixed = true;
        assert_eq!(found, [expected]);
        assert!(shortcuts(&folder, true).is_empty());
    }
}
