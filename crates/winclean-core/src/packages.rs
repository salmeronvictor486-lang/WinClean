//! Installs and uninstalls Microsoft Store apps for the current user.

use std::io;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reinstall {
    Done,
    /// Windows no longer keeps a copy: the Store page is open instead.
    StoreOpened,
}

/// `family` is always a package family name from the catalog.
pub trait Packages {
    fn is_installed(&self, family: &str) -> io::Result<bool>;
    /// Fails unless the app is really gone afterwards.
    fn remove(&self, family: &str) -> io::Result<()>;
    fn reinstall(&self, family: &str) -> io::Result<Reinstall>;
}

#[cfg(windows)]
pub use real::WindowsPackages;

#[cfg(windows)]
mod real {
    use super::{Packages, Reinstall};
    use std::io;
    use windows::core::{w, Result, HSTRING, PCWSTR};
    use windows::Management::Deployment::{DeploymentOptions, PackageManager};
    use windows::Win32::UI::Shell::ShellExecuteW;
    use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

    /// <https://learn.microsoft.com/en-us/uwp/api/windows.management.deployment.packagemanager>
    pub struct WindowsPackages;

    /// Full names of the installed packages of an app (an empty SID means the
    /// current user).
    fn installed(manager: &PackageManager, family: &str) -> Result<Vec<HSTRING>> {
        manager
            .FindPackagesByUserSecurityIdPackageFamilyName(&HSTRING::new(), &family.into())?
            .into_iter()
            .map(|package| package.Id()?.FullName())
            .collect()
    }

    impl Packages for WindowsPackages {
        fn is_installed(&self, family: &str) -> io::Result<bool> {
            let manager = PackageManager::new()?;
            Ok(!installed(&manager, family)?.is_empty())
        }

        fn remove(&self, family: &str) -> io::Result<()> {
            let manager = PackageManager::new()?;
            for name in installed(&manager, family)? {
                let result = manager.RemovePackageAsync(&name)?.join()?;
                result.ExtendedErrorCode()?.ok()?;
            }
            if self.is_installed(family)? {
                return Err(io::Error::other("the app is still installed"));
            }
            Ok(())
        }

        fn reinstall(&self, family: &str) -> io::Result<Reinstall> {
            if self.is_installed(family)? {
                return Ok(Reinstall::Done);
            }
            // Works offline when Windows still keeps the app for other users.
            let from_disk = || -> Result<()> {
                let manager = PackageManager::new()?;
                manager
                    .RegisterPackageByFamilyNameAndOptionalPackagesAsync(
                        &family.into(),
                        None,
                        DeploymentOptions::None,
                        None,
                        None,
                    )?
                    .join()?;
                Ok(())
            };
            if from_disk().is_ok() && self.is_installed(family)? {
                return Ok(Reinstall::Done);
            }
            let page = HSTRING::from(format!("ms-windows-store://pdp/?PFN={family}"));
            // SAFETY: plain call with null-terminated strings that outlive it.
            let result = unsafe {
                ShellExecuteW(
                    None,
                    w!("open"),
                    &page,
                    PCWSTR::null(),
                    PCWSTR::null(),
                    SW_SHOWNORMAL,
                )
            };
            // Documented: anything above 32 means success.
            if result.0 as usize > 32 {
                Ok(Reinstall::StoreOpened)
            } else {
                Err(io::Error::other("the Store could not be opened"))
            }
        }
    }
}

/// Pretend apps: for tests and for the simulated preview data.
#[derive(Default)]
pub struct MemoryPackages {
    pub installed: std::cell::RefCell<Vec<&'static str>>,
    pub only_from_store: bool,
    pub fails: bool,
}

impl MemoryPackages {
    pub fn with_everything_installed() -> Self {
        use crate::catalog::{Action, CATALOG};
        let apps = CATALOG.iter().filter_map(|s| match s.action {
            Action::App(family) => Some(family),
            Action::Registry(_) => None,
        });
        Self {
            installed: std::cell::RefCell::new(apps.collect()),
            ..Self::default()
        }
    }
}

impl Packages for MemoryPackages {
    fn is_installed(&self, family: &str) -> io::Result<bool> {
        Ok(self.installed.borrow().contains(&family))
    }

    fn remove(&self, family: &str) -> io::Result<()> {
        if self.fails {
            return Err(io::ErrorKind::PermissionDenied.into());
        }
        self.installed.borrow_mut().retain(|f| *f != family);
        Ok(())
    }

    fn reinstall(&self, family: &str) -> io::Result<Reinstall> {
        if self.only_from_store {
            return Ok(Reinstall::StoreOpened);
        }
        let known = Self::with_everything_installed().installed.into_inner();
        let app = known.into_iter().find(|f| *f == family);
        self.installed.borrow_mut().extend(app);
        Ok(Reinstall::Done)
    }
}
