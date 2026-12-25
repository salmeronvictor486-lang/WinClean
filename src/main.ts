import "./styles.css";
import { getAppInfo } from "./api";
import { detectLang, strings, type Lang } from "./i18n";
import type { AppInfo, CategoryId } from "./types";

const CATEGORIES: CategoryId[] = [
  "privacy",
  "ai",
  "preinstalled-apps",
  "startup-services",
  "performance",
];

interface State {
  lang: Lang;
  category: CategoryId;
  info: AppInfo | null;
  failed: boolean;
}

const state: State = { lang: detectLang(), category: "privacy", info: null, failed: false };

const root = document.getElementById("app");
if (!root) throw new Error("#app not found");

function render(): void {
  const t = strings[state.lang];
  const info = state.info;
  document.documentElement.lang = state.lang;

  const nav = CATEGORIES.map(
    (id) =>
      `<button class="nav-item" data-category="${id}"${
        id === state.category ? ' aria-current="page"' : ""
      }>${t.categories[id]}</button>`,
  ).join("");

  const system = info
    ? `<dl class="system">
         <dt>${t.system}</dt>
         <dd>${t.windows[info.windowsGeneration]}</dd>
         <dt>${t.build}</dt>
         <dd>${info.windowsBuild ?? "—"}</dd>
         <dt>${t.admin}</dt>
         <dd>${info.isElevated ? t.adminYes : t.adminNo}</dd>
       </dl>`
    : "";

  let banner = "";
  if (state.failed) {
    banner = `<p class="banner" role="alert">${t.loadError}</p>`;
  } else if (info && !info.isWindows) {
    banner = `<p class="banner" role="status">${t.notWindows}</p>`;
  } else if (info && !info.isElevated) {
    banner = `<p class="banner" role="status">${t.adminWarning}</p>`;
  }

  root!.innerHTML = `
    <div class="shell">
      <aside class="sidebar">
        <div class="brand">
          <svg class="brand-mark" viewBox="0 0 32 32" aria-hidden="true">
            <rect width="32" height="32" rx="8" class="mark-bg"/>
            <circle cx="16" cy="16" r="8.5" class="mark-ring"/>
            <path d="M11.5 16.4l3.1 3.2 6-6.4" class="mark-check"/>
          </svg>
          <span class="brand-name">WinClean</span>
          <span class="brand-version">${info ? `v${info.version}` : ""}</span>
        </div>
        <nav class="nav" aria-label="${t.tagline}">${nav}</nav>
        ${system}
      </aside>
      <main class="main">
        <header class="topbar">
          <div>
            <h1>${t.categories[state.category]}</h1>
            <p class="tagline">${t.tagline}</p>
          </div>
          <div class="lang" role="group" aria-label="${t.language}">
            <button data-lang="es"${state.lang === "es" ? ' aria-pressed="true"' : ' aria-pressed="false"'}>ES</button>
            <button data-lang="en"${state.lang === "en" ? ' aria-pressed="true"' : ' aria-pressed="false"'}>EN</button>
          </div>
        </header>
        ${banner}
        <section class="empty">
          <h2>${t.emptyTitle}</h2>
          <p>${t.emptyBody}</p>
        </section>
        <footer class="foot">${t.noNetwork}</footer>
      </main>
    </div>`;
}

root.addEventListener("click", (event) => {
  const target = (event.target as HTMLElement).closest<HTMLElement>("button");
  if (!target) return;
  const category = target.dataset.category as CategoryId | undefined;
  const lang = target.dataset.lang as Lang | undefined;
  if (category && CATEGORIES.includes(category)) {
    state.category = category;
    render();
  } else if (lang === "es" || lang === "en") {
    state.lang = lang;
    localStorage.setItem("winclean.lang", lang);
    render();
  }
});

render();
getAppInfo()
  .then((info) => {
    state.info = info;
    render();
  })
  .catch((error: unknown) => {
    console.error("app_info failed", error);
    state.failed = true;
    render();
  });
