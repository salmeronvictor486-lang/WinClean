// SIMULATED PC, only bundled when VITE_MOCK=1 (screenshots / browser preview).
// The settings are the real catalog (`npm run generate`), but nothing is
// changed anywhere. URL options: ?admin=0 ?edition=home ?fail=<id> ?restore=disabled ?store=1 ?hz=ok ?update=<version>|failed ?reverted=<id>
import { version } from "../package.json";
import cleanup from "./mock-cleanup.json";
import catalog from "./mock-settings.json";
import type {
  AppInfo,
  Cleaned,
  Found,
  HistoryEntry,
  Outcome,
  Overview,
  RestorePoint,
  Setting,
  StartupProgram,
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
  return { settings: settings.map((s) => ({ ...s })), history: [...history], before, now: usage, cleanup, display, disk: { ...disk }, startup };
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
