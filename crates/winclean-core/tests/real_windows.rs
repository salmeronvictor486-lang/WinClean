//! Applies and undoes every setting on the real registry.
//!
//! It changes the PC it runs on, so it is ignored by default. CI runs it on a
//! throwaway machine:
//!   cargo test -p winclean-core --test real_windows -- --ignored
#![cfg(windows)]

use std::process::Command;
use winclean_core::catalog::{Scope, CATALOG};
use winclean_core::{apply, settings, undo};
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
    let usable: Vec<_> = settings()
        .into_iter()
        .filter(|s| !s.is_blocked && !s.can_undo)
        .inspect(|s| println!("{}: {:?}", s.id, s.availability))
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
        for v in s.values {
            let found = reg_query(&format!(r"{root}\{}", v.key), v.name)
                .unwrap_or_else(|| panic!("{} is missing", v.name));
            assert!(
                found.contains("REG_DWORD") && found.ends_with(&format!("0x{:x}", v.blocked)),
                "{found}"
            );
        }
    }

    for o in undo(&usable) {
        assert!(o.changed && o.problem.is_none(), "undo {o:?}");
    }
    assert_eq!(everything(&user), before);
}
