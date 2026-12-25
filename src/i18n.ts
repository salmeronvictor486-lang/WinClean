import type { CategoryId, LevelId, Mode, Problem, Risk, Setting, Undo, UpdateProblem, WindowsGeneration } from "./types";

export type Lang = "es" | "en";

export interface Strings {
  home: string;
  cleanup: string;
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
  youLose: string;
  notTicked: string;
  notInstalled: string;
  history: string;
  historyKind: Record<"apply" | "undo" | "clean", string>;
  historyFailed: Record<"apply" | "undo" | "clean", string>;
  historyEmpty: string;
  beforeAfter: string;
  before: string;
  of: string;
  measured: (date: string) => string;
  notMeasured: string;
  memory: string;
  processes: string;
  startupPrograms: string;
  usageNote: string;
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
  working: Record<"restore" | "apply" | "undo" | "clean" | "update", string>;
  restoreNote: string;
  restoreProblem: Record<"disabled" | "failed", string>;
  restoreBody: string;
  goOn: string;
  resultTitle: Record<"apply" | "undo", (failed: number) => string>;
  resultBody: Record<"apply" | "undo", string>;
  storeTitle: string;
  storeBody: string;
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
  search: {
    open: string;
    label: string;
    hint: string;
    none: string;
    found: (n: number) => string;
  };
  theme: { label: string; system: string; light: string; dark: string };
  progress: (done: number, all: number) => string;
  reverted: { title: (n: number) => string; body: string; look: string; tag: string };
  updated: (version: string) => string;
  updatedBody: string;
  startup: { title: string; body: string; empty: string; everyone: string; you: string; open: string };
  list: {
    open: string;
    title: string;
    lead: string;
    yours: string;
    yoursEmpty: string;
    paste: string;
    pasteBody: string;
    pasteLabel: string;
    review: (n: number) => string;
  };
  report: { title: string; body: string };
  copy: string;
  copied: string;
  copyFailed: string;
  clean: {
    title: string;
    lead: string;
    scanning: string;
    scanFailed: string;
    empty: string;
    files: (n: number, text: string) => string;
    noUndo: string;
    ask: (size: string) => string;
    nothing: string;
    confirm: (size: string) => string;
    confirmBody: string;
    confirmTip: string;
    sure: string;
    freed: (size: string) => string;
    freedNone: string;
    freedBody: string;
    kept: (n: number) => string;
    crashed: string;
    more: string;
    openStorage: string;
    disk: (free: string, total: string) => string;
  };
  update: {
    title: string;
    open: string;
    available: (version: string) => string;
    current: (version: string) => string;
    checking: string;
    upToDate: string;
    failed: string;
    unsupported: string;
    look: string;
    install: string;
    body: string;
    auto: string;
    privacy: string;
    problems: Record<UpdateProblem, string>;
  };
  gaming: {
    title: string;
    lead: string;
    checks: string;
    screen: (hz: number, max: number) => string;
    screenOk: (hz: number) => string;
    screenTip: string;
    mode: string;
    modeTip: string;
    startup: string;
    startupTip: string;
    open: string;
    changes: string;
    battery: string;
    leftOut: string;
    done: string;
  };
}

export const strings: Record<Lang, Strings> = {
  es: {
    home: "Inicio",
    settings: "Ajustes",
    cleanup: "Limpieza",
    categories: {
      gaming: "Juegos",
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
        body: "Añade las funciones de IA, los widgets y lo que arranca solo. Las apps se quitan solo si las marcas tú.",
      },
      max: {
        name: "Máximo",
        hint: "Avanzado",
        body: "Reduce también lo que trabaja en segundo plano y los efectos visuales. Perderás algunas funciones.",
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
      { from: "medium", text: "Copilot e IA en Edge, Paint y Bloc de notas" },
      { from: "medium", text: "Widgets y apps preinstaladas" },
      { from: "medium", text: "Edge y mapas en segundo plano" },
      { from: "max", text: "Recall y voz en línea" },
      { from: "max", text: "Apps en segundo plano" },
      { from: "max", text: "Animaciones de las ventanas" },
    ],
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
      "data-loss": "Borra datos para siempre",
    },
    restorePoint: "Crear antes un punto de restauración",
    back: "Volver",
    apply: (n) => (n === 1 ? "Aplicar 1 cambio" : `Aplicar ${n} cambios`),
    summary: ({ full, reinstall, "data-loss": none }) => {
      if (full + reinstall + none === 0) return "Nada marcado";
      if (reinstall + none === 0) return "Todo se puede deshacer";
      return [full && `${full} con deshacer`, reinstall && `${reinstall} a reinstalar`, none && `${none} con borrado de datos`]
        .filter(Boolean)
        .join(" · ");
    },
    youLose: "Pierdes:",
    notTicked: "Las apps y lo que borra datos no vienen marcados. Márcalos tú si quieres quitarlos.",
    notInstalled: "No está instalada",
    history: "Historial",
    historyKind: { apply: "Aplicado", undo: "Deshecho", clean: "Borrado" },
    historyFailed: { apply: "No aplicado", undo: "No deshecho", clean: "No borrado" },
    historyEmpty: "Aquí verás cada cambio que hagas, con su fecha.",
    beforeAfter: "Antes y después",
    before: "Antes",
    of: "de",
    measured: (date) => `«Antes» se midió el ${date}, justo antes del primer cambio.`,
    notMeasured: "Al aplicar el primer cambio, WinClean guardará estas cifras para que puedas comparar.",
    memory: "Memoria en uso",
    processes: "Procesos abiertos",
    startupPrograms: "Programas de arranque",
    usageNote:
      "Estas cifras suben y bajan solas según lo que tengas abierto. Para comparar bien, reinicia y abre los mismos programas. El arranque cuenta las entradas del registro, también las que hayas apagado en el Administrador de tareas. La lista completa está en «Arranque y servicios».",
    unavailable: {
      "wrong-windows": "No existe en tu versión de Windows",
      "no-user": "No se ha podido identificar con seguridad tu usuario",
      "other-account": "Abre WinClean desde la cuenta que usa esta app",
      "not-offered": "Windows no ofrece este plan en tu PC. Pasa en muchos portátiles",
      unreadable: "No se ha podido leer su estado",
    },
    alreadyBlocked: "Ya estaba bloqueado, no por WinClean",
    byWinClean: "Cambiado por WinClean",
    undocumented:
      "Microsoft no confirma que estos ajustes funcionen en tu edición de Windows. Puedes probarlos y deshacerlos, pero no vienen marcados.",
    undocumentedTag: "Sin confirmar en tu edición",
    active: "Cambios activos",
    activeBody: "Lo que WinClean tiene cambiado ahora. Deshacer recupera el valor exacto que había antes. Las apps se vuelven a instalar.",
    activeNone: "WinClean no tiene nada cambiado en este PC.",
    undoOne: "Deshacer",
    undoAll: (n) => (n === 1 ? "Deshacer todo (1)" : `Deshacer todo (${n})`),
    working: {
      restore: "Creando el punto de restauración. Puede tardar unos minutos…",
      apply: "Aplicando los cambios…",
      undo: "Deshaciendo los cambios…",
      clean: "Borrando los archivos…",
      update: "Descargando la nueva versión. WinClean se cerrará y se volverá a abrir solo…",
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
    storeTitle: "Falta un paso en la Microsoft Store",
    storeBody: "Windows ya no guarda copia de alguna app, así que hay que descargarla otra vez.",
    done: "Hecho",
    unchanged: "Ya estaba así",
    finish: "Volver al inicio",
    problems: {
      "unknown-setting": "Este ajuste no existe en WinClean.",
      "not-admin": "Hace falta abrir WinClean como administrador. No se ha cambiado nada.",
      "wrong-windows": "No existe en tu versión de Windows. No se ha cambiado nada.",
      "no-user": "No se ha podido identificar con seguridad tu usuario. No se ha cambiado nada.",
      "other-account": "WinClean se abrió con otra cuenta de administrador y solo podría quitar las apps de esa cuenta. No se ha cambiado nada.",
      "not-offered": "Windows no ofrece este plan de energía en tu PC. No se ha cambiado nada.",
      "clean-failed": "No se ha podido limpiar. No se ha borrado nada de aquí.",
      "backup-failed": "No se ha podido guardar el valor anterior, así que no se ha cambiado nada.",
      "write-failed": "Windows no ha dejado cambiarlo. Todo está como antes.",
      incomplete: "Se ha quedado a medias. Los valores anteriores están guardados: prueba a deshacerlo.",
      "nothing-to-undo": "No hay ningún valor anterior guardado.",
      "undo-failed": "No se ha podido deshacer del todo. Los valores siguen guardados para volver a intentarlo.",
      "finish-in-store": "Se ha abierto la Microsoft Store: instálala desde ahí. Si son varias, deshazlas de una en una.",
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
    search: {
      open: "Buscar",
      label: "Buscar ajustes",
      hint: "Prueba con «Edge», «anuncios» o «Xbox».",
      none: "Ningún ajuste coincide.",
      found: (n) => (n === 1 ? "1 ajuste" : `${n} ajustes`),
    },
    theme: { label: "Tema", system: "como Windows", light: "claro", dark: "oscuro" },
    progress: (done, all) => `${done} de ${all} ya están así en este PC`,
    reverted: {
      title: (n) => (n === 1 ? "1 cambio ya no está como lo dejaste" : `${n} cambios ya no están como los dejaste`),
      body: "Puede haberlo hecho una actualización de Windows, otro programa o tú. Si quieres, vuelve a aplicarlos.",
      look: "Revisar",
      tag: "Ya no está como lo dejaste",
    },
    updated: (version) => `WinClean se ha actualizado a la versión ${version}`,
    updatedBody: "Tus cambios y lo necesario para deshacerlos siguen aquí.",
    startup: {
      title: "Lo que arranca con Windows",
      body: "WinClean solo te lo enseña. Para apagar algo, usa la página de Windows: ahí también salen las apps de la Store.",
      empty: "No hay ningún programa en las listas de arranque.",
      everyone: "Para todos los usuarios",
      you: "Solo para ti",
      open: "Abrir en Windows",
    },
    list: {
      open: "Guardar o pegar una lista",
      title: "Tu lista de cambios",
      lead: "Guárdala para repetirla en otro PC o después de reinstalar Windows.",
      yours: "Lo que tienes cambiado",
      yoursEmpty: "Cuando apliques cambios, aquí tendrás la lista para copiarla.",
      paste: "Usar una lista",
      pasteBody: "WinClean solo reconoce sus propios ajustes e ignora lo demás. Verás cada cambio antes de aplicarlo.",
      pasteLabel: "Pega aquí la lista",
      review: (n) => (n === 0 ? "Ningún cambio pendiente" : n === 1 ? "Revisar 1 cambio" : `Revisar ${n} cambios`),
    },
    report: {
      title: "¿Algo no funciona?",
      body: "Copia este informe y pégalo al avisar del fallo en la página de WinClean en GitHub. No lleva tu nombre ni tus archivos, y WinClean no lo envía a ningún sitio.",
    },
    copy: "Copiar",
    copied: "Copiado",
    copyFailed: "No se ha podido copiar. Está seleccionado: pulsa Ctrl+C.",
    clean: {
      title: "Libera espacio",
      lead: "Solo se borra lo que lleva más de 7 días sin cambios y no está en uso. La papelera se vacía entera.",
      scanning: "Calculando…",
      scanFailed: "No se ha podido mirar cuánto hay.",
      empty: "Nada que borrar",
      files: (n, text) => (n === 1 ? "1 archivo" : `${text} archivos`),
      noUndo: "Esto no se puede deshacer.",
      ask: (size) => `Borrar ${size}`,
      nothing: "Nada marcado",
      confirm: (size) => `¿Borrar ${size} para siempre?`,
      confirmBody: "No pasa por la papelera y «Deshacer» no puede recuperarlo.",
      confirmTip: "Cierra antes los programas que tengas abiertos: lo que esté en uso se queda como está.",
      sure: "Borrar para siempre",
      freed: (size) => `Has liberado ${size}`,
      freedNone: "No se ha borrado nada",
      freedBody: "Lo que tardes en volver a llenar ese espacio depende de tus programas.",
      kept: (n) => (n === 1 ? "Se ha quedado 1 elemento en uso o protegido" : `Se han quedado ${n} elementos en uso o protegidos`),
      crashed: "Algo ha fallado a medias. Vuelve a entrar en Limpieza para ver lo que queda.",
      more: "¿Necesitas más? WinClean no toca los restos de Windows Update ni las versiones anteriores de Windows. Bórralos desde Configuración.",
      openStorage: "Abrir Almacenamiento",
      disk: (free, total) => `${free} libres de ${total} en el disco de Windows`,
    },
    update: {
      title: "Actualizaciones y ayuda",
      open: "Ver actualizaciones",
      available: (version) => `WinClean ${version} ya está disponible`,
      current: (version) => `Tienes la versión ${version}.`,
      checking: "Buscando una versión nueva…",
      upToDate: "Tienes la última versión",
      failed: "No se ha podido buscar. Comprueba tu conexión y vuelve a intentarlo.",
      unsupported: "Esta copia se compiló a mano y no se actualiza sola.",
      look: "Buscar ahora",
      install: "Actualizar",
      body: "Se conservan tus cambios y lo necesario para deshacerlos. WinClean se cierra, se instala la nueva versión y se vuelve a abrir.",
      auto: "Buscar al abrir WinClean",
      privacy: "La app pregunta a GitHub cuál es la última versión. No envía datos de tu PC, pero GitHub ve tu dirección IP, como cualquier web que visitas. Sin esta casilla, solo se conecta cuando pulsas «Buscar ahora» o «Actualizar».",
      problems: {
        "not-admin": "Hace falta abrir WinClean como administrador para actualizar.",
        "nothing-new": "Ya no hay ninguna versión más nueva.",
        "download-failed": "No se ha podido descargar. Tu versión sigue como estaba.",
        "wrong-file": "El archivo descargado no coincide con el publicado, así que no se ha abierto. Tu versión sigue como estaba.",
        "start-failed": "No se ha podido abrir el instalador. Tu versión sigue como estaba.",
      },
    },
    gaming: {
      title: "Prepara el PC para jugar",
      lead: "Menos trabajo de fondo mientras juegas. Cuánto se nota depende de tu PC y del juego.",
      checks: "Compruébalo tú en Windows",
      screen: (hz, max) => `Tu pantalla va a ${hz} Hz y puede ir a ${max} Hz`,
      screenOk: (hz) => `Tu pantalla ya va a ${hz} Hz, su máximo`,
      screenTip: "Con más Hz el movimiento se ve más fluido. Se cambia en Pantalla avanzada.",
      mode: "Modo de juego",
      modeTip: "Windows da prioridad al juego. Mira que esté activado.",
      startup: "Programas de arranque",
      startupTip: "Apaga los que no uses: ocupan memoria desde que enciendes.",
      open: "Abrir",
      changes: "Lo que puede cambiar WinClean",
      battery: "En un portátil, úsalo con el cargador puesto: gasta más batería.",
      leftOut: "No apagamos protecciones como la integridad de memoria, aunque muchos trucos lo recomienden, ni tocamos nada que Microsoft no documente.",
      done: "Ya está todo listo para jugar.",
    },
  },
  en: {
    home: "Home",
    settings: "Settings",
    cleanup: "Cleanup",
    categories: {
      gaming: "Games",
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
        body: "Adds AI features, widgets and what starts on its own. Apps are removed only if you tick them.",
      },
      max: {
        name: "Maximum",
        hint: "Advanced",
        body: "Also reduces what works in the background and visual effects. You will lose some features.",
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
      { from: "medium", text: "Copilot, and AI in Edge, Paint and Notepad" },
      { from: "medium", text: "Widgets and preinstalled apps" },
      { from: "medium", text: "Edge and maps in the background" },
      { from: "max", text: "Recall and online speech" },
      { from: "max", text: "Apps running in the background" },
      { from: "max", text: "Window animations" },
    ],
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
      "data-loss": "Deletes data for good",
    },
    restorePoint: "Create a restore point first",
    back: "Back",
    apply: (n) => (n === 1 ? "Apply 1 change" : `Apply ${n} changes`),
    summary: ({ full, reinstall, "data-loss": none }) => {
      if (full + reinstall + none === 0) return "Nothing ticked";
      if (reinstall + none === 0) return "Everything can be undone";
      return [full && `${full} can be undone`, reinstall && `${reinstall} reinstall only`, none && `${none} deleting data`]
        .filter(Boolean)
        .join(" · ");
    },
    youLose: "You lose:",
    notTicked: "Apps and anything that deletes data are not ticked. Tick them yourself to remove them.",
    notInstalled: "Not installed",
    history: "History",
    historyKind: { apply: "Applied", undo: "Undone", clean: "Deleted" },
    historyFailed: { apply: "Not applied", undo: "Not undone", clean: "Not deleted" },
    historyEmpty: "Every change you make will show here, with its date.",
    beforeAfter: "Before and after",
    before: "Before",
    of: "of",
    measured: (date) => `“Before” was measured on ${date}, just before the first change.`,
    notMeasured: "When you apply the first change, WinClean will save these figures so you can compare.",
    memory: "Memory in use",
    processes: "Running processes",
    startupPrograms: "Startup programs",
    usageNote:
      "These figures go up and down on their own depending on what is open. For a fair comparison, restart and open the same programs. Startup counts the registry entries, including the ones you have switched off in Task Manager. The full list is in “Startup and services”.",
    unavailable: {
      "wrong-windows": "Your version of Windows does not have it",
      "no-user": "Your user could not be identified safely",
      "other-account": "Open WinClean from the account that uses this app",
      "not-offered": "Windows does not offer this plan on your PC. Common on laptops",
      unreadable: "Its state could not be read",
    },
    alreadyBlocked: "Already blocked, not by WinClean",
    byWinClean: "Changed by WinClean",
    undocumented:
      "Microsoft does not confirm that these settings work on your edition of Windows. You can try and undo them, but they are not ticked for you.",
    undocumentedTag: "Not confirmed on your edition",
    active: "Active changes",
    activeBody: "What WinClean has changed right now. Undo brings back the exact previous value. Apps are installed again.",
    activeNone: "WinClean has nothing changed on this PC.",
    undoOne: "Undo",
    undoAll: (n) => `Undo everything (${n})`,
    working: {
      restore: "Creating the restore point. It can take a few minutes…",
      apply: "Applying the changes…",
      undo: "Undoing the changes…",
      clean: "Deleting the files…",
      update: "Downloading the new version. WinClean will close and open again by itself…",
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
    storeTitle: "One step left in the Microsoft Store",
    storeBody: "Windows no longer keeps a copy of some app, so it has to be downloaded again.",
    done: "Done",
    unchanged: "Already like that",
    finish: "Back to home",
    problems: {
      "unknown-setting": "WinClean does not have this setting.",
      "not-admin": "WinClean must be opened as administrator. Nothing was changed.",
      "wrong-windows": "Your version of Windows does not have it. Nothing was changed.",
      "no-user": "Your user could not be identified safely. Nothing was changed.",
      "other-account": "WinClean was opened with another administrator account and could only remove that account's apps. Nothing was changed.",
      "not-offered": "Windows does not offer this power plan on your PC. Nothing was changed.",
      "clean-failed": "It could not be cleaned. Nothing was deleted here.",
      "backup-failed": "The previous value could not be saved, so nothing was changed.",
      "write-failed": "Windows did not allow the change. Everything is as before.",
      incomplete: "It was left halfway. The previous values are saved: try to undo it.",
      "nothing-to-undo": "There is no previous value saved.",
      "undo-failed": "It could not be fully undone. The values are still saved, so you can try again.",
      "finish-in-store": "The Microsoft Store is open: install it from there. If there are several, undo them one at a time.",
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
    search: {
      open: "Search",
      label: "Search settings",
      hint: "Try “Edge”, “ads” or “Xbox”.",
      none: "No setting matches.",
      found: (n) => (n === 1 ? "1 setting" : `${n} settings`),
    },
    theme: { label: "Theme", system: "same as Windows", light: "light", dark: "dark" },
    progress: (done, all) => `${done} of ${all} already like this on this PC`,
    reverted: {
      title: (n) => (n === 1 ? "1 change is no longer as you left it" : `${n} changes are no longer as you left them`),
      body: "A Windows update, another program or you may have done it. You can apply them again if you want.",
      look: "Review",
      tag: "No longer as you left it",
    },
    updated: (version) => `WinClean was updated to version ${version}`,
    updatedBody: "Your changes and what is needed to undo them are still here.",
    startup: {
      title: "What starts with Windows",
      body: "WinClean only shows it to you. To switch something off, use the Windows page: it also lists Store apps.",
      empty: "There are no programs in the startup lists.",
      everyone: "For every user",
      you: "Only for you",
      open: "Open in Windows",
    },
    list: {
      open: "Save or paste a list",
      title: "Your list of changes",
      lead: "Keep it to repeat it on another PC or after reinstalling Windows.",
      yours: "What you have changed",
      yoursEmpty: "Once you apply changes, the list to copy will be here.",
      paste: "Use a list",
      pasteBody: "WinClean only recognises its own settings and ignores the rest. You will see every change before it is applied.",
      pasteLabel: "Paste the list here",
      review: (n) => (n === 0 ? "No changes left" : n === 1 ? "Review 1 change" : `Review ${n} changes`),
    },
    report: {
      title: "Something not working?",
      body: "Copy this report and paste it when you report the problem on the WinClean page on GitHub. It does not have your name or your files, and WinClean does not send it anywhere.",
    },
    copy: "Copy",
    copied: "Copied",
    copyFailed: "Could not copy it. It is selected: press Ctrl+C.",
    clean: {
      title: "Free up space",
      lead: "Only what has not changed for more than 7 days and is not in use is deleted. The Recycle Bin is emptied completely.",
      scanning: "Working it out…",
      scanFailed: "Could not check how much there is.",
      empty: "Nothing to delete",
      files: (n, text) => (n === 1 ? "1 file" : `${text} files`),
      noUndo: "This cannot be undone.",
      ask: (size) => `Delete ${size}`,
      nothing: "Nothing ticked",
      confirm: (size) => `Delete ${size} for good?`,
      confirmBody: "It does not go to the Recycle Bin and “Undo” cannot bring it back.",
      confirmTip: "Close your open programs first: anything in use stays as it is.",
      sure: "Delete for good",
      freed: (size) => `You freed ${size}`,
      freedNone: "Nothing was deleted",
      freedBody: "How soon that space fills up again depends on your programs.",
      kept: (n) => (n === 1 ? "1 item in use or protected was kept" : `${n} items in use or protected were kept`),
      crashed: "Something failed halfway. Open Cleanup again to see what is left.",
      more: "Need more? WinClean does not touch Windows Update leftovers or previous versions of Windows. Delete them from Settings.",
      openStorage: "Open Storage",
      disk: (free, total) => `${free} free of ${total} on the Windows drive`,
    },
    update: {
      title: "Updates and help",
      open: "See updates",
      available: (version) => `WinClean ${version} is available`,
      current: (version) => `You have version ${version}.`,
      checking: "Looking for a new version…",
      upToDate: "You have the latest version",
      failed: "Could not check. Look at your connection and try again.",
      unsupported: "This copy was built by hand and does not update itself.",
      look: "Check now",
      install: "Update",
      body: "Your changes and what is needed to undo them are kept. WinClean closes, the new version is installed and it opens again.",
      auto: "Check when WinClean opens",
      privacy: "The app asks GitHub which version is the latest. It sends nothing about your PC, but GitHub sees your IP address, like any website you visit. Without this tick, it only connects when you press “Check now” or “Update”.",
      problems: {
        "not-admin": "WinClean has to be open as administrator to update.",
        "nothing-new": "There is no newer version any more.",
        "download-failed": "Could not download it. Your version is as it was.",
        "wrong-file": "The downloaded file does not match the published one, so it was not opened. Your version is as it was.",
        "start-failed": "Could not open the installer. Your version is as it was.",
      },
    },
    gaming: {
      title: "Get the PC ready to play",
      lead: "Less background work while you play. How much you notice depends on your PC and the game.",
      checks: "Check these yourself in Windows",
      screen: (hz, max) => `Your screen runs at ${hz} Hz and can do ${max} Hz`,
      screenOk: (hz) => `Your screen already runs at ${hz} Hz, its maximum`,
      screenTip: "More Hz makes movement look smoother. You change it under Advanced display.",
      mode: "Game Mode",
      modeTip: "Windows puts the game first. Make sure it is on.",
      startup: "Startup programs",
      startupTip: "Switch off the ones you do not use: they take memory from the moment you turn on the PC.",
      open: "Open",
      changes: "What WinClean can change",
      battery: "On a laptop, use it plugged in: it drains the battery faster.",
      leftOut: "We do not switch off protections such as memory integrity, even if many tweaks tell you to, or touch anything Microsoft does not document.",
      done: "Everything is ready to play.",
    },
  },
};

export function detectLang(): Lang {
  const saved = localStorage.getItem("winclean.lang");
  if (saved === "es" || saved === "en") return saved;
  return navigator.language.toLowerCase().startsWith("es") ? "es" : "en";
}
