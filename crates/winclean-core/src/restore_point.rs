//! Windows restore points.
//!
//! System Restore needs special COM security for the whole process, which could
//! clash with the web view. So WinClean starts itself again with [`FLAG`], and
//! that short-lived copy only creates the restore point.

/// Command line flag of the helper process.
pub const FLAG: &str = "--create-restore-point";

#[cfg_attr(not(windows), allow(dead_code))]
const DISABLED: i32 = 2;

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum RestorePoint {
    /// Created, or Windows kept one from the last 24 hours.
    Ready,
    /// System protection is off on this PC.
    Disabled,
    Failed,
}

/// Creates a restore point and waits for it (it can take a minute or two).
pub fn create() -> RestorePoint {
    use std::time::{Duration, Instant};

    let child =
        std::env::current_exe().and_then(|exe| std::process::Command::new(exe).arg(FLAG).spawn());
    let Ok(mut child) = child else {
        return RestorePoint::Failed;
    };
    let limit = Instant::now() + Duration::from_secs(300);
    while Instant::now() < limit {
        match child.try_wait() {
            Ok(None) => std::thread::sleep(Duration::from_millis(200)),
            Ok(Some(status)) => {
                return match status.code() {
                    Some(0) => RestorePoint::Ready,
                    Some(DISABLED) => RestorePoint::Disabled,
                    _ => RestorePoint::Failed,
                }
            }
            Err(_) => break,
        }
    }
    let _ = child.kill();
    RestorePoint::Failed
}

/// Body of the helper process. Returns its exit code.
#[cfg(not(windows))]
pub fn helper_main() -> i32 {
    1
}

/// Body of the helper process. Returns its exit code.
///
/// Follows <https://learn.microsoft.com/en-us/windows/win32/sr/using-system-restore>.
#[cfg(windows)]
pub fn helper_main() -> i32 {
    use windows::core::{s, w, BOOL};
    use windows::Win32::Foundation::ERROR_SERVICE_DISABLED;
    use windows::Win32::System::LibraryLoader::{
        GetProcAddress, LoadLibraryExW, LOAD_LIBRARY_SEARCH_SYSTEM32,
    };
    use windows::Win32::System::Restore::{
        BEGIN_SYSTEM_CHANGE, END_SYSTEM_CHANGE, MODIFY_SETTINGS, RESTOREPOINTINFOW, STATEMGRSTATUS,
    };

    type SetRestorePoint =
        unsafe extern "system" fn(*const RESTOREPOINTINFOW, *mut STATEMGRSTATUS) -> BOOL;

    if let Err(error) = allow_system_restore_callbacks() {
        eprintln!("COM security: {error}");
        return 1;
    }

    // SAFETY: the function has the documented signature and both structures
    // outlive the calls. Microsoft asks to load it at run time.
    unsafe {
        let Ok(library) = LoadLibraryExW(w!("SrClient.dll"), None, LOAD_LIBRARY_SEARCH_SYSTEM32)
        else {
            return DISABLED; // Windows Server does not have it.
        };
        let Some(function) = GetProcAddress(library, s!("SRSetRestorePointW")) else {
            return DISABLED;
        };
        let set_restore_point: SetRestorePoint = std::mem::transmute(function);

        let mut description = [0u16; 256];
        for (to, from) in description.iter_mut().zip("WinClean".encode_utf16()) {
            *to = from;
        }
        let mut info = RESTOREPOINTINFOW {
            dwEventType: BEGIN_SYSTEM_CHANGE,
            dwRestorePtType: MODIFY_SETTINGS,
            llSequenceNumber: 0,
            szDescription: description,
        };
        let mut status = STATEMGRSTATUS::default();
        if !set_restore_point(&info, &mut status).as_bool() {
            let code = status.nStatus;
            eprintln!("SRSetRestorePointW: {code:?}");
            return if code == ERROR_SERVICE_DISABLED {
                DISABLED
            } else {
                1
            };
        }
        info.dwEventType = END_SYSTEM_CHANGE;
        info.llSequenceNumber = status.llSequenceNumber;
        let _ = set_restore_point(&info, &mut status);
    }
    0
}

/// Lets the system accounts call back into this process.
#[cfg(windows)]
fn allow_system_restore_callbacks() -> windows::core::Result<()> {
    use windows::core::w;
    use windows::Win32::Security::Authorization::{
        ConvertStringSecurityDescriptorToSecurityDescriptorW, SDDL_REVISION_1,
    };
    use windows::Win32::Security::{MakeAbsoluteSD, PSECURITY_DESCRIPTOR, PSID};
    use windows::Win32::System::Com::{
        CoInitializeEx, CoInitializeSecurity, COINIT_MULTITHREADED, EOAC_DISABLE_AAA,
        EOAC_NO_CUSTOM_MARSHAL, EOLE_AUTHENTICATION_CAPABILITIES, RPC_C_AUTHN_LEVEL_PKT_PRIVACY,
        RPC_C_IMP_LEVEL_IDENTIFY,
    };

    // Same access list as Microsoft's example. COM only accepts "absolute"
    // descriptors, hence the conversion into separate buffers (u64 elements
    // give them the alignment they need).
    let mut relative = PSECURITY_DESCRIPTOR::default();
    let mut sizes = [512u32; 5];
    let mut buffers = [[0u64; 64]; 5];
    let [descriptor, dacl, sacl, owner, group] = &mut buffers;
    let [descriptor_size, dacl_size, sacl_size, owner_size, group_size] = &mut sizes;
    // SAFETY: every buffer is as big as the size passed with it and lives until
    // COM has copied the descriptor. `relative` is tiny and this process ends
    // right after, so it is not freed.
    unsafe {
        CoInitializeEx(None, COINIT_MULTITHREADED).ok()?;
        ConvertStringSecurityDescriptorToSecurityDescriptorW(
            w!("O:BAG:BAD:(A;;0x3;;;BA)(A;;0x3;;;LS)(A;;0x3;;;NS)(A;;0x3;;;PS)(A;;0x3;;;SY)"),
            SDDL_REVISION_1,
            &mut relative,
            None,
        )?;
        let absolute = PSECURITY_DESCRIPTOR(descriptor.as_mut_ptr().cast());
        MakeAbsoluteSD(
            relative,
            Some(absolute),
            descriptor_size,
            Some(dacl.as_mut_ptr().cast()),
            dacl_size,
            Some(sacl.as_mut_ptr().cast()),
            sacl_size,
            Some(PSID(owner.as_mut_ptr().cast())),
            owner_size,
            Some(PSID(group.as_mut_ptr().cast())),
            group_size,
        )?;
        CoInitializeSecurity(
            Some(absolute),
            -1,
            None,
            None,
            RPC_C_AUTHN_LEVEL_PKT_PRIVACY,
            RPC_C_IMP_LEVEL_IDENTIFY,
            None,
            EOLE_AUTHENTICATION_CAPABILITIES(EOAC_DISABLE_AAA.0 | EOAC_NO_CUSTOM_MARSHAL.0),
            None,
        )
    }
}
