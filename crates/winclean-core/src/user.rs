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
    use windows::Win32::Foundation::{CloseHandle, HANDLE};
    use windows::Win32::Security::{GetTokenInformation, TokenUser, TOKEN_QUERY, TOKEN_USER};
    use windows::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};

    // TOKEN_USER plus the largest SID fit well; u64 gives the right alignment.
    let mut buffer = [0u64; 32];
    let mut returned = 0u32;
    // SAFETY: the buffer is bigger than what Windows writes and its real size
    // is passed along; the SID inside points to that same buffer, still alive.
    unsafe {
        let mut token = HANDLE::default();
        OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token).ok()?;
        let result = GetTokenInformation(
            token,
            TokenUser,
            Some(buffer.as_mut_ptr().cast()),
            std::mem::size_of_val(&buffer) as u32,
            &mut returned,
        );
        let _ = CloseHandle(token);
        result.ok()?;
        sid_text((*buffer.as_ptr().cast::<TOKEN_USER>()).User.Sid)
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
