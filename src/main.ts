import "./styles.css";
import {
  applySettings,
  createRestorePoint,
  getAppInfo,
  getOverview,
  isPreview,
  undoSettings,
  windowAction,
  type WindowAction,
} from "./api";
import { detectLang, strings, type Lang } from "./i18n";
import { backdrop, icon } from "./icons";
import type {
  AppInfo,
  CategoryId,
  LevelId,
  Mode,
  Outcome,
  Overview,
  Setting,
  Undo,
  Usage,
} from "./types";

const CATEGORIES: CategoryId[] = [
  "privacy",
  "ai",
  "preinstalled-apps",
  "startup-services",
  "performance",
];
const LEVELS: LevelId[] = ["basic", "medium", "max"];
const MODES: Mode[] = [...LEVELS, "manual"];

type View =
  | "home"
  | "review"
  | "active"
  | "history"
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
  /** Changes picked one by one in the category pages. */
  manual: new Set<string>(),
  info: null as AppInfo | null,
  failed: false,
  loading: true,
  settings: [] as Setting[],
  history: [] as Overview["history"],
  before: null as Overview["before"],
  now: null as Usage | null,
  busy: "apply" as "restore" | "apply" | "undo",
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
function changesFor(mode: Mode): Setting[] {
  if (mode === "manual") return pending().filter((s) => state.manual.has(s.id));
  const max = LEVELS.indexOf(mode);
  return pending().filter((s) => LEVELS.indexOf(s.level) <= max);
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
  const list = changesFor(state.mode);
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
      ${state.mode !== "manual" && list.some((s) => s.undo !== "full") ? `<p class="notice">${t.notTicked}</p>` : ""}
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
      const setting = state.settings.find((s) => s.id === e.id);
      return `<li class="outcome ${e.ok ? "good" : "bad"}">
        ${icon(e.ok ? (e.kind === "undo" ? "active" : "check") : "close")}
        <span class="change-name">${setting ? setting.name[state.lang] : escape(e.id)}</span>
        <span>${e.ok ? t.historyKind[e.kind] : t.historyFailed[e.kind]} · ${date.format(e.at * 1000)}</span>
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
    case "review":
      return reviewView();
    case "active":
      return activeView();
    case "history":
      return historyView();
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
  const navItem = (id: "home" | "active" | "history" | CategoryId, label: string): string => {
    const picked =
      id === "active"
        ? undoable().length
        : changesFor("manual").filter((c) => c.category === id).length;
    const active = view === id || (view === "review" && id === state.cameFrom);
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
      ${navItem("active", t.active)}
      ${navItem("history", t.history)}
      <p class="group">${t.settings}</p>
      ${CATEGORIES.map((id) => navItem(id, t.categories[id])).join("")}
      ${
        info
          ? `<dl class="system">
              <dt>${t.windows[info.windowsGeneration]}</dt><dd>${info.windowsBuild ?? "—"}</dd>
              <dt>${t.admin}</dt><dd>${info.isElevated ? t.yes : t.no}</dd>
              <dt>WinClean</dt><dd>${info.version}</dd>
            </dl>`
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
  const ids = changesFor(state.mode)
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

function openReview(): void {
  state.cameFrom = state.view;
  // Levels never pre-select what cannot be fully undone or what Microsoft does not
  // confirm for this edition. In manual mode every line was picked by hand.
  state.selected = new Set(
    changesFor(state.mode)
      .filter((c) => state.mode === "manual" || (c.undo === "full" && c.documentedHere))
      .map((c) => c.id),
  );
  state.view = "review";
}

root.addEventListener("click", (event) => {
  const button = (event.target as HTMLElement).closest<HTMLButtonElement>("button");
  if (!button) return;
  const { go, level, lang, undo, run: task, window: action } = button.dataset;
  if (action) {
    void windowAction(action as WindowAction);
    return;
  }
  if (task === "apply") {
    void startApply();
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
  if (go === "review") openReview();
  else if (go === "review-again") state.view = "review";
  else if (go === "review-manual") {
    state.mode = "manual";
    openReview();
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
  });
