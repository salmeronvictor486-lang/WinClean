import type { CategoryId } from "./types";

type IconName = CategoryId | "home" | "cleanup" | "programs" | "target" | "screen" | "active" | "history" | "manual" | "arrow" | "back" | "check" | "shield" | "minimize" | "maximize" | "close" | "search" | "system" | "light" | "dark";

// Own line icons on a 20x20 grid.
const paths: Record<IconName, string> = {
  home: '<path d="M3.5 9 10 3.5 16.5 9v7.5h-4.6v-4.6H8.1v4.6H3.5z"/>',
  privacy: '<path d="M2.5 10S5.2 5 10 5s7.5 5 7.5 5-2.7 5-7.5 5S2.5 10 2.5 10z"/><circle cx="10" cy="10" r="2.2"/>',
  ai: '<path d="M9 3.5c.6 3.7 1.9 5 5.5 5.5-3.6.6-4.9 1.9-5.5 5.5C8.4 10.9 7.1 9.6 3.5 9 7.1 8.5 8.4 7.2 9 3.5z"/><path d="M15 13v4M13 15h4"/>',
  "preinstalled-apps": '<rect x="3.5" y="3.5" width="5.2" height="5.2" rx="1.3"/><rect x="11.3" y="3.5" width="5.2" height="5.2" rx="1.3"/><rect x="3.5" y="11.3" width="5.2" height="5.2" rx="1.3"/><path d="M12 14h4"/>',
  "startup-services": '<path d="M10 3v6.5"/><path d="M6.3 5.3a6 6 0 1 0 7.4 0"/>',
  performance: '<path d="M3.7 14.5a7 7 0 1 1 12.6 0"/><path d="m10 11.5 3-3.7"/>',
  gaming: '<path d="M6.2 5.5h7.6a3.7 3.7 0 0 1 3.6 3l.7 4a2 2 0 0 1-3.5 1.6L13 12.3H7l-1.6 1.8A2 2 0 0 1 1.9 12.5l.7-4a3.7 3.7 0 0 1 3.6-3z"/><path d="M7 7.7v2.4M5.8 8.9h2.4M12.8 8.9h.01"/>',
  cleanup: '<path d="M4 5.8h12M8 5.8V3.8h4v2M5.5 5.8l.7 10.7h7.6l.7-10.7"/><path d="M8.5 9v4.5M11.5 9v4.5"/>',
  programs: '<rect x="3.5" y="5" width="13" height="11.5" rx="1.6"/><path d="M7 5V3.5h6V5"/><path d="m7.8 8.6 4.4 4.4M12.2 8.6 7.8 13"/>',
  target: '<circle cx="10" cy="10" r="4.6"/><path d="M10 2.8v4M10 13.2v4M2.8 10h4M13.2 10h4"/>',
  screen: '<rect x="2.8" y="4" width="14.4" height="9.6" rx="1.3"/><path d="M7.5 16.5h5M10 13.6v2.9"/>',
  manual: '<path d="M3.5 6.5h6M14.5 6.5h2M3.5 13.5h2M10.5 13.5h6"/><circle cx="12" cy="6.5" r="2.2"/><circle cx="8" cy="13.5" r="2.2"/>',
  active: '<path d="M4 5.5v4h4"/><path d="M4.4 9.2a6 6 0 1 1-.3 3.3"/>',
  history: '<circle cx="10" cy="10" r="6.5"/><path d="M10 6.2V10l2.6 1.6"/>',
  arrow: '<path d="M4 10h11.5M11.5 6l4 4-4 4"/>',
  back: '<path d="M16 10H4.5M8.5 6l-4 4 4 4"/>',
  check: '<path d="m5 10.4 3.3 3.3L15 6.8"/>',
  shield: '<path d="M10 3 4.5 5v4.5c0 3.5 2.3 6 5.5 7.5 3.2-1.5 5.5-4 5.5-7.5V5z"/><path d="m7.6 9.9 1.7 1.7 3.2-3.3"/>',
  minimize: '<path d="M5 10h10"/>',
  maximize: '<rect x="5.5" y="5.5" width="9" height="9" rx="1"/>',
  search: '<circle cx="9" cy="9" r="5"/><path d="m12.8 12.8 3.7 3.7"/>',
  system: '<circle cx="10" cy="10" r="6"/><path fill="currentColor" d="M10 4a6 6 0 0 0 0 12z"/>',
  light: '<circle cx="10" cy="10" r="3.2"/><path d="M10 2.8v1.7M10 15.5v1.7M2.8 10h1.7M15.5 10h1.7M4.9 4.9l1.2 1.2M13.9 13.9l1.2 1.2M4.9 15.1l1.2-1.2M13.9 6.1l1.2-1.2"/>',
  dark: '<path d="M16 11.8A6.5 6.5 0 0 1 8.2 4a6.5 6.5 0 1 0 7.8 7.8z"/>',
  close: '<path d="m5.5 5.5 9 9M14.5 5.5l-9 9"/>',
};

export function icon(name: IconName): string {
  return `<svg class="icon" viewBox="0 0 20 20" aria-hidden="true">${paths[name]}</svg>`;
}

/** Folded sheets of light behind the window content. Drawn for WinClean. */
export const backdrop = `
<svg class="backdrop" viewBox="0 0 1080 740" preserveAspectRatio="xMidYMid slice" aria-hidden="true">
  <defs>
    <linearGradient id="fold-a" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0" class="fold-hi"/><stop offset="1" class="fold-lo"/>
    </linearGradient>
    <linearGradient id="fold-b" x1="1" y1="0" x2="0" y2="1">
      <stop offset="0" class="fold-hi"/><stop offset=".7" class="fold-lo"/>
    </linearGradient>
  </defs>
  <path fill="url(#fold-a)" d="M-40 610C210 520 330 250 610 170S790 100 850-40H-40z"/>
  <path class="edge" d="M-40 610C210 520 330 250 610 170S790 100 850-40"/>
  <path fill="url(#fold-b)" d="M260 780C420 560 700 600 860 440S1010 250 1120 230V780z"/>
  <path class="edge" d="M260 780C420 560 700 600 860 440S1010 250 1120 230"/>
</svg>`;
