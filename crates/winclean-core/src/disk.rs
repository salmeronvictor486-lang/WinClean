//! Free space on the drive that has Windows. Read-only.

use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Disk {
    pub free_bytes: u64,
    pub total_bytes: u64,
}

#[cfg(windows)]
pub fn system_drive() -> Option<Disk> {
    use windows::core::HSTRING;
    use windows::Win32::Storage::FileSystem::GetDiskFreeSpaceExW;
    use windows::Win32::UI::Shell::FOLDERID_Windows;

    let windows = crate::user::known_folder(&FOLDERID_Windows, None)?;
    let mut disk = Disk {
        free_bytes: 0,
        total_bytes: 0,
    };
    // SAFETY: the path outlives the call and both pointers are live variables.
    unsafe {
        GetDiskFreeSpaceExW(
            &HSTRING::from(windows.as_path()),
            Some(&mut disk.free_bytes),
            Some(&mut disk.total_bytes),
            None,
        )
    }
    .ok()?;
    (disk.total_bytes > 0).then_some(disk)
}

#[cfg(not(windows))]
pub fn system_drive() -> Option<Disk> {
    None
}
