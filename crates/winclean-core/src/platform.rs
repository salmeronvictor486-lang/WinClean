//! Facts about the running Windows. Everything here is read-only.

use serde::Serialize;

/// Oldest Windows 10 build we aim to support (version 2004, May 2020).
const MIN_WINDOWS10_BUILD: u32 = 19041;
/// First Windows 11 build (21H2). Windows 11 builds start at 22000.
const FIRST_WINDOWS11_BUILD: u32 = 22000;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum WindowsGeneration {
    Windows10,
    Windows11,
    /// Not Windows, too old, or the build could not be read.
    Unsupported,
}

impl WindowsGeneration {
    /// Classifies a Windows build number. `None` means "unknown".
    pub fn from_build(build: Option<u32>) -> Self {
        match build {
            Some(b) if b >= FIRST_WINDOWS11_BUILD => Self::Windows11,
            Some(b) if b >= MIN_WINDOWS10_BUILD => Self::Windows10,
            _ => Self::Unsupported,
        }
    }
}

/// Microsoft documents most policies for Pro, Enterprise and Education only.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Edition {
    Home,
    ProOrHigher,
    /// Windows Server, or an edition we do not know.
    Other,
}

impl Edition {
    /// Classifies the `EditionID` that Windows keeps in the registry.
    pub fn from_id(id: &str) -> Self {
        let is = |names: &[&str]| names.iter().any(|n| id.starts_with(n));
        if is(&["Core"]) {
            Self::Home
        } else if is(&["Professional", "Enterprise", "Education", "IoTEnterprise"]) {
            Self::ProOrHigher
        } else {
            Self::Other
        }
    }
}

#[cfg(windows)]
fn windows_info(name: &str) -> Option<String> {
    winreg::RegKey::predef(winreg::enums::HKEY_LOCAL_MACHINE)
        .open_subkey(r"SOFTWARE\Microsoft\Windows NT\CurrentVersion")
        .and_then(|key| key.get_value(name))
        .ok()
}

#[cfg(not(windows))]
fn windows_info(_name: &str) -> Option<String> {
    None
}

/// Windows build number (e.g. `22631`), or `None` if not on Windows / unreadable.
pub fn current_build() -> Option<u32> {
    windows_info("CurrentBuildNumber")?.trim().parse().ok()
}

pub fn current_edition() -> Edition {
    windows_info("EditionID").map_or(Edition::Other, |id| Edition::from_id(&id))
}

/// `true` if this process runs with an elevated (administrator) token.
#[cfg(windows)]
pub fn is_elevated() -> bool {
    use windows::Win32::Foundation::{CloseHandle, HANDLE};
    use windows::Win32::Security::{
        GetTokenInformation, TokenElevation, TOKEN_ELEVATION, TOKEN_QUERY,
    };
    use windows::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};

    // SAFETY: plain Win32 calls; every pointer passed points to a live local
    // variable and the token handle is closed before returning.
    unsafe {
        let mut token = HANDLE::default();
        if OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token).is_err() {
            return false;
        }
        let mut elevation = TOKEN_ELEVATION::default();
        let mut returned = 0u32;
        let result = GetTokenInformation(
            token,
            TokenElevation,
            Some(std::ptr::from_mut(&mut elevation).cast()),
            std::mem::size_of::<TOKEN_ELEVATION>() as u32,
            &mut returned,
        );
        let _ = CloseHandle(token);
        result.is_ok() && elevation.TokenIsElevated != 0
    }
}

#[cfg(not(windows))]
pub fn is_elevated() -> bool {
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_builds() {
        use WindowsGeneration::*;
        assert_eq!(WindowsGeneration::from_build(None), Unsupported);
        assert_eq!(WindowsGeneration::from_build(Some(10240)), Unsupported); // 1507
        assert_eq!(WindowsGeneration::from_build(Some(19041)), Windows10);
        assert_eq!(WindowsGeneration::from_build(Some(19045)), Windows10); // 22H2
        assert_eq!(WindowsGeneration::from_build(Some(21999)), Windows10);
        assert_eq!(WindowsGeneration::from_build(Some(22000)), Windows11);
        assert_eq!(WindowsGeneration::from_build(Some(26100)), Windows11); // 24H2
    }

    #[test]
    fn classifies_editions() {
        for id in ["Core", "CoreN", "CoreSingleLanguage", "CoreCountrySpecific"] {
            assert_eq!(Edition::from_id(id), Edition::Home);
        }
        for id in ["Professional", "ProfessionalWorkstation", "EnterpriseS"] {
            assert_eq!(Edition::from_id(id), Edition::ProOrHigher);
        }
        for id in ["ServerDatacenter", ""] {
            assert_eq!(Edition::from_id(id), Edition::Other);
        }
    }

    /// Runs against the real registry of the CI machine.
    #[cfg(windows)]
    #[test]
    fn reads_the_real_build_on_windows() {
        let build = current_build().expect("CurrentBuildNumber should be readable");
        assert!(build >= MIN_WINDOWS10_BUILD, "unexpected build {build}");
    }
}
