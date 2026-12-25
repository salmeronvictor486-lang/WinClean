// SIMULATED PC, only bundled when VITE_MOCK=1 (screenshots / browser preview).
// The settings are the real catalog (`npm run generate`), but nothing is
// changed anywhere. URL options: ?admin=0 ?edition=home ?fail=<id> ?restore=disabled ?store=1 ?hz=ok ?update=<version>|failed ?reverted=<id> ?uninstall=<problem> ?slow=1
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
  { name: "Backup", command: String.raw`"C:\Program Files\Backup\backup.exe" --hidden`, everyone: true },
  { name: "Chat", command: String.raw`"C:\Users\You\AppData\Local\Chat\chat.exe" --start-minimized`, everyone: false },
  { name: "Game launcher", command: String.raw`"C:\Program Files\Games\launcher.exe" -silent`, everyone: false },
  { name: "Music", command: "Music.lnk", everyone: false },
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
  return { settings: settings.map((s) => ({ ...s })), history: [...history], before, now: usage, cleanup, display, disk: { ...disk }, startup, restorable: [...restorable] };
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
  store: false, shared: false, broken: false, ...more,
});
// Invented programs: no real brands in screenshots.
let programs: Program[] = [
  program("Atlas Maps", "Northwind", "4.2.0", 612, "2026-03-14"),
  program("Bluebird Chat", "Bluebird Labs", "9.8.1", 384, "2026-11-02"),
  program("Cobalt Studio 2025", "Cobalt Software", "25.3", 4210, "2025-09-20"),
  program("Daily Notes", "Paperplane", "2.6.4.0", null, null, { store: true }),
  program("Ember Player", "Ember", "3.0.7", 96, "2024-01-30"),
  program("Fjord Racing", "Glacier Games", "1.14", 38400, "2026-08-08"),
  program("Harbor VPN", "Harbor", "7.1.2", 148, "2025-05-11", { broken: true }),
  program("Microsoft Visual C++ 2015-2022 Redistributable (x64)", "Microsoft Corporation", "14.40.33810", 21, "2025-02-03", { shared: true }),
  program("Weather Tiles", "Paperplane", "1.9.0.0", null, null, { store: true }),
];
let removing: Program | null = null;
let looks = 0;
let left: Leftover[] = [];
const restorable: string[] = [];

const remember = (entry: Omit<HistoryEntry, "at" | "ok">): void => {
  history = [{ at: Math.floor(Date.now() / 1000), ok: true, ...entry }, ...history];
};

export async function mockPrograms(): Promise<Program[]> {
  await wait(300);
  return programs.map((p) => ({ ...p }));
}

export async function mockUninstall(id: string): Promise<Started> {
  await wait(300);
  const problem = params.get("uninstall");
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
  if (!removing || removing.store) return [];
  const { name, publisher, id } = removing;
  programs = programs.filter((p) => p.id !== id);
  remember({ id: "uninstall", kind: "uninstall", name });
  if (name === "Ember Player") return (left = []);
  const all: Omit<Leftover, "id">[] = [
    { kind: "program", place: ["C:", "Program Files", name].join("\\"), bytes: 48 * mb, files: 73, ticked: true },
    { kind: "shortcut", place: ["C:", "Users", "Public", "Desktop", `${name}.lnk`].join("\\"), bytes: 2048, files: 1, ticked: true },
    { kind: "startup", place: ["HKEY_CURRENT_USER", "Software", "Microsoft", "Windows", "CurrentVersion", `Run → ${name}`].join("\\"), bytes: 0, files: 0, ticked: true },
    { kind: "registry", place: ["HKEY_CURRENT_USER", "Software", publisher, name].join("\\"), bytes: 0, files: 0, ticked: true },
    { kind: "data", place: ["C:", "Users", "You", "AppData", "Roaming", name].join("\\"), bytes: 312 * mb, files: 1284, ticked: false },
  ];
  left = all.map((l, i) => ({ id: i, ...l }));
  return left;
}

export async function mockRemoveLeftovers(ids: number[]): Promise<Removed> {
  await wait(300);
  const picked = left.filter((l) => ids.includes(l.id));
  const stays = (l: Leftover): boolean => params.get("fail") === l.kind;
  const done = picked.filter((l) => !stays(l));
  const id = `removed-${Date.now()}`;
  if (done.some((l) => l.kind === "registry" || l.kind === "startup")) restorable.push(id);
  if (done.length) remember({ id, kind: "leftovers", name: removing?.name ?? "", bytes: done.reduce((n, l) => n + l.bytes, 0) });
  return { done, kept: picked.filter(stays) };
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
