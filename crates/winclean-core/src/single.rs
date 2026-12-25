//! Only one WinClean at a time, so that two windows never change the PC at once.

/// `false`: another WinClean is already open, and it is now in front.
#[cfg(windows)]
pub fn only_one() -> bool {
    use windows::core::w;
    use windows::Win32::Foundation::{GetLastError, ERROR_ACCESS_DENIED, ERROR_ALREADY_EXISTS};
    use windows::Win32::System::Threading::CreateMutexW;
    use windows::Win32::UI::WindowsAndMessaging::{
        FindWindowW, SetForegroundWindow, ShowWindow, SW_RESTORE,
    };

    // SAFETY: plain calls with constant strings. The mutex handle is left open
    // on purpose: Windows closes it when WinClean ends.
    unsafe {
        let mutex = CreateMutexW(None, false, w!(r"Local\WinClean.app"));
        let taken = match &mutex {
            Ok(_) => GetLastError() == ERROR_ALREADY_EXISTS,
            Err(error) => error.code() == ERROR_ACCESS_DENIED.to_hresult(),
        };
        if !taken {
            return true;
        }
        // Another program could take the name to stop WinClean from opening, so
        // what counts is a real window. Its class is the one Tauri uses.
        match FindWindowW(w!("Tauri Window"), w!("WinClean")) {
            Ok(window) if !window.is_invalid() => {
                let _ = ShowWindow(window, SW_RESTORE);
                let _ = SetForegroundWindow(window);
                false
            }
            _ => true,
        }
    }
}

#[cfg(not(windows))]
pub fn only_one() -> bool {
    true
}
