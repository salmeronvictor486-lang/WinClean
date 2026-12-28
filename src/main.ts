import "./styles.css";
import {
  applySettings,
  checkUpdate,
  clean,
  createRestorePoint,
  findLeftovers,
  forceUninstall,
  getAppInfo,
  getOverview,
  getProgramIcons,
  getPrograms,
  getProgramSizes,
  installUpdate,
  isPreview,
  openProgramFolder,
  openSettingsPage,
  removeLeftovers,
  restoreRegistry,
  scanCleanup,
  switchStartup,
  undoSettings,
  uninstall,
  uninstallFinished,
  windowAction,
  windowProgram,
  type WindowAction,
} from "./api";
import { detectLang, strings, type Lang } from "./i18n";
import { backdrop, icon } from "./icons";
import type {
  AppInfo,
  CategoryId,
  Cleaned,
  Found,
  Leftover,
  LeftoverKind,
  LevelId,
  Mode,
  Outcome,
  Overview,
  Pointed,
  Program,
  Removed,
  Setting,
  SettingsPage,
  Started,
  StartupProgram,
  Undo,
  UninstallProblem,
  UpdateCheck,
  UpdateProblem,
  Usage,
} from "./types";

/** Games have their own page. */
const CATEGORIES: CategoryId[] = [
  "privacy",
  "ai",
  "preinstalled-apps",
  "startup-services",
  "performance",
];
const LEVELS: LevelId[] = ["basic", "medium", "max"];
const MODES: Mode[] = [...LEVELS, "manual"];

/** Settings of other categories that also help while playing. */
const ALSO_FOR_GAMES = ["background-apps", "widgets", "edge-startup", "window-animations"];

type Sort = "name" | "bytes" | "installed";
const SORTS: Sort[] = ["name", "bytes", "installed"];
type Show = "all" | "desktop" | "store" | "broken";
const SHOWS: Show[] = ["all", "desktop", "store", "broken"];

/** What the user may miss goes last. */
const KINDS: LeftoverKind[] = ["program", "shortcut", "startup", "background", "registry", "data"];

type Theme = "system" | "light" | "dark";
/** How one of several programs ended. */
interface Uninstalled {
  name: string;
  how: "removed" | "skipped" | "failed";
  /** `null` if there was nothing to remove. */
  removed: Removed | null;
  problem?: UninstallProblem;
}

const THEMES: Theme[] = ["system", "light", "dark"];

/** What the review screen can show. "list" is a pasted one, "reverted" what is no longer as WinClean left it. */
type Reviewed = Mode | "gaming" | "list" | "reverted";

type View =
  | "home"
  | "cleanup"
  | "clean-confirm"
  | "clean-result"
  | "programs"
  | "uninstall-confirm"
  | "uninstall-force"
  | "uninstall-point"
  | "uninstall-wait"
  | "uninstall-problem"
  | "uninstall-result"
  | "leftovers"
  | "uninstall-summary"
  | "review"
  | "active"
  | "history"
  | "update"
  | "search"
  | "list"
  | "busy"
  | "restore-problem"
  | "result"
  | CategoryId;

const state = {
  lang: detectLang() as Lang,
  view: "home" as View,
  /** Page that "Back" returns to from the review screen. */
  cameFrom: "home" as View,
  theme: (THEMES.find((id) => id === localStorage.getItem("winclean.theme")) ?? "system") as Theme,
  query: "",
  /** Text in the box to paste a list. */
  pasted: "",
  /** What the last "Copy" did, until another page is opened. */
  copied: null as { what: string; ok: boolean } | null,
  /** It was opened for the first time after an update. */
  justUpdated: false,
  mode: "basic" as Mode,
  /** What the review screen shows. */
  reviewing: "basic" as Reviewed,
  /** Changes picked one by one in the category pages. */
  manual: new Set<string>(),
  info: null as AppInfo | null,
  failed: false,
  loading: true,
  settings: [] as Setting[],
  history: [] as Overview["history"],
  before: null as Overview["before"],
  now: null as Usage | null,
  cleanup: [] as Overview["cleanup"],
  display: null as Overview["display"],
  disk: null as Overview["disk"],
  startup: [] as Overview["startup"],
  restorable: [] as Overview["restorable"],
  /** `null` while the list is being read. */
  programs: null as Program[] | null,
  programsFailed: false,
  icons: {} as Record<string, string>,
  programQuery: "",
  sort: "name" as Sort,
  show: "all" as Show,
  /** Id of the one with its details open. */
  opened: null as string | null,
  /** Why the window that was opened gave no program. */
  pointed: null as string | null,
  /** Uninstall without questions the ones that can. */
  quiet: false,
  /** Without its uninstaller, as a last resort. */
  forced: false,
  startupFailed: false,
  /** Ids ticked in the list, to uninstall several. */
  marked: new Set<string>(),
  /** The ones being uninstalled, one after another. */
  queue: [] as Program[],
  results: [] as Uninstalled[],
  /** The one being uninstalled. */
  program: null as Program | null,
  unfinished: null as Overview["unfinished"],
  uninstallRestore: false,
  uninstallProblem: "start-failed" as UninstallProblem,
  leftovers: [] as Leftover[],
  toRemove: new Set<number>(),
  /** `null` if there was nothing to remove. */
  removed: null as Removed | null,
  /** Result of the last "Bring back registry". */
  broughtBack: null as "yes" | "no" | null,
  /** What goes on after a restore point fails. */
  restoringFor: "apply" as "apply" | "uninstall",
  /** `null` until it has been worked out. */
  found: null as Found[] | null,
  scanFailed: false,
  toClean: new Set<string>(),
  cleaned: { items: [] as Cleaned[], crashed: false },
  /** Last answer about new versions. `null` until there is one. */
  update: null as UpdateCheck | null,
  checkingUpdate: false,
  updateProblem: null as UpdateProblem | null,
  autoUpdate: localStorage.getItem("winclean.updates") !== "off",
  busy: "apply" as keyof (typeof strings)["es"]["working"],
  restoreProblem: "failed" as "disabled" | "failed",
  result: { kind: "apply" as "apply" | "undo", outcomes: [] as Outcome[], crashed: false },
  selected: new Set<string>(),
  restorePoint: true,
};

const root = document.getElementById("app") as HTMLElement;

async function refresh(): Promise<void> {
  Object.assign(state, await getOverview());
}

/** What can still be changed on this PC. */
function pending(): Setting[] {
  return state.settings.filter((s) => s.availability === "ready" && !s.isBlocked);
}

function undoable(): Setting[] {
  return state.settings.filter((s) => s.canUndo);
}

/** Each level includes the ones before it. Manual has only what was picked. */
function changesFor(mode: Reviewed): Setting[] {
  if (mode === "reverted") return pending().filter((s) => s.canUndo);
  if (mode === "list") {
    const ids = new Set(state.pasted.match(/[a-z]+(?:-[a-z]+)*/g));
    return pending().filter((s) => ids.has(s.id));
  }
  if (mode === "manual") return pending().filter((s) => state.manual.has(s.id));
  if (mode === "gaming") return pending().filter(isForGames);
  return pending().filter((s) => inLevel(s, mode));
}

function inLevel(s: Setting, level: LevelId): boolean {
  return s.level !== "gaming" && LEVELS.indexOf(s.level) <= LEVELS.indexOf(level);
}

function isForGames(s: Setting): boolean {
  return s.category === "gaming" || ALSO_FOR_GAMES.includes(s.id);
}

/** As Windows shows it: 1 GB = 1024 MB. */
function size(bytes: number): string {
  const units = ["KB", "MB", "GB"];
  let value = bytes / 1024;
  let unit = 0;
  while (value >= 1000 && unit < units.length - 1) {
    value /= 1024;
    unit++;
  }
  const digits = unit === 2 ? 1 : 0;
  const text = new Intl.NumberFormat(state.lang, { maximumFractionDigits: digits }).format(
    bytes && value < 1 ? 1 : value,
  );
  return `${text} ${units[unit]}`;
}

/** Error details come from Windows, so they are never treated as HTML. */
function escape(text: string): string {
  return text.replace(/[&<>"']/g, (c) => `&#${c.charCodeAt(0)};`);
}

function describe(s: Setting): string {
  const t = strings[state.lang];
  return `
    <span class="change-main">
      <span class="change-name">${s.name[state.lang]}</span>
      <span class="change-about">${s.about[state.lang]}</span>
      <span class="change-loses">${t.youLose} ${s.loses[state.lang]}</span>
    </span>`;
}

function tags(s: Setting): string {
  const t = strings[state.lang];
  return `
    <span class="tags">
      ${s.documentedHere ? "" : `<span class="unsure">${t.undocumentedTag}</span>`}
      <span class="risk ${s.risk}">${t.risk[s.risk]}</span>
      ${s.undo === "full" ? "" : `<span class="undo-${s.undo}">${t.undo[s.undo]}</span>`}
    </span>`;
}

/** One warning per page instead of repeating it on every line. */
function editionNote(list: Setting[]): string {
  const unsure = list.some((s) => s.availability === "ready" && !s.documentedHere);
  return unsure ? `<p class="notice">${strings[state.lang].undocumented}</p>` : "";
}

function meter(text: string, value: number, max: number): string {
  return `<p class="meter">${text}<progress value="${value}" max="${max}" aria-hidden="true"></progress></p>`;
}

/** Something changed back what WinClean had switched off. */
function revertedNote(): string {
  const t = strings[state.lang].reverted;
  const count = changesFor("reverted").length;
  if (!count) return "";
  return `
    <section class="offer">
      <p><b>${t.title(count)}</b>${t.body}</p>
      <button class="primary" data-key="reverted" data-go="review-reverted">${t.look}</button>
    </section>`;
}

/** Its uninstaller restarted the PC, or WinClean was closed too soon. */
function unfinishedNote(): string {
  const t = strings[state.lang].programs;
  if (!state.unfinished || !state.info?.isElevated) return "";
  return `
    <section class="offer">
      <p><b>${t.unfinished(escape(state.unfinished))}</b>${t.unfinishedBody}</p>
      <button class="small" data-key="forget-uninstall" data-run="forget-uninstall">${t.forget}</button>
      <button class="primary" data-key="resume-uninstall" data-run="resume-uninstall">${t.look}</button>
    </section>`;
}

function updatedNote(): string {
  const t = strings[state.lang];
  if (!state.justUpdated || !state.info) return "";
  return `<section class="offer" role="status"><p><b>${t.updated(state.info.version)}</b>${t.updatedBody}</p></section>`;
}

function homeView(): string {
  const t = strings[state.lang];
  const { mode } = state;
  const count = changesFor(mode).length;

  const levels = MODES.map((id, i) => {
    const bars = LEVELS.map((_, b) => `<i${b <= i ? ' class="on"' : ""}></i>`).join("");
    return `<button class="level" role="radio" data-key="level-${id}" data-level="${id}"
        aria-checked="${id === mode}" tabindex="${id === mode ? 0 : -1}">
        ${id === "manual" ? icon("manual") : `<span class="bars" aria-hidden="true">${bars}</span>`}
        <span class="level-name">${t.levels[id].name}</span>
        <span class="level-hint">${t.levels[id].hint}</span>
      </button>`;
  }).join("");

  const areas = t.areas
    .map((a) => {
      const inside = MODES.indexOf(a.from) <= MODES.indexOf(mode);
      return `<li class="${inside ? "in" : "out"}">${inside ? icon("check") : "<b></b>"}<span>${a.text}</span>
        <span class="sr">${inside ? t.included : t.notIncluded}</span></li>`;
    })
    .join("");

  const steps = t.manualSteps.map((s, i) => `<li><b>${i + 1}</b><span>${s}</span></li>`).join("");

  const possible = state.settings.filter(
    (s) => s.availability === "ready" && mode !== "manual" && inLevel(s, mode),
  );
  const progress = possible.length
    ? meter(t.progress(possible.length - count, possible.length), possible.length - count, possible.length)
    : "";

  const action = state.loading
    ? `<p class="note">${t.loading}</p>`
    : mode !== "manual" && !count
    ? `<p class="note">${t.allDone}</p>`
    : mode === "manual" && !count
      ? `<button class="primary" data-key="choose" data-go="privacy">${t.choose}${icon("arrow")}</button>`
      : `<button class="primary" data-key="review" data-go="review">${t.review(count)}${icon("arrow")}</button>`;
  const useList = mode === "manual" ? `<button class="small" data-key="list" data-go="list">${t.list.open}</button>` : "";

  return `
    <div class="page">
      ${updateOffer() || updatedNote()}
      ${unfinishedNote()}
      ${revertedNote()}
      <h1>${t.homeTitle}</h1>
      <p class="lead">${t.homeBody}</p>
      <div class="levels" role="radiogroup" aria-label="${t.levelsLabel}">${levels}</div>
      <section class="detail">
        <p class="detail-body">${t.levels[mode].body}</p>
        ${mode === "manual" ? `<ol class="areas steps">${steps}</ol>` : `<ul class="areas">${areas}</ul>`}
        ${progress}
      </section>
    </div>
    <footer class="bar">
      <p class="never">${icon("shield")}${t.never}</p>
      ${useList}${action}
    </footer>`;
}

function reviewView(): string {
  const t = strings[state.lang];
  const list = changesFor(state.reviewing);
  const picked = list.filter((c) => state.selected.has(c.id));
  const allowed = state.info?.isElevated === true;
  const count: Record<Undo, number> = { full: 0, reinstall: 0, "data-loss": 0 };
  for (const c of picked) count[c.undo]++;

  const rows = list
    .map(
      (c) => `
      <li>
        <label class="change">
          <input type="checkbox" data-key="pick-${c.id}" data-pick="${c.id}"${state.selected.has(c.id) ? " checked" : ""}>
          ${describe(c)}
          <span class="change-state">
            <span class="sr">${t.now}: </span>${c.allowed[state.lang]}${icon("arrow")}<span class="sr">${t.after}: </span><b>${c.blocked[state.lang]}</b>
          </span>
          ${tags(c)}
        </label>
      </li>`,
    )
    .join("");

  return `
    <div class="page">
      <button class="back" data-key="back" data-go="${state.cameFrom}">${icon("back")}${t.back}</button>
      <h1>${t.reviewTitle}</h1>
      <p class="lead">${t.reviewBody}</p>
      ${editionNote(list)}
      ${state.reviewing !== "manual" && list.some((s) => s.undo !== "full") ? `<p class="notice">${t.notTicked}</p>` : ""}
      <ul class="changes">${rows}</ul>
    </div>
    <footer class="bar">
      <label class="restore"><input type="checkbox" data-key="restore" data-restore${state.restorePoint ? " checked" : ""}><span>${t.restorePoint}<small>${t.restoreNote}</small></span></label>
      <span class="summary" role="status">${t.summary(count)}</span>
      <button class="primary" data-key="apply" data-run="apply"${picked.length && allowed ? "" : " disabled"}>${t.apply(picked.length)}</button>
    </footer>`;
}

/** A setting that has nothing to switch: done, or not possible here. */
function fixedRow(s: Setting): string {
  const t = strings[state.lang];
  const note =
    s.availability !== "ready"
      ? t.unavailable[s.availability]
      : s.canUndo
        ? s.isBlocked
          ? t.byWinClean
          : t.reverted.tag
        : s.undo === "reinstall"
          ? t.notInstalled
          : t.alreadyBlocked;
  return `
    <li>
      <div class="change fixed${s.availability === "ready" ? "" : " off"}">
        ${describe(s)}
        <span class="change-state">${s.isBlocked ? `<b>${s.blocked[state.lang]}</b>` : ""}</span>
        <span class="tags"><span>${note}</span></span>
        ${s.canUndo ? undoButton(s) : ""}
      </div>
    </li>`;
}

function undoButton(s: Setting): string {
  const t = strings[state.lang];
  const off = state.info?.isElevated ? "" : " disabled";
  return `<button class="small" data-key="undo-${s.id}" data-undo="${s.id}" aria-label="${t.undoOne}: ${s.name[state.lang]}"${off}>${t.undoOne}</button>`;
}

/** The switch shows the Windows feature itself: on now, off once picked. */
function switchRow(c: Setting): string {
  if (c.availability !== "ready" || c.isBlocked) return fixedRow(c);
  const picked = state.manual.has(c.id);
  return `
    <li>
      <label class="change manual${picked ? " picked" : ""}">
        ${describe(c)}
        <span class="change-state">${
          picked
            ? `${c.allowed[state.lang]}${icon("arrow")}<b>${c.blocked[state.lang]}</b>`
            : c.allowed[state.lang]
        }</span>
        ${tags(c)}
        <input type="checkbox" role="switch" class="switch" data-key="switch-${c.id}" data-switch="${c.id}"${picked ? "" : " checked"}>
      </label>
    </li>`;
}

function manualBar(): string {
  const t = strings[state.lang];
  const total = changesFor("manual").length;
  return `
    <footer class="bar">
      <p class="never" role="status">${t.picked(total)}</p>
      <button class="primary" data-key="review" data-go="review-manual"${total ? "" : " disabled"}>${t.review(total)}${icon("arrow")}</button>
    </footer>`;
}

/** Startup programs that WinClean switched off. */
function switchedOff(): StartupProgram[] {
  return state.startup.filter((p) => !p.on);
}

/** Names and commands come from this PC, so they are never treated as HTML. */
function startupList(): string {
  const t = strings[state.lang].startup;
  const rows = state.startup
    .map(
      (p) => `
      <li class="outcome starts">
        <span class="change-main"><span class="change-name">${escape(p.name)}</span><code>${escape(p.command)}</code></span>
        <span>${p.everyone ? t.everyone : t.you}</span>
        ${
          p.fixed
            ? `<span class="fixed-start">${t.fixed}</span>`
            : `<input class="switch" type="checkbox" role="switch" data-key="start-${escape(p.id)}" data-startup="${escape(p.id)}" aria-label="${t.toggle(escape(p.name))}"${p.on ? " checked" : ""}${state.info?.isElevated ? "" : " disabled"}>`
        }
      </li>`,
    )
    .join("");
  return `
    <h2 class="section">${t.title}</h2>
    <div class="notice with-button"><p>${t.body}</p>${openButton("startup-apps", t.open)}</div>
    ${state.startupFailed ? `<p class="notice" role="alert">${t.failed}</p>` : ""}
    ${rows ? `<ul class="changes plain">${rows}</ul>` : state.loading ? "" : `<p class="lead">${t.empty}</p>`}`;
}

function categoryView(id: CategoryId): string {
  const t = strings[state.lang];
  const list = state.settings.filter((c) => c.category === id);
  return `
    <div class="page">
      <h1>${t.categories[id]}</h1>
      <p class="lead">${t.manualLead}</p>
      ${editionNote(list)}
      <ul class="changes">${list.map(switchRow).join("")}</ul>
      ${id === "startup-services" ? startupList() : ""}
    </div>
    ${manualBar()}`;
}

/** Without accents or capitals, so "publicidad" and "Públicidad" are the same. */
function plain(text: string): string {
  return text.normalize("NFD").replace(/\p{M}/gu, "").toLowerCase();
}

function searchResults(): string {
  const t = strings[state.lang];
  const words = plain(state.query).split(/\s+/).filter(Boolean);
  if (!words.length) return `<p class="lead">${t.search.hint}</p>`;
  const list = state.settings.filter((s) => {
    const parts = [s.name, s.about, s.loses].map((part) => part[state.lang]);
    const text = plain([...parts, t.categories[s.category]].join(" "));
    return words.every((word) => text.includes(word));
  });
  if (!list.length) return `<p class="lead" role="status">${t.search.none}</p>`;
  return `
    <p class="lead" role="status">${t.search.found(list.length)}</p>
    ${editionNote(list)}
    <ul class="changes">${list.map(switchRow).join("")}</ul>`;
}

function searchView(): string {
  const t = strings[state.lang].search;
  return `
    <div class="page">
      <h1>${t.label}</h1>
      <input type="search" data-key="query" data-query aria-label="${t.label}" value="${escape(state.query)}" spellcheck="false" autocomplete="off">
      <div id="results">${searchResults()}</div>
    </div>
    ${manualBar()}`;
}

/** Text to take elsewhere: always visible before it is copied. */
function copyBox(what: string, label: string, text: string): string {
  const t = strings[state.lang];
  const done = state.copied?.what === what ? (state.copied.ok ? t.copied : t.copyFailed) : "";
  return `
    <textarea readonly data-key="text-${what}" data-text="${what}" aria-label="${label}" spellcheck="false">${escape(text)}</textarea>
    <p class="copy"><button class="small" data-key="copy-${what}" data-copy="${what}">${t.copy}</button><span role="status">${done}</span></p>`;
}

function listView(): string {
  const t = strings[state.lang];
  const l = t.list;
  const mine = undoable().map((s) => s.id);
  return `
    <div class="page">
      <button class="back" data-key="back" data-go="back">${icon("back")}${t.back}</button>
      <h1>${l.title}</h1>
      <p class="lead">${l.lead}</p>
      <h2 class="section">${l.yours}</h2>
      ${mine.length ? copyBox("list", l.yours, ["WinClean", ...mine].join("\n")) : `<p class="lead">${l.yoursEmpty}</p>`}
      <h2 class="section">${l.paste}</h2>
      <p class="lead">${l.pasteBody}</p>
      <textarea data-key="paste" data-paste aria-label="${l.pasteLabel}" placeholder="${l.pasteLabel}" spellcheck="false" maxlength="20000">${escape(state.pasted)}</textarea>
    </div>
    <footer class="bar">
      <p class="never"></p>
      <button class="primary" data-key="review" data-go="review-list"></button>
    </footer>`;
}

/** The button follows what is in the box, without drawing the page again. */
function updateListButton(): void {
  const button = root.querySelector<HTMLButtonElement>('[data-go="review-list"]');
  if (!button) return;
  const count = changesFor("list").length;
  const t = strings[state.lang];
  button.disabled = !count;
  button.innerHTML = state.pasted.trim() ? `${t.list.review(count)}${count ? icon("arrow") : ""}` : t.review(0);
}

/** For bug reports. Only ids and states: nothing that says who uses the PC. */
function report(): string {
  const { info, settings, history } = state;
  const stateOf = (s: Setting): string =>
    s.availability !== "ready" ? s.availability : s.isBlocked ? "blocked" : "allowed";
  const failed = new Set(history.filter((e) => !e.ok).map((e) => `${e.id}: ${e.kind} failed`));
  return [
    `WinClean ${info?.version ?? "?"}`,
    `Windows ${info?.windowsBuild ?? "?"} (${info?.windowsGeneration}, ${info?.edition})`,
    `Administrator: ${info?.isElevated ? "yes" : "no"}`,
    "",
    ...settings.map((s) => `${s.id}: ${stateOf(s)}${s.canUndo ? " (WinClean)" : ""}`),
    ...(failed.size ? ["", ...failed] : []),
  ].join("\n");
}

function openButton(page: SettingsPage, label: string, about = label): string {
  return `<button class="small" data-key="open-${page}" data-open="${page}" aria-label="${about}">${label}</button>`;
}

function gamingView(): string {
  const t = strings[state.lang];
  const g = t.gaming;
  const { display } = state;
  const slow = display !== null && display.hz < display.maxHz;
  const forGames = state.settings.filter(isForGames);
  const list = [
    ...forGames.filter((s) => s.category === "gaming"),
    ...forGames.filter((s) => s.category !== "gaming"),
  ];
  const count = changesFor("gaming").length;
  const check = (page: SettingsPage, title: string, tip: string, kind = ""): string => `
    <li class="check ${kind}">
      ${icon(kind === "ok" ? "check" : page === "display" ? "screen" : page === "game-mode" ? "gaming" : "startup-services")}
      <span class="change-main"><span class="change-name">${title}</span>${tip ? `<span class="change-loses">${tip}</span>` : ""}</span>
      ${kind === "ok" ? "" : openButton(page, g.open, `${g.open}: ${title}`)}
    </li>`;
  const rows = list
    .map((s) =>
      s.availability !== "ready" || s.isBlocked
        ? fixedRow(s)
        : `<li><div class="change fixed">
            ${describe(s)}
            <span class="change-state">${s.allowed[state.lang]}${icon("arrow")}<b>${s.blocked[state.lang]}</b></span>
            ${tags(s)}
          </div></li>`,
    )
    .join("");
  return `
    <div class="page">
      <h1>${g.title}</h1>
      <p class="lead">${g.lead}</p>
      <h2 class="section">${g.checks}</h2>
      <ul class="changes checks">
        ${
          display === null
            ? ""
            : slow
              ? check("display", g.screen(display.hz, display.maxHz), g.screenTip, "warn")
              : check("display", g.screenOk(display.hz), "", "ok")
        }
        ${check("game-mode", g.mode, g.modeTip)}
        ${check("startup-apps", g.startup, g.startupTip)}
      </ul>
      <h2 class="section">${g.changes}</h2>
      <p class="lead">${g.battery}</p>
      ${editionNote(list)}
      <ul class="changes">${rows}</ul>
      <p class="notice">${g.leftOut}</p>
    </div>
    <footer class="bar">
      <p class="never">${icon("shield")}${t.never}</p>
      ${
        state.loading || state.failed
          ? ""
          : count
            ? `<button class="primary" data-key="review" data-go="review-gaming">${t.review(count)}${icon("arrow")}</button>`
            : `<p class="note">${g.done}</p>`
      }
    </footer>`;
}

/** Ticked places that really have something to delete. */
function picksToClean(): Found[] {
  return (state.found ?? []).filter((f) => f.files > 0 && state.toClean.has(f.id));
}

function total(list: { bytes: number }[]): number {
  return list.reduce((sum, item) => sum + item.bytes, 0);
}

function diskMeter(): string {
  const { disk } = state;
  if (!disk) return "";
  const text = strings[state.lang].clean.disk(size(disk.freeBytes), size(disk.totalBytes));
  return meter(text, disk.totalBytes - disk.freeBytes, disk.totalBytes);
}

function cleanupView(): string {
  const t = strings[state.lang];
  const c = t.clean;
  const number = new Intl.NumberFormat(state.lang);
  const picks = picksToClean();
  const rows = state.cleanup
    .map((item) => {
      const found = state.found?.find((f) => f.id === item.id);
      const usable = found?.availability === "ready" && found.files > 0;
      const amount = !found
        ? `<span class="change-state">${state.scanFailed ? "" : c.scanning}</span>`
        : found.availability !== "ready"
          ? `<span class="change-state">${t.unavailable[found.availability]}</span>`
          : found.files === 0
            ? `<span class="change-state">${c.empty}</span>`
            : `<span class="change-state"><b class="amount">${size(found.bytes)}</b></span>
               <span class="tags">${c.files(found.files, number.format(found.files))}</span>`;
      return `
      <li>
        <label class="change${usable ? "" : " none"}">
          <input type="checkbox" data-key="clean-${item.id}" data-clean="${item.id}"${usable && state.toClean.has(item.id) ? " checked" : ""}${usable ? "" : " disabled"}>
          <span class="change-main">
            <span class="change-name">${item.name[state.lang]}</span>
            <span class="change-about">${item.about[state.lang]}</span>
            <span class="change-loses">${t.youLose} ${item.loses[state.lang]}</span>
            ${item.places.length ? `<code>${item.places.join(" · ")}</code>` : ""}
          </span>
          ${amount}
        </label>
      </li>`;
    })
    .join("");
  return `
    <div class="page">
      <h1>${c.title}</h1>
      <p class="lead">${c.lead}</p>
      ${diskMeter()}
      ${state.scanFailed ? `<p class="notice" role="status">${c.scanFailed}</p>` : ""}
      <ul class="changes">${rows}</ul>
      <div class="notice with-button"><p>${c.more}</p>${openButton("storage", c.openStorage)}</div>
    </div>
    <footer class="bar">
      <p class="never" role="status">${state.found === null ? "" : picks.length ? c.noUndo : c.nothing}</p>
      <button class="primary" data-key="clean" data-go="clean-confirm"${picks.length && state.info?.isElevated ? "" : " disabled"}>${c.ask(size(total(picks)))}${icon("arrow")}</button>
    </footer>`;
}

function cleanConfirmView(): string {
  const t = strings[state.lang];
  const c = t.clean;
  const picks = picksToClean();
  const rows = picks
    .map((f) => {
      const item = state.cleanup.find((i) => i.id === f.id);
      return `<li class="outcome"><span class="change-main"><span class="change-name">${item?.name[state.lang]}</span>
        <span class="change-loses">${t.youLose} ${item?.loses[state.lang]}</span></span><span>${size(f.bytes)}</span></li>`;
    })
    .join("");
  return `
    <div class="page">
      <button class="back" data-key="back" data-go="cleanup-again">${icon("back")}${t.back}</button>
      <h1>${c.confirm(size(total(picks)))}</h1>
      <p class="lead">${c.confirmBody}</p>
      <ul class="changes plain">${rows}</ul>
      <p class="notice">${c.confirmTip}</p>
    </div>
    <footer class="bar">
      <p class="never"></p>
      <button class="small" data-key="cancel" data-go="cleanup-again">${t.back}</button>
      <button class="primary danger" data-key="sure" data-run="clean">${c.sure}</button>
    </footer>`;
}

function cleanResultView(): string {
  const t = strings[state.lang];
  const c = t.clean;
  const { items, crashed } = state.cleaned;
  const freed = total(items);
  const rows = items
    .map((r) => {
      const item = state.cleanup.find((i) => i.id === r.id);
      const note = r.problem ? t.problems[r.problem] : r.kept ? c.kept(r.kept) : "";
      return `<li class="outcome ${r.problem ? "bad" : "good"}">
        ${icon(r.problem ? "close" : "check")}
        <span class="change-main"><span class="change-name">${item ? item.name[state.lang] : escape(r.id)}</span>
          ${note ? `<span class="change-loses">${note}</span>` : ""}</span>
        <span>${r.problem ? "" : size(r.bytes)}</span>
      </li>`;
    })
    .join("");
  return `
    <div class="page">
      <h1>${freed ? c.freed(size(freed)) : c.freedNone}</h1>
      <p class="lead" role="status">${crashed ? c.crashed : freed ? c.freedBody : ""}</p>
      ${crashed ? "" : diskMeter()}
      <ul class="changes">${rows}</ul>
    </div>
    <footer class="bar">
      <p class="never"></p>
      <button class="small" data-key="again" data-go="cleanup">${t.cleanup}</button>
      <button class="primary" data-key="finish" data-go="home">${t.finish}</button>
    </footer>`;
}

/** Programs that match the box, in the chosen order. */
function programList(): Program[] {
  const words = plain(state.programQuery).split(/\s+/).filter(Boolean);
  const list = (state.programs ?? []).filter((p) => {
    if (state.show === "store" ? !p.store : state.show === "desktop" ? p.store : state.show === "broken" && !p.broken) return false;
    const text = plain(`${p.name} ${p.publisher}`);
    return words.every((word) => text.includes(word));
  });
  const { sort } = state;
  const byName = (a: Program, b: Program): number => a.name.localeCompare(b.name, state.lang);
  if (sort === "bytes") return list.sort((a, b) => (b.bytes ?? -1) - (a.bytes ?? -1) || byName(a, b));
  if (sort === "installed") {
    return list.sort((a, b) => (b.installed ?? "").localeCompare(a.installed ?? "") || byName(a, b));
  }
  return list.sort(byName);
}

/** Everything about a program is written by the program: never HTML. */
function programFacts(p: Program): string {
  const day = p.installed ? new Date(`${p.installed}T00:00:00`) : null;
  const date =
    day && !Number.isNaN(day.getTime())
      ? new Intl.DateTimeFormat(state.lang, { dateStyle: "medium" }).format(day)
      : "";
  return [p.publisher, p.version, date].filter(Boolean).map(escape).join(" · ");
}

/** The icon of a program or, until it arrives or if it has none, its initial. */
function programIcon(p: Program): string {
  const image = state.icons[p.id];
  // Store logos are often white, made for a dark tile.
  return image
    ? `<img class="app-icon${p.store ? " tile" : ""}" src="${escape(image)}" alt="">`
    : `<span class="initial" data-icon="${escape(p.id)}" aria-hidden="true">${escape([...p.name][0]?.toUpperCase() ?? "")}</span>`;
}

function programDetails(p: Program): string {
  const t = strings[state.lang].programs;
  const off = state.info?.isElevated ? "" : " disabled";
  const notes = [
    p.store ? t.byWindows : p.broken ? "" : p.quiet ? t.canBeQuiet : t.cannotBeQuiet,
    p.force ? t.forceHint : "",
  ].filter(Boolean);
  return `
    <div class="program-more">
      ${p.folder ? `<code>${escape(p.folder)}</code>` : ""}
      ${notes.map((n) => `<p>${n}</p>`).join("")}
      <div class="copy">
        ${p.folder ? `<button class="small" data-key="folder-${escape(p.id)}" data-folder="${escape(p.id)}">${t.openFolder}</button>` : ""}
        ${p.force ? `<button class="small" data-key="force-${escape(p.id)}" data-force="${escape(p.id)}"${off}>${t.force}</button>` : ""}
      </div>
    </div>`;
}

/** The list to paste in a sheet or keep before formatting the PC. */
function programsAsText(): string {
  const t = strings[state.lang].programs;
  const cell = (text: string): string => text.replace(/\s+/g, " ");
  const rows = programList().map((p) => [p.name, p.version, p.publisher, p.installed ?? "", p.bytes === null ? "" : size(p.bytes)]);
  return [t.columns, ...rows].map((row) => row.map(cell).join("\t")).join("\r\n");
}

function programResults(): string {
  const t = strings[state.lang].programs;
  if (state.programsFailed) return `<p class="notice" role="status">${t.failed}</p>`;
  if (!state.programs) return `<p class="lead" role="status">${t.loading}</p>`;
  const list = programList();
  if (!list.length) return `<p class="lead" role="status">${t.none}</p>`;
  const off = state.info?.isElevated ? "" : " disabled";
  const rows = list
    .map((p) => {
      const marks = [p.store && t.store, p.shared && t.shared, p.broken && t.broken].filter(Boolean);
      const name = escape(p.name);
      return `
      <li class="program">
        <input type="checkbox" data-key="mark-${escape(p.id)}" data-mark="${escape(p.id)}" aria-label="${t.mark}: ${name}"${state.marked.has(p.id) ? " checked" : ""}${off}>
        ${programIcon(p)}
        <span class="change-main">
          <button class="change-name more" data-key="more-${escape(p.id)}" data-more="${escape(p.id)}" aria-expanded="${state.opened === p.id}"><span>${name}</span>${icon("arrow")}</button>
          <span class="change-loses">${programFacts(p)}</span>
          ${marks.length ? `<span class="mark-text${p.shared || p.broken ? " warn" : ""}">${marks.join(" · ")}</span>` : ""}
        </span>
        <span class="program-size" data-size="${escape(p.id)}">${p.bytes === null ? t.noSize : size(p.bytes)}</span>
        <button class="small" data-key="program-${escape(p.id)}" data-program="${escape(p.id)}" aria-label="${t.uninstall}: ${name}"${off}>${t.uninstall}</button>
        ${state.opened === p.id ? programDetails(p) : ""}
      </li>`;
    })
    .join("");
  return `<p class="total" role="status">${t.count(list.length)}</p><ul class="changes programs">${rows}</ul>`;
}

/** Only those still in the list. */
function markedPrograms(): Program[] {
  return (state.programs ?? []).filter((p) => state.marked.has(p.id));
}

/** "2 of 3", while there are several. */
function queueStep(): string {
  const { queue, results } = state;
  return queue.length > 1 ? `<p class="total">${strings[state.lang].programs.step(results.length + 1, queue.length)}</p>` : "";
}

function programsView(): string {
  const all = strings[state.lang];
  const t = all.programs;
  const marked = markedPrograms().length;
  const orders = SORTS.map(
    (id) =>
      `<button data-key="sort-${id}" data-sort="${id}" aria-pressed="${state.sort === id}">${t.sort[id]}</button>`,
  ).join("");
  const shows = SHOWS.map(
    (id) =>
      `<button data-key="show-${id}" data-show="${id}" aria-pressed="${state.show === id}">${t.show[id]}</button>`,
  ).join("");
  return `
    <div class="page">
      <h1>${t.title}</h1>
      <p class="lead">${t.lead}</p>
      <div class="filter">
        <input type="search" data-key="program-query" data-program-query aria-label="${t.filter}" placeholder="${t.filter}" value="${escape(state.programQuery)}" spellcheck="false" autocomplete="off">
        <div class="lang" role="group" aria-label="${t.sortLabel}">${orders}</div>
      </div>
      <div class="filter more-filters">
        <div class="lang" role="group" aria-label="${t.showLabel}">${shows}</div>
        <button class="small" data-key="point" data-run="point"${state.programs ? "" : " disabled"}>${icon("target")}${t.point}</button>
        <button class="small" data-key="copy-programs" data-copy="programs"${state.programs?.length ? "" : " disabled"}>${state.copied?.what === "programs" ? (state.copied.ok ? all.copied : all.copyFailed) : t.copyList}</button>
      </div>
      ${state.pointed ? `<p class="notice" role="status">${state.pointed}</p>` : ""}
      <div id="programs">${programResults()}</div>
    </div>
    ${
      marked
        ? `<footer class="bar">
            <p class="never" role="status">${t.markedCount(marked)}</p>
            <button class="small" data-key="unmark" data-run="unmark">${t.noneButton}</button>
            <button class="primary danger" data-key="uninstall-marked" data-run="uninstall-marked">${t.uninstallMany(marked)}</button>
          </footer>`
        : ""
    }`;
}

function uninstallConfirmView(): string {
  const t = strings[state.lang];
  const { program, queue } = state;
  if (!program) return programsView();
  if (queue.length > 1) return uninstallManyView();
  const usual = program.store ? t.programs.storeSteps : program.broken ? t.programs.brokenSteps : t.programs.steps;
  const steps = state.quiet && program.quiet && !program.store ? [t.programs.quietStep, ...usual.slice(1)] : usual;
  return `
    <div class="page">
      <button class="back" data-key="back" data-go="programs-again">${icon("back")}${t.back}</button>
      <div class="program-title">${programIcon(program)}<h1>${t.programs.confirm(escape(program.name))}</h1></div>
      <p class="lead">${programFacts(program)}</p>
      ${program.shared ? `<p class="notice">${t.programs.sharedNote}</p>` : ""}
      <ol class="areas steps next">${steps.map((s, i) => `<li><b>${i + 1}</b><span>${s}</span></li>`).join("")}</ol>
      ${quietBox()}
    </div>
    <footer class="bar">
      ${restoreBox()}
      <span class="summary"></span>
      <button class="primary danger" data-key="uninstall" data-run="uninstall">${program.broken ? t.programs.look : t.programs.uninstall}</button>
    </footer>`;
}

function uninstallManyView(): string {
  const t = strings[state.lang];
  const { queue } = state;
  const rows = queue
    .map(
      (p) => `
      <li class="program plain">
        ${programIcon(p)}
        <span class="change-main"><span class="change-name">${escape(p.name)}</span><span class="change-loses">${programFacts(p)}</span>${p.shared ? `<span class="mark-text warn">${t.programs.shared}</span>` : ""}</span>
      </li>`,
    )
    .join("");
  return `
    <div class="page">
      <button class="back" data-key="back" data-go="programs-again">${icon("back")}${t.back}</button>
      <h1>${t.programs.confirmMany(queue.length)}</h1>
      <p class="lead">${t.programs.manyBody}</p>
      ${queue.some((p) => p.shared) ? `<p class="notice">${t.programs.sharedNote}</p>` : ""}
      ${quietBox()}
      <ul class="changes programs">${rows}</ul>
    </div>
    <footer class="bar">
      ${restoreBox()}
      <span class="summary"></span>
      <button class="primary danger" data-key="uninstall" data-run="uninstall">${t.programs.uninstallMany(queue.length)}</button>
    </footer>`;
}

/** Only if some of the chosen ones have a way to go without questions. */
function quietBox(): string {
  const t = strings[state.lang].programs;
  const able = state.queue.filter((p) => p.quiet && !p.store && !p.broken).length;
  if (!able) return "";
  const own = state.queue.filter((p) => !p.store && !p.broken).length;
  return `<label class="restore quiet"><input type="checkbox" data-key="quiet" data-quiet${state.quiet ? " checked" : ""}><span>${t.quiet}<small>${t.quietNote}${able < own ? ` ${t.quietSome(able, own)}` : ""}</small></span></label>`;
}

function uninstallForceView(): string {
  const t = strings[state.lang];
  const { program } = state;
  if (!program) return programsView();
  return `
    <div class="page">
      <button class="back" data-key="back" data-go="programs-again">${icon("back")}${t.back}</button>
      <div class="program-title">${programIcon(program)}<h1>${t.programs.forceTitle(escape(program.name))}</h1></div>
      <p class="lead">${t.programs.forceBody}</p>
      <ol class="areas steps next">${t.programs.forceSteps.map((s, i) => `<li><b>${i + 1}</b><span>${s}</span></li>`).join("")}</ol>
    </div>
    <footer class="bar">
      ${restoreBox()}
      <span class="summary"></span>
      <button class="primary" data-key="force-look" data-run="uninstall">${t.programs.forceLook}</button>
    </footer>`;
}

function uninstallPointView(): string {
  const t = strings[state.lang].programs;
  return `
    <div class="page center" role="status">
      <span class="spinner" aria-hidden="true"></span>
      <h1>${t.pointTitle}</h1>
      <p>${t.pointBody}</p>
    </div>
    <footer class="bar">
      <p class="never"></p>
      <button class="small" data-key="back" data-go="programs-again">${t.pointCancel}</button>
    </footer>`;
}

function restoreBox(): string {
  const t = strings[state.lang];
  return `<label class="restore"><input type="checkbox" data-key="uninstall-restore" data-uninstall-restore${state.uninstallRestore ? " checked" : ""}><span>${t.restorePoint}<small>${t.restoreNote}</small></span></label>`;
}

/** What happened with each of several programs. */
function uninstallSummaryView(): string {
  const t = strings[state.lang];
  const { results } = state;
  const gone = results.filter((r) => r.how === "removed").length;
  const rows = results
    .map((r) => {
      const { done = [], kept = [] } = r.removed ?? {};
      const facts = r.problem
        ? t.programs.problems[r.problem]
        : r.how === "skipped"
          ? t.programs.skipped
          : [done.length ? t.programs.doneTitle(done.length) : t.programs.noLeftovers, kept.length ? t.programs.keptCount(kept.length) : ""]
              .filter(Boolean)
              .join(" · ");
      return `
      <li class="outcome ${r.how === "removed" ? "good" : r.how === "failed" ? "bad" : ""}">
        ${icon(r.how === "removed" ? "check" : "close")}
        <span class="change-main"><span class="change-name">${escape(r.name)}</span><span class="change-loses">${facts}</span></span>
        <span>${total(done) ? size(total(done)) : ""}</span>
      </li>`;
    })
    .join("");
  return `
    <div class="page">
      <h1>${t.programs.summaryTitle(gone)}</h1>
      <p class="lead" role="status">${results.some((r) => r.removed?.done.length) ? t.programs.doneBody : ""}</p>
      <ul class="changes">${rows}</ul>
    </div>
    <footer class="bar">
      <p class="never"></p>
      <button class="small" data-key="finish" data-go="home">${t.finish}</button>
      <button class="primary" data-key="again" data-go="programs">${t.programs.another}</button>
    </footer>`;
}

function uninstallWaitView(): string {
  const t = strings[state.lang].programs;
  const many = state.queue.length > 1;
  const quiet = state.quiet && state.program?.quiet;
  const name = escape(state.program?.name ?? "");
  return `
    <div class="page center" role="status">
      <span class="spinner" aria-hidden="true"></span>
      ${queueStep()}
      <h1>${quiet ? t.quietWaiting(name) : t.waiting(name)}</h1>
      <p>${quiet ? t.quietWaitingBody : t.waitingBody}</p>
    </div>
    <footer class="bar">
      <p class="never">${many ? t.skipNote : t.cancelNote}</p>
      <button class="small" data-key="back" data-go="programs">${many ? t.stop : t.cancel}</button>
      ${many ? `<button class="small" data-key="skip" data-run="skip">${t.skip}</button>` : ""}
    </footer>`;
}

function uninstallProblemView(): string {
  const t = strings[state.lang];
  return `
    <div class="page">
      <button class="back" data-key="back" data-go="programs">${icon("back")}${t.back}</button>
      <h1>${!state.forced && (state.uninstallProblem === "other-account" || state.uninstallProblem === "read-failed") ? t.programs.removed(escape(state.program?.name ?? "")) : t.programs.problemTitle}</h1>
      <p class="lead" role="alert">${t.programs.problems[state.uninstallProblem]}</p>
    </div>
    <footer class="bar">
      <p class="never"></p>
      ${state.uninstallProblem === "start-failed" && state.program?.force ? `<button class="small" data-key="force" data-force="${escape(state.program.id)}">${t.programs.force}</button>` : ""}
      ${state.uninstallProblem === "start-failed" || state.uninstallProblem === "remove-failed" ? openButton("installed-apps", t.programs.openWindows) : ""}
      <button class="primary" data-key="again" data-go="programs">${t.programs.another}</button>
    </footer>`;
}

function leftoversView(): string {
  const t = strings[state.lang].programs;
  const { leftovers, toRemove } = state;
  const picked = leftovers.filter((l) => toRemove.has(l.id));
  const groups = KINDS.filter((kind) => leftovers.some((l) => l.kind === kind))
    .map((kind) => {
      const rows = leftovers
        .filter((l) => l.kind === kind)
        .map(
          (l) => `
          <li><label class="change left">
            <input type="checkbox" data-key="left-${l.id}" data-left="${l.id}"${toRemove.has(l.id) ? " checked" : ""}>
            <code>${escape(l.place)}</code>
            <span class="change-state">${l.files ? size(l.bytes) : ""}</span>
          </label></li>`,
        )
        .join("");
      return `
        <h2 class="section">${t.kinds[kind].title}</h2>
        ${state.forced && !["registry", "data"].includes(kind) ? "" : `<p class="lead">${t.kinds[kind].body}</p>`}
        <ul class="changes">${rows}</ul>`;
    })
    .join("");
  const every = picked.length === leftovers.length;
  return `
    <div class="page">
      ${queueStep()}
      <h1>${state.forced ? t.forceFound(escape(state.program?.name ?? "")) : t.leftTitle(leftovers.length, escape(state.program?.name ?? ""))}</h1>
      <p class="lead">${state.forced ? (leftovers.some((l) => l.kind === "program") ? t.forceFoundBody : t.forceNoFolder) : t.leftBody}</p>
      <p class="copy"><button class="small" data-key="left-all" data-left-all="${every ? "none" : "all"}">${every ? t.noneButton : t.all}</button></p>
      ${groups}
    </div>
    <footer class="bar">
      <p class="never" role="status">${total(picked) ? t.summary(size(total(picked))) : ""}</p>
      <button class="small" data-key="back" data-run="leave">${t.leave}</button>
      <button class="primary" data-key="remove-left" data-run="remove-leftovers"${picked.length ? "" : " disabled"}>${state.forced ? t.forceRemove(picked.length) : t.remove(picked.length)}</button>
    </footer>`;
}

function uninstallResultView(): string {
  const t = strings[state.lang];
  const { removed, program } = state;
  const row = (l: Leftover, ok: boolean): string => `
    <li class="outcome ${ok ? "good" : "bad"}">
      ${icon(ok ? "check" : "close")}
      <span class="change-main"><code>${escape(l.place)}</code>${ok ? "" : `<span class="change-loses">${t.programs.kept}</span>`}</span>
      <span>${ok && l.files ? size(l.bytes) : ""}</span>
    </li>`;
  const stays = state.forced && removed && removed.kept.length > 0;
  // The user may have left out its files or its entry in the list.
  const partly =
    state.forced && state.leftovers.some((l) => ["program", "registry"].includes(l.kind) && !state.toRemove.has(l.id));
  const title = stays
    ? t.programs.forceKept
    : partly
    ? t.programs.forcePartly
    : !removed || state.forced
    ? t.programs.removed(escape(program?.name ?? ""))
    : removed.done.length
      ? t.programs.doneTitle(removed.done.length)
      : t.programs.doneNone;
  const body = stays
    ? t.programs.forceKeptBody
    : !removed
    ? program?.store
      ? t.programs.storeClean
      : t.programs.clean
    : removed.done.length
      ? t.programs.doneBody
      : "";
  return `
    <div class="page">
      <h1>${title}</h1>
      <p class="lead" role="status">${body}</p>
      ${removed ? `<ul class="changes">${removed.kept.map((l) => row(l, false)).join("")}${removed.done.map((l) => row(l, true)).join("")}</ul>` : ""}
    </div>
    <footer class="bar">
      <p class="never"></p>
      <button class="small" data-key="finish" data-go="home">${t.finish}</button>
      <button class="primary" data-key="again" data-go="programs">${t.programs.another}</button>
    </footer>`;
}

function activeView(): string {
  const t = strings[state.lang];
  const list = undoable();
  const starts = switchedOff();
  const count = list.length + starts.length;
  const off = state.info?.isElevated ? "" : " disabled";
  const rows = starts
    .map(
      (p) => `
      <li class="outcome starts">
        <span class="change-main"><span class="change-name">${escape(p.name)}</span><code>${escape(p.command)}</code></span>
        <span>${t.startup.off}</span>
        <button class="small" data-key="start-on-${escape(p.id)}" data-start-on="${escape(p.id)}" aria-label="${t.undoOne}: ${escape(p.name)}"${off}>${t.undoOne}</button>
      </li>`,
    )
    .join("");
  return `
    <div class="page">
      <h1>${t.active}</h1>
      <p class="lead">${count ? t.activeBody : t.activeNone}</p>
      ${state.startupFailed ? `<p class="notice" role="alert">${t.startup.failed}</p>` : ""}
      <ul class="changes">${list.map(fixedRow).join("")}</ul>
      ${rows ? `<h2 class="section">${t.startupPrograms}</h2><ul class="changes plain">${rows}</ul>` : ""}
    </div>
    ${
      count
        ? `<footer class="bar">
            <p class="never"></p>
            ${list.length ? `<button class="small" data-key="list" data-go="list">${t.list.open}</button>` : ""}
            <button class="primary" data-key="undo-all" data-run="undo-all"${off}>${t.undoAll(count)}</button>
          </footer>`
        : ""
    }`;
}

/** Plain figures, no percentages: they change on their own all the time. */
function historyView(): string {
  const t = strings[state.lang];
  const { before, now, history } = state;
  const date = new Intl.DateTimeFormat(state.lang, { dateStyle: "medium", timeStyle: "short" });
  const number = new Intl.NumberFormat(state.lang, { maximumFractionDigits: 1 });
  const memory = (u: Usage): string =>
    `${number.format(u.memoryUsedMb / 1024)} ${t.of} ${number.format(u.memoryTotalMb / 1024)} GB`;
  const row = (label: string, value: (u: Usage) => string): string =>
    `<tr><th scope="row">${label}</th><td>${before ? value(before.usage) : "—"}</td><td>${now ? value(now) : "—"}</td></tr>`;
  const entries = history
    .map((e) => {
      const setting = [...state.settings, ...state.cleanup].find((s) => s.id === e.id);
      const freed = e.ok && e.bytes ? ` · ${size(e.bytes)}` : "";
      return `<li class="outcome ${e.ok ? "good" : "bad"}">
        ${icon(e.ok ? (e.kind === "undo" || e.kind === "startup-on" ? "active" : "check") : "close")}
        <span class="change-name">${setting ? setting.name[state.lang] : escape(e.name ?? e.id)}</span>
        <span>${e.ok ? t.historyKind[e.kind] : t.historyFailed[e.kind]}${freed} · ${date.format(e.at * 1000)}</span>
        ${state.restorable.includes(e.id) ? `<button class="small" data-key="registry-${escape(e.id)}" data-registry="${escape(e.id)}"${state.info?.isElevated ? "" : " disabled"}>${t.programs.restore}</button>` : ""}
      </li>`;
    })
    .join("");
  return `
    <div class="page">
      <h1>${t.beforeAfter}</h1>
      <p class="lead">${before ? t.measured(date.format(before.at * 1000)) : t.notMeasured}</p>
      <table class="usage">
        <thead><tr><td></td><th scope="col">${t.before}</th><th scope="col">${t.now}</th></tr></thead>
        <tbody>
          ${row(t.memory, memory)}
          ${row(t.processes, (u) => number.format(u.processes))}
          ${row(t.startupPrograms, (u) => number.format(u.startupPrograms))}
        </tbody>
      </table>
      <p class="notice">${t.usageNote}</p>
      <h2 class="section">${t.history}</h2>
      ${state.broughtBack ? `<p class="notice" role="status">${state.broughtBack === "yes" ? t.programs.restored : t.programs.restoreFailed}</p>` : ""}
      ${entries ? `<ul class="changes log">${entries}</ul>` : `<p class="lead">${t.historyEmpty}</p>`}
    </div>`;
}

/** The new version with its button, or nothing. */
function updateOffer(): string {
  const u = strings[state.lang].update;
  if (state.update?.status !== "available") return "";
  return `
    <section class="offer">
      <p><b>${u.available(escape(state.update.version))}</b>${u.body}</p>
      <button class="primary" data-key="update" data-run="update"${state.info?.isElevated ? "" : " disabled"}>${u.install}</button>
    </section>`;
}

function updateView(): string {
  const u = strings[state.lang].update;
  const { update, updateProblem, checkingUpdate } = state;
  const status = checkingUpdate
    ? u.checking
    : update?.status === "up-to-date"
      ? u.upToDate
      : update?.status === "failed"
        ? u.failed
        : update?.status === "unsupported"
          ? u.unsupported
          : "";
  return `
    <div class="page">
      <h1>${u.title}</h1>
      <p class="lead">${state.info ? u.current(state.info.version) : ""}</p>
      ${updateProblem ? `<p class="notice" role="alert">${u.problems[updateProblem]}</p>` : ""}
      ${checkingUpdate ? "" : updateOffer()}
      <label class="restore auto"><input type="checkbox" data-key="auto-update" data-auto-update${state.autoUpdate ? " checked" : ""}><span>${u.auto}</span></label>
      <p class="notice">${u.privacy}</p>
      <h2 class="section">${strings[state.lang].report.title}</h2>
      <p class="lead">${strings[state.lang].report.body}</p>
      ${state.info ? copyBox("report", strings[state.lang].report.title, report()) : ""}
    </div>
    <footer class="bar">
      <p class="never" role="status">${status}</p>
      <button class="${update?.status === "available" ? "small" : "primary"}" data-key="look" data-run="look"${checkingUpdate ? " disabled" : ""}>${u.look}</button>
    </footer>`;
}

function busyView(): string {
  return `<div class="page center" role="status"><span class="spinner" aria-hidden="true"></span><p>${strings[state.lang].working[state.busy]}</p></div>`;
}

function restoreProblemView(): string {
  const t = strings[state.lang];
  const forPrograms = state.restoringFor === "uninstall";
  return `
    <div class="page">
      <h1>${t.restoreProblem[state.restoreProblem]}</h1>
      <p class="lead">${forPrograms ? t.programs.restoreBody : t.restoreBody}</p>
    </div>
    <footer class="bar">
      <p class="never"></p>
      <button class="small" data-key="back" data-go="${forPrograms ? "uninstall-again" : "review-again"}">${t.back}</button>
      <button class="primary" data-key="go-on" data-run="go-on">${forPrograms ? t.programs.goOn : t.goOn}</button>
    </footer>`;
}

function resultView(): string {
  const t = strings[state.lang];
  const { kind, outcomes, crashed } = state.result;
  const waiting = (o: Outcome): boolean => o.problem === "finish-in-store";
  const failed = outcomes.filter((o) => o.problem && !waiting(o)).length;
  const inStore = !crashed && !failed && outcomes.some(waiting);
  const rows = outcomes
    .map((o) => {
      const setting = state.settings.find((s) => s.id === o.id);
      return `
      <li class="outcome ${waiting(o) ? "wait" : o.problem ? "bad" : "good"}">
        ${icon(waiting(o) ? "arrow" : o.problem ? "close" : "check")}
        <span class="change-main">
          <span class="change-name">${setting ? setting.name[state.lang] : escape(o.id)}</span>
          ${o.problem ? `<span class="change-loses">${t.problems[o.problem]}</span>` : ""}
          ${o.detail && !waiting(o) ? `<code>${escape(o.detail)}</code>` : ""}
        </span>
        <span>${o.problem ? "" : o.changed ? t.done : t.unchanged}</span>
      </li>`;
    })
    .join("");
  return `
    <div class="page">
      <h1>${inStore ? t.storeTitle : t.resultTitle[kind](crashed ? 1 : failed)}</h1>
      <p class="lead" role="status">${crashed ? t.unexpected : inStore ? t.storeBody : t.resultBody[kind]}</p>
      <ul class="changes">${rows}</ul>
    </div>
    <footer class="bar">
      <p class="never"></p>
      ${undoable().length ? `<button class="small" data-key="active" data-go="active">${t.active}</button>` : ""}
      <button class="primary" data-key="finish" data-go="home">${t.finish}</button>
    </footer>`;
}

function mainView(view: View): string {
  switch (view) {
    case "home":
      return homeView();
    case "cleanup":
      return cleanupView();
    case "clean-confirm":
      return cleanConfirmView();
    case "clean-result":
      return cleanResultView();
    case "programs":
      return programsView();
    case "uninstall-confirm":
      return uninstallConfirmView();
    case "uninstall-force":
      return uninstallForceView();
    case "uninstall-point":
      return uninstallPointView();
    case "uninstall-wait":
      return uninstallWaitView();
    case "uninstall-problem":
      return uninstallProblemView();
    case "uninstall-result":
      return uninstallResultView();
    case "leftovers":
      return leftoversView();
    case "uninstall-summary":
      return uninstallSummaryView();
    case "gaming":
      return gamingView();
    case "review":
      return reviewView();
    case "active":
      return activeView();
    case "history":
      return historyView();
    case "update":
      return updateView();
    case "search":
      return searchView();
    case "list":
      return listView();
    case "busy":
      return busyView();
    case "restore-problem":
      return restoreProblemView();
    case "result":
      return resultView();
    default:
      return categoryView(view);
  }
}

const windowsIsLight = matchMedia("(prefers-color-scheme: light)");

function applyTheme(): void {
  const { theme } = state;
  document.documentElement.dataset.theme =
    theme === "system" ? (windowsIsLight.matches ? "light" : "dark") : theme;
}
windowsIsLight.addEventListener("change", applyTheme);

function render(): void {
  const t = strings[state.lang];
  const { info, view } = state;
  document.documentElement.lang = state.lang;
  applyTheme();

  const busy = view === "busy";
  const navItem = (id: "home" | "cleanup" | "programs" | "active" | "history" | CategoryId, label: string): string => {
    const picked =
      id === "active"
        ? undoable().length + switchedOff().length
        : changesFor("manual").filter((c) => c.category === id).length;
    const active = view === id || ((view === "review" || view === "list") && id === state.cameFrom) || (view === "clean-confirm" && id === "cleanup") || (id === "programs" && (view === "leftovers" || view.startsWith("uninstall-")));
    return `<button class="nav-item" data-key="nav-${id}" data-go="${id}"${active ? ' aria-current="page"' : ""}${busy ? " disabled" : ""}>${icon(id)}${label}${picked ? `<span class="count">${picked}</span>` : ""}</button>`;
  };

  const themeName = `${t.theme.label}: ${t.theme[state.theme]}`;
  const warning = state.failed
    ? t.loadError
    : info && !info.isWindows
      ? t.notWindows
      : info && !info.isElevated
        ? t.adminWarning
        : "";

  // Keep keyboard focus and scroll position across re-renders.
  const before = document.activeElement as HTMLElement | null;
  const focused = before?.dataset.key;
  const caret = isTextBox(before) ? ([before.selectionStart, before.selectionEnd] as const) : null;
  const scroll = root.querySelector(".page")?.scrollTop ?? 0;
  const sameView = root.dataset.view === view;
  root.dataset.view = view;

  root.innerHTML = `
    ${backdrop}
    <header class="titlebar" data-tauri-drag-region>
      <svg class="mark" viewBox="30 128 452 258" aria-hidden="true"><path class="fold" d="M124 386h94l85-258h-94zM294 386h94l85-258h-94z"/><path d="M39 128h94l85 258h-94zM209 128h94l85 258h-94z"/></svg>
      <span class="brand">WinClean</span>
      ${isPreview ? `<span class="sample">${t.sample}</span>` : ""}
      <button class="find" data-key="find" data-go="search"${view === "search" ? ' aria-current="page"' : ""}${busy ? " disabled" : ""}>${icon("search")}${t.search.open}<kbd>Ctrl+F</kbd></button>
      <button class="theme" data-key="theme" data-theme-next aria-label="${themeName}" title="${themeName}">${icon(state.theme)}</button>
      <div class="lang" role="group" aria-label="${t.language}">
        <button data-key="es" data-lang="es" aria-pressed="${state.lang === "es"}">ES</button>
        <button data-key="en" data-lang="en" aria-pressed="${state.lang === "en"}">EN</button>
      </div>
      <div class="window">
        <button data-window="minimize" aria-label="${t.minimize}">${icon("minimize")}</button>
        <button data-window="maximize" aria-label="${t.maximize}">${icon("maximize")}</button>
        <button data-window="close" class="close" aria-label="${t.close}">${icon("close")}</button>
      </div>
    </header>
    <nav class="sidebar">
      ${navItem("home", t.home)}
      ${navItem("cleanup", t.cleanup)}
      ${navItem("programs", t.programs.nav)}
      ${navItem("gaming", t.categories.gaming)}
      ${navItem("active", t.active)}
      ${navItem("history", t.history)}
      <p class="group">${t.settings}</p>
      ${CATEGORIES.map((id) => navItem(id, t.categories[id])).join("")}
      ${
        info
          ? `<dl class="system">
              <dt>${t.windows[info.windowsGeneration]}</dt><dd>${info.windowsBuild ?? "—"}</dd>
              <dt>${t.admin}</dt><dd>${info.isElevated ? t.yes : t.no}</dd>
            </dl>
            <button class="version" data-key="nav-update" data-go="update"${view === "update" ? ' aria-current="page"' : ""}${busy ? " disabled" : ""}>
              WinClean <span class="sr">${t.update.open}</span><b>${state.update?.status === "available" ? "<i></i>" : ""}${info.version}</b>
            </button>`
          : ""
      }
    </nav>
    <main class="panel">
      ${warning ? `<p class="warning" role="status">${warning}</p>` : ""}
      ${mainView(view)}
    </main>`;

  if (sameView) {
    const page = root.querySelector(".page");
    if (page) page.scrollTop = scroll;
  }
  if (view === "list") updateListButton();
  if (focused) {
    const again = root.querySelector<HTMLElement>(`[data-key="${CSS.escape(focused)}"]`);
    again?.focus();
    if (caret && isTextBox(again)) again.setSelectionRange(...caret);
  }
}

function isTextBox(element: Element | null): element is HTMLInputElement | HTMLTextAreaElement {
  return (
    element instanceof HTMLTextAreaElement ||
    (element instanceof HTMLInputElement && element.type === "search")
  );
}

function openSearch(): void {
  state.view = "search";
  render();
  const box = root.querySelector<HTMLInputElement>("[data-query]");
  box?.focus();
  box?.select();
}

async function copy(what: string): Promise<void> {
  if (what === "programs") {
    const ok = await navigator.clipboard.writeText(programsAsText()).then(
      () => true,
      () => false,
    );
    state.copied = { what, ok };
    render();
    return;
  }
  const box = root.querySelector<HTMLTextAreaElement>(`[data-text="${what}"]`);
  if (!box) return;
  const ok = await navigator.clipboard.writeText(box.value).then(
    () => true,
    () => false,
  );
  state.copied = { what, ok };
  render();
  if (!ok) {
    const again = root.querySelector<HTMLTextAreaElement>(`[data-text="${what}"]`);
    again?.focus();
    again?.select();
  }
}

/** Runs something that writes, then shows what really happened. */
async function run(kind: "apply" | "undo", work: () => Promise<Outcome[]>): Promise<void> {
  state.busy = kind;
  state.view = "busy";
  render();
  state.result = { kind, outcomes: [], crashed: false };
  try {
    state.result.outcomes = await work();
    await refresh();
  } catch (error: unknown) {
    console.error(`${kind} failed`, error);
    state.result.crashed = true;
  }
  state.manual.clear();
  state.view = "result";
  render();
}

function applyPicked(): Promise<void> {
  const ids = changesFor(state.reviewing)
    .map((s) => s.id)
    .filter((id) => state.selected.has(id));
  return run("apply", () => applySettings(ids));
}

async function startApply(): Promise<void> {
  if (state.restorePoint) {
    state.busy = "restore";
    state.view = "busy";
    render();
    const result = await createRestorePoint().catch(() => "failed" as const);
    if (result !== "ready") {
      state.restoreProblem = result;
      state.restoringFor = "apply";
      state.view = "restore-problem";
      render();
      return;
    }
  }
  await applyPicked();
}

/** Looks again every time the page is opened. Only the last look counts. */
async function scan(): Promise<void> {
  state.found = null;
  state.scanFailed = false;
  state.toClean = new Set(state.cleanup.filter((i) => i.ticked).map((i) => i.id));
  const look = ++scans;
  try {
    const found = await scanCleanup();
    if (look === scans) state.found = found;
  } catch (error: unknown) {
    console.error("scan failed", error);
    if (look === scans) state.scanFailed = true;
  }
  if (state.view === "cleanup") render();
}
let scans = 0;

async function cleanPicked(): Promise<void> {
  const ids = picksToClean().map((f) => f.id);
  state.busy = "clean";
  state.view = "busy";
  render();
  state.cleaned = { items: [], crashed: false };
  try {
    state.cleaned.items = await clean(ids);
    await refresh();
  } catch (error: unknown) {
    console.error("clean failed", error);
    state.cleaned.crashed = true;
  }
  state.view = "clean-result";
  render();
}

/** Reads the list every time the page is opened. Only the last answer counts. */
async function loadPrograms(): Promise<void> {
  state.programs = null;
  state.marked.clear();
  state.opened = null;
  state.pointed = null;
  state.programsFailed = false;
  const look = ++programLooks;
  try {
    const list = await getPrograms();
    if (look === programLooks) state.programs = list;
  } catch (error: unknown) {
    console.error("programs failed", error);
    if (look === programLooks) state.programsFailed = true;
  }
  if (state.view === "programs") render();
  await loadIcons(look);
  await loadSizes(look);
}
let programLooks = 0;

/** Many programs do not say what they take up, so their folder is measured. */
async function loadSizes(look: number): Promise<void> {
  const unknown = (state.programs ?? []).filter((p) => p.bytes === null && (p.folder || p.store));
  for (let from = 0; from < unknown.length && look === programLooks; from += 4) {
    const some = unknown.slice(from, from + 4);
    try {
      const sizes = await getProgramSizes(some.map((p) => p.id));
      for (const p of some) p.bytes = sizes[p.id] ?? null;
    } catch (error: unknown) {
      console.error("sizes failed", error);
      return;
    }
    for (const p of some) {
      const place = root.querySelector(`[data-size="${CSS.escape(p.id)}"]`);
      if (place && p.bytes !== null) place.textContent = size(p.bytes);
    }
  }
  if (look === programLooks && state.view === "programs" && state.sort === "bytes" && unknown.length) render();
}

/** The user opens the window of a program and WinClean finds it in the list. */
async function pointAtWindow(): Promise<void> {
  const t = strings[state.lang].programs;
  const turn = ++points;
  state.pointed = null;
  state.view = "uninstall-point";
  render();
  const found = await windowProgram().catch((error: unknown): Pointed => {
    console.error("pointing failed", error);
    return { status: "nothing" };
  });
  if (state.view !== "uninstall-point" || turn !== points) return;
  state.view = "programs";
  const program = found.status === "program" ? state.programs?.find((p) => p.id === found.id) : undefined;
  if (program) {
    state.programQuery = "";
    state.show = "all";
    state.opened = program.id;
  } else {
    state.pointed = found.status === "unknown" ? t.pointUnknown(escape(found.name)) : t.pointNothing;
  }
  render();
  if (program) {
    const row = root.querySelector<HTMLElement>(`[data-more="${CSS.escape(program.id)}"]`);
    row?.closest("li")?.scrollIntoView({ block: "center" });
    row?.focus({ preventScroll: true });
  }
  await windowAction("front").catch((error: unknown) => console.error("focus failed", error));
}
let points = 0;

async function switchStart(ids: string[], on: boolean): Promise<void> {
  state.startupFailed = false;
  for (const id of ids) {
    const ok = await switchStartup(id, on).catch(() => false);
    if (!ok) state.startupFailed = true;
  }
  await refresh().catch((error: unknown) => console.error("refresh failed", error));
  render();
}

/** Store logos can be mostly empty margin. Keeps the square with the drawing. */
async function withoutMargin(source: string): Promise<string> {
  const image = new Image();
  image.src = source;
  await image.decode();
  const { naturalWidth: width, naturalHeight: height } = image;
  const canvas = document.createElement("canvas");
  canvas.width = width;
  canvas.height = height;
  const pen = canvas.getContext("2d", { willReadFrequently: true });
  if (!pen || !width || !height) return source;
  pen.drawImage(image, 0, 0, width, height);
  const dots = pen.getImageData(0, 0, width, height).data;
  let [left, top, right, bottom] = [width, height, 0, 0];
  for (let y = 0; y < height; y++) {
    for (let x = 0; x < width; x++) {
      if ((dots[(y * width + x) * 4 + 3] ?? 0) < 16) continue;
      left = Math.min(left, x);
      right = Math.max(right, x + 1);
      top = Math.min(top, y);
      bottom = Math.max(bottom, y + 1);
    }
  }
  const side = Math.max(right - left, bottom - top);
  if (side <= 0 || side > Math.max(width, height) * 0.9) return source;
  canvas.width = canvas.height = side;
  pen.drawImage(image, (side - (left + right)) / 2, (side - (top + bottom)) / 2, width, height);
  return canvas.toDataURL();
}

/** A few at a time, so the list appears at once and fills in from the top. */
async function loadIcons(look: number): Promise<void> {
  const missing = programList().filter((p) => !(p.id in state.icons));
  for (let from = 0; from < missing.length && look === programLooks; from += 12) {
    const some = missing.slice(from, from + 12);
    try {
      const icons = await getProgramIcons(some.map((p) => p.id));
      for (const p of some) {
        const image = icons[p.id];
        if (image) state.icons[p.id] = p.store ? await withoutMargin(image).catch(() => image) : image;
      }
    } catch (error: unknown) {
      console.error("icons failed", error);
      return;
    }
    for (const p of some) {
      if (!state.icons[p.id]) continue;
      for (const place of root.querySelectorAll(`[data-icon="${CSS.escape(p.id)}"]`)) {
        place.outerHTML = programIcon(p);
      }
    }
  }
}

const pause = (ms: number): Promise<void> => new Promise((done) => setTimeout(done, ms));

function uninstallFailed(error: unknown, otherwise: UninstallProblem): void {
  console.error("uninstall failed", error);
  const known = strings[state.lang].programs.problems;
  const problem = String(error) in known ? (error as UninstallProblem) : otherwise;
  if (state.queue.length > 1) {
    // It is gone, only its leftovers could not be looked for.
    const gone = problem === "other-account" || problem === "read-failed";
    void goOn({ how: gone ? "removed" : "failed", removed: null, problem });
    return;
  }
  state.uninstallProblem = problem;
  state.view = "uninstall-problem";
  render();
}

function showBusy(what: typeof state.busy): void {
  state.busy = what;
  state.view = "busy";
  render();
}

async function startUninstall(): Promise<void> {
  if (state.uninstallRestore) {
    showBusy("restore");
    const result = await createRestorePoint().catch(() => "failed" as const);
    if (result !== "ready") {
      state.restoreProblem = result;
      state.restoringFor = "uninstall";
      state.view = "restore-problem";
      render();
      return;
    }
  }
  await removeChosen();
}

function removeChosen(): Promise<void> {
  return state.forced ? forcePicked() : uninstallPicked();
}

/** Looks for everything the program has, to show it before removing it. */
async function forcePicked(): Promise<void> {
  const { program } = state;
  if (!program) return;
  showBusy("leftovers");
  state.removed = null;
  try {
    await forceUninstall(program.id);
  } catch (error: unknown) {
    uninstallFailed(error, "read-failed");
    return;
  }
  await lookForLeftovers(true);
}

/** Several: writes down how this one ended and starts the next one. */
async function goOn(result: Omit<Uninstalled, "name">): Promise<void> {
  state.results.push({ name: state.program?.name ?? "", ...result });
  const next = state.queue[state.results.length];
  if (next) {
    state.program = next;
    await uninstallPicked();
    return;
  }
  await refresh().catch((error: unknown) => console.error("refresh failed", error));
  state.view = "uninstall-summary";
  render();
}

function choosePrograms(picked: Program[]): void {
  state.queue = picked;
  state.results = [];
  state.program = picked[0] ?? null;
  state.uninstallRestore = false;
  state.quiet = false;
  state.forced = false;
  if (state.program) state.view = "uninstall-confirm";
  render();
}

/** Opens the uninstaller, waits for it and then looks for leftovers. */
async function uninstallPicked(): Promise<void> {
  const { program } = state;
  if (!program) return;
  showBusy("uninstall");
  let started: Started;
  try {
    started = await uninstall(program.id, state.quiet && program.quiet);
  } catch (error: unknown) {
    uninstallFailed(error, "start-failed");
    return;
  }
  state.removed = null;
  if (started === "open") {
    state.view = "uninstall-wait";
    render();
    const waiting = ++waits;
    // Leaving the page stops the wait: the program may still be there.
    do {
      await pause(1500);
      if (state.view !== "uninstall-wait" || waiting !== waits) return;
    } while (!(await uninstallFinished().catch(() => false)));
    // Many finish deleting files a moment after leaving the list.
    await pause(1500);
    if (state.view !== "uninstall-wait" || waiting !== waits) return;
  }
  await lookForLeftovers(started !== "done");
}

async function lookForLeftovers(canHave: boolean): Promise<void> {
  showBusy("leftovers");
  try {
    state.leftovers = canHave ? await findLeftovers() : [];
    await refresh();
  } catch (error: unknown) {
    uninstallFailed(error, "read-failed");
    return;
  }
  if (!state.leftovers.length && state.queue.length > 1) {
    await goOn({ how: "removed", removed: null });
    return;
  }
  state.toRemove = new Set(state.leftovers.filter((l) => l.ticked).map((l) => l.id));
  state.view = state.leftovers.length ? "leftovers" : "uninstall-result";
  render();
}
let waits = 0;

async function removePicked(): Promise<void> {
  const ids = [...state.toRemove];
  showBusy("leftovers");
  try {
    state.removed = await removeLeftovers(ids);
    await refresh();
  } catch (error: unknown) {
    uninstallFailed(error, "read-failed");
    return;
  }
  if (state.queue.length > 1) {
    await goOn({ how: "removed", removed: state.removed });
    return;
  }
  state.view = "uninstall-result";
  render();
}

/** Goes on with the program that was left halfway. */
async function resumeUninstall(): Promise<void> {
  const name = state.unfinished ?? "";
  state.program = { id: "", name, publisher: "", version: "", bytes: null, installed: null, store: false, shared: false, broken: false, quiet: false, force: false, folder: null };
  state.forced = false;
  state.queue = [state.program];
  state.results = [];
  state.removed = null;
  await lookForLeftovers(true);
}

async function forgetUninstall(): Promise<void> {
  state.unfinished = null;
  render();
  await removeLeftovers([]).catch((error: unknown) => console.error("forget failed", error));
}

async function bringBack(id: string): Promise<void> {
  showBusy("registry");
  const ok = await restoreRegistry(id).catch(() => false);
  await refresh().catch((error: unknown) => console.error("refresh failed", error));
  state.broughtBack = ok ? "yes" : "no";
  state.view = "history";
  render();
}

async function lookForUpdate(): Promise<void> {
  if (state.checkingUpdate) return;
  state.checkingUpdate = true;
  state.updateProblem = null;
  render();
  state.update = await checkUpdate().catch((error: unknown): UpdateCheck => {
    console.error("update check failed", error);
    return { status: "failed" };
  });
  state.checkingUpdate = false;
  render();
}

/** If it works, WinClean closes and the installer opens the new one. */
async function startUpdate(): Promise<void> {
  state.busy = "update";
  state.view = "busy";
  render();
  try {
    await installUpdate();
  } catch (error: unknown) {
    const known = strings[state.lang].update.problems;
    state.updateProblem = String(error) in known ? (error as UpdateProblem) : "start-failed";
    state.view = "update";
    render();
  }
}

function openReview(what: Reviewed): void {
  state.reviewing = what;
  state.cameFrom = state.view;
  // Levels never pre-select what cannot be fully undone or what Microsoft does not
  // confirm for this edition. In manual mode every line was picked by hand, and
  // what was reverted had already been picked once.
  state.selected = new Set(
    changesFor(what)
      .filter(
        (c) => what === "manual" || (c.undo === "full" && (c.documentedHere || what === "reverted")),
      )
      .map((c) => c.id),
  );
  state.view = "review";
}

let listFrom: View = "home";

root.addEventListener("click", (event) => {
  const button = (event.target as HTMLElement).closest<HTMLButtonElement>("button");
  if (!button) return;
  const { go, level, lang, undo, open, copy: what, run: task, window: action } = button.dataset;
  if (action) {
    void windowAction(action as WindowAction);
    return;
  }
  if (open) {
    void openSettingsPage(open as SettingsPage);
    return;
  }
  if (what) {
    void copy(what);
    return;
  }
  const { program, sort, registry, leftAll, show, more, folder, force, startOn } = button.dataset;
  if (startOn) {
    void switchStart([startOn], true);
    return;
  }
  if (more) {
    state.opened = state.opened === more ? null : more;
    render();
    return;
  }
  if (folder) {
    void openProgramFolder(folder).catch((error: unknown) => console.error("folder failed", error));
    return;
  }
  if (force) {
    choosePrograms((state.programs ?? []).filter((p) => p.id === force));
    if (state.program) {
      state.forced = true;
      state.view = "uninstall-force";
      render();
    }
    return;
  }
  if (show) {
    state.show = show as Show;
    render();
    return;
  }
  if (program) {
    choosePrograms((state.programs ?? []).filter((p) => p.id === program));
    return;
  }
  if (sort) {
    state.sort = sort as Sort;
    render();
    return;
  }
  if (leftAll) {
    state.toRemove = new Set(leftAll === "all" ? state.leftovers.map((l) => l.id) : []);
    render();
    return;
  }
  if (registry) {
    void bringBack(registry);
    return;
  }
  if ("themeNext" in button.dataset) {
    state.theme = THEMES[(THEMES.indexOf(state.theme) + 1) % THEMES.length] ?? "system";
    localStorage.setItem("winclean.theme", state.theme);
    render();
    return;
  }
  if (go === "search") {
    openSearch();
    return;
  }
  if (go) {
    state.copied = null;
    state.justUpdated = false;
    state.broughtBack = null;
    state.startupFailed = false;
  }
  if (task === "point") {
    void pointAtWindow();
    return;
  }
  if (task === "uninstall") {
    void startUninstall();
    return;
  }
  if (task === "uninstall-marked") {
    const shown = new Set(markedPrograms().map((p) => p.id));
    state.programQuery = "";
    state.show = "all";
    choosePrograms(programList().filter((p) => shown.has(p.id)));
    return;
  }
  if (task === "unmark") {
    state.marked.clear();
    render();
    return;
  }
  if (task === "skip") {
    void goOn({ how: "skipped", removed: null });
    return;
  }
  if (task === "leave") {
    if (state.queue.length > 1) void goOn({ how: "removed", removed: null });
    else {
      state.view = "programs";
      void loadPrograms();
      render();
    }
    return;
  }
  if (task === "resume-uninstall") {
    void resumeUninstall();
    return;
  }
  if (task === "forget-uninstall") {
    void forgetUninstall();
    return;
  }
  if (task === "remove-leftovers") {
    void removePicked();
    return;
  }
  if (task === "clean") {
    void cleanPicked();
    return;
  }
  if (task === "apply") {
    void startApply();
    return;
  }
  if (task === "look") {
    void lookForUpdate();
    return;
  }
  if (task === "update") {
    void startUpdate();
    return;
  }
  if (task === "go-on") {
    void (state.restoringFor === "uninstall" ? removeChosen() : applyPicked());
    return;
  }
  if (task === "undo-all" && switchedOff().length) {
    // If something fails, its page says so and keeps it in the list.
    void switchStart(switchedOff().map((p) => p.id), true).then(() => {
      const ids = undoable().map((s) => s.id);
      if (ids.length && !state.startupFailed) return run("undo", () => undoSettings(ids));
      return undefined;
    });
    return;
  }
  if (task === "undo-all" || undo) {
    const ids = undo ? [undo] : undoable().map((s) => s.id);
    void run("undo", () => undoSettings(ids));
    return;
  }
  if (go === "review") openReview(state.mode);
  else if (go === "review-gaming") openReview("gaming");
  else if (go === "review-reverted") openReview("reverted");
  else if (go === "review-list") openReview("list");
  else if (go === "back") state.view = state.cameFrom;
  else if (go === "list") {
    // Coming back from the review keeps the page that opened the list.
    if (state.view !== "review") listFrom = state.view;
    state.cameFrom = listFrom;
    state.view = "list";
  } else if (go === "cleanup-again") state.view = "cleanup";
  else if (go === "cleanup") {
    state.view = "cleanup";
    void scan();
  }
  else if (go === "programs") {
    state.view = "programs";
    void loadPrograms();
  } else if (go === "programs-again") state.view = "programs";
  else if (go === "uninstall-again") state.view = state.forced ? "uninstall-force" : "uninstall-confirm";
  else if (go === "review-again") state.view = "review";
  else if (go === "review-manual") {
    state.mode = "manual";
    openReview("manual");
  } else if (go === "history") {
    state.view = "history";
    // Measure again every time the page is opened.
    void refresh().then(render, (error: unknown) => console.error("refresh failed", error));
  } else if (go) state.view = go as View;
  else if (level) state.mode = level as Mode;
  else if (lang) {
    state.lang = lang as Lang;
    localStorage.setItem("winclean.lang", lang);
  } else return;
  render();
});

root.addEventListener("change", (event) => {
  const input = event.target as HTMLInputElement;
  if (isTextBox(event.target as Element)) return;
  const id = input.dataset.pick;
  const toggled = input.dataset.switch;
  const place = input.dataset.clean;
  if ("uninstallRestore" in input.dataset) {
    state.uninstallRestore = input.checked;
    render();
    return;
  }
  if ("quiet" in input.dataset) {
    state.quiet = input.checked;
    render();
    return;
  }
  if (input.dataset.startup) {
    void switchStart([input.dataset.startup], input.checked);
    return;
  }
  if (input.dataset.mark) {
    if (input.checked) state.marked.add(input.dataset.mark);
    else state.marked.delete(input.dataset.mark);
    render();
    return;
  }
  if (input.dataset.left) {
    const one = Number(input.dataset.left);
    if (input.checked) state.toRemove.add(one);
    else state.toRemove.delete(one);
    render();
    return;
  }
  if ("autoUpdate" in input.dataset) {
    state.autoUpdate = input.checked;
    localStorage.setItem("winclean.updates", input.checked ? "on" : "off");
    render();
    return;
  }
  if (place) {
    if (input.checked) state.toClean.add(place);
    else state.toClean.delete(place);
    render();
    return;
  }
  if (toggled) {
    // Switch off = the feature goes away = one more picked change.
    if (input.checked) state.manual.delete(toggled);
    else state.manual.add(toggled);
    render();
    return;
  }
  if (id) {
    if (input.checked) state.selected.add(id);
    else state.selected.delete(id);
  } else {
    state.restorePoint = input.checked;
  }
  render();
});

root.addEventListener("input", (event) => {
  const box = event.target as HTMLInputElement | HTMLTextAreaElement;
  if ("query" in box.dataset) {
    state.query = box.value;
    const results = root.querySelector("#results");
    if (results) results.innerHTML = searchResults();
  } else if ("programQuery" in box.dataset) {
    state.programQuery = box.value;
    const results = root.querySelector("#programs");
    if (results) results.innerHTML = programResults();
  } else if ("paste" in box.dataset) {
    state.pasted = box.value;
    updateListButton();
  }
});

// Ctrl+F searches. Esc does what the "Back" button of the page does, or goes home.
document.addEventListener("keydown", (event) => {
  if (state.view === "busy") return;
  if (event.ctrlKey && !event.altKey && event.key.toLowerCase() === "f") {
    event.preventDefault();
    openSearch();
  } else if (event.key === "Escape" && !event.isComposing) {
    if (state.view === "search" && state.query) {
      event.preventDefault();
      state.query = "";
      openSearch();
      return;
    }
    const back = root.querySelector<HTMLElement>('.back, [data-key="back"]');
    if (back) back.click();
    else if (state.view !== "home" && state.view !== "result" && state.view !== "clean-result") {
      root.querySelector<HTMLElement>('[data-key="nav-home"]')?.click();
    }
  }
});

// Arrow keys move between levels, as in any radio group.
root.addEventListener("keydown", (event) => {
  if (!(event.target as HTMLElement).dataset.level) return;
  const step =
    event.key === "ArrowRight" || event.key === "ArrowDown"
      ? 1
      : event.key === "ArrowLeft" || event.key === "ArrowUp"
        ? -1
        : 0;
  if (!step) return;
  event.preventDefault();
  const next = (MODES.indexOf(state.mode) + step + MODES.length) % MODES.length;
  state.mode = MODES[next] ?? "basic";
  render();
  root.querySelector<HTMLElement>(`[data-level="${state.mode}"]`)?.focus();
});

render();
Promise.all([getAppInfo(), refresh()])
  .then(([info]) => {
    state.info = info;
    const last = localStorage.getItem("winclean.version");
    state.justUpdated = last !== null && last !== info.version;
    localStorage.setItem("winclean.version", info.version);
  })
  .catch((error: unknown) => {
    console.error("startup failed", error);
    state.failed = true;
  })
  .finally(() => {
    state.loading = false;
    render();
    if (state.autoUpdate) void lookForUpdate();
  });
