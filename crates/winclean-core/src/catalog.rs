//! The closed list of settings WinClean knows. Nothing outside this file can
//! ever be written: the UI only sends an `id`, and undo checks every saved
//! value against this list.
//!
//! Rules for adding a setting:
//! - It must be documented by Microsoft; link the exact page.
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

/// What "undo" can really bring back. Only `Full` is ever ticked by default.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Undo {
    /// The exact previous values.
    Full,
    /// The app can be installed again, but its local data may be gone.
    Reinstall,
    /// The setting goes back, but Windows deletes something for good.
    DataLoss,
}

/// What a setting changes.
#[derive(Debug, Clone, Copy)]
pub enum Action {
    Registry(&'static [Value]),
    /// Uninstalls a Store app, by package family name, for the current user.
    App(&'static str),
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
    pub undo: Undo,
    pub scope: Scope,
    /// First Windows build that has the setting.
    pub min_build: u32,
    /// `false`: Microsoft lists it for Pro, Enterprise and Education only.
    /// `true`: its page does not limit it to any edition.
    pub any_edition: bool,
    pub name: Text,
    pub about: Text,
    pub loses: Text,
    /// Label for "WinClean has not blocked this".
    pub allowed: Text,
    /// Label for "blocked".
    pub blocked: Text,
    pub source: &'static str,
    pub action: Action,
}

impl Setting {
    pub fn values(&self) -> &'static [Value] {
        match self.action {
            Action::Registry(values) => values,
            Action::App(_) => &[],
        }
    }
}

const ALLOWED: Text = text("Permitido", "Allowed");
const BLOCKED: Text = text("Bloqueado", "Blocked");
const INSTALLED: Text = text("Instalada", "Installed");
const REMOVED: Text = text("Desinstalada", "Uninstalled");
const WINDOWS_10: u32 = 19041;
const WINDOWS_11: u32 = 22000;

pub static CATALOG: &[Setting] = &[
    Setting {
        id: "advertising-id",
        category: Category::Privacy,
        level: Level::Basic,
        risk: Risk::Low,
        undo: Undo::Full,
        scope: Scope::Machine,
        min_build: WINDOWS_10,
        any_edition: false,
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
        action: Action::Registry(&[value(
            r"SOFTWARE\Policies\Microsoft\Windows\AdvertisingInfo",
            "DisabledByGroupPolicy",
            1,
        )]),
    },
    Setting {
        id: "optional-diagnostic-data",
        category: Category::Privacy,
        level: Level::Basic,
        risk: Risk::Low,
        undo: Undo::Full,
        scope: Scope::Machine,
        min_build: WINDOWS_10,
        any_edition: false,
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
        action: Action::Registry(&[Value {
            key: r"SOFTWARE\Policies\Microsoft\Windows\DataCollection",
            name: "AllowTelemetry",
            blocked: 1,
            // 0 sends even less (Enterprise and Education). Never raise it to 1.
            accepts: &[0, 1],
        }]),
    },
    Setting {
        id: "activity-history",
        category: Category::Privacy,
        level: Level::Basic,
        risk: Risk::Low,
        undo: Undo::Full,
        scope: Scope::Machine,
        min_build: WINDOWS_10,
        any_edition: false,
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
        action: Action::Registry(&[
            value(r"SOFTWARE\Policies\Microsoft\Windows\System", "EnableActivityFeed", 0),
            value(r"SOFTWARE\Policies\Microsoft\Windows\System", "PublishUserActivities", 0),
            value(r"SOFTWARE\Policies\Microsoft\Windows\System", "UploadUserActivities", 0),
        ]),
    },
    Setting {
        id: "typing-data",
        category: Category::Privacy,
        level: Level::Basic,
        risk: Risk::Low,
        undo: Undo::Full,
        scope: Scope::Machine,
        min_build: WINDOWS_10,
        any_edition: false,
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
        action: Action::Registry(&[value(
            r"SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\TextInput",
            "AllowLinguisticDataCollection",
            0,
        )]),
    },
    Setting {
        id: "tailored-experiences",
        category: Category::Privacy,
        level: Level::Basic,
        risk: Risk::Low,
        undo: Undo::Full,
        scope: Scope::User,
        min_build: WINDOWS_10,
        any_edition: false,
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
        action: Action::Registry(&[value(
            r"Software\Policies\Microsoft\Windows\CloudContent",
            "DisableTailoredExperiencesWithDiagnosticData",
            1,
        )]),
    },
    Setting {
        id: "feedback-requests",
        category: Category::Privacy,
        level: Level::Basic,
        risk: Risk::Low,
        undo: Undo::Full,
        scope: Scope::Machine,
        min_build: WINDOWS_10,
        any_edition: false,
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
        action: Action::Registry(&[value(
            r"SOFTWARE\Policies\Microsoft\Windows\DataCollection",
            "DoNotShowFeedbackNotifications",
            1,
        )]),
    },
    Setting {
        id: "settings-tips",
        category: Category::Privacy,
        level: Level::Basic,
        risk: Risk::Low,
        undo: Undo::Full,
        scope: Scope::Machine,
        min_build: WINDOWS_10,
        any_edition: false,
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
        action: Action::Registry(&[value(
            r"SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\Explorer",
            "AllowOnlineTips",
            0,
        )]),
    },
    Setting {
        id: "search-highlights",
        category: Category::Privacy,
        level: Level::Basic,
        risk: Risk::Low,
        undo: Undo::Full,
        scope: Scope::Machine,
        min_build: 19042,
        any_edition: false,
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
        action: Action::Registry(&[value(
            r"SOFTWARE\Policies\Microsoft\Windows\Windows Search",
            "EnableDynamicContentInWSB",
            0,
        )]),
    },
    Setting {
        id: "widgets",
        category: Category::Performance,
        level: Level::Medium,
        risk: Risk::Low,
        undo: Undo::Full,
        scope: Scope::Machine,
        min_build: WINDOWS_11,
        any_edition: false,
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
        action: Action::Registry(&[value(r"SOFTWARE\Policies\Microsoft\Dsh", "AllowNewsAndInterests", 0)]),
    },
    Setting {
        id: "paint-ai",
        category: Category::Ai,
        level: Level::Medium,
        risk: Risk::Low,
        undo: Undo::Full,
        scope: Scope::Machine,
        min_build: 22621,
        any_edition: false,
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
        action: Action::Registry(&[
            value(r"SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\Paint", "DisableCocreator", 1),
            value(r"SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\Paint", "DisableGenerativeFill", 1),
            value(r"SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\Paint", "DisableImageCreator", 1),
        ]),
    },
    Setting {
        id: "edge-ads-data", category: Category::Privacy, level: Level::Basic, risk: Risk::Low, undo: Undo::Full,
        scope: Scope::Machine, min_build: WINDOWS_10, any_edition: true,
        name: text("Datos de navegación en Edge", "Browsing data in Edge"), about: text("Edge no usa tu historial ni tus favoritos para personalizar anuncios y noticias.", "Edge does not use your history or favourites to personalise ads and news."), loses: text("La personalización. Edge mostrará que lo gestiona una organización.", "The personalisation. Edge will say that an organisation manages it."),
        allowed: ALLOWED, blocked: BLOCKED,
        source: "https://learn.microsoft.com/en-us/deployedge/microsoft-edge-browser-policies/personalizationreportingenabled",
        action: Action::Registry(&[value(r"SOFTWARE\Policies\Microsoft\Edge", "PersonalizationReportingEnabled", 0)]),
    },
    Setting {
        id: "edge-tips", category: Category::Privacy, level: Level::Basic, risk: Risk::Low, undo: Undo::Full,
        scope: Scope::Machine, min_build: WINDOWS_10, any_edition: true,
        name: text("Recomendaciones de Edge", "Edge recommendations"), about: text("Edge deja de mostrar avisos para que pruebes sus funciones.", "Edge stops showing prompts to try its features."), loses: text("Los consejos sobre Edge. Mostrará que lo gestiona una organización.", "Tips about Edge. It will say that an organisation manages it."),
        allowed: ALLOWED, blocked: BLOCKED,
        source: "https://learn.microsoft.com/en-us/deployedge/microsoft-edge-browser-policies/showrecommendationsenabled",
        action: Action::Registry(&[value(r"SOFTWARE\Policies\Microsoft\Edge", "ShowRecommendationsEnabled", 0)]),
    },
    Setting {
        id: "notepad-ai", category: Category::Ai, level: Level::Medium, risk: Risk::Low, undo: Undo::Full,
        scope: Scope::Machine, min_build: 22621, any_edition: false,
        name: text("IA en el Bloc de notas", "AI in Notepad"), about: text("Apaga las funciones de IA del Bloc de notas.", "Switches off the AI features of Notepad."), loses: text("Reescribir y resumir texto con IA. Lo demás sigue igual.", "Rewriting and summarising text with AI. The rest stays the same."),
        allowed: ALLOWED, blocked: BLOCKED,
        source: "https://learn.microsoft.com/en-us/windows/client-management/manage-notepad#disableaifeaturesinnotepad",
        action: Action::Registry(&[value(r"SOFTWARE\Policies\WindowsNotepad", "DisableAIFeatures", 1)]),
    },
    Setting {
        id: "edge-startup", category: Category::StartupServices, level: Level::Medium, risk: Risk::Low, undo: Undo::Full,
        scope: Scope::Machine, min_build: WINDOWS_10, any_edition: true,
        name: text("Edge al encender el PC", "Edge when the PC starts"), about: text("Edge no arranca con Windows ni se queda abierto después de cerrarlo.", "Edge does not start with Windows or stay open after you close it."), loses: text("Edge puede tardar un poco más en abrirse. Mostrará que lo gestiona una organización.", "Edge may take a little longer to open. It will say that an organisation manages it."),
        allowed: ALLOWED, blocked: BLOCKED,
        source: "https://learn.microsoft.com/en-us/deployedge/microsoft-edge-browser-policies/startupboostenabled",
        action: Action::Registry(&[value(r"SOFTWARE\Policies\Microsoft\Edge", "StartupBoostEnabled", 0),
value(r"SOFTWARE\Policies\Microsoft\Edge", "BackgroundModeEnabled", 0)]),
    },
    Setting {
        id: "offline-maps", category: Category::StartupServices, level: Level::Medium, risk: Risk::Low, undo: Undo::Full,
        scope: Scope::Machine, min_build: WINDOWS_10, any_edition: false,
        name: text("Descarga automática de mapas", "Automatic map downloads"), about: text("Windows deja de descargar y actualizar mapas sin conexión por su cuenta.", "Windows stops downloading and updating offline maps on its own."), loses: text("Los mapas sin conexión que ya tengas no se actualizarán solos.", "Offline maps you already have will not update on their own."),
        allowed: ALLOWED, blocked: BLOCKED,
        source: "https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-maps#enableofflinemapsautoupdate",
        action: Action::Registry(&[value(r"SOFTWARE\Policies\Microsoft\Windows\Maps", "AutoDownloadAndUpdateMapData", 0)]),
    },
    Setting {
        id: "copilot", category: Category::Ai, level: Level::Medium, risk: Risk::Medium, undo: Undo::Reinstall,
        scope: Scope::User, min_build: WINDOWS_10, any_edition: true,
        name: text("App Copilot", "Copilot app"), about: text("Desinstala la app Copilot de tu usuario.", "Uninstalls the Copilot app for your user."), loses: text("El asistente. No quita el Copilot que hay dentro de Edge u Office.", "The assistant. It does not remove Copilot inside Edge or Office."),
        allowed: INSTALLED, blocked: REMOVED,
        source: "https://learn.microsoft.com/en-us/windows/client-management/manage-windows-copilot#remove-or-prevent-installation-of-the-microsoft-copilot-app",
        action: Action::App("Microsoft.Copilot_8wekyb3d8bbwe"),
    },
    Setting {
        id: "app-weather", category: Category::PreinstalledApps, level: Level::Medium, risk: Risk::Medium, undo: Undo::Reinstall,
        scope: Scope::User, min_build: WINDOWS_10, any_edition: true,
        name: text("El Tiempo", "Weather"), about: text("Desinstala la app El Tiempo.", "Uninstalls the Weather app."), loses: text("La app y sus ciudades guardadas.", "The app and its saved cities."),
        allowed: INSTALLED, blocked: REMOVED,
        source: "https://learn.microsoft.com/en-us/windows/application-management/remove-provisioned-apps-during-update",
        action: Action::App("Microsoft.BingWeather_8wekyb3d8bbwe"),
    },
    Setting {
        id: "app-solitaire", category: Category::PreinstalledApps, level: Level::Medium, risk: Risk::Medium, undo: Undo::Reinstall,
        scope: Scope::User, min_build: WINDOWS_10, any_edition: true,
        name: text("Solitaire Collection", "Solitaire Collection"), about: text("Desinstala los juegos de cartas de Microsoft.", "Uninstalls Microsoft's card games."), loses: text("Los juegos y las partidas que no estén en tu cuenta.", "The games and any progress not saved to your account."),
        allowed: INSTALLED, blocked: REMOVED,
        source: "https://learn.microsoft.com/en-us/windows/application-management/remove-provisioned-apps-during-update",
        action: Action::App("Microsoft.MicrosoftSolitaireCollection_8wekyb3d8bbwe"),
    },
    Setting {
        id: "app-feedback-hub", category: Category::PreinstalledApps, level: Level::Medium, risk: Risk::Medium, undo: Undo::Reinstall,
        scope: Scope::User, min_build: WINDOWS_10, any_edition: true,
        name: text("Centro de opiniones", "Feedback Hub"), about: text("Desinstala la app para enviar opiniones a Microsoft.", "Uninstalls the app that sends feedback to Microsoft."), loses: text("Enviar errores y sugerencias desde Windows.", "Sending bugs and suggestions from Windows."),
        allowed: INSTALLED, blocked: REMOVED,
        source: "https://learn.microsoft.com/en-us/windows/application-management/remove-provisioned-apps-during-update",
        action: Action::App("Microsoft.WindowsFeedbackHub_8wekyb3d8bbwe"),
    },
    Setting {
        id: "app-office-hub", category: Category::PreinstalledApps, level: Level::Medium, risk: Risk::Medium, undo: Undo::Reinstall,
        scope: Scope::User, min_build: WINDOWS_10, any_edition: true,
        name: text("Microsoft 365 Copilot (antes Office)", "Microsoft 365 Copilot (formerly Office)"), about: text("Desinstala la app que reúne tus documentos y Copilot.", "Uninstalls the app that gathers your documents and Copilot."), loses: text("El acceso directo a tus documentos. Word y Excel no se tocan.", "The shortcut to your documents. Word and Excel are not touched."),
        allowed: INSTALLED, blocked: REMOVED,
        source: "https://learn.microsoft.com/en-us/windows/application-management/remove-provisioned-apps-during-update",
        action: Action::App("Microsoft.MicrosoftOfficeHub_8wekyb3d8bbwe"),
    },
    Setting {
        id: "app-clipchamp", category: Category::PreinstalledApps, level: Level::Medium, risk: Risk::Medium, undo: Undo::Reinstall,
        scope: Scope::User, min_build: WINDOWS_10, any_edition: true,
        name: text("Clipchamp", "Clipchamp"), about: text("Desinstala el editor de vídeo de Microsoft.", "Uninstalls Microsoft's video editor."), loses: text("La app y los proyectos que solo estén en este PC.", "The app and any projects stored only on this PC."),
        allowed: INSTALLED, blocked: REMOVED,
        source: "https://techcommunity.microsoft.com/blog/windows-itpro-blog/policy-based-removal-of-pre-installed-microsoft-store-apps/4463835",
        action: Action::App("Clipchamp.Clipchamp_yxz26nhyzhsrt"),
    },
    Setting {
        id: "background-apps", category: Category::Performance, level: Level::Max, risk: Risk::Medium, undo: Undo::Full,
        scope: Scope::Machine, min_build: WINDOWS_10, any_edition: false,
        name: text("Apps de la Store en segundo plano", "Store apps in the background"), about: text("Las apps de la Microsoft Store dejan de trabajar cuando no las usas.", "Microsoft Store apps stop working while you are not using them."), loses: text("Sus avisos y su sincronización con la app cerrada, como correo o alarmas.", "Their notifications and syncing while closed, such as mail or alarms."),
        allowed: ALLOWED, blocked: BLOCKED,
        source: "https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-privacy#letappsruninbackground",
        action: Action::Registry(&[Value {
            key: r"SOFTWARE\Policies\Microsoft\Windows\AppPrivacy",
            name: "LetAppsRunInBackground",
            blocked: 2,
            accepts: &[2],
        }]),
    },
    Setting {
        id: "window-animations", category: Category::Performance, level: Level::Max, risk: Risk::Low, undo: Undo::Full,
        scope: Scope::Machine, min_build: WINDOWS_10, any_edition: false,
        name: text("Animaciones de las ventanas", "Window animations"), about: text("Las ventanas se abren, minimizan y maximizan sin animación. Se nota al cerrar sesión.", "Windows open, minimise and maximise without animation. Needs signing out."), loses: text("El efecto visual.", "The visual effect."),
        allowed: ALLOWED, blocked: BLOCKED,
        source: "https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-admx-dwm#dwmdisallowanimations_2",
        action: Action::Registry(&[value(r"SOFTWARE\Policies\Microsoft\Windows\DWM", "DisallowAnimations", 1)]),
    },
    Setting {
        id: "online-speech", category: Category::Privacy, level: Level::Max, risk: Risk::Medium, undo: Undo::Full,
        scope: Scope::Machine, min_build: WINDOWS_10, any_edition: false,
        name: text("Reconocimiento de voz en línea", "Online speech recognition"), about: text("Tu voz no se envía a Microsoft para convertirla en texto.", "Your voice is not sent to Microsoft to turn it into text."), loses: text("El dictado y las apps que dependen de ese servicio.", "Dictation and apps that depend on that service."),
        allowed: ALLOWED, blocked: BLOCKED,
        source: "https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-privacy#allowinputpersonalization",
        action: Action::Registry(&[value(r"SOFTWARE\Policies\Microsoft\InputPersonalization", "AllowInputPersonalization", 0)]),
    },
    Setting {
        id: "recall", category: Category::Ai, level: Level::Max, risk: Risk::High, undo: Undo::DataLoss,
        scope: Scope::Machine, min_build: 26100, any_edition: false,
        name: text("Capturas de Recall", "Recall snapshots"), about: text("Windows no guarda capturas de tu pantalla para buscarlas después.", "Windows does not save snapshots of your screen to search later."), loses: text("Se borran para siempre las capturas que ya tengas. Deshacer solo permite guardar nuevas.", "Any snapshots you already have are deleted for good. Undo only allows new ones."),
        allowed: ALLOWED, blocked: BLOCKED,
        source: "https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-windowsai#disableaidataanalysis",
        action: Action::Registry(&[value(r"SOFTWARE\Policies\Microsoft\Windows\WindowsAI", "DisableAIDataAnalysis", 1)]),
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
            for v in s.values() {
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
            match s.action {
                Action::Registry(values) => assert!(!values.is_empty(), "{} does nothing", s.id),
                Action::App(family) => {
                    assert!(ids.insert(family), "{family} is repeated");
                    assert_eq!(s.undo, Undo::Reinstall, "{}", s.id);
                    // The Store, its installer and WebView must stay.
                    for keep in [
                        "WindowsStore",
                        "DesktopAppInstaller",
                        "SecHealthUI",
                        "WebView",
                    ] {
                        assert!(!family.contains(keep), "{} removes {keep}", s.id);
                    }
                }
            }
            for v in s.values() {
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
                    || s.source
                        .starts_with("https://techcommunity.microsoft.com/blog/"),
                "{} needs a link to Microsoft's own documentation",
                s.id
            );
            assert!(s.min_build >= 19041, "{}", s.id);
        }
    }

    #[test]
    fn what_we_write_counts_as_blocked() {
        for v in CATALOG.iter().flat_map(|s| s.values()) {
            assert!(v.accepts.contains(&v.blocked), "{}", v.name);
        }
    }

    #[test]
    fn basic_level_is_low_risk_only() {
        for s in CATALOG.iter().filter(|s| s.level == Level::Basic) {
            assert_eq!(s.risk, Risk::Low, "{}", s.id);
            assert_eq!(s.undo, Undo::Full, "{}", s.id);
        }
    }

    /// Only administrators can write under a user's `Software\Policies`, so
    /// another program cannot redirect our elevated writes from there.
    #[test]
    fn user_settings_stay_inside_the_protected_policies_key() {
        for s in CATALOG.iter().filter(|s| s.scope == Scope::User) {
            for v in s.values() {
                assert!(v.key.starts_with(r"Software\Policies\"), "{}", s.id);
            }
        }
    }
}
