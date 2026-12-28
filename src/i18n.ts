import type { CategoryId, LeftoverKind, LevelId, Mode, Problem, Risk, Setting, Undo, UninstallProblem, UpdateProblem, WindowsGeneration } from "./types";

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
  historyKind: Record<"apply" | "undo" | "clean" | "uninstall" | "leftovers" | "startup-off" | "startup-on", string>;
  historyFailed: Record<"apply" | "undo" | "clean" | "uninstall" | "leftovers" | "startup-off" | "startup-on", string>;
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
  working: Record<"restore" | "apply" | "undo" | "clean" | "update" | "uninstall" | "leftovers" | "registry", string>;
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
  startup: { title: string; body: string; empty: string; everyone: string; you: string; open: string; fixed: string; off: string; toggle: (name: string) => string; failed: string };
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
  programs: {
    nav: string;
    title: string;
    lead: string;
    filter: string;
    sort: Record<"name" | "bytes" | "installed", string>;
    sortLabel: string;
    loading: string;
    failed: string;
    count: (n: number) => string;
    none: string;
    store: string;
    shared: string;
    broken: string;
    noSize: string;
    uninstall: string;
    show: Record<"all" | "desktop" | "store" | "broken", string>;
    showLabel: string;
    point: string;
    pointTitle: string;
    pointBody: string;
    pointUnknown: (file: string) => string;
    pointNothing: string;
    pointCancel: string;
    copyList: string;
    columns: string[];
    openFolder: string;
    byWindows: string;
    canBeQuiet: string;
    cannotBeQuiet: string;
    quiet: string;
    quietNote: string;
    quietStep: string;
    quietSome: (n: number, total: number) => string;
    quietWaiting: (name: string) => string;
    quietWaitingBody: string;
    force: string;
    forceHint: string;
    forceTitle: (name: string) => string;
    forceBody: string;
    forceSteps: string[];
    forceLook: string;
    forceFound: (name: string) => string;
    forceFoundBody: string;
    forceRemove: (n: number) => string;
    forceKept: string;
    forcePartly: string;
    forceNoFolder: string;
    forceKeptBody: string;
    mark: string;
    markedCount: (n: number) => string;
    uninstallMany: (n: number) => string;
    confirmMany: (n: number) => string;
    manyBody: string;
    step: (n: number, total: number) => string;
    skip: string;
    skipNote: string;
    stop: string;
    skipped: string;
    summaryTitle: (n: number) => string;
    noLeftovers: string;
    keptCount: (n: number) => string;
    unfinished: (name: string) => string;
    unfinishedBody: string;
    forget: string;
    confirm: (name: string) => string;
    steps: string[];
    storeSteps: string[];
    brokenSteps: string[];
    sharedNote: string;
    restoreBody: string;
    goOn: string;
    look: string;
    waiting: (name: string) => string;
    waitingBody: string;
    cancel: string;
    cancelNote: string;
    removed: (name: string) => string;
    clean: string;
    storeClean: string;
    problemTitle: string;
    problems: Record<UninstallProblem, string>;
    openWindows: string;
    leftTitle: (n: number, name: string) => string;
    leftBody: string;
    kinds: Record<LeftoverKind, { title: string; body: string }>;
    all: string;
    noneButton: string;
    remove: (n: number) => string;
    leave: string;
    summary: (size: string) => string;
    doneTitle: (n: number) => string;
    doneNone: string;
    doneBody: string;
    kept: string;
    another: string;
    restore: string;
    restored: string;
    restoreFailed: string;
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
    historyKind: { apply: "Aplicado", undo: "Deshecho", clean: "Borrado", uninstall: "Desinstalado", leftovers: "Restos borrados", "startup-off": "Ya no arranca con Windows", "startup-on": "Arranca con Windows otra vez" },
    historyFailed: { apply: "No aplicado", undo: "No deshecho", clean: "No borrado", uninstall: "No desinstalado", leftovers: "Restos no borrados", "startup-off": "Sigue arrancando con Windows", "startup-on": "No arranca con Windows" },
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
      uninstall: "Desinstalando…",
      leftovers: "Trabajando con los restos…",
      registry: "Devolviendo las claves del registro…",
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
      body: "Apaga lo que no necesites al encender el PC. Sigue instalado y puedes volver a encenderlo. Las apps de la Store se apagan en la página de Windows.",
      empty: "No hay ningún programa en las listas de arranque.",
      everyone: "Para todos los usuarios",
      you: "Solo para ti",
      fixed: "En Windows",
      off: "No arranca con Windows",
      toggle: (name) => `${name} arranca con Windows`,
      failed: "No se ha podido cambiar. El programa puede haberlo cambiado antes.",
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
    programs: {
      nav: "Desinstalar",
      title: "Desinstala programas",
      lead: "Todo lo que tienes instalado. Al quitar uno, WinClean busca lo que deja y te pregunta si lo borras.",
      filter: "Buscar un programa",
      sort: { name: "Nombre", bytes: "Tamaño", installed: "Fecha" },
      sortLabel: "Ordenar por",
      loading: "Buscando programas…",
      failed: "No se ha podido leer la lista de programas.",
      count: (n) => (n === 1 ? "1 programa" : `${n} programas`),
      none: "Ningún programa coincide.",
      store: "Microsoft Store",
      shared: "Lo usan otros programas",
      broken: "Sin desinstalador",
      noSize: "—",
      uninstall: "Desinstalar",
      show: { all: "Todos", desktop: "Escritorio", store: "Store", broken: "Sin desinstalador" },
      showLabel: "Enseñar",
      point: "Buscar por su ventana",
      pointTitle: "Abre la ventana del programa",
      pointBody: "Haz clic en ella o ábrela desde la barra de tareas. WinClean te dirá qué programa es. Tienes 20 segundos.",
      pointUnknown: (file) => `Esa ventana es de ${file}, que no está en la lista de programas instalados.`,
      pointCancel: "Volver a la lista",
      pointNothing: "No se ha abierto ninguna ventana de un programa.",
      copyList: "Copiar la lista",
      columns: ["Programa", "Versión", "Autor", "Instalado", "Tamaño"],
      openFolder: "Abrir su carpeta",
      byWindows: "Lo quita Windows, sin preguntas.",
      canBeQuiet: "Se puede desinstalar sin preguntas.",
      cannotBeQuiet: "Hay que seguir los pasos de su desinstalador.",
      quiet: "Desinstalar sin preguntas",
      quietStep: "Su desinstalador trabaja solo.",
      quietNote: "Se usan las opciones normales de cada programa. Windows puede pedirte permiso.",
      quietSome: (n, total) => `Lo permiten ${n} de ${total}.`,
      quietWaiting: (name) => `Quitando ${name}`,
      quietWaitingBody: "Si Windows te pide permiso, acéptalo. Si pasan unos minutos y no termina, vuelve y desinstálalo con preguntas.",
      force: "Quitar a la fuerza",
      forceHint: "Si su desinstalador falla, puedes quitarlo a la fuerza.",
      forceTitle: (name) => `¿Quitar ${name} a la fuerza?`,
      forceBody: "Úsalo solo si su desinstalador no funciona. WinClean no sabe todo lo que el programa cambió en Windows y puede quedar algo.",
      forceSteps: ["Cierra el programa.", "WinClean busca sus archivos, accesos, servicios y registro, y te enseña la lista.", "Tú eliges qué quitar. Los archivos van a la papelera y del resto se guarda una copia."],
      forceLook: "Ver qué se quitaría",
      forceFound: (name) => `Esto es lo que tiene ${name}`,
      forceFoundBody: "Todavía no se ha tocado nada. Cierra el programa antes de seguir.",
      forceRemove: (n) => (n === 1 ? "Quitar 1 elemento" : `Quitar ${n} elementos`),
      forcePartly: "Se ha quitado lo que elegiste",
      forceNoFolder: "WinClean no sabe seguro cuál es su carpeta, así que sus archivos se quedarían en el PC. Todavía no se ha tocado nada.",
      forceKept: "No se ha podido quitar del todo",
      forceKeptBody: "Algo está en uso. Cierra el programa y vuelve a intentarlo: sigue en la lista.",
      mark: "Marcar",
      markedCount: (n) => (n === 1 ? "1 programa marcado" : `${n} programas marcados`),
      uninstallMany: (n) => (n === 1 ? "Desinstalar 1 programa" : `Desinstalar ${n} programas`),
      confirmMany: (n) => `¿Desinstalar ${n} programas?`,
      manyBody: "Se quitan de uno en uno. Con cada uno se abre su desinstalador y luego te enseñamos sus restos.",
      step: (n, total) => `${n} de ${total}`,
      skip: "Saltar este",
      skipNote: "¿Te has echado atrás con este? Sáltalo y sigue con los demás.",
      stop: "Parar aquí",
      skipped: "Lo has saltado",
      summaryTitle: (n) => (n === 0 ? "No se ha desinstalado ningún programa" : n === 1 ? "1 programa desinstalado" : `${n} programas desinstalados`),
      noLeftovers: "Sin restos borrados",
      keptCount: (n) => (n === 1 ? "1 en uso, se queda" : `${n} en uso, se quedan`),
      unfinished: (name) => `Has desinstalado ${name}`,
      unfinishedBody: "Falta mirar si ha dejado restos.",
      forget: "Dejarlo así",
      confirm: (name) => `¿Desinstalar ${name}?`,
      steps: [
        "Se abre el desinstalador del propio programa. Sigue sus pasos.",
        "Cuando termine, WinClean busca los restos.",
        "Tú eliges cuáles borrar. Los archivos van a la papelera.",
      ],
      storeSteps: ["Windows quita la app y sus datos de este PC.", "Puedes volver a instalarla desde la Microsoft Store."],
      brokenSteps: [
        "Su desinstalador ya no existe, así que Windows no puede quitarlo.",
        "WinClean busca lo que queda de él y te enseña la lista.",
        "Tú eliges qué borrar. Los archivos van a la papelera.",
      ],
      sharedNote: "Otros programas pueden necesitarlo y dejar de abrirse. Quítalo solo si sabes que no lo usa ninguno.",
      restoreBody: "Todavía no se ha tocado nada.",
      goOn: "Desinstalar sin punto de restauración",
      look: "Buscar sus restos",
      waiting: (name) => `Sigue los pasos para quitar ${name}`,
      waitingBody: "Su desinstalador está abierto en otra ventana. Al terminar, WinClean buscará los restos sin que hagas nada.",
      cancel: "No lo he desinstalado",
      cancelNote: "¿Te has echado atrás? Vuelve a la lista.",
      removed: (name) => `${name} ya no está`,
      clean: "No hemos encontrado ningún resto.",
      storeClean: "Windows ha quitado la app y sus datos.",
      problemTitle: "No se ha podido desinstalar",
      problems: {
        "not-admin": "Hace falta abrir WinClean como administrador.",
        "not-found": "Ese programa ya no está en la lista.",
        "start-failed": "Windows no ha podido abrir su desinstalador. Prueba desde Configuración.",
        "remove-failed": "Windows no ha podido quitar la app. Ciérrala y vuelve a intentarlo.",
        "still-installed": "El programa sigue instalado.",
        "other-account": "WinClean se abrió con otra cuenta de administrador, así que no busca restos en la tuya.",
        "read-failed": "No se han podido buscar los restos. No se ha borrado nada.",
      },
      openWindows: "Abrir Configuración",
      leftTitle: (n, name) => (n === 1 ? `Queda 1 resto de ${name}` : `Quedan ${n} restos de ${name}`),
      leftBody: "Mira la lista antes de borrar. Todavía no se ha tocado nada.",
      kinds: {
        program: { title: "Archivos del programa", body: "Lo que ha dejado en su carpeta." },
        shortcut: { title: "Accesos directos", body: "Ya no abren nada." },
        startup: { title: "Arranque con Windows", body: "Windows aún intenta abrirlo al encender." },
        background: { title: "Servicios y tareas programadas", body: "Windows intenta abrirlos, pero su programa ya no existe. Se guarda una copia." },
        registry: { title: "Registro de Windows", body: "Se guarda una copia y puedes devolverla desde el Historial." },
        data: { title: "Tus datos y configuración", body: "Puede haber partidas, perfiles o ajustes tuyos. Por eso no viene marcado." },
      },
      all: "Marcar todo",
      noneButton: "Desmarcar todo",
      remove: (n) => (n === 1 ? "Borrar 1 resto" : `Borrar ${n} restos`),
      leave: "Dejarlo así",
      summary: (size) => `${size} a la papelera`,
      doneTitle: (n) => (n === 1 ? "1 resto borrado" : `${n} restos borrados`),
      doneNone: "No se ha borrado nada",
      doneBody: "Los archivos están en la papelera. Lo demás se puede devolver desde el Historial.",
      kept: "En uso o protegido: se queda como estaba",
      another: "Desinstalar otro",
      restore: "Devolver lo borrado",
      restored: "Registro, servicios y tareas devueltos",
      restoreFailed: "No se ha podido devolver todo. La copia sigue guardada.",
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
    historyKind: { apply: "Applied", undo: "Undone", clean: "Deleted", uninstall: "Uninstalled", leftovers: "Leftovers deleted", "startup-off": "No longer starts with Windows", "startup-on": "Starts with Windows again" },
    historyFailed: { apply: "Not applied", undo: "Not undone", clean: "Not deleted", uninstall: "Not uninstalled", leftovers: "Leftovers not deleted", "startup-off": "Still starts with Windows", "startup-on": "Does not start with Windows" },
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
      uninstall: "Uninstalling…",
      leftovers: "Working on the leftovers…",
      registry: "Bringing back the registry keys…",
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
      body: "Switch off what you do not need when the PC starts. It stays installed and you can switch it on again. Store apps are switched off on the Windows page.",
      empty: "There are no programs in the startup lists.",
      everyone: "For every user",
      you: "Only for you",
      fixed: "In Windows",
      off: "Does not start with Windows",
      toggle: (name) => `${name} starts with Windows`,
      failed: "It could not be changed. The program may have changed it first.",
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
    programs: {
      nav: "Uninstall",
      title: "Uninstall programs",
      lead: "Everything you have installed. After removing one, WinClean looks for what it left and asks before deleting it.",
      filter: "Find a program",
      sort: { name: "Name", bytes: "Size", installed: "Date" },
      sortLabel: "Sort by",
      loading: "Looking for programs…",
      failed: "The list of programs could not be read.",
      count: (n) => (n === 1 ? "1 program" : `${n} programs`),
      none: "No program matches.",
      store: "Microsoft Store",
      shared: "Used by other programs",
      broken: "No uninstaller",
      noSize: "—",
      uninstall: "Uninstall",
      show: { all: "All", desktop: "Desktop", store: "Store", broken: "No uninstaller" },
      showLabel: "Show",
      point: "Find by its window",
      pointTitle: "Open the program's window",
      pointBody: "Click it or open it from the taskbar. WinClean will tell you which program it is. You have 20 seconds.",
      pointUnknown: (file) => `That window belongs to ${file}, which is not in the list of installed programs.`,
      pointCancel: "Back to the list",
      pointNothing: "No program window was opened.",
      copyList: "Copy the list",
      columns: ["Program", "Version", "Publisher", "Installed", "Size"],
      openFolder: "Open its folder",
      byWindows: "Windows removes it, without questions.",
      canBeQuiet: "It can be uninstalled without questions.",
      cannotBeQuiet: "You have to follow the steps of its uninstaller.",
      quiet: "Uninstall without questions",
      quietStep: "Its uninstaller works on its own.",
      quietNote: "Each program uses its usual options. Windows may ask for permission.",
      quietSome: (n, total) => `${n} of ${total} allow it.`,
      quietWaiting: (name) => `Removing ${name}`,
      quietWaitingBody: "If Windows asks for permission, accept it. If it does not finish after a few minutes, go back and uninstall it with questions.",
      force: "Remove by force",
      forceHint: "If its uninstaller fails, you can remove it by force.",
      forceTitle: (name) => `Remove ${name} by force?`,
      forceBody: "Use it only if its uninstaller does not work. WinClean does not know everything the program changed in Windows, so something may stay.",
      forceSteps: ["Close the program.", "WinClean looks for its files, shortcuts, services and registry entries, and shows you the list.", "You choose what to remove. Files go to the Recycle Bin and a copy of the rest is kept."],
      forceLook: "See what would go",
      forceFound: (name) => `This is what ${name} has`,
      forceFoundBody: "Nothing has been touched yet. Close the program before you go on.",
      forceRemove: (n) => (n === 1 ? "Remove 1 item" : `Remove ${n} items`),
      forcePartly: "What you chose has been removed",
      forceNoFolder: "WinClean is not sure which folder is its own, so its files would stay on the PC. Nothing has been touched yet.",
      forceKept: "It could not be removed completely",
      forceKeptBody: "Something is in use. Close the program and try again: it is still in the list.",
      mark: "Select",
      markedCount: (n) => (n === 1 ? "1 program selected" : `${n} programs selected`),
      uninstallMany: (n) => (n === 1 ? "Uninstall 1 program" : `Uninstall ${n} programs`),
      confirmMany: (n) => `Uninstall ${n} programs?`,
      manyBody: "They are removed one by one. Each one opens its own uninstaller, and then we show you its leftovers.",
      step: (n, total) => `${n} of ${total}`,
      skip: "Skip this one",
      skipNote: "Changed your mind about this one? Skip it and go on with the rest.",
      stop: "Stop here",
      skipped: "You skipped it",
      summaryTitle: (n) => (n === 0 ? "No programs were uninstalled" : n === 1 ? "1 program uninstalled" : `${n} programs uninstalled`),
      noLeftovers: "No leftovers deleted",
      keptCount: (n) => (n === 1 ? "1 in use, stays" : `${n} in use, stay`),
      unfinished: (name) => `You uninstalled ${name}`,
      unfinishedBody: "WinClean has not checked whether it left anything behind.",
      forget: "Leave it as it is",
      confirm: (name) => `Uninstall ${name}?`,
      steps: [
        "The program's own uninstaller opens. Follow its steps.",
        "When it finishes, WinClean looks for leftovers.",
        "You choose which ones to delete. Files go to the Recycle Bin.",
      ],
      storeSteps: ["Windows removes the app and its data from this PC.", "You can install it again from the Microsoft Store."],
      brokenSteps: [
        "Its uninstaller no longer exists, so Windows cannot remove it.",
        "WinClean looks for what is left of it and shows you the list.",
        "You choose what to delete. Files go to the Recycle Bin.",
      ],
      sharedNote: "Other programs may need it and stop opening. Remove it only if you know that none of them uses it.",
      restoreBody: "Nothing has been touched yet.",
      goOn: "Uninstall without a restore point",
      look: "Look for its leftovers",
      waiting: (name) => `Follow the steps to remove ${name}`,
      waitingBody: "Its uninstaller is open in another window. When it finishes, WinClean looks for leftovers on its own.",
      cancel: "I did not uninstall it",
      cancelNote: "Changed your mind? Go back to the list.",
      removed: (name) => `${name} is gone`,
      clean: "We found no leftovers.",
      storeClean: "Windows removed the app and its data.",
      problemTitle: "It could not be uninstalled",
      problems: {
        "not-admin": "WinClean must be opened as administrator.",
        "not-found": "That program is no longer in the list.",
        "start-failed": "Windows could not open its uninstaller. Try from Settings.",
        "remove-failed": "Windows could not remove the app. Close it and try again.",
        "still-installed": "The program is still installed.",
        "other-account": "WinClean was opened with another administrator account, so it does not look for leftovers in yours.",
        "read-failed": "It was not possible to look for leftovers. Nothing was deleted.",
      },
      openWindows: "Open Settings",
      leftTitle: (n, name) => (n === 1 ? `${name} left 1 thing behind` : `${name} left ${n} things behind`),
      leftBody: "Check the list before deleting. Nothing has been touched yet.",
      kinds: {
        program: { title: "Program files", body: "What it left in its folder." },
        shortcut: { title: "Shortcuts", body: "They no longer open anything." },
        startup: { title: "Startup", body: "Windows still tries to open it when it starts." },
        background: { title: "Services and scheduled tasks", body: "Windows tries to open them, but their program is gone. A copy is kept." },
        registry: { title: "Windows registry", body: "A copy is kept and you can bring it back from History." },
        data: { title: "Your data and settings", body: "It may have saved games, profiles or settings of yours. That is why it is not ticked." },
      },
      all: "Select all",
      noneButton: "Select none",
      remove: (n) => (n === 1 ? "Delete 1 leftover" : `Delete ${n} leftovers`),
      leave: "Leave it as it is",
      summary: (size) => `${size} to the Recycle Bin`,
      doneTitle: (n) => (n === 1 ? "1 leftover deleted" : `${n} leftovers deleted`),
      doneNone: "Nothing was deleted",
      doneBody: "The files are in the Recycle Bin. The rest can be brought back from History.",
      kept: "In use or protected: it stays as it was",
      another: "Uninstall another",
      restore: "Bring back",
      restored: "Registry, services and tasks brought back",
      restoreFailed: "Not everything could be brought back. The copy is still kept.",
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
