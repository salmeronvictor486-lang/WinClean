//! How fast the main screen refreshes, and how fast it could. Read-only.

use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Display {
    pub hz: u32,
    /// Fastest rate that Windows offers at the current resolution.
    pub max_hz: u32,
}

/// `None` if the driver does not say, as on many virtual machines.
#[cfg(windows)]
pub fn main_screen() -> Option<Display> {
    use windows::core::PCWSTR;
    use windows::Win32::Graphics::Gdi::{
        EnumDisplaySettingsW, DEVMODEW, ENUM_CURRENT_SETTINGS, ENUM_DISPLAY_SETTINGS_MODE,
    };

    let mode = |which| {
        let mut mode = DEVMODEW {
            dmSize: std::mem::size_of::<DEVMODEW>() as u16,
            ..Default::default()
        };
        // SAFETY: `mode` is a live structure that says its own size.
        unsafe { EnumDisplaySettingsW(PCWSTR::null(), which, &mut mode) }
            .as_bool()
            .then_some(mode)
    };
    let now = mode(ENUM_CURRENT_SETTINGS)?;
    let max_hz = (0..)
        .map_while(|i| mode(ENUM_DISPLAY_SETTINGS_MODE(i)))
        .filter(|m| m.dmPelsWidth == now.dmPelsWidth && m.dmPelsHeight == now.dmPelsHeight)
        .map(|m| m.dmDisplayFrequency)
        .max()?;
    // 0 and 1 mean "whatever the hardware uses".
    (now.dmDisplayFrequency > 1).then_some(Display {
        hz: now.dmDisplayFrequency,
        max_hz: max_hz.max(now.dmDisplayFrequency),
    })
}

#[cfg(not(windows))]
pub fn main_screen() -> Option<Display> {
    None
}
