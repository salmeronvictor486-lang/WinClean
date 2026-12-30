// SIMULATED PC, only bundled when VITE_MOCK=1 (screenshots / browser preview).
// The settings are the real catalog (`npm run generate`), but nothing is
// changed anywhere. URL options: ?admin=0 ?edition=home ?fail=<id> ?restore=disabled ?store=1 ?hz=ok ?update=<version>|failed ?reverted=<id> ?uninstall=<problem> ?slow=1 ?point=unknown|nothing
import { version } from "../package.json";
import cleanup from "./mock-cleanup.json";
import catalog from "./mock-settings.json";
import type {
  AppInfo,
  Cleaned,
  Found,
  HistoryEntry,
  Leftover,
  Outcome,
  Overview,
  Pointed,
  Program,
  Removed,
  RestorePoint,
  Setting,
  StartupProgram,
  Started,
  UninstallProblem,
  UpdateCheck,
  UpdateProblem,
  Usage,
} from "./types";

const params = new URLSearchParams(location.search);
const edition = params.get("edition") === "home" ? "home" : "pro-or-higher";
const settings = (catalog as (Setting & { anyEdition: boolean })[]).map((s) => ({
  ...s,
  documentedHere: s.anyEdition || edition !== "home",
}));

const usage: Usage = { memoryUsedMb: 6144, memoryTotalMb: 16384, processes: 187, startupPrograms: 6 };
const gb = 1024 ** 3;
const disk = { freeBytes: 84 * gb, totalBytes: 476 * gb };
const startup: StartupProgram[] = [
  { id: "pc:Backup", on: true, fixed: false, name: "Backup", command: String.raw`"C:\Program Files\Backup\backup.exe" --hidden`, everyone: true },
  { id: "user:Chat", on: true, fixed: false, name: "Chat", command: String.raw`"C:\Users\You\AppData\Local\Chat\chat.exe" --start-minimized`, everyone: false },
  { id: "user:Game launcher", on: true, fixed: false, name: "Game launcher", command: String.raw`"C:\Program Files\Games\launcher.exe" -silent`, everyone: false },
  { id: "link:Music.lnk", on: true, fixed: true, name: "Music", command: "Music.lnk", everyone: false },
];
const display = { hz: params.get("hz") === "ok" ? 144 : 60, maxHz: 144 };
/** Megabytes and files in each place. */
const junk: Record<string, [number, number]> = {
  "clean-user-temp": [1843, 2316],
  "clean-windows-temp": [412, 187],
  "clean-app-dumps": [96, 4],
  "clean-system-dumps": [0, 0],
  "clean-recycle-bin": [734, 58],
};
// As if something had changed it back after WinClean switched it off.
for (const s of settings) if (params.getAll("reverted").includes(s.id)) s.canUndo = true;
let history: HistoryEntry[] = [];
let before: Overview["before"] = null;

const wait = (ms: number): Promise<void> => new Promise((done) => setTimeout(done, ms));

export function mockAppInfo(): AppInfo {
  return {
    version,
    isWindows: true,
    windowsBuild: 26100,
    windowsGeneration: "windows11",
    edition,
    isElevated: params.get("admin") !== "0",
  };
}

export function mockOverview(): Overview {
  return { settings: settings.map((s) => ({ ...s })), history: [...history], before, now: usage, cleanup, display, disk: { ...disk }, startup: startup.map((p) => ({ ...p })), restorable: [...restorable], unfinished };
}

async function change(ids: string[], blocked: boolean): Promise<Outcome[]> {
  await wait(250);
  const at = Math.floor(Date.now() / 1000);
  if (blocked && !settings.some((s) => s.canUndo)) before = { at, usage };
  const outcomes = ids.map((id): Outcome => {
    if (id === params.get("fail")) {
      return {
        id,
        changed: false,
        problem: blocked ? "write-failed" : "undo-failed",
        detail: "Access is denied. (os error 5)",
      };
    }
    const setting = settings.find((s) => s.id === id);
    if (!blocked && setting?.undo === "reinstall" && params.has("store")) {
      return { id, changed: false, problem: "finish-in-store", detail: null };
    }
    if (setting) setting.isBlocked = setting.canUndo = blocked;
    return { id, changed: true, problem: null, detail: null };
  });
  if (!settings.some((s) => s.canUndo)) before = null;
  const kind = blocked ? "apply" : "undo";
  history = [...outcomes.map((o) => ({ at, id: o.id, kind, ok: o.changed }) as const), ...history];
  return outcomes;
}

export const mockApply = (ids: string[]): Promise<Outcome[]> => change(ids, true);
export const mockUndo = (ids: string[]): Promise<Outcome[]> => change(ids, false);

export async function mockScan(): Promise<Found[]> {
  await wait(350);
  return cleanup.map(({ id }) => {
    const [mb, files] = junk[id] ?? [0, 0];
    return { id, availability: "ready", bytes: mb * 1024 * 1024, files };
  });
}

export async function mockClean(ids: string[]): Promise<Cleaned[]> {
  await wait(350);
  const at = Math.floor(Date.now() / 1000);
  const cleaned = ids.map((id): Cleaned => {
    if (id === params.get("fail")) return { id, bytes: 0, files: 0, kept: 0, problem: "clean-failed" };
    const [mb, files] = junk[id] ?? [0, 0];
    junk[id] = [0, 0];
    disk.freeBytes += mb * 1024 * 1024;
    return { id, bytes: mb * 1024 * 1024, files, kept: id === "clean-user-temp" ? 3 : 0, problem: null };
  });
  history = [
    ...cleaned.map((c) => ({ at, id: c.id, kind: "clean", ok: !c.problem, bytes: c.bytes }) as const),
    ...history,
  ];
  return cleaned;
}

const mb = 1024 ** 2;
const program = (name: string, publisher: string, version: string, size: number | null, installed: string | null, more: Partial<Program> = {}): Program => ({
  id: `pc:${name}`, name, publisher, version, bytes: size === null ? null : size * mb, installed,
  store: false, shared: false, broken: false, quiet: true, force: !more.shared && !more.store && !more.broken,
  folder: more.store ? null : ["C:", "Program Files", name].join("\\"), ...more,
});
// Invented programs: no real brands in screenshots.
let programs: Program[] = [
  program("Atlas Maps", "Northwind", "4.2.0", 612, "2026-03-14"),
  program("Bluebird Chat", "Bluebird Labs", "9.8.1", null, "2026-11-02"),
  program("Cobalt Studio 2025", "Cobalt Software", "25.3", 4210, "2025-09-20"),
  program("Daily Notes", "Paperplane", "2.6.4.0", null, null, { store: true }),
  program("Ember Player", "Ember", "3.0.7", 96, "2024-01-30", { quiet: false }),
  program("Fjord Racing", "Glacier Games", "1.14", 38400, "2026-08-08"),
  program("Harbor VPN", "Harbor", "7.1.2", 148, "2025-05-11", { broken: true }),
  program("Microsoft Visual C++ 2015-2022 Redistributable (x64)", "Microsoft Corporation", "14.40.33810", 21, "2025-02-03", { shared: true }),
  program("Weather Tiles", "Paperplane", "1.9.0.0", null, null, { store: true }),
];
let removing: Program | null = null;
let forcing = false;
let looks = 0;
let left: Leftover[] = [];
const restorable: string[] = [];
/** `?unfinished=Name`: as if its uninstaller had restarted the PC. */
let unfinished = params.get("unfinished");

const remember = (entry: Omit<HistoryEntry, "at" | "ok">): void => {
  history = [{ at: Math.floor(Date.now() / 1000), ok: true, ...entry }, ...history];
};

export async function mockPrograms(): Promise<Program[]> {
  await wait(300);
  return programs.map((p) => ({ ...p }));
}

const drawing = (tile: string, shape: string): string =>
  `data:image/svg+xml,${encodeURIComponent(`<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 48 48">${tile && `<rect x="2" y="2" width="44" height="44" rx="11" fill="${tile}"/>`}${shape}</svg>`)}`;
// Invented icons. Harbor VPN has none, as happens to some programs.
const icons: Record<string, string> = {
  "Atlas Maps": drawing("#2f8f5b", '<path fill="#fff" d="M24 9a11 11 0 0 0-11 11c0 8 11 19 11 19s11-11 11-19A11 11 0 0 0 24 9z"/><circle cx="24" cy="20" r="4.5" fill="#2f8f5b"/>'),
  "Bluebird Chat": drawing("#2b7de0", '<path fill="#fff" d="M12 13h24a4 4 0 0 1 4 4v12a4 4 0 0 1-4 4H23l-8 7v-7h-3a4 4 0 0 1-4-4V17a4 4 0 0 1 4-4z"/>'),
  "Cobalt Studio 2025": drawing("#1c2f8a", '<path fill="#7ea2ff" d="M24 9l13 7.500v15L24 39 11 31.500v-15z"/><path fill="#d5e0ff" d="M24 9l13 7.500L24 24 11 16.500z"/>'),
  "Daily Notes": drawing("", '<path fill="none" stroke="#fff" stroke-width="3" stroke-linejoin="round" d="M12 7h24v34H12z"/><path stroke="#fff" stroke-width="3" d="M18 17h12M18 24h12M18 31h7"/>'),
  "Ember Player": drawing("#e2552d", '<path fill="#fff" d="M18 13l18 11-18 11z"/>'),
  "Fjord Racing": drawing("#14181a", '<path fill="#54d2c4" d="M5 36l12-20 8 12 5-7 13 15z"/><circle cx="34" cy="14" r="4" fill="#ffd166"/>'),
  "Microsoft Visual C++ 2015-2022 Redistributable (x64)": drawing("#7a5cc7", '<path fill="#fff" d="M12 18l12-6 12 6v13l-12 6-12-6z" opacity=".9"/>'),
  "Weather Tiles": drawing("", '<circle cx="31" cy="17" r="8" fill="#ffd166"/><path fill="#fff" d="M15 38a8 8 0 0 1 0-16 11 11 0 0 1 21 3 6.500 6.500 0 0 1-1 13z"/>'),
};

export async function mockProgramIcons(ids: string[]): Promise<Record<string, string>> {
  await wait(150);
  return Object.fromEntries(
    programs.flatMap((p) => {
      const image = icons[p.name];
      return image && ids.includes(p.id) ? [[p.id, image]] : [];
    }),
  );
}

const measured: Record<string, number> = { "Bluebird Chat": 384 * mb, "Daily Notes": 38 * mb, "Weather Tiles": 74 * mb };

export async function mockProgramSizes(ids: string[]): Promise<Record<string, number>> {
  await wait(200);
  return Object.fromEntries(
    programs.flatMap((p) => {
      const bytes = measured[p.name];
      return bytes && ids.includes(p.id) ? [[p.id, bytes]] : [];
    }),
  );
}

/** As if the user opened the window of Fjord Racing. */
export async function mockWindowProgram(): Promise<Pointed> {
  await wait(params.has("slow") ? 5000 : 900);
  const point = params.get("point");
  if (point === "nothing") return { status: "nothing" };
  if (point === "unknown") return { status: "unknown", name: "portable.exe" };
  return { status: "program", id: "pc:Fjord Racing" };
}

export async function mockSwitchStartup(id: string, on: boolean): Promise<boolean> {
  await wait(150);
  const one = startup.find((p) => p.id === id);
  if (!one || one.fixed || params.get("fail") === id) return false;
  one.on = on;
  remember({ id, kind: on ? "startup-on" : "startup-off", name: one.name });
  return true;
}

export async function mockForceUninstall(id: string): Promise<void> {
  await wait(200);
  removing = programs.find((p) => p.id === id && p.force) ?? null;
  if (!removing) throw "not-found" satisfies UninstallProblem;
  forcing = true;
}

export async function mockUninstall(id: string): Promise<Started> {
  await wait(300);
  const problem = params.get("uninstall");
  forcing = false;
  if (problem) throw problem as UninstallProblem;
  removing = programs.find((p) => p.id === id) ?? null;
  if (!removing) throw "not-found" satisfies UninstallProblem;
  looks = 0;
  if (!removing.store) return removing.broken ? "no-uninstaller" : "open";
  programs = programs.filter((p) => p.id !== id);
  remember({ id: "uninstall", kind: "uninstall", name: removing.name });
  return "done";
}

/** As if the user took a moment in the uninstaller. */
export async function mockUninstallFinished(): Promise<boolean> {
  return !params.has("slow") && ++looks > 1;
}

export async function mockFindLeftovers(): Promise<Leftover[]> {
  await wait(300);
  if (unfinished) {
    removing = program(unfinished, "Northwind", "", null, null);
    unfinished = null;
  }
  if (!removing || removing.store) return [];
  const { name, publisher, id } = removing;
  if (!forcing) {
    programs = programs.filter((p) => p.id !== id);
    remember({ id: "uninstall", kind: "uninstall", name });
  }
  if (name === "Ember Player") return (left = []);
  const all: Omit<Leftover, "id">[] = [
    { kind: "program", place: ["C:", "Program Files", name].join("\\"), bytes: 48 * mb, files: 73, ticked: true },
    { kind: "shortcut", place: ["C:", "Users", "Public", "Desktop", `${name}.lnk`].join("\\"), bytes: 2048, files: 1, ticked: true },
    { kind: "startup", place: ["HKEY_CURRENT_USER", "Software", "Microsoft", "Windows", "CurrentVersion", `Run → ${name}`].join("\\"), bytes: 0, files: 0, ticked: true },
    { kind: "background", place: ["", name, "Update"].join("\\"), bytes: 0, files: 0, ticked: true },
    { kind: "registry", place: ["HKEY_CURRENT_USER", "Software", publisher, name].join("\\"), bytes: 0, files: 0, ticked: true },
    { kind: "data", place: ["C:", "Users", "You", "AppData", "Roaming", name].join("\\"), bytes: 312 * mb, files: 1284, ticked: false },
  ];
  left = all.map((l, i) => ({ id: i, ...l }));
  return left;
}

export async function mockRemoveLeftovers(ids: number[]): Promise<Removed> {
  await wait(300);
  if (!ids.length) unfinished = null;
  const picked = left.filter((l) => ids.includes(l.id));
  const stays = (l: Leftover): boolean => params.get("fail") === l.kind;
  // By force, if its files are in use only what Windows was going to open goes.
  const inUse = forcing && picked.some(stays);
  const done = picked.filter((l) => (inUse ? l.kind === "background" : !stays(l)));
  const id = `removed-${Date.now()}`;
  if (forcing && picked.every((l) => !stays(l))) {
    const gone = removing?.id;
    programs = programs.filter((p) => p.id !== gone);
    remember({ id: "uninstall", kind: "uninstall", name: removing?.name ?? "" });
  }
  if (done.some((l) => l.kind === "registry" || l.kind === "startup")) restorable.push(id);
  if (done.length) remember({ id, kind: "leftovers", name: removing?.name ?? "", bytes: done.reduce((n, l) => n + l.bytes, 0) });
  return { done, kept: picked.filter((l) => !done.includes(l)) };
}

export async function mockRestoreRegistry(id: string): Promise<boolean> {
  await wait(300);
  const at = restorable.indexOf(id);
  if (at < 0) return false;
  restorable.splice(at, 1);
  return true;
}

export async function mockRestorePoint(): Promise<RestorePoint> {
  await wait(250);
  return params.get("restore") === "disabled" ? "disabled" : "ready";
}

export async function mockCheckUpdate(): Promise<UpdateCheck> {
  await wait(250);
  const update = params.get("update");
  if (!update) return { status: "up-to-date" };
  return update === "failed" ? { status: "failed" } : { status: "available", version: update };
}

export async function mockInstallUpdate(): Promise<never> {
  await wait(1200);
  throw "download-failed" satisfies UpdateProblem;
}
