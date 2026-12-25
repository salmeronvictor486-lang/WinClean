import { invoke } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window";
import type { AppInfo, Outcome, RestorePoint, Setting } from "./types";

// VITE_MOCK=1 is set only for browser previews and screenshots. It is replaced
// at build time, so normal builds contain no simulated data at all.
export const isPreview = import.meta.env.VITE_MOCK === "1";

export async function getAppInfo(): Promise<AppInfo> {
  if (import.meta.env.VITE_MOCK === "1") {
    return (await import("./mock")).mockAppInfo();
  }
  return invoke<AppInfo>("app_info");
}

export async function getSettings(): Promise<Setting[]> {
  if (import.meta.env.VITE_MOCK === "1") {
    return (await import("./mock")).mockSettings();
  }
  return invoke<Setting[]>("settings");
}

export async function applySettings(ids: string[]): Promise<Outcome[]> {
  if (import.meta.env.VITE_MOCK === "1") {
    return (await import("./mock")).mockApply(ids);
  }
  return invoke<Outcome[]>("apply_settings", { ids });
}

export async function undoSettings(ids: string[]): Promise<Outcome[]> {
  if (import.meta.env.VITE_MOCK === "1") {
    return (await import("./mock")).mockUndo(ids);
  }
  return invoke<Outcome[]>("undo_settings", { ids });
}

export async function createRestorePoint(): Promise<RestorePoint> {
  if (import.meta.env.VITE_MOCK === "1") {
    return (await import("./mock")).mockRestorePoint();
  }
  return invoke<RestorePoint>("create_restore_point");
}

export type WindowAction = "minimize" | "maximize" | "close";

export async function windowAction(action: WindowAction): Promise<void> {
  if (isPreview) return;
  const win = getCurrentWindow();
  if (action === "minimize") await win.minimize();
  else if (action === "maximize") await win.toggleMaximize();
  else await win.close();
}
