//! Files made from the catalog, so they can never tell a different story:
//! - `docs/SETTINGS.md`, the public list of settings;
//! - `src/mock-settings.json` and `src/mock-cleanup.json`, used only by the
//!   browser preview.
//!
//! After changing the catalog: `npm run generate`.

use std::fmt::Write;
use std::path::Path;
use winclean_core::catalog::{Action, Level, Scope, Undo, CATALOG};
use winclean_core::cleanup;
use winclean_core::engine::{Engine, Machine};
use winclean_core::packages::MemoryPackages;
use winclean_core::power::MemoryPowerPlans;
use winclean_core::registry::MemoryRegistry;
use winclean_core::Edition;

fn check(file: &str, expected: &str) {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(file);
    if std::env::var_os("WINCLEAN_GENERATE").is_some() {
        std::fs::write(&path, expected).expect("write");
    }
    let found = std::fs::read_to_string(&path)
        .unwrap_or_default()
        .replace("\r\n", "\n");
    assert!(found == expected, "{file} is old: run `npm run generate`");
}

#[test]
fn settings_list_is_current() {
    let mut md = String::from(
        "# Ajustes de WinClean · WinClean settings\n\n\
         <!-- Generado desde el catálogo con `npm run generate`. No lo edites a mano. -->\n\n\
         Lista completa de lo que WinClean puede cambiar. «Home: no» quiere decir que Microsoft solo lo\n\
         documenta para Pro, Enterprise y Education, así que en Home puede que no tenga efecto.\n\n\
         This is everything WinClean can change. \"Home: no\" means that Microsoft documents it\n\
         only for Pro, Enterprise and Education, so it may have no effect on Home.\n",
    );
    for s in CATALOG {
        let level = match s.level {
            Level::Basic => "Básico · Basic",
            Level::Medium => "Intermedio · Medium",
            Level::Max => "Máximo · Maximum",
            Level::Gaming => "Solo en Juegos · Only in Games",
        };
        let windows = if s.min_build >= 22000 {
            "Windows 11"
        } else {
            "Windows 10, 11"
        };
        let home = if s.any_edition { "sí (yes)" } else { "no" };
        let undo = match s.undo {
            Undo::Full => "Se deshace del todo · Full undo",
            Undo::Reinstall => "Se reinstala, sin sus datos · Reinstall, data is lost",
            Undo::DataLoss => "Borra datos para siempre · Deletes data for good",
        };
        let root = match s.scope {
            Scope::Machine => "HKLM",
            Scope::User => r"HKU\<SID>",
        };
        write!(
            md,
            "\n## {} · {}\n\n- **ES:** {} *Pierdes:* {}\n- **EN:** {} *You lose:* {}\n\
             - {level} · {windows} ({}+) · Home: {home} · {undo} · [Microsoft]({})\n\n",
            s.name.es,
            s.name.en,
            s.about.es,
            s.loses.es,
            s.about.en,
            s.loses.en,
            s.min_build,
            s.source
        )
        .unwrap();
        if let Action::App(family) = s.action {
            writeln!(md, "  `{family}`").unwrap();
        }
        if let Action::PowerPlan(plan) = s.action {
            writeln!(md, "  `PowerSetActiveScheme` → `{plan}`").unwrap();
        }
        for v in s.values() {
            writeln!(
                md,
                "  `{root}\\{}` → `{}` = `{}`\n",
                v.key, v.name, v.blocked
            )
            .unwrap();
        }
        md.truncate(md.trim_end().len());
        md.push('\n');
    }
    md.push_str(
        "\n# Limpieza · Cleanup\n\n\
         Lo que se borra aquí no se puede recuperar. Solo se borra lo que lleva más de 7 días sin cambios,\n\
         salvo en la papelera, que se vacía entera.\n\n\
         What is deleted here cannot be recovered. Only things unchanged for more than 7 days are deleted,\n\
         except in the Recycle Bin, which is emptied completely.\n",
    );
    for i in cleanup::items() {
        let ticked = if i.ticked {
            "Marcado de serie · Ticked by default"
        } else {
            "Sin marcar · Not ticked"
        };
        write!(
            md,
            "\n## {} · {}\n\n- **ES:** {} *Pierdes:* {}\n- **EN:** {} *You lose:* {}\n\
             - {ticked} · [Microsoft]({})\n",
            i.name.es, i.name.en, i.about.es, i.loses.es, i.about.en, i.loses.en, i.source
        )
        .unwrap();
        for place in i.places {
            write!(md, "\n  `{place}`\n").unwrap();
        }
    }
    check("docs/SETTINGS.md", &md);
}

#[test]
fn preview_data_is_current() {
    let engine = Engine {
        registry: MemoryRegistry::default(),
        packages: MemoryPackages::with_everything_installed(),
        power: MemoryPowerPlans::default(),
        machine: Machine {
            build: Some(26100),
            edition: Edition::ProOrHigher,
            user: Some("S-1-5-21-0-0-0-1001".to_owned()),
            runs_as_user: true,
        },
    };
    let mut settings = serde_json::to_value(engine.settings()).unwrap();
    // The preview can also pretend to be Windows Home.
    for (view, s) in settings.as_array_mut().unwrap().iter_mut().zip(CATALOG) {
        view["anyEdition"] = s.any_edition.into();
    }
    let json = serde_json::to_string_pretty(&settings).unwrap();
    check("src/mock-settings.json", &(json + "\n"));
    let json = serde_json::to_string_pretty(&cleanup::items()).unwrap();
    check("src/mock-cleanup.json", &(json + "\n"));
}

#[test]
fn every_file_has_the_same_version() {
    for file in ["package.json", "src-tauri/tauri.conf.json"] {
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../..")
            .join(file);
        let json: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
        assert_eq!(json["version"], env!("CARGO_PKG_VERSION"), "{file}");
    }
}
