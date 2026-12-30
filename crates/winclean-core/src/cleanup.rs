//! Deletes files that are no longer needed. Unlike the settings, this cannot be
//! undone, so it has its own rules:
//! - Only the places in [`ITEMS`]. The UI sends an id, never a path.
//! - Only what has not changed for [`MIN_AGE`]. A folder goes whole or stays:
//!   one recent file inside keeps all of it.
//! - Links are never followed, so nothing outside those places can be reached.
//! - The user's folders are cleaned with the user's own rights and not as
//!   administrator (see [`crate::user::with_user_rights`]).

use crate::catalog::Text;
use crate::engine::{Availability, Machine, Problem};
use serde::Serialize;
use std::fs::{self, Metadata};
use std::io;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

/// Microsoft: "You can safely delete temporary files that haven't been modified
/// within the last week."
pub const MIN_AGE: Duration = Duration::from_secs(7 * 24 * 60 * 60);

/// Files, or folders whose content is deleted. The folder itself stays.
#[derive(Debug, Clone, Copy)]
pub enum Place {
    /// Inside `%LOCALAPPDATA%` of the person using the session.
    User(&'static [&'static str]),
    /// Inside `%SystemRoot%`.
    Windows(&'static [&'static str]),
    /// Of the person using the session, on every drive. It has no minimum age:
    /// everything in it was already deleted by hand.
    RecycleBin,
}

#[derive(Debug)]
pub struct Item {
    pub id: &'static str,
    pub name: Text,
    pub about: Text,
    pub loses: Text,
    /// Ticked for the user. Only for what nobody will miss.
    pub ticked: bool,
    pub source: &'static str,
    pub place: Place,
}

pub static ITEMS: &[Item] = &[
    Item {
        id: "clean-user-temp",
        name: Text {
            es: "Archivos temporales de tus programas",
            en: "Temporary files of your programs",
        },
        about: Text {
            es: "Restos que los programas e instaladores dejan sin borrar.",
            en: "Leftovers that programs and installers do not delete.",
        },
        loses: Text {
            es: "Nada en el uso normal.",
            en: "Nothing in normal use.",
        },
        ticked: true,
        source: "https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/cleanmgr",
        place: Place::User(&["Temp"]),
    },
    Item {
        id: "clean-windows-temp",
        name: Text {
            es: "Archivos temporales de Windows",
            en: "Temporary files of Windows",
        },
        about: Text {
            es: "Lo mismo, pero de los servicios y del propio sistema.",
            en: "The same, but from services and the system itself.",
        },
        loses: Text {
            es: "Nada en el uso normal.",
            en: "Nothing in normal use.",
        },
        ticked: true,
        source: "https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/cleanmgr",
        place: Place::Windows(&["Temp"]),
    },
    Item {
        id: "clean-app-dumps",
        name: Text {
            es: "Volcados de programas que fallaron",
            en: "Dumps of programs that crashed",
        },
        about: Text {
            es: "Copias de la memoria de un programa en el momento de fallar.",
            en: "Copies of a program's memory at the moment it crashed.",
        },
        loses: Text {
            es: "Datos para investigar por qué falló.",
            en: "Data to find out why it crashed.",
        },
        ticked: false,
        source: "https://learn.microsoft.com/en-us/windows/win32/wer/collecting-user-mode-dumps",
        place: Place::User(&["CrashDumps"]),
    },
    Item {
        id: "clean-system-dumps",
        name: Text {
            es: "Volcados de pantallas azules",
            en: "Blue screen dumps",
        },
        about: Text {
            es: "Copias de la memoria que Windows guarda cuando se bloquea. Pueden ocupar varios GB.",
            en: "Copies of memory that Windows saves when it crashes. They can take several GB.",
        },
        loses: Text {
            es: "Datos para investigar esos fallos. Consérvalos si tu PC se bloquea a menudo.",
            en: "Data to find out why. Keep them if your PC crashes often.",
        },
        ticked: false,
        source: "https://learn.microsoft.com/en-us/troubleshoot/windows-server/performance/memory-dump-file-options",
        place: Place::Windows(&["Minidump", "MEMORY.DMP"]),
    },
    Item {
        id: "clean-recycle-bin",
        name: Text {
            es: "Papelera de reciclaje",
            en: "Recycle Bin",
        },
        about: Text {
            es: "La vacía entera, en todos los discos.",
            en: "Empties all of it, on every drive.",
        },
        loses: Text {
            es: "Todo lo que tengas dentro. Míralo antes por si quieres recuperar algo.",
            en: "Everything inside. Look first in case you want something back.",
        },
        ticked: false,
        source: "https://learn.microsoft.com/en-us/windows/win32/api/shellapi/nf-shellapi-shemptyrecyclebinw",
        place: Place::RecycleBin,
    },
];

pub fn find(id: &str) -> Option<&'static Item> {
    ITEMS.iter().find(|i| i.id == id)
}

/// What the UI shows before looking at the disk.
#[derive(Debug, Clone, Serialize)]
pub struct ItemView {
    pub id: &'static str,
    pub name: Text,
    pub about: Text,
    pub loses: Text,
    pub ticked: bool,
    pub source: &'static str,
    pub places: Vec<String>,
}

pub fn items() -> Vec<ItemView> {
    ITEMS
        .iter()
        .map(|i| ItemView {
            id: i.id,
            name: i.name,
            about: i.about,
            loses: i.loses,
            ticked: i.ticked,
            source: i.source,
            places: match i.place {
                Place::User(names) => shown(r"%LOCALAPPDATA%", names),
                Place::Windows(names) => shown(r"%SystemRoot%", names),
                Place::RecycleBin => Vec::new(),
            },
        })
        .collect()
}

fn shown(base: &str, names: &[&str]) -> Vec<String> {
    names.iter().map(|n| format!(r"{base}\{n}")).collect()
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
pub struct Size {
    pub bytes: u64,
    pub files: u64,
}

impl std::ops::AddAssign for Size {
    fn add_assign(&mut self, other: Self) {
        self.bytes += other.bytes;
        self.files += other.files;
    }
}

/// What could be deleted right now.
#[derive(Debug, Clone, Serialize)]
pub struct Found {
    pub id: &'static str,
    pub availability: Availability,
    #[serde(flatten)]
    pub size: Size,
}

/// What really happened.
#[derive(Debug, Clone, Serialize)]
pub struct Cleaned {
    pub id: String,
    /// Files and bytes deleted.
    #[serde(flatten)]
    pub size: Size,
    /// Files or folders that are in use or protected, so they stay.
    pub kept: u64,
    pub problem: Option<Problem>,
}

/// Looks at every place. Deletes nothing.
pub fn scan(machine: &Machine) -> Vec<Found> {
    let now = SystemTime::now();
    ITEMS
        .iter()
        .map(|item| {
            let result = match item.place {
                Place::RecycleBin => recycle_bin(machine, false),
                _ => with_targets(item, machine, |targets| {
                    let mut size = Size::default();
                    for target in targets {
                        for entry in old_entries(target, now)? {
                            size += entry.size;
                        }
                    }
                    Ok(size)
                }),
            };
            let (availability, size) = match result {
                Ok(Ok(size)) => (Availability::Ready, size),
                Ok(Err(_)) => (Availability::Unreadable, Size::default()),
                Err(availability) => (availability, Size::default()),
            };
            Found {
                id: item.id,
                availability,
                size,
            }
        })
        .collect()
}

/// Deletes for good.
pub fn clean(ids: &[String], machine: &Machine) -> Vec<Cleaned> {
    let now = SystemTime::now();
    ids.iter()
        .map(|id| {
            let Some(item) = find(id) else {
                return refused(id, Problem::UnknownSetting);
            };
            let result = match item.place {
                Place::RecycleBin => recycle_bin(machine, true).map(|r| r.map(|size| (size, 0))),
                _ => with_targets(item, machine, |targets| {
                    let mut total = (Size::default(), 0);
                    for target in targets {
                        let (size, kept) = clean_target(target, now)?;
                        total.0 += size;
                        total.1 += kept;
                    }
                    Ok(total)
                }),
            };
            match result {
                Ok(Ok((size, kept))) => Cleaned {
                    id: id.clone(),
                    size,
                    kept,
                    problem: None,
                },
                Ok(Err(_)) => refused(id, Problem::CleanFailed),
                Err(Availability::OtherAccount) => refused(id, Problem::OtherAccount),
                Err(Availability::NoUser) => refused(id, Problem::NoUser),
                Err(Availability::Unreadable) => refused(id, Problem::CleanFailed),
                Err(_) => refused(id, Problem::WrongWindows),
            }
        })
        .collect()
}

pub(crate) fn refused(id: &str, problem: Problem) -> Cleaned {
    Cleaned {
        id: id.to_owned(),
        size: Size::default(),
        kept: 0,
        problem: Some(problem),
    }
}

struct Entry {
    path: PathBuf,
    is_dir: bool,
    size: Size,
}

/// What can go from a folder, or the file itself if `target` is a file.
fn old_entries(target: &Path, now: SystemTime) -> io::Result<Vec<Entry>> {
    let meta = match fs::symlink_metadata(target) {
        Ok(meta) => meta,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(e),
    };
    if meta.is_file() {
        return Ok(old_entry(target.to_owned(), &meta, now)
            .into_iter()
            .collect());
    }
    // Neither a file nor a folder: someone replaced it with a link.
    if !meta.is_dir() {
        return Ok(Vec::new());
    }
    Ok(fs::read_dir(target)?
        .flatten()
        .filter_map(|child| old_entry(child.path(), &child.metadata().ok()?, now))
        .collect())
}

/// `None` if it must stay: it is recent, a link, or cannot be read whole.
fn old_entry(path: PathBuf, meta: &Metadata, now: SystemTime) -> Option<Entry> {
    if meta.file_type().is_symlink() {
        return None;
    }
    let limit = now.checked_sub(MIN_AGE)?;
    let mut size = Size::default();
    let mut look = |meta: &Metadata| -> Option<()> {
        // Installers and zips keep the old date of what they unpack, so the
        // date when the file appeared here matters as much.
        let created = meta.created().unwrap_or(SystemTime::UNIX_EPOCH);
        if created > limit || meta.modified().ok()? > limit {
            return None;
        }
        if !meta.is_dir() {
            size += Size {
                bytes: meta.len(),
                files: 1,
            };
        }
        Some(())
    };
    look(meta)?;
    if meta.is_dir() {
        for_each_inside(&path, |_, meta| look(meta))?;
    }
    Some(Entry {
        path,
        is_dir: meta.is_dir(),
        size,
    })
}

/// Everything inside a folder, without following links, which count as plain
/// files. Stops with `None` as soon as `look` says so or something is unreadable.
fn for_each_inside(
    folder: &Path,
    mut look: impl FnMut(&Path, &Metadata) -> Option<()>,
) -> Option<()> {
    let mut folders = vec![folder.to_owned()];
    while let Some(folder) = folders.pop() {
        for child in fs::read_dir(folder).ok()? {
            let child = child.ok()?;
            let meta = child.metadata().ok()?;
            look(&child.path(), &meta)?;
            if meta.is_dir() {
                folders.push(child.path());
            }
        }
    }
    Some(())
}

/// Deletes the old content of a place: how much, and how many had to stay.
pub fn clean_target(target: &Path, now: SystemTime) -> io::Result<(Size, u64)> {
    let mut size = Size::default();
    let mut kept = 0;
    for entry in old_entries(target, now)? {
        let deleted = if entry.is_dir {
            remove_folder(&entry.path)
        } else {
            fs::remove_file(&entry.path)
        };
        match deleted {
            Ok(()) => size += entry.size,
            Err(_) => kept += 1,
        }
    }
    Ok((size, kept))
}

/// Renames the folder first: Windows refuses while a program has a file open
/// inside, and then nothing in it is lost. That does not notice programs that
/// run from there, so each file is checked too. `remove_dir_all` does not follow
/// links, even if someone puts one there in the middle.
fn remove_folder(path: &Path) -> io::Result<()> {
    static COUNT: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
    let n = COUNT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let aside = path.with_file_name(format!("winclean-{}-{n}", std::process::id()));
    rename(path, &aside)?;
    let free = for_each_inside(&aside, |path, meta| {
        let link = meta.file_type().is_symlink();
        (meta.is_dir() || link || is_free(path)).then_some(())
    });
    let deleted = match free {
        Some(()) => fs::remove_dir_all(&aside),
        None => Err(io::ErrorKind::ResourceBusy.into()),
    };
    deleted.inspect_err(|_| {
        let _ = rename(&aside, path);
    })
}

/// Whether something is running from a file or folder or has it open, or it
/// cannot be known. Windows would move it to the Recycle Bin all the same.
#[cfg(windows)]
pub(crate) fn is_in_use(path: &Path) -> bool {
    use windows::Win32::Foundation::ERROR_SHARING_VIOLATION;
    let look = |path: &Path, meta: &Metadata| {
        let open = !meta.is_dir()
            && !meta.file_type().is_symlink()
            && open_to_write(path).is_err_and(|e| {
                // Others, such as a read-only file, are not a problem.
                e.raw_os_error() == Some(ERROR_SHARING_VIOLATION.0 as i32)
            });
        (!open).then_some(())
    };
    let Ok(meta) = fs::symlink_metadata(path) else {
        return true;
    };
    let inside = || match meta.is_dir() {
        true => for_each_inside(path, look),
        false => Some(()),
    };
    look(path, &meta).and_then(|()| inside()).is_none()
}

/// Windows does not let anyone write to a program or library that is running.
/// Opening it changes nothing.
#[cfg(windows)]
fn is_free(path: &Path) -> bool {
    open_to_write(path).is_ok()
}

#[cfg(windows)]
fn open_to_write(path: &Path) -> io::Result<fs::File> {
    use std::os::windows::fs::OpenOptionsExt;
    use windows::Win32::Storage::FileSystem::FILE_FLAG_OPEN_REPARSE_POINT;
    fs::File::options()
        .write(true)
        .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT.0)
        .open(path)
}

#[cfg(not(windows))]
fn is_free(_path: &Path) -> bool {
    true
}

/// `fs::rename` can move folders that are in use; this one never does.
#[cfg(windows)]
fn rename(from: &Path, to: &Path) -> io::Result<()> {
    use windows::core::HSTRING;
    use windows::Win32::Storage::FileSystem::{MoveFileExW, MOVE_FILE_FLAGS};
    let (from, to) = (HSTRING::from(from), HSTRING::from(to));
    // SAFETY: plain call with null-terminated strings that outlive it.
    unsafe { MoveFileExW(&from, &to, MOVE_FILE_FLAGS(0)) }.map_err(io::Error::from)
}

#[cfg(not(windows))]
use std::fs::rename;

/// Finds the real folders and works on them with the right permissions.
#[cfg(windows)]
fn with_targets<T: Send>(
    item: &Item,
    machine: &Machine,
    work: impl FnOnce(&[PathBuf]) -> T + Send,
) -> Result<T, Availability> {
    use crate::user::{known_folder, with_user_rights};
    use windows::Win32::UI::Shell::{FOLDERID_LocalAppData, FOLDERID_Windows};

    let join = |base: &Path, names: &[&str]| names.iter().map(|n| base.join(n)).collect::<Vec<_>>();
    match item.place {
        Place::Windows(names) => {
            let base = known_folder(&FOLDERID_Windows, None).ok_or(Availability::Unreadable)?;
            Ok(work(&join(&base, names)))
        }
        Place::User(names) => {
            let sid = person(machine)?;
            with_user_rights(sid, |token| {
                known_folder(&FOLDERID_LocalAppData, Some(token))
                    .map(|base| work(&join(&base, names)))
            })
            .flatten()
            .ok_or(Availability::NoUser)
        }
        Place::RecycleBin => Err(Availability::Unreadable),
    }
}

#[cfg(windows)]
fn person(machine: &Machine) -> Result<&str, Availability> {
    match &machine.user {
        None => Err(Availability::NoUser),
        Some(_) if !machine.runs_as_user => Err(Availability::OtherAccount),
        Some(sid) => Ok(sid),
    }
}

/// How much the Recycle Bin holds, emptying it if asked.
#[cfg(windows)]
fn recycle_bin(machine: &Machine, empty: bool) -> Result<io::Result<Size>, Availability> {
    use windows::core::PCWSTR;
    use windows::Win32::System::Com::{CoInitializeEx, CoUninitialize, COINIT_APARTMENTTHREADED};
    use windows::Win32::UI::Shell::{
        SHEmptyRecycleBinW, SHQueryRecycleBinW, SHERB_NOCONFIRMATION, SHERB_NOPROGRESSUI,
        SHERB_NOSOUND, SHQUERYRBINFO,
    };

    fn holds() -> io::Result<Size> {
        let mut info = SHQUERYRBINFO {
            cbSize: std::mem::size_of::<SHQUERYRBINFO>() as u32,
            ..Default::default()
        };
        // SAFETY: `info` is a live structure that says its own size.
        unsafe { SHQueryRecycleBinW(PCWSTR::null(), &mut info) }?;
        Ok(Size {
            bytes: info.i64Size.try_into().unwrap_or(0),
            files: info.i64NumItems.try_into().unwrap_or(0),
        })
    }

    person(machine)?;
    // The shell wants COM, so it gets a thread of its own.
    let result = std::thread::spawn(move || {
        // SAFETY: COM is started and stopped once on this new thread.
        let com = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
        let result = holds().and_then(|before| {
            // Emptying an empty bin is an error for Windows.
            if !empty || before.files == 0 {
                return Ok(before);
            }
            let quiet = SHERB_NOCONFIRMATION | SHERB_NOPROGRESSUI | SHERB_NOSOUND;
            // SAFETY: plain call; null means every drive.
            unsafe { SHEmptyRecycleBinW(None, PCWSTR::null(), quiet) }?;
            let after = holds()?;
            Ok(Size {
                bytes: before.bytes.saturating_sub(after.bytes),
                files: before.files.saturating_sub(after.files),
            })
        });
        if com.is_ok() {
            // SAFETY: matches the successful start above.
            unsafe { CoUninitialize() };
        }
        result
    })
    .join();
    Ok(result.unwrap_or_else(|_| Err(io::Error::other("the Recycle Bin did not answer"))))
}

#[cfg(not(windows))]
fn with_targets<T: Send>(
    _item: &Item,
    _machine: &Machine,
    _work: impl FnOnce(&[PathBuf]) -> T + Send,
) -> Result<T, Availability> {
    Err(Availability::WrongWindows)
}

#[cfg(not(windows))]
fn recycle_bin(_machine: &Machine, _empty: bool) -> Result<io::Result<Size>, Availability> {
    Err(Availability::WrongWindows)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A folder of its own for each test, deleted at the end.
    struct Sandbox(PathBuf);

    impl Sandbox {
        fn new(name: &str) -> Self {
            let path =
                std::env::temp_dir().join(format!("winclean-test-{name}-{}", std::process::id()));
            let _ = fs::remove_dir_all(&path);
            fs::create_dir_all(path.join("Temp")).unwrap();
            Self(path)
        }

        fn temp(&self) -> PathBuf {
            self.0.join("Temp")
        }

        fn file(&self, name: &str, bytes: usize) -> PathBuf {
            let path = self.temp().join(name);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(&path, vec![b'x'; bytes]).unwrap();
            path
        }
    }

    impl Drop for Sandbox {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn in_days(days: u64) -> SystemTime {
        SystemTime::now() + Duration::from_secs(days * 24 * 60 * 60)
    }

    #[test]
    fn old_files_go_and_the_folder_stays() {
        let s = Sandbox::new("old");
        s.file("a.tmp", 100);
        s.file(r"setup/deep/b.bin", 50);
        let (size, kept) = clean_target(&s.temp(), in_days(8)).unwrap();
        let all = Size {
            bytes: 150,
            files: 2,
        };
        assert_eq!((size, kept), (all, 0));
        assert_eq!(fs::read_dir(s.temp()).unwrap().count(), 0);
    }

    #[test]
    fn recent_files_stay() {
        let s = Sandbox::new("recent");
        let a = s.file("a.tmp", 1);
        for days in [0, 6] {
            assert_eq!(
                clean_target(&s.temp(), in_days(days)).unwrap(),
                (Size::default(), 0)
            );
        }
        assert!(a.exists());
    }

    /// An installer unpacks files with the date they were made, years ago.
    #[test]
    fn an_old_date_on_a_new_file_is_not_enough() {
        let s = Sandbox::new("unpacked");
        let a = s.file("setup/a.dll", 1);
        let years_ago = SystemTime::now() - Duration::from_secs(3 * 365 * 24 * 60 * 60);
        let file = fs::File::options().write(true).open(&a).unwrap();
        file.set_modified(years_ago).unwrap();
        if file.metadata().unwrap().created().is_ok() {
            clean_target(&s.temp(), SystemTime::now()).unwrap();
            assert!(a.exists());
        }
    }

    #[test]
    fn one_recent_file_keeps_its_whole_folder() {
        let s = Sandbox::new("mixed");
        let old = s.file("app/old.dat", 1);
        let new = s.file("app/sub/new.dat", 1);
        fs::File::options()
            .write(true)
            .open(&new)
            .unwrap()
            .set_modified(in_days(5))
            .unwrap();
        clean_target(&s.temp(), in_days(8)).unwrap();
        assert!(old.exists() && new.exists());
    }

    #[test]
    fn a_place_that_does_not_exist_is_empty() {
        let s = Sandbox::new("missing");
        let nowhere = s.temp().join("nowhere");
        assert!(old_entries(&nowhere, in_days(8)).unwrap().is_empty());
    }

    #[test]
    fn a_place_can_be_a_single_file() {
        let s = Sandbox::new("single");
        let dump = s.file("MEMORY.DMP", 9);
        assert_eq!(clean_target(&dump, in_days(8)).unwrap().0.bytes, 9);
        assert!(!dump.exists());
    }

    #[cfg(unix)]
    #[test]
    fn links_never_lead_outside() {
        use std::os::unix::fs::symlink;
        let s = Sandbox::new("links");
        let precious = s.0.join("precious");
        fs::create_dir(&precious).unwrap();
        fs::write(precious.join("photo.jpg"), "x").unwrap();
        fs::create_dir(s.temp().join("inside")).unwrap();
        symlink(&precious, s.temp().join("top")).unwrap();
        symlink(&precious, s.temp().join("inside/nested")).unwrap();
        clean_target(&s.temp(), in_days(8)).unwrap();
        assert!(precious.join("photo.jpg").exists());
        assert!(!s.temp().join("inside").exists());

        // Nor when the place itself is a link.
        let fake = s.0.join("fake");
        symlink(&precious, &fake).unwrap();
        assert!(old_entries(&fake, in_days(8)).unwrap().is_empty());
    }

    /// Junctions are what a program without permissions can create on Windows.
    #[cfg(windows)]
    #[test]
    fn junctions_never_lead_outside() {
        let s = Sandbox::new("junctions");
        let precious = s.0.join("precious");
        fs::create_dir(&precious).unwrap();
        fs::write(precious.join("photo.jpg"), "x").unwrap();
        fs::create_dir(s.temp().join("inside")).unwrap();
        let junction = |link: PathBuf| {
            let done = std::process::Command::new("cmd")
                .args(["/c", "mklink", "/J"])
                .args([&link, &precious])
                .status()
                .unwrap();
            assert!(done.success());
        };
        junction(s.temp().join("top"));
        junction(s.temp().join("inside").join("nested"));
        let fake = s.0.join("fake");
        junction(fake.clone());
        assert!(old_entries(&fake, in_days(8)).unwrap().is_empty());
        clean_target(&s.temp(), in_days(8)).unwrap();
        assert!(precious.join("photo.jpg").exists());
        assert!(!s.temp().join("inside").exists());
        // Or the sandbox could not be deleted safely at the end.
        fs::remove_dir(s.temp().join("top")).unwrap();
        fs::remove_dir(fake).unwrap();
    }

    #[cfg(windows)]
    #[test]
    fn a_folder_in_use_is_left_whole() {
        let s = Sandbox::new("in-use");
        let open = s.file(r"app\open.dat", 1);
        let other = s.file(r"app\other.dat", 1);
        let handle = fs::File::open(&open).unwrap();
        let (size, kept) = clean_target(&s.temp(), in_days(8)).unwrap();
        assert_eq!((size, kept), (Size::default(), 1));
        assert!(open.exists() && other.exists());
        drop(handle);
        assert_eq!(clean_target(&s.temp(), in_days(8)).unwrap().1, 0);
        assert!(!open.exists());
    }

    /// Some portable programs unpack themselves in Temp and run from there.
    #[cfg(windows)]
    #[test]
    fn a_running_program_keeps_its_folder() {
        let s = Sandbox::new("running");
        let data = s.file(r"app\data.dat", 1);
        let exe = s.temp().join(r"app\ping.exe");
        let windows = std::env::var("SystemRoot").unwrap();
        fs::copy(format!(r"{windows}\System32\PING.EXE"), &exe).unwrap();
        let mut running = std::process::Command::new(&exe)
            .args(["-n", "60", "127.0.0.1"])
            .current_dir(&s.0)
            .stdout(std::process::Stdio::null())
            .spawn()
            .unwrap();
        let result = clean_target(&s.temp(), in_days(8));
        let whole = data.exists() && exe.exists();
        running.kill().unwrap();
        running.wait().unwrap();
        assert_eq!(result.unwrap().1, 1);
        assert!(whole, "a running program lost files");
    }

    #[test]
    fn only_known_ids_and_safe_places() {
        let machine = Machine {
            build: None,
            edition: crate::Edition::Other,
            user: None,
            runs_as_user: false,
        };
        for id in ["", "widgets", r"C:\", "Clean-user-temp"] {
            let result = &clean(&[id.to_owned()], &machine)[0];
            assert_eq!(result.problem, Some(Problem::UnknownSetting));
        }
        let mut ids = std::collections::HashSet::new();
        for item in ITEMS {
            assert!(ids.insert(item.id) && item.id.starts_with("clean-"));
            assert!(crate::catalog::find(item.id).is_none());
            assert!(item
                .source
                .starts_with("https://learn.microsoft.com/en-us/"));
            for t in [item.name, item.about, item.loses] {
                assert!(!t.es.is_empty() && !t.en.is_empty(), "{}", item.id);
            }
            if let Place::User(names) | Place::Windows(names) = item.place {
                for name in names {
                    // One plain name: no way up, no separators, no drive.
                    assert!(!name.is_empty() && !name.contains(['\\', '/', ':', '*', '%']));
                    assert!(!name.contains(".."));
                    // System folders that must never appear here.
                    for keep in ["System32", "SysWOW64", "WinSxS", "SoftwareDistribution"] {
                        assert!(!name.eq_ignore_ascii_case(keep));
                    }
                }
            }
        }
    }
}
