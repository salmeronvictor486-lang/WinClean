//! What the PC is using right now. Read-only, and shown as plain numbers: they
//! go up and down on their own, so WinClean draws no conclusions from them.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Usage {
    pub memory_used_mb: u64,
    pub memory_total_mb: u64,
    pub processes: u32,
    /// Programs registered in the `Run` keys, including those the user has
    /// switched off in Task Manager.
    pub startup_programs: u32,
}

#[cfg(windows)]
pub fn measure(user: Option<&str>) -> Option<Usage> {
    use windows::Win32::System::ProcessStatus::{GetPerformanceInfo, PERFORMANCE_INFORMATION};
    use winreg::enums::{HKEY_LOCAL_MACHINE, HKEY_USERS};
    use winreg::RegKey;

    let mut info = PERFORMANCE_INFORMATION::default();
    let size = std::mem::size_of_val(&info) as u32;
    // SAFETY: `info` is a live local variable and `size` is its real size.
    unsafe { GetPerformanceInfo(&mut info, size) }.ok()?;
    let megabytes = |pages: usize| (pages as u64 * info.PageSize as u64) >> 20;

    const RUN: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
    const RUN_32: &str = r"Software\WOW6432Node\Microsoft\Windows\CurrentVersion\Run";
    let machine = RegKey::predef(HKEY_LOCAL_MACHINE);
    let mut places = vec![machine.open_subkey(RUN), machine.open_subkey(RUN_32)];
    if let Some(sid) = user {
        places.push(RegKey::predef(HKEY_USERS).open_subkey(format!(r"{sid}\{RUN}")));
    }
    Some(Usage {
        memory_used_mb: megabytes(info.PhysicalTotal - info.PhysicalAvailable),
        memory_total_mb: megabytes(info.PhysicalTotal),
        processes: info.ProcessCount,
        startup_programs: places
            .iter()
            .flatten()
            .filter_map(|key| key.query_info().ok())
            .map(|key| key.values)
            .sum(),
    })
}

#[cfg(not(windows))]
pub fn measure(_user: Option<&str>) -> Option<Usage> {
    None
}
