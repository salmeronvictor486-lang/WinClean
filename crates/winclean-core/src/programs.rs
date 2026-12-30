//! The programs installed on this PC, and how to uninstall them.
//!
//! WinClean does not know these programs, so it never runs anything of theirs
//! as administrator: it asks the user's own desktop to open the uninstaller
//! (see [`crate::explorer::open_as_user`]). If that needs more rights, Windows
//! asks for them, as when it is opened from Settings.
//!
//! The UI sends the id of a program of the list, never a path or a command.

use crate::icons::{self, Place};
use crate::registry::Hive;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

pub const UNINSTALL: &str = r"Microsoft\Windows\CurrentVersion\Uninstall";
/// Windows Installer keeps the icon of each product apart.
const PRODUCT_ICON: &str = "ProductIcon";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Program {
    pub id: String,
    pub name: String,
    pub publisher: String,
    pub version: String,
    /// What the program itself says. Many say nothing.
    pub bytes: Option<u64>,
    /// `2026-12-25`
    pub installed: Option<String>,
    /// From the Microsoft Store or packaged like those.
    pub store: bool,
    /// Other programs may need it.
    pub shared: bool,
    /// Its uninstaller is gone, so only its leftovers can be deleted.
    pub broken: bool,
    /// It says how to be uninstalled without asking anything.
    #[serde(default)]
    pub quiet: bool,
    /// Its files can be removed without its uninstaller, as a last resort.
    #[serde(default)]
    pub force: bool,
    /// Only to show it.
    #[serde(default)]
    pub folder: Option<String>,
}

/// What to open to uninstall a program.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Command {
    pub program: PathBuf,
    pub arguments: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Source {
    /// A key that says how to uninstall the program.
    Registry {
        hive: Hive,
        key: String,
        command: Command,
        /// The same without questions, if the program has a way.
        #[serde(default)]
        quiet: Option<Command>,
        /// Where the program is, as far as Windows knows.
        folder: Option<PathBuf>,
    },
    /// Package family name.
    Store(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Installed {
    pub program: Program,
    pub source: Source,
    pub icons: Vec<Place>,
    /// Where a Store app is. Only Windows writes there.
    pub store_folder: Option<PathBuf>,
}

/// One key of the list that Windows keeps, as text.
#[derive(Debug, Clone)]
pub struct Raw {
    /// Start of the id: which of the lists it is in.
    pub list: &'static str,
    pub hive: Hive,
    /// Whole path of the key.
    pub key: String,
    pub name: String,
    pub values: BTreeMap<String, String>,
}

impl Raw {
    fn text(&self, name: &str) -> &str {
        self.values.get(name).map_or("", |v| v.trim())
    }

    fn is_on(&self, name: &str) -> bool {
        self.text(name) == "1"
    }
}

/// Parts of Windows that some lists show as if they were programs. WinClean
/// must never help to remove them, nor itself while it is open.
fn is_protected(name: &str, publisher: &str) -> bool {
    let name = name.to_lowercase();
    let microsoft = publisher.is_empty() || publisher.to_lowercase().starts_with("microsoft");
    name == "winclean"
        || microsoft
            && [
                "webview2",
                "defender",
                "update health tools",
                "windows security",
                "edge update",
            ]
            .iter()
            .any(|part| name.contains(part))
}

/// Pieces that other programs install because they need them.
fn is_shared(name: &str) -> bool {
    let name = name.to_lowercase();
    [
        "microsoft visual c++",
        "microsoft .net",
        "microsoft asp.net",
        "microsoft windows desktop runtime",
        "windows app runtime",
        "vulkan run time",
        "gaming services",
    ]
    .iter()
    .any(|start| name.starts_with(start))
}

fn is_product_code(name: &str) -> bool {
    name.len() == 38
        && name.starts_with('{')
        && name.ends_with('}')
        && name[1..37]
            .chars()
            .all(|c| c.is_ascii_hexdigit() || c == '-')
}

/// `None` for what Windows does not show in its own list either.
pub fn read(raw: &Raw, system: &Path, exists: &dyn Fn(&Path) -> bool) -> Option<Installed> {
    let name = raw.text("DisplayName");
    let publisher = raw.text("Publisher");
    if name.is_empty()
        || raw.is_on("SystemComponent")
        || raw.is_on("NoRemove")
        || !raw.text("ParentKeyName").is_empty()
        || [
            "Update",
            "Hotfix",
            "Security Update",
            "Update Rollup",
            "Service Pack",
        ]
        .contains(&raw.text("ReleaseType"))
        || is_protected(name, publisher)
    {
        return None;
    }
    let command = if raw.is_on("WindowsInstaller") && is_product_code(&raw.name) {
        msi(system, &raw.name)
    } else {
        parse_command(raw.text("UninstallString"), system, exists)?
    };
    let is_msi = |c: &Command| c.program == join(system, "msiexec.exe");
    let quiet = if is_msi(&command) {
        Some(command.clone())
    } else {
        parse_command(raw.text("QuietUninstallString"), system, exists)
            .filter(|c| exists(&c.program))
    }
    .map(|c| if is_msi(&c) { unattended(c) } else { c });
    let icons: Vec<Place> = ["DisplayIcon", PRODUCT_ICON]
        .iter()
        .filter_map(|value| icons::parse_place(raw.text(value)))
        .filter(|(path, _)| is_plain(path))
        .map(|(path, number)| Place::File(path, number))
        .collect();
    let folder = Some(raw.text("InstallLocation").trim_matches('"'))
        .filter(|text| !text.is_empty())
        .map(PathBuf::from)
        .or_else(|| {
            let icon = icons::parse_place(raw.text("DisplayIcon"));
            [icon.map(|(path, _)| path), Some(command.program.clone())]
                .into_iter()
                .filter_map(|path| parent(&path?))
                .find(|folder| !inside(folder, system))
        })
        .filter(|folder| is_plain(folder));
    let installed = raw.text("InstallDate");
    let installed =
        (installed.len() == 8 && installed.bytes().all(|b| b.is_ascii_digit())).then(|| {
            format!(
                "{}-{}-{}",
                &installed[..4],
                &installed[4..6],
                &installed[6..]
            )
        });
    Some(Installed {
        program: Program {
            id: format!("{}:{}", raw.list, raw.name),
            name: name.to_owned(),
            publisher: publisher.to_owned(),
            version: raw.text("DisplayVersion").to_owned(),
            bytes: raw
                .text("EstimatedSize")
                .parse::<u64>()
                .ok()
                .filter(|kb| *kb > 0)
                .map(|kb| kb * 1024),
            installed,
            store: false,
            shared: is_shared(name),
            broken: !exists(&command.program),
            quiet: quiet.is_some() && exists(&command.program),
            // Without its own uninstall, Windows Installer would go on believing
            // that the program is there and refuse to install it again.
            force: !is_shared(name) && !is_msi(&command) && exists(&command.program),
            folder: folder.as_ref().map(|f| f.to_string_lossy().into_owned()),
        },
        source: Source::Registry {
            hive: raw.hive.clone(),
            key: raw.key.clone(),
            command,
            quiet,
            folder,
        },
        icons,
        store_folder: None,
    })
}

fn msi(system: &Path, product: &str) -> Command {
    Command {
        program: join(system, "msiexec.exe"),
        arguments: format!("/X{product}"),
    }
}

/// Only a progress bar, and never a restart on its own:
/// <https://learn.microsoft.com/en-us/windows/win32/msi/standard-installer-command-line-options>
fn unattended(mut msi: Command) -> Command {
    msi.arguments += " /passive /norestart";
    msi
}

/// Windows paths are cut by hand so that the tests also run elsewhere.
pub fn join(folder: &Path, name: &str) -> PathBuf {
    PathBuf::from(format!(
        r"{}\{name}",
        folder.to_string_lossy().trim_end_matches('\\')
    ))
}

pub fn parent(path: &Path) -> Option<PathBuf> {
    let text = path.to_string_lossy();
    let (folder, _) = text.trim_end_matches('\\').rsplit_once('\\')?;
    Some(PathBuf::from(folder))
}

pub fn file_name(path: &Path) -> String {
    let text = path.to_string_lossy();
    let text = text.trim_end_matches('\\');
    text.rsplit('\\').next().unwrap_or(text).to_owned()
}

/// `true` also for the folder itself.
pub fn inside(path: &Path, folder: &Path) -> bool {
    let clean =
        |p: &Path| format!(r"{}\", p.to_string_lossy().trim_end_matches('\\')).to_lowercase();
    clean(path).starts_with(&clean(folder))
}

/// A whole path on a drive of this PC, without tricks to go somewhere else.
pub fn is_plain(path: &Path) -> bool {
    let text = path.to_string_lossy();
    let mut start = text.chars();
    start.next().is_some_and(|c| c.is_ascii_alphabetic())
        && start.next() == Some(':')
        && start.next() == Some('\\')
        && !text[3..].contains([':', '/', '*', '?', '"', '<', '>', '|', '%'])
        && (text.len() == 3
            || !text[3..]
                .trim_end_matches('\\')
                .split('\\')
                .any(|part| part.is_empty() || part.ends_with(['.', ' '])))
}

/// Cuts the program from its arguments the way Windows does: up to the closing
/// quote or, without quotes, up to the first program that exists.
pub fn parse_command(text: &str, system: &Path, exists: &dyn Fn(&Path) -> bool) -> Option<Command> {
    let text = text.trim();
    let (program, arguments) = match text.strip_prefix('"') {
        Some(rest) => rest.split_once('"')?,
        None => {
            let lower = text.to_ascii_lowercase();
            let mut cuts: Vec<usize> = [".exe", ".bat", ".cmd"]
                .iter()
                .flat_map(|end| lower.match_indices(end).map(|(at, end)| at + end.len()))
                .filter(|at| text[*at..].chars().next().is_none_or(char::is_whitespace))
                .collect();
            cuts.sort_unstable();
            let cut = cuts
                .iter()
                .copied()
                .find(|at| is_plain(Path::new(&text[..*at])) && exists(Path::new(&text[..*at])))
                .or(cuts.first().copied())
                // "rundll32 something": a program of Windows without its ending.
                .or_else(|| text.find(' '))?;
            text.split_at(cut)
        }
    };
    let (program, arguments) = (program.trim(), arguments.trim());
    // Windows Installer always gets our own arguments: many lists say "/I", which
    // opens the program's options instead of uninstalling it.
    let name = file_name(Path::new(program)).to_lowercase();
    if name == "msiexec.exe" || name == "msiexec" {
        let start = arguments.find('{')?;
        let product = arguments.get(start..start + 38)?;
        return is_product_code(product).then(|| msi(system, product));
    }
    let program = if program.contains('\\') {
        PathBuf::from(program)
    } else if name.contains('.') {
        join(system, program)
    } else {
        join(system, &format!("{program}.exe"))
    };
    is_plain(&program).then(|| Command {
        program,
        arguments: arguments.to_owned(),
    })
}

/// By name. The same program can be in the list for everyone and in the user's.
#[cfg_attr(not(windows), allow(dead_code))]
fn tidy(mut found: Vec<Installed>) -> Vec<Installed> {
    found.sort_by_key(|p| (p.program.name.to_lowercase(), p.program.version.clone()));
    found.dedup_by(|a, b| a.program.name == b.program.name && a.source == b.source);
    found
}

#[cfg(windows)]
pub use real::{
    expand, installer_is_busy, list, on_disk, raw_list, remove_store_app, system_folder,
};

#[cfg(windows)]
mod real {
    use super::*;
    use winreg::enums::{HKEY_LOCAL_MACHINE, HKEY_USERS, REG_DWORD, REG_EXPAND_SZ, REG_SZ};
    use winreg::RegKey;

    pub fn system_folder() -> PathBuf {
        crate::user::known_folder(&windows::Win32::UI::Shell::FOLDERID_System, None)
            .unwrap_or_else(|| r"C:\Windows\System32".into())
    }

    /// Windows Installer only does one thing at a time, and the next uninstall
    /// would fail: <https://learn.microsoft.com/en-us/windows/win32/msi/-msiexecute-mutex>
    pub fn installer_is_busy() -> bool {
        use windows::core::w;
        use windows::Win32::Foundation::{CloseHandle, WAIT_TIMEOUT};
        use windows::Win32::System::Threading::{
            OpenMutexW, ReleaseMutex, WaitForSingleObject, SYNCHRONIZATION_SYNCHRONIZE,
        };
        // SAFETY: the handle is closed once, after its last use.
        unsafe {
            let Ok(mutex) = OpenMutexW(
                SYNCHRONIZATION_SYNCHRONIZE,
                false,
                w!("Global\\_MSIExecute"),
            ) else {
                return false;
            };
            let busy = WaitForSingleObject(mutex, 0) == WAIT_TIMEOUT;
            if !busy {
                let _ = ReleaseMutex(mutex);
            }
            let _ = CloseHandle(mutex);
            busy
        }
    }

    /// Never looks on the network: that would show the user's account to
    /// whoever wrote the path.
    pub fn on_disk(path: &Path) -> bool {
        is_plain(path) && std::fs::symlink_metadata(path).is_ok()
    }

    /// `%ProgramFiles%\Thing` and similar.
    pub fn expand(text: &str) -> String {
        use windows::core::HSTRING;
        use windows::Win32::System::Environment::ExpandEnvironmentStringsW;
        let mut buffer = [0u16; 2048];
        // SAFETY: the text outlives the call and the buffer says its own size.
        let length =
            unsafe { ExpandEnvironmentStringsW(&HSTRING::from(text), Some(&mut buffer)) } as usize;
        // It counts the final zero.
        match length {
            1..=2048 => String::from_utf16_lossy(&buffer[..length - 1]),
            _ => text.to_owned(),
        }
    }

    fn product_icon(root: &RegKey, list: &str, prefix: &str, name: &str) -> Option<String> {
        let place = if list == "user" {
            r"Software\Microsoft\Installer"
        } else {
            r"SOFTWARE\Classes\Installer"
        };
        let key = icons::installer_key(name)?;
        let key = format!(r"{prefix}{place}\Products\{key}");
        let icon: String = root.open_subkey(key).ok()?.get_value(PRODUCT_ICON).ok()?;
        Some(expand(&icon))
    }

    /// Every key of the three lists, before deciding what is a program.
    pub fn raw_list(user: Option<&str>) -> Vec<Raw> {
        let machine = RegKey::predef(HKEY_LOCAL_MACHINE);
        let users = RegKey::predef(HKEY_USERS);
        let mut places = vec![
            ("pc", &machine, Hive::Machine, "SOFTWARE", String::new()),
            (
                "pc32",
                &machine,
                Hive::Machine,
                r"SOFTWARE\WOW6432Node",
                String::new(),
            ),
        ];
        if let Some(sid) = user {
            let hive = Hive::User(sid.to_owned());
            places.push(("user", &users, hive, "Software", format!(r"{sid}\")));
        }
        let mut found = Vec::new();
        for (list, root, hive, software, prefix) in places {
            let key = format!(r"{software}\{UNINSTALL}");
            let Ok(open) = root.open_subkey(format!("{prefix}{key}")) else {
                continue;
            };
            for name in open.enum_keys().flatten() {
                let Ok(entry) = open.open_subkey(&name) else {
                    continue;
                };
                let mut values = BTreeMap::new();
                for (value, raw) in entry.enum_values().flatten() {
                    let text = match raw.vtype {
                        REG_SZ => entry.get_value::<String, _>(&value).ok(),
                        REG_EXPAND_SZ => entry
                            .get_value::<String, _>(&value)
                            .ok()
                            .map(|t| expand(&t)),
                        REG_DWORD => entry
                            .get_value::<u32, _>(&value)
                            .ok()
                            .map(|n| n.to_string()),
                        _ => None,
                    };
                    values.extend(text.map(|text| (value, text)));
                }
                if let Some(icon) = product_icon(root, list, &prefix, &name) {
                    values.insert(PRODUCT_ICON.into(), icon);
                }
                found.push(Raw {
                    list,
                    hive: hive.clone(),
                    key: format!(r"{key}\{name}"),
                    name,
                    values,
                });
            }
        }
        found
    }

    /// `own_apps`: whether Store apps can be listed. Windows only gives those of
    /// the account WinClean runs as.
    pub fn list(user: Option<&str>, own_apps: bool) -> Vec<Installed> {
        let system = system_folder();
        let mut found: Vec<Installed> = raw_list(user)
            .iter()
            .filter_map(|raw| read(raw, &system, &on_disk))
            .map(look_for_icon)
            .collect();
        if own_apps {
            found.extend(store_apps().unwrap_or_default());
        }
        tidy(found)
    }

    /// Some say nothing about their icon, but their folder has it.
    fn look_for_icon(mut found: Installed) -> Installed {
        let Source::Registry {
            folder: Some(folder),
            ..
        } = &found.source
        else {
            return found;
        };
        let known = |place: &Place| matches!(place, Place::File(path, _) if on_disk(path));
        if !found.icons.iter().any(known) && on_disk(folder) {
            let files: Vec<PathBuf> = std::fs::read_dir(folder)
                .into_iter()
                .flatten()
                .flatten()
                .map(|file| file.path())
                .take(2000)
                .collect();
            let main = icons::main_program(&found.program.name, &files);
            found.icons.extend(main.map(|f| Place::File(f.into(), 0)));
        }
        found
    }

    fn store_apps() -> windows::core::Result<Vec<Installed>> {
        use windows::core::HSTRING;
        use windows::ApplicationModel::{Package, PackageSignatureKind};
        use windows::Management::Deployment::PackageManager;

        /// What Windows or other apps need to work.
        const KEEP: &[&str] = &[
            "Microsoft.WindowsStore_",
            "Microsoft.StorePurchaseApp_",
            "Microsoft.DesktopAppInstaller_",
            "Microsoft.SecHealthUI_",
            "Microsoft.Winget.",
            "Microsoft.MicrosoftEdge",
            "Microsoft.Win32WebViewHost_",
        ];

        fn read(package: &Package) -> windows::core::Result<Option<Installed>> {
            let id = package.Id()?;
            let family = id.FamilyName()?.to_string_lossy();
            let name = package.DisplayName()?.to_string_lossy();
            let publisher = package.PublisherDisplayName()?.to_string_lossy();
            if package.IsFramework()?
                || package.IsResourcePackage()?
                || package.IsOptional()?
                || package.SignatureKind()? == PackageSignatureKind::System
                || KEEP.iter().any(|start| family.starts_with(start))
                || family.contains("AppRuntime")
                || name.is_empty()
                || name.starts_with("ms-resource:")
                || is_protected(&name, &publisher)
            {
                return Ok(None);
            }
            let v = id.Version()?;
            Ok(Some(Installed {
                program: Program {
                    id: format!("app:{family}"),
                    shared: is_shared(&name),
                    name,
                    publisher: if publisher.starts_with("ms-resource:") {
                        String::new()
                    } else {
                        publisher
                    },
                    version: format!("{}.{}.{}.{}", v.Major, v.Minor, v.Build, v.Revision),
                    bytes: None,
                    installed: None,
                    store: true,
                    broken: false,
                    quiet: true,
                    force: false,
                    folder: None,
                },
                store_folder: package
                    .InstalledPath()
                    .map(|path| path.to_string_lossy().into())
                    .ok(),
                icons: vec![Place::Store(family.clone())],
                source: Source::Store(family),
            }))
        }

        let packages = PackageManager::new()?.FindPackagesByUserSecurityId(&HSTRING::new())?;
        // One strange package must not hide the rest.
        Ok(packages
            .into_iter()
            .filter_map(|package| read(&package).ok().flatten())
            .collect())
    }

    pub fn remove_store_app(family: &str) -> std::io::Result<()> {
        use crate::packages::{Packages, WindowsPackages};
        WindowsPackages.remove(family)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SYSTEM: &str = r"C:\Windows\System32";

    fn raw(values: &[(&str, &str)]) -> Raw {
        Raw {
            list: "pc",
            hive: Hive::Machine,
            key: format!(r"SOFTWARE\{UNINSTALL}\Thing"),
            name: "Thing".into(),
            values: values
                .iter()
                .map(|(k, v)| (k.to_string(), v.to_string()))
                .collect(),
        }
    }

    fn command(text: &str, on_disk: &[&str]) -> Option<(String, String)> {
        let exists = |p: &Path| on_disk.iter().any(|d| Path::new(d) == p);
        parse_command(text, Path::new(SYSTEM), &exists)
            .map(|c| (c.program.to_string_lossy().into_owned(), c.arguments))
    }

    fn pair(program: &str, arguments: &str) -> Option<(String, String)> {
        Some((program.into(), arguments.into()))
    }

    #[test]
    fn commands_are_cut_like_windows_does() {
        assert_eq!(
            command(r#""C:\Program Files\A b\un.exe" /x "y z""#, &[]),
            pair(r"C:\Program Files\A b\un.exe", r#"/x "y z""#)
        );
        let real = r"C:\Program Files\A.exe b\un.exe";
        assert_eq!(command(&format!("{real} /S"), &[real]), pair(real, "/S"));
        assert_eq!(command(r"C:\A\un.EXE", &[]), pair(r"C:\A\un.EXE", ""));
        assert_eq!(
            command("rundll32.exe dfshim.dll,ShArpMaintain x", &[]),
            pair(
                r"C:\Windows\System32\rundll32.exe",
                "dfshim.dll,ShArpMaintain x"
            )
        );
    }

    #[test]
    fn windows_installer_always_uninstalls() {
        let id = "{12345678-ABCD-1234-ABCD-1234567890AB}";
        for text in [
            format!("MsiExec.exe /I{id}"),
            format!(r"C:\Windows\System32\msiexec.exe /X {id} /qn REBOOT=Force"),
        ] {
            assert_eq!(
                command(&text, &[]),
                pair(r"C:\Windows\System32\msiexec.exe", &format!("/X{id}"))
            );
        }
        assert_eq!(command("msiexec /x thing.msi", &[]), None);
    }

    #[test]
    fn strange_commands_are_refused() {
        for text in [
            "",
            r"\\server\share\un.exe",
            r#""\\server\share\un.exe" /S"#,
            r"C:\A\..\Windows\un.exe",
            r"https://example.com/un.exe",
            r#""C:\never closed.exe"#,
        ] {
            assert_eq!(command(text, &[text]), None, "{text}");
        }
    }

    #[test]
    fn only_real_programs_are_listed() {
        let system = Path::new(SYSTEM);
        let read = |values: &[(&str, &str)]| read(&raw(values), system, &|_| true);
        let base = [
            ("DisplayName", "Thing 2.1"),
            ("Publisher", "Someone"),
            ("UninstallString", r"C:\Thing\un.exe"),
            ("EstimatedSize", "2048"),
            ("InstallDate", "20261224"),
        ];
        let thing = read(&base).unwrap();
        assert_eq!(thing.program.id, "pc:Thing");
        assert_eq!(thing.program.bytes, Some(2 * 1024 * 1024));
        assert_eq!(thing.program.installed.as_deref(), Some("2026-12-24"));
        assert!(!thing.program.broken);

        for extra in [
            ("SystemComponent", "1"),
            ("NoRemove", "1"),
            ("ParentKeyName", "Office"),
            ("ReleaseType", "Security Update"),
            ("DisplayName", ""),
            ("DisplayName", "WinClean"),
            ("UninstallString", ""),
        ] {
            let mut values = base.to_vec();
            values.push(extra);
            assert_eq!(read(&values), None, "{extra:?}");
        }
        let mut webview = base.to_vec();
        webview.push(("DisplayName", "Microsoft Edge WebView2 Runtime"));
        webview.push(("Publisher", "Microsoft Corporation"));
        assert_eq!(read(&webview), None);
    }

    #[test]
    fn a_program_without_uninstaller_is_broken() {
        let raw = raw(&[
            ("DisplayName", "Thing"),
            ("UninstallString", r#""C:\Program Files\Thing\un.exe""#),
        ]);
        let thing = read(&raw, Path::new(SYSTEM), &|_| false).unwrap();
        assert!(thing.program.broken);
        let Source::Registry { folder, .. } = thing.source else {
            panic!("not from the registry");
        };
        assert_eq!(folder, Some(r"C:\Program Files\Thing".into()));
    }

    #[test]
    fn only_some_can_go_without_questions_or_by_force() {
        let look = |values: &[(&str, &str)], name: &str| {
            let mut raw = raw(values);
            raw.name = name.into();
            let found = read(&raw, Path::new(SYSTEM), &|_| true).unwrap();
            let Source::Registry { quiet, .. } = found.source else {
                panic!("not from the registry");
            };
            let quiet = quiet.map(|c| c.arguments);
            assert_eq!(found.program.quiet, quiet.is_some());
            (quiet, found.program.force)
        };
        let id = "{12345678-ABCD-1234-ABCD-1234567890AB}";
        let plain = [
            ("DisplayName", "Thing"),
            ("UninstallString", r"C:\T\un.exe"),
        ];
        assert_eq!(look(&plain, "Thing"), (None, true));
        let mut with = plain.to_vec();
        with.push(("QuietUninstallString", r#""C:\T\un.exe" /SILENT"#));
        assert_eq!(look(&with, "Thing"), (Some("/SILENT".into()), true));
        with.push(("QuietUninstallString", r"\\server\un.exe /S"));
        assert_eq!(look(&with, "Thing"), (None, true));
        let msi = [("DisplayName", "Thing"), ("WindowsInstaller", "1")];
        let quiet = format!("/X{id} /passive /norestart");
        assert_eq!(look(&msi, id), (Some(quiet), false));
        let mut shared = plain.to_vec();
        shared[0].1 = "Microsoft Visual C++ 2015 Redistributable";
        assert_eq!(look(&shared, "Thing"), (None, false));
    }

    #[test]
    fn icons_are_never_looked_up_on_the_network() {
        let icons = |icon: &str| {
            let raw = raw(&[
                ("DisplayName", "Thing"),
                ("UninstallString", r"C:\Thing\un.exe"),
                ("DisplayIcon", icon),
                (PRODUCT_ICON, r"C:\Windows\Installer\{1}\i.exe"),
            ]);
            read(&raw, Path::new(SYSTEM), &|_| true).unwrap().icons
        };
        let file = |path: &str, number| Place::File(path.into(), number);
        let product = file(r"C:\Windows\Installer\{1}\i.exe", 0);
        assert_eq!(
            icons(r"C:\Thing\thing.exe,-5"),
            [file(r"C:\Thing\thing.exe", -5), product.clone()]
        );
        assert_eq!(icons(r"\\server\share\thing.ico"), [product]);
    }

    #[test]
    fn paths_are_compared_by_whole_names() {
        let p = Path::new;
        assert!(inside(p(r"c:\A\b"), p(r"C:\a\")) && inside(p(r"C:\a"), p(r"C:\a")));
        assert!(!inside(p(r"C:\ab"), p(r"C:\a")));
        assert_eq!(file_name(p(r"C:\a\b c\")), "b c");
        for bad in [r"C:", r"\\x\y", r"C:\a\..\b", r"C:\a.\b", r"C:\a\\b", "a"] {
            assert!(!is_plain(p(bad)), "{bad}");
        }
        assert!(is_plain(p(r"C:\")) && is_plain(p(r"D:\Juegos\Uno (x86)\")));
        assert!(is_plain(p(r"C:\PROGRA~1\x.exe")));
    }
}
