import "./styles.css";
import { getAppInfo, getChanges, isPreview, windowAction, type WindowAction } from "./api";
import { detectLang, strings, type Lang } from "./i18n";
import { backdrop, icon } from "./icons";
import type { AppInfo, CategoryId, LevelId, Mode, PlannedChange, Undo } from "./types";

const CATEGORIES: CategoryId[] = [
  "privacy",
  "ai",
  "preinstalled-apps",
  "startup-services",
  "performance",
];
const LEVELS: LevelId[] = ["basic", "medium", "max"];
const MODES: Mode[] = [...LEVELS, "manual"];

type View = "home" | "review" | CategoryId;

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
  changes: [] as PlannedChange[],
  selected: new Set<string>(),
  restorePoint: true,
};

const root = document.getElementById("app") as HTMLElement;

/** Each level includes the ones before it. Manual has only what was picked. */
function changesFor(mode: Mode): PlannedChange[] {
  if (mode === "manual") return state.changes.filter((c) => state.manual.has(c.id));
  const max = LEVELS.indexOf(mode);
  return state.changes.filter((c) => LEVELS.indexOf(c.level) <= max);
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

  const action = !state.changes.length
    ? `<p class="note">${t.notReady}</p>`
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
  const count: Record<Undo, number> = { full: 0, reinstall: 0, none: 0 };
  for (const c of picked) count[c.undo]++;

  const rows = list
    .map(
      (c) => `
      <li>
        <label class="change">
          <input type="checkbox" data-key="pick-${c.id}" data-pick="${c.id}"${state.selected.has(c.id) ? " checked" : ""}>
          <span class="change-main">
            <span class="change-name">${c.name[state.lang]}</span>
            <span class="change-loses">${c.loses[state.lang]}</span>
          </span>
          <span class="change-state">
            <span class="sr">${t.now}: </span>${c.before[state.lang]}${icon("arrow")}<span class="sr">${t.after}: </span><b>${c.after[state.lang]}</b>
          </span>
          <span class="tags">
            <span class="risk ${c.risk}">${t.risk[c.risk]}</span>
            ${c.undo === "full" ? "" : `<span class="undo-${c.undo}">${t.undo[c.undo]}</span>`}
          </span>
        </label>
      </li>`,
    )
    .join("");

  return `
    <div class="page">
      <button class="back" data-key="back" data-go="${state.cameFrom}">${icon("back")}${t.back}</button>
      <h1>${t.reviewTitle}</h1>
      <p class="lead">${t.reviewBody}</p>
      <ul class="changes">${rows}</ul>
    </div>
    <footer class="bar">
      <label class="restore"><input type="checkbox" data-key="restore" data-restore${state.restorePoint ? " checked" : ""}>${t.restorePoint}</label>
      <span class="summary" role="status">${t.summary(count)}</span>
      <button class="primary" data-key="apply"${picked.length ? "" : " disabled"}>${t.apply(picked.length)}</button>
    </footer>`;
}

/** Switches show the Windows feature itself: on now, off once picked. */
function manualView(id: CategoryId, list: PlannedChange[]): string {
  const t = strings[state.lang];
  const total = state.manual.size;
  const rows = list
    .map((c) => {
      const picked = state.manual.has(c.id);
      return `
      <li>
        <label class="change manual${picked ? " picked" : ""}">
          <span class="change-main">
            <span class="change-name">${c.name[state.lang]}</span>
            <span class="change-loses">${c.loses[state.lang]}</span>
          </span>
          <span class="change-state">${
            picked
              ? `${c.before[state.lang]}${icon("arrow")}<b>${c.after[state.lang]}</b>`
              : c.before[state.lang]
          }</span>
          <span class="tags">
            <span class="risk ${c.risk}">${t.risk[c.risk]}</span>
            ${c.undo === "full" ? "" : `<span class="undo-${c.undo}">${t.undo[c.undo]}</span>`}
          </span>
          <input type="checkbox" role="switch" class="switch" data-key="switch-${c.id}" data-switch="${c.id}"${picked ? "" : " checked"}>
        </label>
      </li>`;
    })
    .join("");
  return `
    <div class="page">
      <h1>${t.categories[id]}</h1>
      <p class="lead">${t.manualLead}</p>
      <ul class="changes">${rows}</ul>
    </div>
    <footer class="bar">
      <p class="never" role="status">${t.picked(total)}</p>
      <button class="primary" data-key="review" data-go="review-manual"${total ? "" : " disabled"}>${t.review(total)}${icon("arrow")}</button>
    </footer>`;
}

function categoryView(id: CategoryId): string {
  const t = strings[state.lang];
  const list = state.changes.filter((c) => c.category === id);
  if (list.length) return manualView(id, list);
  return `
    <div class="page">
      <h1>${t.categories[id]}</h1>
      <section class="empty">${icon(id)}<h2>${t.emptyTitle}</h2><p>${t.emptyBody}</p></section>
    </div>`;
}

function render(): void {
  const t = strings[state.lang];
  const { info, view } = state;
  document.documentElement.lang = state.lang;

  const navItem = (id: "home" | CategoryId, label: string): string => {
    const picked = changesFor("manual").filter((c) => c.category === id).length;
    const active = view === id || (view === "review" && id === state.cameFrom);
    return `<button class="nav-item" data-key="nav-${id}" data-go="${id}"${active ? ' aria-current="page"' : ""}>${icon(id)}${label}${picked ? `<span class="count">${picked}</span>` : ""}</button>`;
  };

  const warning = state.failed
    ? t.loadError
    : info && !info.isWindows
      ? t.notWindows
      : info && !info.isElevated
        ? t.adminWarning
        : "";

  const main =
    view === "home" ? homeView() : view === "review" ? reviewView() : categoryView(view);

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
      ${main}
    </main>`;

  if (sameView) {
    const page = root.querySelector(".page");
    if (page) page.scrollTop = scroll;
  }
  if (focused) root.querySelector<HTMLElement>(`[data-key="${focused}"]`)?.focus();
}

function openReview(): void {
  state.cameFrom = state.view;
  // Levels never pre-select what cannot be undone. In manual mode the user
  // already picked every line by hand.
  state.selected = new Set(
    changesFor(state.mode)
      .filter((c) => state.mode === "manual" || c.undo !== "none")
      .map((c) => c.id),
  );
  state.view = "review";
}

root.addEventListener("click", (event) => {
  const button = (event.target as HTMLElement).closest<HTMLButtonElement>("button");
  if (!button) return;
  const { go, level, lang, window: action } = button.dataset;
  if (action) {
    void windowAction(action as WindowAction);
    return;
  }
  if (go === "review") openReview();
  else if (go === "review-manual") {
    state.mode = "manual";
    openReview();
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
Promise.all([getAppInfo(), getChanges()])
  .then(([info, changes]) => {
    state.info = info;
    state.changes = changes;
  })
  .catch((error: unknown) => {
    console.error("startup failed", error);
    state.failed = true;
  })
  .finally(render);
