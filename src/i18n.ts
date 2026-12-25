import type { CategoryId, LevelId, Mode, Problem, Risk, Setting, Undo, WindowsGeneration } from "./types";

export type Lang = "es" | "en";

export interface Strings {
  home: string;
  settings: string;
  categories: Record<CategoryId, string>;
  homeTitle: string;
  homeBody: string;
  levelsLabel: string;
  levels: Record<Mode, { name: string; hint: string; body: string }>;
  areas: { from: LevelId; text: string; soon?: boolean }[];
  soon: string;
  included: string;
  notIncluded: string;
  never: string;
  review: (n: number) => string;
  allDone: string;
  loading: string;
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
  youLose: string;
  unavailable: Record<Exclude<Setting["availability"], "ready">, string>;
  alreadyBlocked: string;
  byWinClean: string;
  undocumented: string;
  undocumentedTag: string;
  active: string;
  activeBody: string;
  activeNone: string;
  undoOne: string;
  undoAll: (n: number) => string;
  working: Record<"restore" | "apply" | "undo", string>;
  restoreNote: string;
  restoreProblem: Record<"disabled" | "failed", string>;
  restoreBody: string;
  goOn: string;
  resultTitle: Record<"apply" | "undo", (failed: number) => string>;
  resultBody: Record<"apply" | "undo", string>;
  done: string;
  unchanged: string;
  finish: string;
  problems: Record<Problem, string>;
  unexpected: string;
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
      { from: "medium", text: "IA en Paint y widgets" },
      { from: "medium", text: "Copilot, Recall y otra IA", soon: true },
      { from: "medium", text: "Apps preinstaladas", soon: true },
      { from: "max", text: "Arranque y servicios opcionales", soon: true },
      { from: "max", text: "Animaciones y efectos", soon: true },
    ],
    soon: "próximamente",
    included: "Incluido",
    notIncluded: "No incluido",
    never: "WinClean nunca toca Defender, el cortafuegos ni Windows Update.",
    review: (n) => (n === 1 ? "Revisar 1 cambio" : `Revisar ${n} cambios`),
    allDone: "No queda nada que cambiar en este nivel.",
    loading: "Leyendo el estado de Windows…",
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
      "Llegarán en próximas versiones, cada uno con su explicación, su riesgo y cómo deshacerlo.",
    youLose: "Pierdes:",
    unavailable: {
      "wrong-windows": "No existe en tu versión de Windows",
      "no-user": "No se ha podido identificar con seguridad tu usuario",
      unreadable: "No se ha podido leer su estado",
    },
    alreadyBlocked: "Ya estaba bloqueado, no por WinClean",
    byWinClean: "Cambiado por WinClean",
    undocumented:
      "Microsoft no confirma que estos ajustes funcionen en tu edición de Windows. Puedes probarlos y deshacerlos, pero no vienen marcados.",
    undocumentedTag: "Sin confirmar en tu edición",
    active: "Cambios activos",
    activeBody: "Lo que WinClean tiene cambiado ahora. Deshacer recupera el valor exacto que había antes.",
    activeNone: "WinClean no tiene nada cambiado en este PC.",
    undoOne: "Deshacer",
    undoAll: (n) => (n === 1 ? "Deshacer todo (1)" : `Deshacer todo (${n})`),
    working: {
      restore: "Creando el punto de restauración. Puede tardar unos minutos…",
      apply: "Aplicando los cambios…",
      undo: "Deshaciendo los cambios…",
    },
    restoreNote: "Si hay uno de las últimas 24 horas, Windows usa ese.",
    restoreProblem: {
      disabled: "Windows tiene desactivados los puntos de restauración",
      failed: "Windows no ha podido crear el punto de restauración",
    },
    restoreBody:
      "Todavía no se ha cambiado nada. WinClean guarda igualmente los valores anteriores, así que podrás deshacer los cambios desde la app.",
    goOn: "Aplicar sin punto de restauración",
    resultTitle: {
      apply: (failed) => (failed ? "Algunos cambios no se han aplicado" : "Cambios aplicados"),
      undo: (failed) => (failed ? "Algunos cambios no se han deshecho" : "Cambios deshechos"),
    },
    resultBody: {
      apply: "Algunos se notan después de reiniciar. Puedes deshacerlos cuando quieras en «Cambios activos».",
      undo: "Vuelven los valores que había antes. Algunos se notan después de reiniciar.",
    },
    done: "Hecho",
    unchanged: "Ya estaba así",
    finish: "Volver al inicio",
    problems: {
      "unknown-setting": "Este ajuste no existe en WinClean.",
      "not-admin": "Hace falta abrir WinClean como administrador. No se ha cambiado nada.",
      "wrong-windows": "No existe en tu versión de Windows. No se ha cambiado nada.",
      "no-user": "No se ha podido identificar con seguridad tu usuario. No se ha cambiado nada.",
      "backup-failed": "No se ha podido guardar el valor anterior, así que no se ha cambiado nada.",
      "write-failed": "Windows no ha dejado cambiarlo. Todo está como antes.",
      incomplete: "Se ha quedado a medias. Los valores anteriores están guardados: prueba a deshacerlo.",
      "nothing-to-undo": "No hay ningún valor anterior guardado.",
      "undo-failed": "No se ha podido deshacer del todo. Los valores siguen guardados para volver a intentarlo.",
    },
    unexpected: "Algo ha fallado. Mira en «Cambios activos» qué ha quedado cambiado.",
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
      { from: "medium", text: "AI in Paint and widgets" },
      { from: "medium", text: "Copilot, Recall and other AI", soon: true },
      { from: "medium", text: "Preinstalled apps", soon: true },
      { from: "max", text: "Startup and optional services", soon: true },
      { from: "max", text: "Animations and effects", soon: true },
    ],
    soon: "coming soon",
    included: "Included",
    notIncluded: "Not included",
    never: "WinClean never touches Defender, the firewall or Windows Update.",
    review: (n) => (n === 1 ? "Review 1 change" : `Review ${n} changes`),
    allDone: "There is nothing left to change at this level.",
    loading: "Reading the state of Windows…",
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
    emptyBody: "They will arrive in later versions, each with its explanation, risk and how to undo it.",
    youLose: "You lose:",
    unavailable: {
      "wrong-windows": "Your version of Windows does not have it",
      "no-user": "Your user could not be identified safely",
      unreadable: "Its state could not be read",
    },
    alreadyBlocked: "Already blocked, not by WinClean",
    byWinClean: "Changed by WinClean",
    undocumented:
      "Microsoft does not confirm that these settings work on your edition of Windows. You can try and undo them, but they are not ticked for you.",
    undocumentedTag: "Not confirmed on your edition",
    active: "Active changes",
    activeBody: "What WinClean has changed right now. Undo brings back the exact previous value.",
    activeNone: "WinClean has nothing changed on this PC.",
    undoOne: "Undo",
    undoAll: (n) => `Undo everything (${n})`,
    working: {
      restore: "Creating the restore point. It can take a few minutes…",
      apply: "Applying the changes…",
      undo: "Undoing the changes…",
    },
    restoreNote: "If there is one from the last 24 hours, Windows uses it.",
    restoreProblem: {
      disabled: "Restore points are switched off in Windows",
      failed: "Windows could not create the restore point",
    },
    restoreBody:
      "Nothing has been changed yet. WinClean still saves the previous values, so you will be able to undo the changes from the app.",
    goOn: "Apply without a restore point",
    resultTitle: {
      apply: (failed) => (failed ? "Some changes were not applied" : "Changes applied"),
      undo: (failed) => (failed ? "Some changes were not undone" : "Changes undone"),
    },
    resultBody: {
      apply: "Some show up after a restart. You can undo them at any time in “Active changes”.",
      undo: "The previous values are back. Some show up after a restart.",
    },
    done: "Done",
    unchanged: "Already like that",
    finish: "Back to home",
    problems: {
      "unknown-setting": "WinClean does not have this setting.",
      "not-admin": "WinClean must be opened as administrator. Nothing was changed.",
      "wrong-windows": "Your version of Windows does not have it. Nothing was changed.",
      "no-user": "Your user could not be identified safely. Nothing was changed.",
      "backup-failed": "The previous value could not be saved, so nothing was changed.",
      "write-failed": "Windows did not allow the change. Everything is as before.",
      incomplete: "It was left halfway. The previous values are saved: try to undo it.",
      "nothing-to-undo": "There is no previous value saved.",
      "undo-failed": "It could not be fully undone. The values are still saved, so you can try again.",
    },
    unexpected: "Something failed. Check “Active changes” to see what was changed.",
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
