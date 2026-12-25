//! The closed list of settings WinClean knows. Nothing outside this file can
//! ever be written: the UI only sends an `id`, and undo checks every saved
//! value against this list.
//!
//! Rules for adding a setting:
//! - It must be documented on learn.microsoft.com; link the exact policy.
//! - `accepts` lists every value that already means "blocked", so a stricter
//!   value set by the user or their company is never loosened.
//! - Do not remove a published setting, or its changes could not be undone.

use crate::Category;
use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Text {
    pub es: &'static str,
    pub en: &'static str,
}

const fn text(es: &'static str, en: &'static str) -> Text {
    Text { es, en }
}

/// Lowest preset that includes the setting.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Level {
    Basic,
    Medium,
    Max,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Risk {
    Low,
    Medium,
    High,
}

/// Whose part of the registry a setting lives in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Scope {
    /// `HKEY_LOCAL_MACHINE`: everyone who uses this PC.
    Machine,
    /// The registry of the person using the session, not of the account that
    /// accepted the administrator prompt.
    User,
}

/// One `REG_DWORD` value. Detecting, applying and reverting all come from it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Value {
    pub key: &'static str,
    pub name: &'static str,
    /// What WinClean writes.
    pub blocked: u32,
    /// Values that already count as blocked, `blocked` included.
    pub accepts: &'static [u32],
}

const fn value(key: &'static str, name: &'static str, blocked: u32) -> Value {
    let accepts: &[u32] = if blocked == 0 { &[0] } else { &[1] };
    Value {
        key,
        name,
        blocked,
        accepts,
    }
}

#[derive(Debug)]
pub struct Setting {
    pub id: &'static str,
    pub category: Category,
    pub level: Level,
    pub risk: Risk,
    pub scope: Scope,
    /// First Windows build that has the setting.
    pub min_build: u32,
    pub name: Text,
    pub about: Text,
    pub loses: Text,
    /// Label for "WinClean has not blocked this".
    pub allowed: Text,
    /// Label for "blocked".
    pub blocked: Text,
    pub source: &'static str,
    pub values: &'static [Value],
}

const ALLOWED: Text = text("Permitido", "Allowed");
const BLOCKED: Text = text("Bloqueado", "Blocked");
const WINDOWS_10: u32 = 19041;
const WINDOWS_11: u32 = 22000;

pub static CATALOG: &[Setting] = &[
    Setting {
        id: "advertising-id",
        category: Category::Privacy,
        level: Level::Basic,
        risk: Risk::Low,
        scope: Scope::Machine,
        min_build: WINDOWS_10,
        name: text("Identificador de publicidad", "Advertising ID"),
        about: text(
            "Impide que las apps usen un identificador para seguirte de una a otra.",
            "Stops apps from using an ID to follow you from one to another.",
        ),
        loses: text(
            "La personalización de los anuncios. Verás los mismos, pero más genéricos.",
            "Ad personalisation. You see as many ads, but more generic ones.",
        ),
        allowed: ALLOWED,
        blocked: BLOCKED,
        source: "https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-privacy#disableadvertisingid",
        values: &[value(
            r"SOFTWARE\Policies\Microsoft\Windows\AdvertisingInfo",
            "DisabledByGroupPolicy",
            1,
        )],
    },
    Setting {
        id: "optional-diagnostic-data",
        category: Category::Privacy,
        level: Level::Basic,
        risk: Risk::Low,
        scope: Scope::Machine,
        min_build: WINDOWS_10,
        name: text("Datos de diagnóstico opcionales", "Optional diagnostic data"),
        about: text(
            "Windows envía a Microsoft solo los datos obligatorios. Esos no se pueden apagar en Home ni Pro.",
            "Windows sends Microsoft only the required data. That part cannot be switched off on Home or Pro.",
        ),
        loses: text(
            "El acceso al programa Windows Insider, que exige los datos opcionales.",
            "Access to the Windows Insider Program, which needs the optional data.",
        ),
        allowed: text("Tú eliges", "Your choice"),
        blocked: text("Solo obligatorios", "Required only"),
        source: "https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-system#allowtelemetry",
        values: &[Value {
            key: r"SOFTWARE\Policies\Microsoft\Windows\DataCollection",
            name: "AllowTelemetry",
            blocked: 1,
            // 0 sends even less (Enterprise and Education). Never raise it to 1.
            accepts: &[0, 1],
        }],
    },
    Setting {
        id: "activity-history",
        category: Category::Privacy,
        level: Level::Basic,
        risk: Risk::Low,
        scope: Scope::Machine,
        min_build: WINDOWS_10,
        name: text("Historial de actividad", "Activity history"),
        about: text(
            "Windows deja de guardar y subir la lista de lo que abres.",
            "Windows stops saving and uploading the list of what you open.",
        ),
        loses: text(
            "Continuar una actividad en otro de tus equipos.",
            "Picking up an activity on another of your devices.",
        ),
        allowed: ALLOWED,
        blocked: BLOCKED,
        source: "https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-privacy#enableactivityfeed",
        values: &[
            value(r"SOFTWARE\Policies\Microsoft\Windows\System", "EnableActivityFeed", 0),
            value(r"SOFTWARE\Policies\Microsoft\Windows\System", "PublishUserActivities", 0),
            value(r"SOFTWARE\Policies\Microsoft\Windows\System", "UploadUserActivities", 0),
        ],
    },
    Setting {
        id: "typing-data",
        category: Category::Privacy,
        level: Level::Basic,
        risk: Risk::Low,
        scope: Scope::Machine,
        min_build: WINDOWS_10,
        name: text("Datos de escritura", "Typing data"),
        about: text(
            "No se envía a Microsoft lo que escribes o dibujas para mejorar sus servicios.",
            "What you type or draw is not sent to Microsoft to improve its services.",
        ),
        loses: text(
            "Nada en el uso diario.",
            "Nothing day to day.",
        ),
        allowed: ALLOWED,
        blocked: BLOCKED,
        source: "https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-textinput#allowlinguisticdatacollection",
        values: &[value(
            r"SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\TextInput",
            "AllowLinguisticDataCollection",
            0,
        )],
    },
    Setting {
        id: "tailored-experiences",
        category: Category::Privacy,
        level: Level::Basic,
        risk: Risk::Low,
        scope: Scope::User,
        min_build: WINDOWS_10,
        name: text("Sugerencias personalizadas", "Tailored suggestions"),
        about: text(
            "Windows no usa tus datos de diagnóstico para elegir consejos, anuncios y ofertas.",
            "Windows does not use your diagnostic data to pick tips, ads and offers.",
        ),
        loses: text(
            "Que se ajusten a lo que usas. Seguirán saliendo, pero más genéricos.",
            "Suggestions that match what you use. You still get generic ones.",
        ),
        allowed: ALLOWED,
        blocked: BLOCKED,
        source: "https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-experience#allowtailoredexperienceswithdiagnosticdata",
        values: &[value(
            r"Software\Policies\Microsoft\Windows\CloudContent",
            "DisableTailoredExperiencesWithDiagnosticData",
            1,
        )],
    },
    Setting {
        id: "feedback-requests",
        category: Category::Privacy,
        level: Level::Basic,
        risk: Risk::Low,
        scope: Scope::Machine,
        min_build: WINDOWS_10,
        name: text("Encuestas de Windows", "Windows surveys"),
        about: text(
            "Windows deja de pedirte tu opinión con notificaciones.",
            "Windows stops asking for your opinion with notifications.",
        ),
        loses: text(
            "Nada. Puedes seguir enviando opiniones desde la app.",
            "Nothing. You can still send feedback from the app.",
        ),
        allowed: ALLOWED,
        blocked: BLOCKED,
        source: "https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-experience#donotshowfeedbacknotifications",
        values: &[value(
            r"SOFTWARE\Policies\Microsoft\Windows\DataCollection",
            "DoNotShowFeedbackNotifications",
            1,
        )],
    },
    Setting {
        id: "settings-tips",
        category: Category::Privacy,
        level: Level::Basic,
        risk: Risk::Low,
        scope: Scope::Machine,
        min_build: WINDOWS_10,
        name: text("Consejos en Configuración", "Tips in Settings"),
        about: text(
            "La app Configuración no se conecta a Microsoft para mostrar consejos y ayuda.",
            "The Settings app does not contact Microsoft to show tips and help.",
        ),
        loses: text(
            "La ayuda en línea dentro de Configuración.",
            "Online help inside Settings.",
        ),
        allowed: ALLOWED,
        blocked: BLOCKED,
        source: "https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-settings#allowonlinetips",
        values: &[value(
            r"SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\Explorer",
            "AllowOnlineTips",
            0,
        )],
    },
    Setting {
        id: "search-highlights",
        category: Category::Privacy,
        level: Level::Basic,
        risk: Risk::Low,
        scope: Scope::Machine,
        min_build: 19042,
        name: text("Contenido destacado en Buscar", "Search highlights"),
        about: text(
            "Quita los dibujos y las noticias del cuadro de búsqueda.",
            "Removes the pictures and news from the search box.",
        ),
        loses: text(
            "Las efemérides y tendencias del buscador. Buscar funciona igual.",
            "The daily events and trends in search. Searching works the same.",
        ),
        allowed: ALLOWED,
        blocked: BLOCKED,
        source: "https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-search#allowsearchhighlights",
        values: &[value(
            r"SOFTWARE\Policies\Microsoft\Windows\Windows Search",
            "EnableDynamicContentInWSB",
            0,
        )],
    },
    Setting {
        id: "widgets",
        category: Category::Performance,
        level: Level::Medium,
        risk: Risk::Low,
        scope: Scope::Machine,
        min_build: WINDOWS_11,
        name: text("Widgets", "Widgets"),
        about: text(
            "Quita el panel de widgets, con sus noticias, y su botón de la barra de tareas.",
            "Removes the widgets panel, with its news, and its taskbar button.",
        ),
        loses: text(
            "El tiempo, las noticias y los demás widgets.",
            "Weather, news and all other widgets.",
        ),
        allowed: ALLOWED,
        blocked: BLOCKED,
        source: "https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-newsandinterests#allownewsandinterests",
        values: &[value(r"SOFTWARE\Policies\Microsoft\Dsh", "AllowNewsAndInterests", 0)],
    },
    Setting {
        id: "paint-ai",
        category: Category::Ai,
        level: Level::Medium,
        risk: Risk::Low,
        scope: Scope::Machine,
        min_build: 22621,
        name: text("IA en Paint", "AI in Paint"),
        about: text(
            "Apaga Cocreator, el relleno generativo y el creador de imágenes de Paint.",
            "Switches off Cocreator, generative fill and Image Creator in Paint.",
        ),
        loses: text(
            "Crear imágenes con IA en Paint. El resto de Paint sigue igual.",
            "Creating images with AI in Paint. The rest of Paint stays the same.",
        ),
        allowed: ALLOWED,
        blocked: BLOCKED,
        source: "https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-windowsai#disablecocreator",
        values: &[
            value(r"SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\Paint", "DisableCocreator", 1),
            value(r"SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\Paint", "DisableGenerativeFill", 1),
            value(r"SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\Paint", "DisableImageCreator", 1),
        ],
    },
];

pub fn find(id: &str) -> Option<&'static Setting> {
    CATALOG.iter().find(|s| s.id == id)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    /// The promise in the README: these are never touched, by any setting.
    #[test]
    fn never_touches_security_components() {
        const FORBIDDEN: &[&str] = &[
            "defender",
            "securityhealth",
            "security center",
            "firewall",
            "windowsupdate",
            "wuauserv",
            "usosvc",
            "smartscreen",
            "appinstallcontrol",
            "webcontentevaluation",
            // UAC lives in CurrentVersion\Policies\System.
            r"currentversion\policies\system",
            "enablelua",
            "consentprompt",
            "webview",
            "edgeupdate",
            r"microsoft\mrt",
            "systemcertificates",
        ];
        for s in CATALOG {
            for v in s.values {
                let place = format!(r"{}\{}", v.key, v.name).to_lowercase();
                for word in FORBIDDEN {
                    assert!(!place.contains(word), "{} touches {word}: {place}", s.id);
                }
            }
        }
    }

    #[test]
    fn ids_and_values_are_unique() {
        let mut ids = HashSet::new();
        let mut places = HashSet::new();
        for s in CATALOG {
            assert!(ids.insert(s.id), "duplicate id {}", s.id);
            assert!(
                s.id.chars().all(|c| c.is_ascii_lowercase() || c == '-'),
                "{} is used as a registry value name",
                s.id
            );
            assert!(!s.values.is_empty(), "{} does nothing", s.id);
            for v in s.values {
                let place = (s.scope == Scope::User, v.key.to_lowercase(), v.name);
                assert!(places.insert(place), "{} repeats {}", s.id, v.name);
            }
        }
    }

    #[test]
    fn every_setting_is_explained_and_has_an_official_source() {
        for s in CATALOG {
            for t in [s.name, s.about, s.loses, s.allowed, s.blocked] {
                assert!(!t.es.is_empty() && !t.en.is_empty(), "{} lacks text", s.id);
            }
            assert!(
                s.source.starts_with("https://learn.microsoft.com/en-us/")
                    && s.source.contains('#'),
                "{} needs a link to the exact policy",
                s.id
            );
            assert!(s.min_build >= 19041, "{}", s.id);
        }
    }

    #[test]
    fn what_we_write_counts_as_blocked() {
        for v in CATALOG.iter().flat_map(|s| s.values) {
            assert!(v.accepts.contains(&v.blocked), "{}", v.name);
        }
    }

    #[test]
    fn basic_level_is_low_risk_only() {
        for s in CATALOG.iter().filter(|s| s.level == Level::Basic) {
            assert_eq!(s.risk, Risk::Low, "{}", s.id);
        }
    }

    /// Only administrators can write under a user's `Software\Policies`, so
    /// another program cannot redirect our elevated writes from there.
    #[test]
    fn user_settings_stay_inside_the_protected_policies_key() {
        for s in CATALOG.iter().filter(|s| s.scope == Scope::User) {
            for v in s.values {
                assert!(v.key.starts_with(r"Software\Policies\"), "{}", s.id);
            }
        }
    }
}
