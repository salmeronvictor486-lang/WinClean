//! Which program the window that the user opens belongs to. Only looks.
#![cfg(windows)]

use crate::programs::{file_name, inside, parent, system_folder};
use std::path::PathBuf;
use std::time::{Duration, Instant};
use windows::core::{BOOL, PWSTR};
use windows::Win32::Foundation::{CloseHandle, HWND, LPARAM};
use windows::Win32::System::Threading::{
    OpenProcess, QueryFullProcessImageNameW, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION,
};
use windows::Win32::UI::WindowsAndMessaging::{
    EnumChildWindows, GetForegroundWindow, GetWindowThreadProcessId,
};

const PATIENCE: Duration = Duration::from_secs(20);

/// The file behind the next window that is neither of WinClean nor of Windows.
pub fn wait_for_another() -> Option<PathBuf> {
    let start = Instant::now();
    let windows = parent(&system_folder())?;
    while start.elapsed() < PATIENCE {
        // SAFETY: takes nothing. It can give no window at all.
        let window = unsafe { GetForegroundWindow() };
        let mut process = process_of(window);
        let mut file = file_of(process);
        // Windows shows many Store apps inside a window of its own.
        if file
            .as_ref()
            .is_some_and(|f| file_name(f).eq_ignore_ascii_case("ApplicationFrameHost.exe"))
        {
            process = guest(window, process);
            file = file_of(process);
        }
        if process != std::process::id() {
            if let Some(file) = file.filter(|f| !inside(f, &windows)) {
                return Some(file);
            }
        }
        std::thread::sleep(Duration::from_millis(150));
    }
    None
}

fn process_of(window: HWND) -> u32 {
    let mut process = 0;
    // SAFETY: a window that no longer exists only makes it fail.
    unsafe { GetWindowThreadProcessId(window, Some(&mut process)) };
    process
}

/// The first process inside a window that is not its owner.
fn guest(window: HWND, owner: u32) -> u32 {
    unsafe extern "system" fn look(child: HWND, found: LPARAM) -> BOOL {
        // SAFETY: `found` is the pair below, alive during the whole call.
        let (owner, guest) = unsafe { &mut *(found.0 as *mut (u32, u32)) };
        let process = process_of(child);
        if process != 0 && process != *owner {
            *guest = process;
        }
        (*guest == 0).into()
    }
    let mut found = (owner, 0u32);
    // SAFETY: `look` only runs during this call.
    unsafe {
        let _ = EnumChildWindows(Some(window), Some(look), LPARAM(&raw mut found as isize));
    }
    found.1
}

fn file_of(process: u32) -> Option<PathBuf> {
    if process == 0 {
        return None;
    }
    let mut buffer = [0u16; 1024];
    let mut length = buffer.len() as u32;
    // SAFETY: the handle is closed once and the buffer says its own size.
    unsafe {
        let handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, process).ok()?;
        let result = QueryFullProcessImageNameW(
            handle,
            PROCESS_NAME_WIN32,
            PWSTR(buffer.as_mut_ptr()),
            &mut length,
        );
        let _ = CloseHandle(handle);
        result.ok()?;
    }
    Some(String::from_utf16_lossy(&buffer[..length as usize]).into())
}
