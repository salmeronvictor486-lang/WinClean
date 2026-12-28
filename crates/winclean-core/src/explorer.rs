//! What WinClean asks of the Windows shell: to open something with the user's
//! own rights, to send things to the Recycle Bin and to read shortcuts.
#![cfg(windows)]

use std::io;
use std::path::{Path, PathBuf};
use windows::core::{Interface, BSTR, HSTRING};
use windows::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, CoUninitialize, IDispatch, IPersistFile, IServiceProvider,
    CLSCTX_ALL, CLSCTX_INPROC_SERVER, CLSCTX_LOCAL_SERVER, COINIT_APARTMENTTHREADED, STGM_READ,
};

/// COM, for the thread that creates it.
pub(crate) struct Com;

impl Com {
    pub(crate) fn start() -> io::Result<Self> {
        // SAFETY: stopped once, in `drop`, on the same thread.
        unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) }
            .ok()
            .map_err(io::Error::from)?;
        Ok(Self)
    }
}

impl Drop for Com {
    fn drop(&mut self) {
        // SAFETY: matches the successful start.
        unsafe { CoUninitialize() };
    }
}

/// The desktop opens the program, so it has the rights of the desktop's user and
/// not those of WinClean. Same way as Microsoft's "Execute In Explorer" sample:
/// <https://github.com/microsoft/Windows-classic-samples/tree/main/Samples/Win7Samples/winui/shell/appplatform/ExecInExplorer>
pub fn open_as_user(program: &Path, arguments: &str) -> io::Result<()> {
    use windows::Win32::System::Variant::VARIANT;
    use windows::Win32::UI::Shell::{
        IShellBrowser, IShellDispatch2, IShellFolderViewDual, IShellWindows, SID_STopLevelBrowser,
        ShellWindows, SVGIO_BACKGROUND, SWC_DESKTOP, SWFO_NEEDDISPATCH,
    };
    use windows::Win32::UI::WindowsAndMessaging::{
        AllowSetForegroundWindow, ASFW_ANY, SW_SHOWNORMAL,
    };

    let file = program.to_string_lossy().into_owned();
    let arguments = arguments.to_owned();
    let folder = crate::programs::parent(program).unwrap_or_default();
    // A thread of its own, because the shell wants COM.
    std::thread::spawn(move || {
        let _com = Com::start()?;
        // SAFETY: plain COM calls; everything passed lives until they return.
        unsafe {
            let windows: IShellWindows =
                CoCreateInstance(&ShellWindows, None, CLSCTX_LOCAL_SERVER)?;
            let (place, empty) = (VARIANT::from(0i32), VARIANT::default());
            let mut window = 0;
            let desktop = windows.FindWindowSW(
                &place,
                &empty,
                SWC_DESKTOP,
                &mut window,
                SWFO_NEEDDISPATCH,
            )?;
            let browser: IShellBrowser = desktop
                .cast::<IServiceProvider>()?
                .QueryService(&SID_STopLevelBrowser)?;
            // The desktop only answers to its general interface.
            let view: IDispatch = browser
                .QueryActiveShellView()?
                .GetItemObject(SVGIO_BACKGROUND)?;
            let view: IShellFolderViewDual = view.cast()?;
            let shell: IShellDispatch2 = view.Application()?.cast()?;
            // Or the uninstaller could stay hidden behind WinClean.
            let _ = AllowSetForegroundWindow(ASFW_ANY);
            shell.ShellExecute(
                &BSTR::from(file.as_str()),
                &VARIANT::from(arguments.as_str()),
                &VARIANT::from(folder.to_string_lossy().as_ref()),
                &VARIANT::from("open"),
                &VARIANT::from(SW_SHOWNORMAL.0),
            )?;
        }
        Ok(())
    })
    .join()
    .unwrap_or_else(|_| Err(io::Error::other("the desktop did not answer")))
}

/// Sends one file or folder to the Recycle Bin with the rights of this thread.
/// If it does not fit there, Windows asks the user before deleting it.
pub fn recycle(path: &Path) -> io::Result<()> {
    use windows::Win32::UI::Shell::{
        FileOperation, IFileOperation, IShellItem, SHCreateItemFromParsingName, FOFX_EARLYFAILURE,
        FOFX_RECYCLEONDELETE, FOF_NOCONFIRMATION, FOF_NOERRORUI, FOF_SILENT, FOF_WANTNUKEWARNING,
    };

    let _com = Com::start()?;
    // SAFETY: plain COM calls; everything passed lives until they return.
    unsafe {
        let work: IFileOperation = CoCreateInstance(&FileOperation, None, CLSCTX_ALL)?;
        work.SetOperationFlags(
            FOFX_RECYCLEONDELETE
                | FOFX_EARLYFAILURE
                | FOF_WANTNUKEWARNING
                | FOF_NOCONFIRMATION
                | FOF_NOERRORUI
                | FOF_SILENT,
        )?;
        let item: IShellItem = SHCreateItemFromParsingName(&HSTRING::from(path), None)?;
        work.DeleteItem(&item, None)?;
        work.PerformOperations()?;
    }
    // Windows can say that it went well and leave it there.
    match std::fs::symlink_metadata(path) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
        _ => Err(io::ErrorKind::ResourceBusy.into()),
    }
}

/// What each shortcut opens. Those that open no file are left out.
pub fn shortcut_targets(shortcuts: Vec<PathBuf>) -> Vec<(PathBuf, PathBuf)> {
    use windows::Win32::UI::Shell::{IShellLinkW, ShellLink, SLGP_RAWPATH};

    let Ok(_com) = Com::start() else {
        return Vec::new();
    };
    let target = |shortcut: &Path| -> windows::core::Result<PathBuf> {
        let mut path = [0u16; 1024];
        // SAFETY: plain COM calls; the buffer says its own size.
        unsafe {
            let link: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)?;
            link.cast::<IPersistFile>()?
                .Load(&HSTRING::from(shortcut), STGM_READ)?;
            link.GetPath(&mut path, std::ptr::null_mut(), SLGP_RAWPATH.0 as u32)?;
        }
        let length = path.iter().position(|c| *c == 0).unwrap_or(0);
        Ok(String::from_utf16_lossy(&path[..length]).into())
    };
    shortcuts
        .into_iter()
        .filter_map(|shortcut| {
            let target = target(&shortcut).ok()?;
            (!target.as_os_str().is_empty()).then_some((shortcut, target))
        })
        .collect()
}
