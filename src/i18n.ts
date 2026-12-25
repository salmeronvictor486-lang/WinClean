import type { CategoryId, LevelId, Mode, Risk, Undo, WindowsGeneration } from "./types";

export type Lang = "es" | "en";

export interface Strings {
  home: string;
  settings: string;
  categories: Record<CategoryId, string>;
  homeTitle: string;
  homeBody: string;
  levelsLabel: string;
  levels: Record<Mode, { name: string; hint: string; body: string }>;
  areas: { from: LevelId; text: string }[];
  included: string;
  notIncluded: string;
  never: string;
  review: (n: number) => string;
  notReady: string;
  choose: string;
  manualSteps: string[];
  manualLead: string;
  picked: (n: number) => string;
  reviewTitle: string;
  reviewBody: string;
  now: string;
  after: string;
  risk: Record<Risk, string>;
  undo: Record<Undo, string>;
  restorePoint: string;
  back: string;
  apply: (n: number) => string;
  summary: (count: Record<Undo, number>) => string;
  emptyTitle: string;
  emptyBody: string;
  build: string;
  admin: string;
  yes: string;
  no: string;
  windows: Record<WindowsGeneration, string>;
  adminWarning: string;
  notWindows: string;
  loadError: string;
  language: string;
  sample: string;
  minimize: string;
  maximize: string;
  close: string;
}

export const strings: Record<Lang, Strings> = {
  es: {
    home: "Inicio",
    settings: "Ajustes",
    categories: {
      privacy: "Privacidad",
      ai: "IA",
      "preinstalled-apps": "Apps preinstaladas",
      "startup-services": "Arranque y servicios",
      performance: "Rendimiento",
    },
    homeTitle: "¿Cuánto quieres limpiar?",
    homeBody: "Elige un nivel. Verás cada cambio antes de aplicarlo.",
    levelsLabel: "Nivel de limpieza",
    levels: {
      basic: {
        name: "Básico",
        hint: "Para empezar",
        body: "Quita publicidad y telemetría opcional. Solo cambios de riesgo bajo.",
      },
      medium: {
        name: "Intermedio",
        hint: "Más limpio",
        body: "Añade las funciones de IA y las apps que no usas. Tú decides cuáles se van.",
      },
      max: {
        name: "Máximo",
        hint: "Avanzado",
        body: "Reduce también lo que arranca solo y los efectos visuales. Perderás algunas funciones.",
      },
      manual: {
        name: "Manual",
        hint: "Uno a uno",
        body: "Tú decides cada ajuste. Nada viene elegido de antemano.",
      },
    },
    areas: [
      { from: "basic", text: "Publicidad y sugerencias" },
      { from: "basic", text: "Telemetría opcional" },
      { from: "medium", text: "Copilot y otras funciones de IA" },
      { from: "medium", text: "Apps preinstaladas" },
      { from: "max", text: "Arranque y servicios opcionales" },
      { from: "max", text: "Animaciones y efectos" },
    ],
    included: "Incluido",
    notIncluded: "No incluido",
    never: "WinClean nunca toca Defender, el cortafuegos ni Windows Update.",
    review: (n) => (n === 1 ? "Revisar 1 cambio" : `Revisar ${n} cambios`),
    notReady: "Los ajustes llegan en la siguiente versión. Esta todavía no cambia nada.",
    choose: "Elegir ajustes",
    manualSteps: [
      "Entra en una categoría y cambia lo que quieras",
      "Lee qué pierdes y qué riesgo tiene",
      "Revisa la lista completa",
      "Aplica solo cuando estés seguro",
    ],
    manualLead: "Usa los interruptores. Nada se aplica hasta que lo revises.",
    picked: (n) =>
      n === 0 ? "Ningún cambio elegido" : n === 1 ? "1 cambio elegido" : `${n} cambios elegidos`,
    reviewTitle: "Esto es lo que va a cambiar",
    reviewBody: "Todavía no se ha tocado nada. Desmarca lo que quieras conservar.",
    now: "Ahora",
    after: "Después",
    risk: { low: "Riesgo bajo", medium: "Riesgo medio", high: "Riesgo alto" },
    undo: {
      full: "Se puede deshacer",
      reinstall: "Se reinstala, sin sus datos",
      none: "No se puede deshacer",
    },
    restorePoint: "Crear antes un punto de restauración",
    back: "Volver",
    apply: (n) => (n === 1 ? "Aplicar 1 cambio" : `Aplicar ${n} cambios`),
    summary: ({ full, reinstall, none }) => {
      if (full + reinstall + none === 0) return "Nada marcado";
      if (reinstall + none === 0) return "Todo se puede deshacer";
      return [full && `${full} con deshacer`, reinstall && `${reinstall} a reinstalar`, none && `${none} sin vuelta atrás`]
        .filter(Boolean)
        .join(" · ");
    },
    emptyTitle: "Todavía no hay ajustes",
    emptyBody:
      "Llegan en la siguiente versión, cada uno con su explicación, su riesgo y cómo deshacerlo.",
    build: "Compilación",
    admin: "Administrador",
    yes: "Sí",
    no: "No",
    windows: { windows10: "Windows 10", windows11: "Windows 11", unsupported: "No compatible" },
    adminWarning: "WinClean no se ejecuta como administrador. Puedes mirar, pero no aplicar cambios.",
    notWindows: "Esta app solo funciona en Windows 10 y 11.",
    loadError: "No se ha podido leer la información del sistema.",
    language: "Idioma",
    sample: "Vista previa con datos simulados",
    minimize: "Minimizar",
    maximize: "Maximizar",
    close: "Cerrar",
  },
  en: {
    home: "Home",
    settings: "Settings",
    categories: {
      privacy: "Privacy",
      ai: "AI",
      "preinstalled-apps": "Preinstalled apps",
      "startup-services": "Startup and services",
      performance: "Performance",
    },
    homeTitle: "How much do you want to clean?",
    homeBody: "Pick a level. You will see every change before it is applied.",
    levelsLabel: "Cleaning level",
    levels: {
      basic: {
        name: "Basic",
        hint: "Start here",
        body: "Removes ads and optional telemetry. Low-risk changes only.",
      },
      medium: {
        name: "Medium",
        hint: "Cleaner",
        body: "Adds AI features and apps you do not use. You decide which ones go.",
      },
      max: {
        name: "Maximum",
        hint: "Advanced",
        body: "Also reduces what starts on its own and visual effects. You will lose some features.",
      },
      manual: {
        name: "Manual",
        hint: "One by one",
        body: "You decide every setting. Nothing is chosen for you.",
      },
    },
    areas: [
      { from: "basic", text: "Ads and suggestions" },
      { from: "basic", text: "Optional telemetry" },
      { from: "medium", text: "Copilot and other AI features" },
      { from: "medium", text: "Preinstalled apps" },
      { from: "max", text: "Startup and optional services" },
      { from: "max", text: "Animations and effects" },
    ],
    included: "Included",
    notIncluded: "Not included",
    never: "WinClean never touches Defender, the firewall or Windows Update.",
    review: (n) => (n === 1 ? "Review 1 change" : `Review ${n} changes`),
    notReady: "Settings arrive in the next version. This one does not change anything yet.",
    choose: "Choose settings",
    manualSteps: [
      "Open a category and change what you want",
      "Read what you lose and how risky it is",
      "Review the full list",
      "Apply only when you are sure",
    ],
    manualLead: "Use the switches. Nothing is applied until you review it.",
    picked: (n) =>
      n === 0 ? "No changes chosen" : n === 1 ? "1 change chosen" : `${n} changes chosen`,
    reviewTitle: "This is what will change",
    reviewBody: "Nothing has been touched yet. Untick anything you want to keep.",
    now: "Now",
    after: "After",
    risk: { low: "Low risk", medium: "Medium risk", high: "High risk" },
    undo: {
      full: "Can be undone",
      reinstall: "Reinstall only, data is lost",
      none: "Cannot be undone",
    },
    restorePoint: "Create a restore point first",
    back: "Back",
    apply: (n) => (n === 1 ? "Apply 1 change" : `Apply ${n} changes`),
    summary: ({ full, reinstall, none }) => {
      if (full + reinstall + none === 0) return "Nothing ticked";
      if (reinstall + none === 0) return "Everything can be undone";
      return [full && `${full} can be undone`, reinstall && `${reinstall} reinstall only`, none && `${none} cannot be undone`]
        .filter(Boolean)
        .join(" · ");
    },
    emptyTitle: "No settings yet",
    emptyBody: "They arrive in the next version, each with its explanation, risk and how to undo it.",
    build: "Build",
    admin: "Administrator",
    yes: "Yes",
    no: "No",
    windows: { windows10: "Windows 10", windows11: "Windows 11", unsupported: "Not supported" },
    adminWarning: "WinClean is not running as administrator. You can look, but not apply changes.",
    notWindows: "This app only works on Windows 10 and 11.",
    loadError: "System information could not be read.",
    language: "Language",
    sample: "Preview with simulated data",
    minimize: "Minimize",
    maximize: "Maximize",
    close: "Close",
  },
};

export function detectLang(): Lang {
  const saved = localStorage.getItem("winclean.lang");
  if (saved === "es" || saved === "en") return saved;
  return navigator.language.toLowerCase().startsWith("es") ? "es" : "en";
}
