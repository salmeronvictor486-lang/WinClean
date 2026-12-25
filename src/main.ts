import "./styles.css";
import {
  applySettings,
  checkUpdate,
  clean,
  createRestorePoint,
  getAppInfo,
  getOverview,
  installUpdate,
  isPreview,
  openSettingsPage,
  scanCleanup,
  undoSettings,
  windowAction,
  type WindowAction,
} from "./api";
import { detectLang, strings, type Lang } from "./i18n";
import { backdrop, icon } from "./icons";
import type {
  AppInfo,
  CategoryId,
  Cleaned,
  Found,
  LevelId,
  Mode,
  Outcome,
  Overview,
  Setting,
  SettingsPage,
  Undo,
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

type View =
  | "home"
  | "cleanup"
  | "clean-confirm"
  | "clean-result"
  | "review"
  | "active"
  | "history"
  | "update"
  | "busy"
  | "restore-problem"
  | "result"
  | CategoryId;

const state = {
  lang: detectLang() as Lang,
  view: "home" as View,
  /** Page that "Back" returns to from the review screen. */
  cameFrom: "home" as View,
  mode: "basic" as Mode,
  /** What the review screen shows. */
  reviewing: "basic" as Mode | "gaming",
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
  busy: "apply" as "restore" | "apply" | "undo" | "clean" | "update",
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
function changesFor(mode: Mode | "gaming"): Setting[] {
  if (mode === "manual") return pending().filter((s) => state.manual.has(s.id));
  if (mode === "gaming") return pending().filter(isForGames);
  const max = LEVELS.indexOf(mode);
  return pending().filter((s) => s.level !== "gaming" && LEVELS.indexOf(s.level) <= max);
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

  const action = state.loading
    ? `<p class="note">${t.loading}</p>`
    : mode !== "manual" && !count
    ? `<p class="note">${t.allDone}</p>`
    : mode === "manual" && !count
      ? `<button class="primary" data-key="choose" data-go="privacy">${t.choose}${icon("arrow")}</button>`
      : `<button class="primary" data-key="review" data-go="review">${t.review(count)}${icon("arrow")}</button>`;

  return `
    <div class="page">
      ${updateOffer()}
      <h1>${t.homeTitle}</h1>
      <p class="lead">${t.homeBody}</p>
      <div class="levels" role="radiogroup" aria-label="${t.levelsLabel}">${levels}</div>
      <section class="detail">
        <p class="detail-body">${t.levels[mode].body}</p>
        ${mode === "manual" ? `<ol class="areas steps">${steps}</ol>` : `<ul class="areas">${areas}</ul>`}
      </section>
    </div>
    <footer class="bar">
      <p class="never">${icon("shield")}${t.never}</p>
      ${action}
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
        ? t.byWinClean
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

/** Switches show the Windows feature itself: on now, off once picked. */
function categoryView(id: CategoryId): string {
  const t = strings[state.lang];
  const list = state.settings.filter((c) => c.category === id);
  const total = changesFor("manual").length;
  const rows = list
    .map((c) => {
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
    })
    .join("");
  return `
    <div class="page">
      <h1>${t.categories[id]}</h1>
      <p class="lead">${t.manualLead}</p>
      ${editionNote(list)}
      <ul class="changes">${rows}</ul>
    </div>
    <footer class="bar">
      <p class="never" role="status">${t.picked(total)}</p>
      <button class="primary" data-key="review" data-go="review-manual"${total ? "" : " disabled"}>${t.review(total)}${icon("arrow")}</button>
    </footer>`;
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
      <ul class="changes">${rows}</ul>
    </div>
    <footer class="bar">
      <p class="never"></p>
      <button class="small" data-key="again" data-go="cleanup">${t.cleanup}</button>
      <button class="primary" data-key="finish" data-go="home">${t.finish}</button>
    </footer>`;
}

function activeView(): string {
  const t = strings[state.lang];
  const list = undoable();
  return `
    <div class="page">
      <h1>${t.active}</h1>
      <p class="lead">${list.length ? t.activeBody : t.activeNone}</p>
      <ul class="changes">${list.map(fixedRow).join("")}</ul>
    </div>
    ${
      list.length
        ? `<footer class="bar">
            <p class="never"></p>
            <button class="primary" data-key="undo-all" data-run="undo-all"${state.info?.isElevated ? "" : " disabled"}>${t.undoAll(list.length)}</button>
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
        ${icon(e.ok ? (e.kind === "undo" ? "active" : "check") : "close")}
        <span class="change-name">${setting ? setting.name[state.lang] : escape(e.id)}</span>
        <span>${e.ok ? t.historyKind[e.kind] : t.historyFailed[e.kind]}${freed} · ${date.format(e.at * 1000)}</span>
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
  return `
    <div class="page">
      <h1>${t.restoreProblem[state.restoreProblem]}</h1>
      <p class="lead">${t.restoreBody}</p>
    </div>
    <footer class="bar">
      <p class="never"></p>
      <button class="small" data-key="back" data-go="review-again">${t.back}</button>
      <button class="primary" data-key="go-on" data-run="go-on">${t.goOn}</button>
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

function render(): void {
  const t = strings[state.lang];
  const { info, view } = state;
  document.documentElement.lang = state.lang;

  const busy = view === "busy";
  const navItem = (id: "home" | "cleanup" | "active" | "history" | CategoryId, label: string): string => {
    const picked =
      id === "active"
        ? undoable().length
        : changesFor("manual").filter((c) => c.category === id).length;
    const active = view === id || (view === "review" && id === state.cameFrom) || (view === "clean-confirm" && id === "cleanup");
    return `<button class="nav-item" data-key="nav-${id}" data-go="${id}"${active ? ' aria-current="page"' : ""}${busy ? " disabled" : ""}>${icon(id)}${label}${picked ? `<span class="count">${picked}</span>` : ""}</button>`;
  };

  const warning = state.failed
    ? t.loadError
    : info && !info.isWindows
      ? t.notWindows
      : info && !info.isElevated
        ? t.adminWarning
        : "";

  // Keep keyboard focus and scroll position across re-renders.
  const focused = (document.activeElement as HTMLElement | null)?.dataset.key;
  const scroll = root.querySelector(".page")?.scrollTop ?? 0;
  const sameView = root.dataset.view === view;
  root.dataset.view = view;

  root.innerHTML = `
    ${backdrop}
    <header class="titlebar" data-tauri-drag-region>
      <svg class="mark" viewBox="0 0 20 20" aria-hidden="true"><path d="M3 13.5C7 13 8 6.5 17 5"/><path d="M6.5 16c3-1 4.5-4.5 10-5.5"/></svg>
      <span class="brand">WinClean</span>
      ${isPreview ? `<span class="sample">${t.sample}</span>` : ""}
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
  if (focused) root.querySelector<HTMLElement>(`[data-key="${focused}"]`)?.focus();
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

function openReview(what: Mode | "gaming"): void {
  state.reviewing = what;
  state.cameFrom = state.view;
  // Levels never pre-select what cannot be fully undone or what Microsoft does not
  // confirm for this edition. In manual mode every line was picked by hand.
  state.selected = new Set(
    changesFor(what)
      .filter((c) => what === "manual" || (c.undo === "full" && c.documentedHere))
      .map((c) => c.id),
  );
  state.view = "review";
}

root.addEventListener("click", (event) => {
  const button = (event.target as HTMLElement).closest<HTMLButtonElement>("button");
  if (!button) return;
  const { go, level, lang, undo, open, run: task, window: action } = button.dataset;
  if (action) {
    void windowAction(action as WindowAction);
    return;
  }
  if (open) {
    void openSettingsPage(open as SettingsPage);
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
    void applyPicked();
    return;
  }
  if (task === "undo-all" || undo) {
    const ids = undo ? [undo] : undoable().map((s) => s.id);
    void run("undo", () => undoSettings(ids));
    return;
  }
  if (go === "review") openReview(state.mode);
  else if (go === "review-gaming") openReview("gaming");
  else if (go === "cleanup-again") state.view = "cleanup";
  else if (go === "cleanup") {
    state.view = "cleanup";
    void scan();
  }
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
  const id = input.dataset.pick;
  const toggled = input.dataset.switch;
  const place = input.dataset.clean;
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
