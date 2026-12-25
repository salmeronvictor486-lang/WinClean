//! Files made from the catalog, so they can never tell a different story:
//! - `docs/SETTINGS.md`, the public list of settings;
//! - `src/mock-settings.json`, used only by the browser preview.
//!
//! After changing the catalog: `npm run generate`.

use std::fmt::Write;
use std::path::Path;
use winclean_core::catalog::{Level, Scope, CATALOG};
use winclean_core::engine::{Engine, Machine};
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
         Lista completa de lo que WinClean puede cambiar. Todo son valores `REG_DWORD`, y al deshacer\n\
         vuelve el valor anterior exacto. Microsoft documenta estas políticas para Pro, Enterprise y\n\
         Education; **en Home puede que no tengan efecto**.\n\n\
         This is everything WinClean can change. All of them are `REG_DWORD` values, and undo brings back\n\
         the exact previous one. Microsoft documents these policies for Pro, Enterprise and Education;\n\
         **on Home they may have no effect**.\n",
    );
    for s in CATALOG {
        let level = match s.level {
            Level::Basic => "Básico · Basic",
            Level::Medium => "Intermedio · Medium",
            Level::Max => "Máximo · Maximum",
        };
        let windows = if s.min_build >= 22000 {
            "Windows 11"
        } else {
            "Windows 10, 11"
        };
        let root = match s.scope {
            Scope::Machine => "HKLM",
            Scope::User => r"HKU\<SID>",
        };
        write!(
            md,
            "\n## {} · {}\n\n- **ES:** {} *Pierdes:* {}\n- **EN:** {} *You lose:* {}\n\
             - {level} · {windows} ({}+) · [Microsoft]({})\n\n",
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
        for v in s.values {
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
    check("docs/SETTINGS.md", &md);
}

#[test]
fn preview_data_is_current() {
    let engine = Engine {
        registry: MemoryRegistry::default(),
        machine: Machine {
            build: Some(26100),
            edition: Edition::ProOrHigher,
            user: Some("S-1-5-21-0-0-0-1001".to_owned()),
        },
    };
    let json = serde_json::to_string_pretty(&engine.settings()).unwrap();
    check("src/mock-settings.json", &(json + "\n"));
}
