// SIMULATED PC, only bundled when VITE_MOCK=1 (screenshots / browser preview).
// The settings are the real catalog (`npm run generate`), but nothing is
// changed anywhere. URL options: ?admin=0 ?edition=home ?fail=<id> ?restore=disabled
import catalog from "./mock-settings.json";
import type { AppInfo, Outcome, RestorePoint, Setting } from "./types";

const params = new URLSearchParams(location.search);
const edition = params.get("edition") === "home" ? "home" : "pro-or-higher";
const settings = (catalog as Setting[]).map((s) => ({ ...s, documentedHere: edition !== "home" }));

const wait = (ms: number): Promise<void> => new Promise((done) => setTimeout(done, ms));

export function mockAppInfo(): AppInfo {
  return {
    version: "0.1.0",
    isWindows: true,
    windowsBuild: 26100,
    windowsGeneration: "windows11",
    edition,
    isElevated: params.get("admin") !== "0",
  };
}

export function mockSettings(): Setting[] {
  return settings.map((s) => ({ ...s }));
}

async function change(ids: string[], blocked: boolean): Promise<Outcome[]> {
  await wait(250);
  return ids.map((id) => {
    if (id === params.get("fail")) {
      return {
        id,
        changed: false,
        problem: blocked ? "write-failed" : "undo-failed",
        detail: "Access is denied. (os error 5)",
      };
    }
    const setting = settings.find((s) => s.id === id);
    if (setting) setting.isBlocked = setting.canUndo = blocked;
    return { id, changed: true, problem: null, detail: null };
  });
}

export const mockApply = (ids: string[]): Promise<Outcome[]> => change(ids, true);
export const mockUndo = (ids: string[]): Promise<Outcome[]> => change(ids, false);

export async function mockRestorePoint(): Promise<RestorePoint> {
  await wait(250);
  return params.get("restore") === "disabled" ? "disabled" : "ready";
}
