//! Scheduled tasks and services that programs leave: Windows goes on trying to
//! start something that no longer exists.
#![cfg(windows)]

use crate::explorer::Com;
use crate::programs::expand;
use std::io;
use std::path::{Path, PathBuf};
use windows::core::{Interface, BSTR, HSTRING, PCWSTR};
use windows::Win32::System::Com::{CoCreateInstance, CLSCTX_INPROC_SERVER};
use windows::Win32::System::Services::{
    CloseServiceHandle, ControlService, DeleteService, OpenSCManagerW, OpenServiceW,
    QueryServiceStatus, SC_MANAGER_CONNECT, SERVICE_CONTROL_STOP, SERVICE_QUERY_STATUS,
    SERVICE_STATUS, SERVICE_STOP, SERVICE_STOPPED,
};
use windows::Win32::System::TaskScheduler::{
    IExecAction, IRegisteredTask, ITaskFolder, ITaskService, TaskScheduler, TASK_CREATE,
    TASK_ENUM_HIDDEN, TASK_LOGON_NONE, TASK_LOGON_PASSWORD, TASK_LOGON_S4U,
};
use windows::Win32::System::Variant::VARIANT;

/// The tasks of Windows itself.
const WINDOWS: &str = r"\Microsoft";

fn text(from: &BSTR) -> String {
    String::from_utf16_lossy(from)
}

/// Runs on a thread of its own, because the scheduler wants COM.
fn with_tasks<T: Send>(
    work: impl FnOnce(&ITaskFolder) -> windows::core::Result<T> + Send,
) -> io::Result<T> {
    std::thread::scope(|s| {
        s.spawn(|| {
            let _com = Com::start()?;
            let nothing = VARIANT::default();
            // SAFETY: plain COM calls; everything passed lives until they return.
            let root = unsafe {
                let service: ITaskService =
                    CoCreateInstance(&TaskScheduler, None, CLSCTX_INPROC_SERVER)?;
                service.Connect(&nothing, &nothing, &nothing, &nothing)?;
                service.GetFolder(&BSTR::from(r"\"))?
            };
            Ok(work(&root)?)
        })
        .join()
    })
    .unwrap_or_else(|_| Err(io::Error::other("the scheduler did not answer")))
}

/// Tasks where everything they open is `gone`. Those that keep a password are
/// left out: they could not be brought back.
pub fn dangling(gone: &(dyn Fn(&Path) -> bool + Sync)) -> Vec<String> {
    let look = |task: &IRegisteredTask| -> windows::core::Result<Option<String>> {
        // SAFETY: plain COM calls; what they fill in lives until they return.
        unsafe {
            let definition = task.Definition()?;
            let mut logon = TASK_LOGON_NONE;
            definition.Principal()?.LogonType(&mut logon)?;
            if [TASK_LOGON_PASSWORD, TASK_LOGON_S4U].contains(&logon) {
                return Ok(None);
            }
            let actions = definition.Actions()?;
            let mut count = 0;
            actions.Count(&mut count)?;
            for number in 1..=count {
                let mut path = BSTR::new();
                actions
                    .get_Item(number)?
                    .cast::<IExecAction>()?
                    .Path(&mut path)?;
                let path = expand(&text(&path));
                if !gone(Path::new(path.trim().trim_matches('"'))) {
                    return Ok(None);
                }
            }
            Ok((count > 0).then_some(text(&task.Path()?)))
        }
    };
    // Gives the folders inside. A strange task or folder must not hide the rest.
    let open = |folder: &ITaskFolder, found: &mut Vec<String>| {
        // SAFETY: as above. The lists count from one.
        unsafe {
            let mut inside = Vec::new();
            if text(&folder.Path()?).eq_ignore_ascii_case(WINDOWS) {
                return Ok(inside);
            }
            let tasks = folder.GetTasks(TASK_ENUM_HIDDEN.0)?;
            for number in 1..=tasks.Count()? {
                let task = tasks.get_Item(&VARIANT::from(number));
                found.extend(task.and_then(|t| look(&t)).ok().flatten());
            }
            let folders = folder.GetFolders(0)?;
            for number in 1..=folders.Count()? {
                inside.extend(folders.get_Item(&VARIANT::from(number)));
            }
            windows::core::Result::Ok(inside)
        }
    };
    with_tasks(|root| {
        let mut found = Vec::new();
        let mut pending = vec![root.clone()];
        while let Some(folder) = pending.pop() {
            pending.extend(open(&folder, &mut found).unwrap_or_default());
        }
        Ok(found)
    })
    .unwrap_or_default()
}

/// The whole task as text, to be able to bring it back.
pub fn copy_of(task: &str) -> io::Result<String> {
    // SAFETY: plain COM calls; everything passed lives until they return.
    with_tasks(|root| unsafe { Ok(text(&root.GetTask(&BSTR::from(task))?.Xml()?)) })
}

pub fn delete_task(task: &str) -> io::Result<()> {
    // SAFETY: as above.
    with_tasks(|root| unsafe { root.DeleteTask(&BSTR::from(task), 0) })
}

pub fn exists(task: &str) -> bool {
    // SAFETY: as above.
    with_tasks(|root| unsafe { root.GetTask(&BSTR::from(task)).map(|_| ()) }).is_ok()
}

pub fn create_task(task: &str, copy: &str) -> io::Result<()> {
    let nothing = VARIANT::default;
    // SAFETY: as above.
    with_tasks(|root| unsafe {
        root.RegisterTask(
            &BSTR::from(task),
            &BSTR::from(copy),
            TASK_CREATE.0,
            &nothing(),
            &nothing(),
            TASK_LOGON_NONE,
            &nothing(),
        )
        .map(|_| ())
    })
}

pub const SERVICES: &str = r"SYSTEM\CurrentControlSet\Services";

/// Services whose program is `gone`. Drivers are never looked at.
pub fn dangling_services(gone: &dyn Fn(&Path) -> bool) -> Vec<String> {
    use winreg::enums::HKEY_LOCAL_MACHINE;
    /// Services with a process of their own, or sharing one.
    const PROCESS: u32 = 0x10 | 0x20;

    let system = crate::programs::system_folder();
    let Ok(all) = winreg::RegKey::predef(HKEY_LOCAL_MACHINE).open_subkey(SERVICES) else {
        return Vec::new();
    };
    let program = |name: &str| -> Option<PathBuf> {
        let service = all.open_subkey(name).ok()?;
        let kind: u32 = service.get_value("Type").ok()?;
        let command: String = service.get_value("ImagePath").ok()?;
        let command = expand(&command);
        let found = crate::programs::parse_command(&command, &system, &crate::programs::on_disk)?;
        (kind & PROCESS != 0).then_some(found.program)
    };
    all.enum_keys()
        .flatten()
        .filter(|name| program(name).is_some_and(|p| gone(&p)))
        .collect()
}

/// If it is running, it is stopped first.
pub fn delete_service(name: &str) -> io::Result<()> {
    const DELETE: u32 = 0x0001_0000;
    // SAFETY: each handle is closed once, after its last use.
    unsafe {
        let manager = OpenSCManagerW(PCWSTR::null(), PCWSTR::null(), SC_MANAGER_CONNECT)?;
        let result = OpenServiceW(
            manager,
            &HSTRING::from(name),
            DELETE | SERVICE_STOP | SERVICE_QUERY_STATUS,
        )
        .and_then(|service| {
            let mut status = SERVICE_STATUS::default();
            if ControlService(service, SERVICE_CONTROL_STOP, &mut status).is_ok() {
                for _ in 0..50 {
                    let known = QueryServiceStatus(service, &mut status).is_ok();
                    if !known || status.dwCurrentState == SERVICE_STOPPED {
                        break;
                    }
                    std::thread::sleep(std::time::Duration::from_millis(200));
                }
            }
            let deleted = DeleteService(service);
            let _ = CloseServiceHandle(service);
            deleted
        });
        let _ = CloseServiceHandle(manager);
        Ok(result?)
    }
}
