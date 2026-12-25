//! Windows power plans, by GUID in lowercase text and without braces.

use crate::catalog::{BALANCED, HIGH_PERFORMANCE};
use std::io;

/// Name of the saved plan inside a backup.
pub const SAVED_AS: &str = "ActivePowerScheme";

pub trait PowerPlans {
    fn active(&self) -> io::Result<String>;
    /// PCs with Modern Standby, like most new laptops, only have "Balanced".
    fn exists(&self, plan: &str) -> io::Result<bool>;
    fn activate(&self, plan: &str) -> io::Result<()>;
}

pub fn is_guid(text: &str) -> bool {
    text.len() == 36
        && text.bytes().enumerate().all(|(i, b)| match i {
            8 | 13 | 18 | 23 => b == b'-',
            _ => b.is_ascii_digit() || (b'a'..=b'f').contains(&b),
        })
}

#[cfg(windows)]
pub use real::WindowsPowerPlans;

#[cfg(windows)]
mod real {
    use super::{is_guid, PowerPlans};
    use std::io;
    use windows::core::GUID;
    use windows::Win32::Foundation::{LocalFree, HLOCAL};
    use windows::Win32::System::Power::{
        PowerEnumerate, PowerGetActiveScheme, PowerSetActiveScheme, ACCESS_SCHEME,
    };

    /// <https://learn.microsoft.com/en-us/windows/win32/power/managing-power-schemes>
    pub struct WindowsPowerPlans;

    fn text(guid: &GUID) -> String {
        let n = format!("{:032x}", guid.to_u128());
        [&n[..8], &n[8..12], &n[12..16], &n[16..20], &n[20..]].join("-")
    }

    fn guid(plan: &str) -> io::Result<GUID> {
        let invalid = || io::Error::other("not a power plan");
        if !is_guid(plan) {
            return Err(invalid());
        }
        u128::from_str_radix(&plan.replace('-', ""), 16)
            .map(GUID::from_u128)
            .map_err(|_| invalid())
    }

    impl PowerPlans for WindowsPowerPlans {
        fn active(&self) -> io::Result<String> {
            let mut found: *mut GUID = std::ptr::null_mut();
            // SAFETY: on success Windows returns a GUID that we copy and then
            // free exactly once, as its documentation asks.
            unsafe {
                PowerGetActiveScheme(None, &mut found).ok()?;
                let plan = text(&*found);
                LocalFree(Some(HLOCAL(found.cast())));
                Ok(plan)
            }
        }

        fn exists(&self, plan: &str) -> io::Result<bool> {
            let wanted = guid(plan)?;
            // Far more than any PC has: only a limit for the loop.
            for index in 0..256 {
                let mut found = GUID::zeroed();
                let mut size = std::mem::size_of::<GUID>() as u32;
                // SAFETY: `found` is a live GUID and `size` is its real size.
                let result = unsafe {
                    PowerEnumerate(
                        None,
                        None,
                        None,
                        ACCESS_SCHEME,
                        index,
                        Some(std::ptr::from_mut(&mut found).cast()),
                        &mut size,
                    )
                };
                if result.is_err() {
                    break; // No more plans.
                }
                if found == wanted {
                    return Ok(true);
                }
            }
            Ok(false)
        }

        fn activate(&self, plan: &str) -> io::Result<()> {
            let wanted = guid(plan)?;
            // SAFETY: plain call with a live GUID.
            unsafe { PowerSetActiveScheme(None, Some(&wanted)) }.ok()?;
            if self.active()? != plan {
                return Err(io::Error::other("the power plan did not change"));
            }
            Ok(())
        }
    }
}

/// Pretend plans: for tests and for the simulated preview data.
pub struct MemoryPowerPlans {
    pub active: std::cell::RefCell<String>,
    pub plans: Vec<&'static str>,
    pub fails: bool,
}

impl Default for MemoryPowerPlans {
    fn default() -> Self {
        Self {
            active: BALANCED.to_owned().into(),
            plans: vec![BALANCED, HIGH_PERFORMANCE],
            fails: false,
        }
    }
}

impl PowerPlans for MemoryPowerPlans {
    fn active(&self) -> io::Result<String> {
        Ok(self.active.borrow().clone())
    }

    fn exists(&self, plan: &str) -> io::Result<bool> {
        Ok(self.plans.contains(&plan))
    }

    fn activate(&self, plan: &str) -> io::Result<()> {
        if self.fails || !self.plans.contains(&plan) {
            return Err(io::ErrorKind::PermissionDenied.into());
        }
        *self.active.borrow_mut() = plan.to_owned();
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_plain_guids_are_accepted() {
        assert!(is_guid(BALANCED));
        for bad in [
            "",
            "381b4222",
            "{381b4222-f694-41f0-9685-ff5bb260df2e}",
            "381B4222-F694-41F0-9685-FF5BB260DF2E",
            "381b4222xf694-41f0-9685-ff5bb260df2e",
        ] {
            assert!(!is_guid(bad), "{bad}");
        }
    }

    #[cfg(windows)]
    #[test]
    fn reads_the_real_plan_on_windows() {
        let plan = WindowsPowerPlans.active().unwrap();
        assert!(is_guid(&plan), "{plan}");
        assert!(WindowsPowerPlans.exists(&plan).unwrap());
        assert!(!WindowsPowerPlans
            .exists("00000000-0000-0000-0000-000000000001")
            .unwrap());
    }
}
