import { invoke } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window";
import type { AppInfo, PlannedChange } from "./types";

// VITE_MOCK=1 is set only for browser previews and screenshots. It is replaced
// at build time, so normal builds contain no simulated data at all.
export const isPreview = import.meta.env.VITE_MOCK === "1";

export async function getAppInfo(): Promise<AppInfo> {
  if (import.meta.env.VITE_MOCK === "1") {
    return (await import("./mock")).mockAppInfo();
  }
  return invoke<AppInfo>("app_info");
}

/** The settings engine arrives in phase 2; until then the real app has none. */
export async function getChanges(): Promise<PlannedChange[]> {
  if (import.meta.env.VITE_MOCK === "1") {
    return (await import("./mock")).mockChanges;
  }
  return [];
}

export type WindowAction = "minimize" | "maximize" | "close";

export async function windowAction(action: WindowAction): Promise<void> {
  if (isPreview) return;
  const win = getCurrentWindow();
  if (action === "minimize") await win.minimize();
  else if (action === "maximize") await win.toggleMaximize();
  else await win.close();
}
