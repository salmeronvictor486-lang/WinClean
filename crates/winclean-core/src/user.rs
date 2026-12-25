//! Finds the person using the session. When someone else's account accepts the
//! administrator prompt, `HKEY_CURRENT_USER` belongs to that account and not
//! to the person sitting at the PC.

/// SID of the session's user, or `None` if there is any doubt.
#[cfg(windows)]
pub fn session_user_sid() -> Option<String> {
    use windows::Win32::System::RemoteDesktop::{ProcessIdToSessionId, WTSDomainName, WTSUserName};

    let mut session = 0u32;
    // SAFETY: `session` is a live local variable.
    unsafe { ProcessIdToSessionId(std::process::id(), &mut session) }.ok()?;
    let user = session_text(session, WTSUserName)?;
    let domain = session_text(session, WTSDomainName)?;
    let sid = account_sid(&format!(r"{domain}\{user}"))?;

    let loaded = winreg::RegKey::predef(winreg::enums::HKEY_USERS)
        .open_subkey(&sid)
        .is_ok();
    (is_person(&sid) && loaded).then_some(sid)
}

/// SID of the account WinClean runs as (the one that accepted the prompt).
#[cfg(windows)]
pub fn process_user_sid() -> Option<String> {
    use windows::Win32::Security::TOKEN_QUERY;
    use windows::Win32::System::Threading::GetCurrentProcess;

    // SAFETY: this handle is always valid and needs no closing.
    let process = unsafe { GetCurrentProcess() };
    open_token(process, TOKEN_QUERY)?.sid()
}

/// Closes the handle when dropped.
#[cfg(windows)]
struct Owned(windows::Win32::Foundation::HANDLE);

#[cfg(windows)]
impl Drop for Owned {
    fn drop(&mut self) {
        // SAFETY: `self` owns the handle, so it is closed exactly once.
        let _ = unsafe { windows::Win32::Foundation::CloseHandle(self.0) };
    }
}

#[cfg(windows)]
fn open_token(
    process: windows::Win32::Foundation::HANDLE,
    access: windows::Win32::Security::TOKEN_ACCESS_MASK,
) -> Option<Owned> {
    let mut token = windows::Win32::Foundation::HANDLE::default();
    // SAFETY: `token` is a live local variable.
    unsafe { windows::Win32::System::Threading::OpenProcessToken(process, access, &mut token) }
        .ok()?;
    Some(Owned(token))
}

#[cfg(windows)]
impl Owned {
    /// Whose token this is.
    fn sid(&self) -> Option<String> {
        use windows::Win32::Security::{GetTokenInformation, TokenUser, TOKEN_USER};

        // TOKEN_USER plus the largest SID fit well; u64 gives the right alignment.
        let mut buffer = [0u64; 32];
        let mut returned = 0u32;
        // SAFETY: the buffer is bigger than what Windows writes and its real size
        // is passed along; the SID inside points to that same buffer, still alive.
        unsafe {
            GetTokenInformation(
                self.0,
                TokenUser,
                Some(buffer.as_mut_ptr().cast()),
                std::mem::size_of_val(&buffer) as u32,
                &mut returned,
            )
            .ok()?;
            sid_text((*buffer.as_ptr().cast::<TOKEN_USER>()).User.Sid)
        }
    }
}

/// Runs `work` with the rights of the person using the session, never as
/// administrator: any program of theirs can put things in their folders, so
/// that must not get it anything it could not do itself.
///
/// The rights are those of their desktop (the process that owns the shell
/// window). `None` if they cannot be used or the desktop is someone else's.
#[cfg(windows)]
pub fn with_user_rights<T: Send>(
    sid: &str,
    work: impl FnOnce(windows::Win32::Foundation::HANDLE) -> T + Send,
) -> Option<T> {
    use windows::Win32::Security::{
        ImpersonateLoggedOnUser, RevertToSelf, TOKEN_DUPLICATE, TOKEN_IMPERSONATE, TOKEN_QUERY,
    };
    use windows::Win32::System::Threading::{OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION};
    use windows::Win32::UI::WindowsAndMessaging::{GetShellWindow, GetWindowThreadProcessId};

    // A thread of its own, so no other work can ever run with changed rights.
    std::thread::scope(|threads| {
        threads
            .spawn(|| {
                let mut process = 0u32;
                // SAFETY: plain calls; `process` is a live local variable and
                // the new handle gets an owner at once.
                let shell = unsafe {
                    GetWindowThreadProcessId(GetShellWindow(), Some(&mut process));
                    Owned(OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, process).ok()?)
                };
                let token = open_token(shell.0, TOKEN_QUERY | TOKEN_DUPLICATE | TOKEN_IMPERSONATE)?;
                if token.sid()? != sid {
                    return None;
                }
                // SAFETY: the token outlives the call. If it fails nothing runs.
                unsafe { ImpersonateLoggedOnUser(token.0) }.ok()?;
                let result = work(token.0);
                // SAFETY: ends what the call above started; the thread ends here
                // anyway.
                let _ = unsafe { RevertToSelf() };
                Some(result)
            })
            .join()
            .ok()?
    })
}

/// Where Windows says a folder is, for the owner of `token` if given.
#[cfg(windows)]
pub fn known_folder(
    id: &windows::core::GUID,
    token: Option<windows::Win32::Foundation::HANDLE>,
) -> Option<std::path::PathBuf> {
    use windows::Win32::System::Com::CoTaskMemFree;
    use windows::Win32::UI::Shell::{SHGetKnownFolderPath, KF_FLAG_DEFAULT};

    // SAFETY: on success Windows returns a string that we copy and then free
    // exactly once.
    unsafe {
        let text = SHGetKnownFolderPath(id, KF_FLAG_DEFAULT, token).ok()?;
        let path = text.to_string().ok();
        CoTaskMemFree(Some(text.0.cast()));
        path.map(std::path::PathBuf::from)
            .filter(|p| p.is_absolute())
    }
}

/// # Safety
/// `sid` must point to a valid SID.
#[cfg(windows)]
unsafe fn sid_text(sid: windows::Win32::Security::PSID) -> Option<String> {
    use windows::core::PWSTR;
    use windows::Win32::Foundation::{LocalFree, HLOCAL};
    use windows::Win32::Security::Authorization::ConvertSidToStringSidW;

    let mut text = PWSTR::null();
    // SAFETY: the returned string is copied and freed once.
    unsafe {
        ConvertSidToStringSidW(sid, &mut text).ok()?;
        let copy = text.to_string().ok();
        LocalFree(Some(HLOCAL(text.0.cast())));
        copy
    }
}

/// Local and domain accounts, or Microsoft Entra ones. Not services.
#[cfg_attr(not(any(windows, test)), allow(dead_code))]
fn is_person(sid: &str) -> bool {
    ["S-1-5-21-", "S-1-12-1-"]
        .iter()
        .any(|prefix| sid.starts_with(prefix))
}

#[cfg(windows)]
fn session_text(
    session: u32,
    what: windows::Win32::System::RemoteDesktop::WTS_INFO_CLASS,
) -> Option<String> {
    use windows::core::PWSTR;
    use windows::Win32::System::RemoteDesktop::{WTSFreeMemory, WTSQuerySessionInformationW};

    let mut text = PWSTR::null();
    let mut bytes = 0u32;
    // SAFETY: on success Windows returns a null-terminated string that we copy
    // and then free exactly once.
    unsafe {
        WTSQuerySessionInformationW(None, session, what, &mut text, &mut bytes).ok()?;
        let copy = text.to_string().ok();
        WTSFreeMemory(text.0.cast());
        copy.filter(|t| !t.is_empty())
    }
}

#[cfg(windows)]
fn account_sid(account: &str) -> Option<String> {
    use windows::core::{HSTRING, PCWSTR, PWSTR};
    use windows::Win32::Security::{LookupAccountNameW, SidTypeUser, PSID, SID_NAME_USE};

    // 68 bytes is the largest SID and 256 characters the longest domain name.
    // u32 elements give the alignment a SID needs.
    let mut sid = [0u32; 17];
    let mut sid_bytes = std::mem::size_of_val(&sid) as u32;
    let mut domain = [0u16; 256];
    let mut domain_chars = domain.len() as u32;
    let mut kind = SID_NAME_USE::default();
    let account = HSTRING::from(account);
    // SAFETY: the buffers outlive the calls and their sizes are passed along.
    unsafe {
        let psid = PSID(sid.as_mut_ptr().cast());
        LookupAccountNameW(
            PCWSTR::null(),
            &account,
            Some(psid),
            &mut sid_bytes,
            Some(PWSTR(domain.as_mut_ptr())),
            &mut domain_chars,
            &mut kind,
        )
        .ok()?;
        if kind != SidTypeUser {
            return None;
        }
        sid_text(psid)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_people_count_as_users() {
        assert!(is_person("S-1-5-21-1-2-3-1001"));
        assert!(is_person("S-1-12-1-1-2-3-4"));
        assert!(!is_person("S-1-5-18")); // SYSTEM
        assert!(!is_person("S-1-5-32-544")); // Administrators group
        assert!(!is_person(""));
    }
}
