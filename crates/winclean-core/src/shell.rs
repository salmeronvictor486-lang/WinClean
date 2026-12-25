//! Opens pages of Windows itself. Only fixed addresses, never one from the UI.

use serde::Deserialize;

/// Pages of the Settings app that WinClean can point to, from
/// <https://learn.microsoft.com/en-us/windows/apps/develop/launch/launch-settings>.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum SettingsPage {
    Storage,
    Display,
    GameMode,
    StartupApps,
    InstalledApps,
}

impl SettingsPage {
    pub fn address(self) -> &'static str {
        match self {
            Self::Storage => "ms-settings:storagesense",
            Self::Display => "ms-settings:display-advanced",
            Self::GameMode => "ms-settings:gaming-gamemode",
            Self::StartupApps => "ms-settings:startupapps",
            Self::InstalledApps => "ms-settings:appsfeatures",
        }
    }

    /// `false` if Windows could not open it.
    pub fn open(self) -> bool {
        open(self.address())
    }
}

#[cfg(windows)]
pub(crate) fn open(address: &str) -> bool {
    use windows::core::{w, HSTRING, PCWSTR};
    use windows::Win32::UI::Shell::ShellExecuteW;
    use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

    let address = HSTRING::from(address);
    // SAFETY: plain call with null-terminated strings that outlive it.
    let result = unsafe {
        ShellExecuteW(
            None,
            w!("open"),
            &address,
            PCWSTR::null(),
            PCWSTR::null(),
            SW_SHOWNORMAL,
        )
    };
    // Documented: anything above 32 means success.
    result.0 as usize > 32
}

#[cfg(not(windows))]
pub(crate) fn open(_address: &str) -> bool {
    false
}
