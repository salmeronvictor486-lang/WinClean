//! Applies and undoes every setting on the real registry.
//!
//! It changes the PC it runs on, so it is ignored by default. CI runs it on a
//! throwaway machine:
//!   cargo test -p winclean-core --test real_windows -- --ignored
#![cfg(windows)]

use std::process::Command;
use winclean_core::catalog::{Action, Scope, CATALOG};
use winclean_core::packages::{Packages, WindowsPackages};
use winclean_core::{apply, overview, undo};
use winreg::enums::{HKEY_LOCAL_MACHINE, HKEY_USERS};
use winreg::RegKey;

/// Asks `reg.exe` instead of our own code.
fn reg_query(place: &str, name: &str) -> Option<String> {
    let output = Command::new("reg")
        .args(["query", place, "/v", name, "/reg:64"])
        .output()
        .expect("reg.exe should run");
    output
        .status
        .success()
        .then(|| String::from_utf8_lossy(&output.stdout).trim().to_owned())
}

/// Every key and value under the places the catalog touches.
fn everything(user: &str) -> Vec<String> {
    fn walk(key: &RegKey, path: &str, out: &mut Vec<String>) {
        out.push(path.to_owned());
        for (name, value) in key.enum_values().flatten() {
            // The history stays on purpose after undoing.
            if path == r"SOFTWARE\WinClean" && name == "History" {
                continue;
            }
            out.push(format!("{path} | {name} = {value:?}"));
        }
        for name in key.enum_keys().flatten() {
            if let Ok(child) = key.open_subkey(&name) {
                walk(&child, &format!(r"{path}\{name}"), out);
            }
        }
    }
    let mut out = Vec::new();
    let machine = RegKey::predef(HKEY_LOCAL_MACHINE);
    let users = RegKey::predef(HKEY_USERS);
    for (root, path) in [
        (&machine, r"SOFTWARE\Policies".to_owned()),
        (
            &machine,
            r"SOFTWARE\Microsoft\Windows\CurrentVersion\Policies".to_owned(),
        ),
        (&machine, r"SOFTWARE\WinClean".to_owned()),
        (&users, format!(r"{user}\Software\Policies")),
    ] {
        if let Ok(key) = root.open_subkey(&path) {
            walk(&key, &path, &mut out);
        }
    }
    out.retain(|line| line != r"SOFTWARE\WinClean");
    out.sort();
    out
}

#[test]
#[ignore = "changes the settings of this PC"]
fn every_setting_applies_and_undo_leaves_the_registry_identical() {
    let whoami = Command::new("whoami")
        .args(["/user", "/fo", "csv", "/nh"])
        .output()
        .expect("whoami should run");
    let whoami = String::from_utf8_lossy(&whoami.stdout).into_owned();
    let user = whoami.trim().rsplit('"').nth(1).expect("a SID").to_owned();

    let before = everything(&user);
    let start = overview();
    let now = start.now.expect("measurements");
    println!("{now:?}");
    assert!(now.processes > 10 && now.memory_used_mb > 100);
    assert!(now.memory_used_mb < now.memory_total_mb);
    let is_app = |id: &str| {
        let setting = CATALOG.iter().find(|s| s.id == id).unwrap();
        matches!(setting.action, Action::App(_))
    };
    let usable: Vec<_> = start
        .settings
        .into_iter()
        .filter(|s| !s.is_blocked && !s.can_undo)
        .inspect(|s| println!("{}: {:?}", s.id, s.availability))
        // Undoing an app can need the Store, which this machine does not have.
        .filter(|s| !is_app(s.id))
        .map(|s| s.id.to_owned())
        .collect();
    assert!(usable.len() >= 8, "too few settings to test: {usable:?}");

    for o in apply(&usable) {
        assert!(o.changed && o.problem.is_none(), "apply {o:?}");
    }
    for s in CATALOG
        .iter()
        .filter(|s| usable.iter().any(|id| id == s.id))
    {
        let root = match s.scope {
            Scope::Machine => "HKLM".to_owned(),
            Scope::User => format!(r"HKU\{user}"),
        };
        for v in s.values() {
            let found = reg_query(&format!(r"{root}\{}", v.key), v.name)
                .unwrap_or_else(|| panic!("{} is missing", v.name));
            assert!(
                found.contains("REG_DWORD") && found.ends_with(&format!("0x{:x}", v.blocked)),
                "{found}"
            );
        }
    }

    let after = overview();
    assert!(after.before.is_some());
    assert_eq!(after.history.len(), usable.len());

    for o in undo(&usable) {
        assert!(o.changed && o.problem.is_none(), "undo {o:?}");
    }
    assert_eq!(everything(&user), before);
    assert!(overview().before.is_none());
}

/// CI registers a small test app first and gives its family name here.
#[test]
#[ignore = "uninstalls an app"]
fn an_installed_app_is_found_and_removed() {
    let family = std::env::var("WINCLEAN_TEST_APP").expect("WINCLEAN_TEST_APP");
    assert!(WindowsPackages.is_installed(&family).unwrap());
    WindowsPackages.remove(&family).unwrap();
    assert!(!WindowsPackages.is_installed(&family).unwrap());
    assert!(!WindowsPackages
        .is_installed("No.Such_8wekyb3d8bbwe")
        .unwrap());
}
