//! Programs that start with Windows. Read-only: Microsoft does not document how
//! Windows stores that one is switched off, so WinClean only lists them and
//! opens the page of Settings that does it.

use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub struct StartupProgram {
    pub name: String,
    /// What Windows runs, or the name of the shortcut.
    pub command: String,
    /// `false`: only for the person using the session.
    pub everyone: bool,
}

/// Places documented in <https://learn.microsoft.com/en-us/windows/win32/setupapi/run-and-runonce-registry-keys>
/// plus the two Startup folders.
#[cfg(windows)]
pub fn programs(user: Option<&str>) -> Vec<StartupProgram> {
    use windows::Win32::UI::Shell::{FOLDERID_CommonStartup, FOLDERID_Startup};
    use winreg::enums::{HKEY_LOCAL_MACHINE, HKEY_USERS};
    use winreg::RegKey;

    const RUN: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
    const RUN_32: &str = r"Software\WOW6432Node\Microsoft\Windows\CurrentVersion\Run";

    let mut found = Vec::new();
    let mut read = |root: &RegKey, path: &str, everyone: bool| {
        let Ok(key) = root.open_subkey(path) else {
            return;
        };
        for name in key.enum_values().flatten().map(|(name, _)| name) {
            let command = key.get_value::<String, _>(&name).unwrap_or_default();
            // An empty value starts nothing.
            if !command.trim().is_empty() {
                found.push(StartupProgram {
                    name,
                    command,
                    everyone,
                });
            }
        }
    };
    let machine = RegKey::predef(HKEY_LOCAL_MACHINE);
    read(&machine, RUN, true);
    read(&machine, RUN_32, true);
    if let Some(sid) = user {
        let users = RegKey::predef(HKEY_USERS);
        read(&users, &format!(r"{sid}\{RUN}"), false);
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
    tidy(found)
}

#[cfg(not(windows))]
pub fn programs(_user: Option<&str>) -> Vec<StartupProgram> {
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
                name: path
                    .file_stem()
                    .map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_default(),
                command,
                everyone,
            })
        })
        .collect()
}

/// By name, without repeating what is in two places.
#[cfg_attr(not(windows), allow(dead_code))]
fn tidy(mut found: Vec<StartupProgram>) -> Vec<StartupProgram> {
    found.sort_by_key(|p| (p.name.to_lowercase(), p.command.to_lowercase(), !p.everyone));
    found.dedup_by(|a, b| {
        a.name.eq_ignore_ascii_case(&b.name) && a.command.eq_ignore_ascii_case(&b.command)
    });
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    fn program(name: &str, command: &str, everyone: bool) -> StartupProgram {
        StartupProgram {
            name: name.to_owned(),
            command: command.to_owned(),
            everyone,
        }
    }

    #[test]
    fn the_same_program_in_two_places_counts_once() {
        let list = tidy(vec![
            program("steam", "steam.exe", false),
            program("Backup", "b.exe", true),
            program("Steam", "STEAM.EXE", true),
            program("Steam", "other.exe", false),
        ]);
        assert_eq!(
            list,
            [
                program("Backup", "b.exe", true),
                program("Steam", "other.exe", false),
                program("Steam", "STEAM.EXE", true),
            ]
        );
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
        assert_eq!(found, [program("My app", "My app.lnk", true)]);
        assert!(shortcuts(&folder, true).is_empty());
    }
}
