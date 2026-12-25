import type { CategoryId, WindowsGeneration } from "./types";

export type Lang = "es" | "en";

interface Strings {
  tagline: string;
  categories: Record<CategoryId, string>;
  emptyTitle: string;
  emptyBody: string;
  system: string;
  windows: Record<WindowsGeneration, string>;
  build: string;
  admin: string;
  adminYes: string;
  adminNo: string;
  adminWarning: string;
  notWindows: string;
  language: string;
  loadError: string;
  noNetwork: string;
}

export const strings: Record<Lang, Strings> = {
  es: {
    tagline: "Panel de control de privacidad y rendimiento",
    categories: {
      privacy: "Privacidad",
      ai: "IA",
      "preinstalled-apps": "Apps preinstaladas",
      "startup-services": "Arranque y servicios",
      performance: "Rendimiento",
    },
    emptyTitle: "Todavía no hay ajustes",
    emptyBody:
      "Esta es la versión esqueleto. Los ajustes llegan en la siguiente fase, cada uno con su explicación, su nivel de riesgo y la opción de deshacerlo.",
    system: "Sistema",
    windows: {
      windows10: "Windows 10",
      windows11: "Windows 11",
      unsupported: "No compatible",
    },
    build: "Compilación",
    admin: "Administrador",
    adminYes: "Sí",
    adminNo: "No",
    adminWarning:
      "WinClean no se está ejecutando como administrador. Podrás ver el estado, pero no aplicar cambios.",
    notWindows: "Esta app solo funciona en Windows 10 y 11.",
    language: "Idioma",
    loadError: "No se ha podido leer la información del sistema.",
    noNetwork: "WinClean no se conecta a internet ni envía datos.",
  },
  en: {
    tagline: "Privacy and performance control panel",
    categories: {
      privacy: "Privacy",
      ai: "AI",
      "preinstalled-apps": "Preinstalled apps",
      "startup-services": "Startup & services",
      performance: "Performance",
    },
    emptyTitle: "No settings yet",
    emptyBody:
      "This is the skeleton build. Settings arrive in the next phase, each with its explanation, risk level and an undo option.",
    system: "System",
    windows: {
      windows10: "Windows 10",
      windows11: "Windows 11",
      unsupported: "Not supported",
    },
    build: "Build",
    admin: "Administrator",
    adminYes: "Yes",
    adminNo: "No",
    adminWarning:
      "WinClean is not running as administrator. You can view the state but not apply changes.",
    notWindows: "This app only works on Windows 10 and 11.",
    language: "Language",
    loadError: "System information could not be read.",
    noNetwork: "WinClean does not connect to the internet or send any data.",
  },
};

export function detectLang(): Lang {
  const saved = localStorage.getItem("winclean.lang");
  if (saved === "es" || saved === "en") return saved;
  return navigator.language.toLowerCase().startsWith("es") ? "es" : "en";
}
