//! Applies and undoes every setting on the real registry, and really deletes
//! temporary files.
//!
//! It changes the PC it runs on, so it is ignored by default. CI runs it on a
//! throwaway machine:
//!   cargo test -p winclean-core --test real_windows -- --ignored --test-threads 1
#![cfg(windows)]

use std::process::Command;
use std::time::{Duration, SystemTime};
use winclean_core::catalog::{Action, Scope, BALANCED, CATALOG, HIGH_PERFORMANCE};
use winclean_core::journal::Kind;
use winclean_core::leftovers::Kind as Left;
use winclean_core::packages::{Packages, WindowsPackages};
use winclean_core::power::{PowerPlans, WindowsPowerPlans};
use winclean_core::{
    apply, clean, find_leftovers, force_uninstall, open_program_folder, overview, program_icons,
    program_sizes, programs, remove_leftovers, restore_registry, scan_cleanup, switch_startup,
    undo, uninstall, uninstall_finished, update, window_program, Leftover, Pointed, Started,
    UninstallProblem, UpdateProblem,
};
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
            // Windows' own counters and the plan in use, checked separately.
            if path.starts_with(r"SYSTEM\") && !path.ends_with("PowerThrottling") {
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
        (
            &machine,
            r"SYSTEM\CurrentControlSet\Control\Power".to_owned(),
        ),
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
    // Servers already use High performance, so start from another plan.
    WindowsPowerPlans.activate(BALANCED).unwrap();
    let plan = WindowsPowerPlans.active().unwrap();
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

    if WindowsPowerPlans.exists(HIGH_PERFORMANCE).unwrap() {
        let output = Command::new("powercfg")
            .arg("/getactivescheme")
            .output()
            .unwrap();
        let output = String::from_utf8_lossy(&output.stdout).to_lowercase();
        assert!(output.contains(HIGH_PERFORMANCE), "{output}");
    }

    let after = overview();
    assert!(after.before.is_some());
    let applied = after.history.iter().filter(|e| e.kind == Kind::Apply);
    assert_eq!(applied.count(), usable.len());

    for o in undo(&usable) {
        assert!(o.changed && o.problem.is_none(), "undo {o:?}");
    }
    assert_eq!(everything(&user), before);
    assert_eq!(WindowsPowerPlans.active().unwrap(), plan);
    assert!(overview().before.is_none());
}

#[test]
#[ignore = "adds and removes startup programs"]
fn startup_programs_and_disk_space_are_read() {
    let run = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run";
    let reg = |args: &[&str]| {
        let done = Command::new("reg").args(args).status().unwrap();
        assert!(done.success(), "{args:?}");
    };
    let folder = std::path::PathBuf::from(std::env::var("APPDATA").unwrap())
        .join(r"Microsoft\Windows\Start Menu\Programs\Startup");
    std::fs::create_dir_all(&folder).unwrap();
    let shortcut = folder.join("winclean-ci-folder.lnk");
    std::fs::write(&shortcut, "").unwrap();
    reg(&[
        "add",
        run,
        "/v",
        "winclean-ci-run",
        "/d",
        "example.exe",
        "/f",
    ]);
    let found = overview();
    reg(&["delete", run, "/v", "winclean-ci-run", "/f"]);
    std::fs::remove_file(&shortcut).unwrap();

    println!("{:#?} {:?}", found.startup, found.disk);
    for (name, command) in [
        ("winclean-ci-run", "example.exe"),
        ("winclean-ci-folder", "winclean-ci-folder.lnk"),
    ] {
        let program = found.startup.iter().find(|p| p.name == name).expect(name);
        assert!(program.command == command && !program.everyone);
    }
    let disk = found.disk.expect("the Windows drive");
    assert!(disk.free_bytes > 0 && disk.free_bytes < disk.total_bytes);
}

/// Creates a file as if it had been there for a month.
fn old_file(path: &std::path::Path) {
    use std::os::windows::fs::FileTimesExt;
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, "x".repeat(1000)).unwrap();
    let then = SystemTime::now() - Duration::from_secs(30 * 24 * 60 * 60);
    let times = std::fs::FileTimes::new()
        .set_created(then)
        .set_modified(then);
    let file = std::fs::File::options().write(true).open(path).unwrap();
    file.set_times(times).unwrap();
}

#[test]
#[ignore = "deletes temporary files"]
fn cleaning_deletes_only_what_is_old() {
    // CI starts the desktop first: the user's rights come from there.
    let windows = std::path::PathBuf::from(std::env::var("SystemRoot").unwrap());
    let local = std::path::PathBuf::from(std::env::var("LOCALAPPDATA").unwrap());
    let places = [
        ("clean-user-temp", local.join("Temp")),
        ("clean-windows-temp", windows.join("Temp")),
        ("clean-app-dumps", local.join("CrashDumps")),
        ("clean-system-dumps", windows.join("Minidump")),
    ];
    let ids: Vec<String> = places.iter().map(|(id, _)| id.to_string()).collect();
    for (_, place) in &places {
        old_file(&place.join("winclean-ci-old.tmp"));
        std::fs::write(place.join("winclean-ci-new.tmp"), "x").unwrap();
    }
    let found = scan_cleanup();
    println!("{found:#?}");
    for id in &ids {
        let place = found.iter().find(|f| f.id == *id).unwrap();
        assert!(place.size.files >= 1 && place.size.bytes >= 1000, "{id}");
    }
    let cleaned = clean(&ids);
    println!("{cleaned:#?}");
    for (c, (id, place)) in cleaned.iter().zip(&places) {
        assert!(c.problem.is_none() && c.size.files >= 1, "{c:?}");
        assert!(!place.join("winclean-ci-old.tmp").exists(), "{id}");
        assert!(place.join("winclean-ci-new.tmp").exists(), "{id}");
    }
    let history = overview().history;
    assert!(ids.iter().all(|id| history.iter().any(|e| e.id == *id)));

    // A file sent to the Recycle Bin the way Explorer does it.
    let trash = local.join("Temp").join("winclean-ci-trash.txt");
    std::fs::write(&trash, "x".repeat(2000)).unwrap();
    let script = format!(
        "Add-Type -AssemblyName Microsoft.VisualBasic; \
         [Microsoft.VisualBasic.FileIO.FileSystem]::DeleteFile('{}', 'OnlyErrorDialogs', 'SendToRecycleBin')",
        trash.display()
    );
    let sent = Command::new("powershell")
        .args(["-NoProfile", "-Command", &script])
        .status()
        .unwrap();
    assert!(sent.success() && !trash.exists());
    let bin = || {
        let found = scan_cleanup();
        found
            .into_iter()
            .find(|f| f.id == "clean-recycle-bin")
            .unwrap()
            .size
    };
    assert!(bin().files >= 1, "{:?}", bin());
    let emptied = &clean(&["clean-recycle-bin".to_owned()])[0];
    assert!(
        emptied.problem.is_none() && emptied.size.files >= 1,
        "{emptied:?}"
    );
    assert_eq!(bin().files, 0);
}

/// CI registers a small test app first and gives its family name here.
#[test]
#[ignore = "uninstalls an app"]
fn an_installed_app_is_found_and_removed() {
    let family = std::env::var("WINCLEAN_TEST_APP").expect("WINCLEAN_TEST_APP");
    assert!(WindowsPackages.is_installed(&family).unwrap());
    let id = format!("app:{family}");
    let app = programs().into_iter().find(|p| p.id == id).expect("listed");
    println!("{app:?}");
    assert!(app.store && !app.broken);
    let icons = program_icons(std::slice::from_ref(&id));
    assert!(icons[&id].starts_with("data:image/"), "{icons:?}");
    assert_eq!(uninstall(&id, false), Ok(Started::Done));
    assert_eq!(find_leftovers(), Ok(Vec::new()));
    assert!(programs().iter().all(|p| p.id != id));
    assert!(!WindowsPackages.is_installed(&family).unwrap());
    assert!(!WindowsPackages
        .is_installed("No.Such_8wekyb3d8bbwe")
        .unwrap());
}

/// A program of our own with an uninstaller as careless as many real ones.
#[test]
#[ignore = "installs and uninstalls a program"]
fn a_program_is_uninstalled_and_its_leftovers_removed() {
    let var = |name: &str| std::path::PathBuf::from(std::env::var(name).unwrap());
    let run = |program: &str, args: &[&str]| {
        let done = Command::new(program).args(args).output().unwrap();
        assert!(done.status.success(), "{args:?} {done:?}");
    };
    let reg = |args: &[&str]| run("reg", args);
    let maker = var("ProgramFiles").join("Cimaker");
    let folder = maker.join("Cithing");
    let settings = var("APPDATA").join("Cithing");
    let other = var("APPDATA").join("Cithing Notes");
    let menu = var("APPDATA").join(r"Microsoft\Windows\Start Menu\Programs\Cithing tools");
    let shortcut = menu.join("Open it.lnk");
    for place in [&folder, &settings, &other, &menu] {
        std::fs::create_dir_all(place).unwrap();
        std::fs::write(place.join("keep.txt"), "x".repeat(500)).unwrap();
    }
    std::fs::remove_file(menu.join("keep.txt")).unwrap();
    let (exe, un) = (folder.join("cithing.exe"), folder.join("un.cmd"));
    // It says nothing about its icon, so it must be found in its folder.
    std::fs::copy(var("SystemRoot").join("regedit.exe"), &exe).unwrap();
    let entry = r"HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\Cithing_is1";
    let script = format!(
        "@del \"{}\"\r\n@if \"%~1\"==\"/ok yes\" reg delete {entry} /f\r\n",
        exe.display()
    );
    std::fs::write(&un, script).unwrap();
    let link = format!(
        "$s = (New-Object -ComObject WScript.Shell).CreateShortcut('{}'); $s.TargetPath = '{}'; $s.Save()",
        shortcut.display(),
        exe.display()
    );
    run("powershell", &["-NoProfile", "-Command", &link]);
    let command = format!("\"{}\" \"/ok yes\"", un.display());
    for (name, value) in [
        ("DisplayName", "Cithing 1.2.3"),
        ("Publisher", "Cimaker, Inc."),
        ("DisplayVersion", "1.2.3"),
        ("UninstallString", command.as_str()),
        ("InstallLocation", folder.to_str().unwrap()),
    ] {
        reg(&["add", entry, "/v", name, "/d", value, "/f"]);
    }
    let start = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run";
    let start_command = format!("\"{}\" /hidden", exe.display());
    reg(&["add", start, "/v", "Cithing", "/d", &start_command, "/f"]);
    let mine = r"HKCU\Software\Cimaker\Cithing";
    reg(&[
        "add",
        &format!(r"{mine}\Deep"),
        "/v",
        "Color",
        "/d",
        "red",
        "/f",
    ]);
    reg(&[
        "add",
        mine,
        "/v",
        "Size",
        "/t",
        "REG_DWORD",
        "/d",
        "7",
        "/f",
    ]);
    reg(&["add", r"HKCU\Software\Cimaker\Else", "/f"]);
    // Things that Windows would go on trying to start.
    let background = format!("\"{}\" /background", exe.display());
    run("sc", &["create", "CithingHelper", "binPath=", &background]);
    let task = r"\Cithing jobs\Look for news";
    run(
        "schtasks",
        &[
            "/Create",
            "/TN",
            task,
            "/TR",
            &background,
            "/SC",
            "DAILY",
            "/RU",
            "SYSTEM",
        ],
    );
    let service = r"HKLM\SYSTEM\CurrentControlSet\Services\CithingHelper";

    let all = programs();
    for p in &all {
        println!("{} | {} | {} | {:?}", p.id, p.name, p.publisher, p.bytes);
    }
    let thing = all
        .iter()
        .find(|p| p.name == "Cithing 1.2.3")
        .expect("listed");
    assert!(!thing.store && !thing.broken && !thing.shared);
    let ids: Vec<String> = all.iter().map(|p| p.id.clone()).collect();
    let icons = program_icons(&ids);
    println!("{} of {} programs have an icon", icons.len(), all.len());
    for p in all.iter().filter(|p| !icons.contains_key(&p.id)) {
        println!("Without icon: {}", p.name);
    }
    assert!(icons[&thing.id].starts_with("data:image/bmp;base64,"));
    assert!(program_icons(&["pc:nothing".into()]).is_empty());
    assert!(thing.force && !thing.quiet);
    let sizes = program_sizes(&ids);
    println!("{} programs measured", sizes.len());
    assert!(sizes[&thing.id] > 500);
    assert!(open_program_folder(&thing.id) && !open_program_folder("pc:nothing"));

    // Its start with Windows goes and comes back exactly as it was.
    let starts = |on: bool| {
        let found = overview().startup;
        let one = found.iter().find(|p| p.id == "user:Cithing").unwrap();
        one.on == on && !one.fixed
    };
    for p in overview().startup {
        println!("Startup: {p:?}");
        assert!(p.fixed || p.name != "SecurityHealth");
    }
    let as_it_was = reg_query(start, "Cithing");
    assert!(starts(true) && switch_startup("user:Cithing", false) && starts(false));
    assert_eq!(reg_query(start, "Cithing"), None);
    assert!(!switch_startup("user:Cithing", false) && !switch_startup("user:other", true));
    assert!(switch_startup("user:Cithing", true) && starts(true));
    assert_eq!(reg_query(start, "Cithing"), as_it_was);

    assert_eq!(
        uninstall("pc:nothing", true),
        Err(UninstallProblem::NotFound)
    );
    assert_eq!(uninstall(&thing.id, false), Ok(Started::Open));
    for _ in 0..60 {
        if uninstall_finished() {
            break;
        }
        std::thread::sleep(Duration::from_millis(500));
    }
    assert!(uninstall_finished(), "its uninstaller did not run");
    assert!(!exe.exists());

    // Its window closes a moment after its work is done.
    std::thread::sleep(Duration::from_secs(2));
    // If the PC restarted now, WinClean would still know.
    assert_eq!(overview().unfinished.as_deref(), Some("Cithing 1.2.3"));
    let left = find_leftovers().unwrap();
    println!("{left:#?}");
    assert_eq!(overview().unfinished, None);
    let has = |kind: Left, place: &str| {
        let found = left
            .iter()
            .find(|l| l.kind == kind && l.place.eq_ignore_ascii_case(place));
        assert_eq!(found.expect(place).ticked, kind != Left::Data, "{place}");
    };
    has(Left::Program, folder.to_str().unwrap());
    has(Left::Data, settings.to_str().unwrap());
    has(Left::Shortcut, shortcut.to_str().unwrap());
    has(
        Left::Registry,
        r"HKEY_CURRENT_USER\Software\Cimaker\Cithing",
    );
    has(
        Left::Startup,
        r"HKEY_CURRENT_USER\Software\Microsoft\Windows\CurrentVersion\Run → Cithing",
    );
    has(
        Left::Background,
        r"HKEY_LOCAL_MACHINE\SYSTEM\CurrentControlSet\Services\CithingHelper",
    );
    has(Left::Background, task);
    assert_eq!(left.len(), 7);

    let bin = || {
        let found = scan_cleanup();
        found
            .into_iter()
            .find(|f| f.id == "clean-recycle-bin")
            .unwrap()
            .size
            .files
    };
    let before = bin();
    let removed = remove_leftovers(&left.iter().map(|l| l.id).collect::<Vec<_>>()).unwrap();
    assert!(
        removed.kept.is_empty() && removed.done.len() == 7,
        "{removed:#?}"
    );
    assert_eq!(bin(), before + 3, "not in the Recycle Bin");
    for gone in [&folder, &maker, &settings, &menu] {
        assert!(!gone.exists(), "{gone:?}");
    }
    assert!(other.join("keep.txt").exists());
    let query = |place: &str, name: &str| reg_query(place, name);
    let color = || query(&format!(r"{mine}\Deep"), "Color");
    assert!(color().is_none() && query(start, "Cithing").is_none());
    run("reg", &["query", r"HKCU\Software\Cimaker\Else"]);
    let there = |program: &str, args: &[&str]| {
        Command::new(program)
            .args(args)
            .output()
            .unwrap()
            .status
            .success()
    };
    assert!(query(service, "ImagePath").is_none());
    assert!(!there("sc", &["qc", "CithingHelper"]));
    assert!(!there("schtasks", &["/Query", "/TN", task]));
    // The same list does not serve twice.
    assert_eq!(remove_leftovers(&[0, 1]).unwrap().done, []);

    let after = overview();
    let done = after
        .history
        .iter()
        .find(|e| e.kind == Kind::Leftovers)
        .unwrap();
    assert_eq!(done.name.as_deref(), Some("Cithing 1.2.3"));
    assert!(after.history.iter().any(|e| e.kind == Kind::Uninstall));
    assert!(after.restorable.contains(&done.id));
    assert!(!restore_registry("removed-1") && restore_registry(&done.id));
    assert!(color().is_some_and(|c| c.ends_with("red")));
    assert!(query(mine, "Size").is_some_and(|s| s.ends_with("0x7")));
    assert!(query(start, "Cithing").is_some_and(|c| c.contains("/hidden")));
    assert!(!overview().restorable.contains(&done.id));
    assert!(query(service, "ImagePath").is_some_and(|c| c.contains("/background")));
    assert!(there("schtasks", &["/Query", "/TN", task]));

    reg(&["delete", service, "/f"]);
    run("schtasks", &["/Delete", "/TN", task, "/F"]);
    reg(&["delete", start, "/v", "Cithing", "/f"]);
    reg(&["delete", r"HKCU\Software\Cimaker", "/f"]);
    std::fs::remove_dir_all(other).unwrap();
}

#[test]
#[ignore = "changes this PC"]
fn a_program_can_go_without_questions_or_by_force() {
    let var = |name: &str| std::path::PathBuf::from(std::env::var(name).unwrap());
    let reg = |args: &[&str]| {
        let done = Command::new("reg").args(args).output().unwrap();
        assert!(done.status.success(), "{args:?} {done:?}");
    };
    let folder = var("ProgramFiles").join("Forcething");
    let (exe, un) = (folder.join("forcething.exe"), folder.join("un.cmd"));
    let entry = r"HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\Forcething";
    let service = r"HKLM\SYSTEM\CurrentControlSet\Services\ForcethingHelper";
    let install = || {
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::copy(std::env::current_exe().unwrap(), &exe).unwrap();
        let script = format!("@if \"%~1\"==\"/silently\" reg delete {entry} /f\r\n");
        std::fs::write(&un, script).unwrap();
        for (name, value) in [
            ("DisplayName", "Forcething"),
            ("UninstallString", &format!("\"{}\"", un.display())),
            (
                "QuietUninstallString",
                &format!("\"{}\" /silently", un.display()),
            ),
            ("InstallLocation", folder.to_str().unwrap()),
        ] {
            reg(&["add", entry, "/v", name, "/d", value, "/f"]);
        }
    };
    let find = || programs().into_iter().find(|p| p.name == "Forcething");
    install();
    let path = format!("\"{}\"", exe.display());
    let made = Command::new("sc")
        .args(["create", "ForcethingHelper", "binPath=", &path])
        .output();
    assert!(made.unwrap().status.success());
    let thing = find().expect("listed");
    assert!(thing.quiet && thing.force);

    // Whether it comes to the front depends on the desktop of the machine, where
    // the window of a terminal may be open. That one must be right too.
    let mut open = Command::new(&exe)
        .args(["a_window_waits_to_be_closed", "--exact", "--ignored"])
        .env("WINCLEAN_TEST_WINDOW", "1")
        .spawn()
        .unwrap();
    for _ in 0..5 {
        std::thread::sleep(Duration::from_secs(1));
        let pointed = window_program();
        println!("Pointed at: {pointed:?}");
        let Pointed::Program { id } = pointed else {
            break;
        };
        assert!(programs().iter().any(|p| p.id == id));
        if id == thing.id {
            break;
        }
    }

    // While it is open its files stay, and it stays in the list to try again.
    assert!(open.try_wait().unwrap().is_none(), "the program closed");
    assert_eq!(
        force_uninstall("pc:nothing"),
        Err(UninstallProblem::NotFound)
    );
    assert_eq!(force_uninstall(&thing.id), Ok(()));
    let all = |left: Vec<Leftover>| left.iter().map(|l| l.id).collect::<Vec<_>>();
    let left = find_leftovers().unwrap();
    println!("{left:#?}");
    assert_eq!(left.len(), 3);
    assert!(exe.exists() && find().is_some());
    let removed = remove_leftovers(&all(left)).unwrap();
    println!("{removed:#?}");
    assert!(!removed.kept.is_empty() && exe.exists() && find().is_some());

    open.kill().unwrap();
    open.wait().unwrap();
    assert_eq!(force_uninstall(&thing.id), Ok(()));
    let removed = remove_leftovers(&all(find_leftovers().unwrap())).unwrap();
    assert!(removed.kept.is_empty() && !folder.exists(), "{removed:#?}");
    assert!(find().is_none() && reg_query(service, "ImagePath").is_none());

    install();
    assert_eq!(uninstall(&thing.id, true), Ok(Started::Open));
    for _ in 0..60 {
        if uninstall_finished() {
            break;
        }
        std::thread::sleep(Duration::from_millis(500));
    }
    assert!(find().is_none(), "it did not go without questions");
    std::thread::sleep(Duration::from_secs(2));
    let removed = remove_leftovers(&all(find_leftovers().unwrap())).unwrap();
    assert!(removed.kept.is_empty() && !folder.exists(), "{removed:#?}");
}

/// The program that the test above installs is a copy of this file.
#[test]
#[ignore = "a window for another test"]
fn a_window_waits_to_be_closed() {
    use windows::core::w;
    use windows::Win32::UI::WindowsAndMessaging::{MessageBoxW, MB_SETFOREGROUND};
    if std::env::var_os("WINCLEAN_TEST_WINDOW").is_some() {
        // SAFETY: plain call with fixed texts.
        unsafe { MessageBoxW(None, w!("Forcething"), w!("Forcething"), MB_SETFOREGROUND) };
    }
}

/// SHA-256 of the installer published as 0.1.0. Published files never change.
const FIRST_INSTALLER: &str = "f6d5e245e06aa99653c7c88709e78cda8fd68f499220b1d7d7fa40a069531174";

#[test]
#[ignore = "downloads an installer"]
fn updates_come_from_github_and_must_match_their_fingerprint() {
    let repository = std::env::var("GITHUB_REPOSITORY").expect("only runs in GitHub Actions");
    // GitHub limits these questions per address, so no answer is not a failure.
    println!("Latest version: {:?}", update::check("0.0.1"));
    let first = update::release(&repository, "tags/v0.1.0");
    println!("First version: {first:?}");
    assert!(first.is_none_or(|r| r.version == (0, 1, 0) && r.sha256 == FIRST_INSTALLER));

    let path = format!("/{repository}/releases/download/v0.1.0/WinClean-Setup.exe");
    let installer = update::download(&path, FIRST_INSTALLER).expect("real installer");
    assert!(installer.starts_with(b"MZ"));

    let other = "0".repeat(64);
    assert_eq!(
        update::download(&path, &other),
        Err(UpdateProblem::WrongFile)
    );
    assert_eq!(
        update::download("/no-such-page/x/releases", FIRST_INSTALLER),
        Err(UpdateProblem::DownloadFailed)
    );
}
