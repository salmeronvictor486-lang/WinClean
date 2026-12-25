import { invoke } from "@tauri-apps/api/core";
import type { AppInfo } from "./types";

/**
 * Only read-only commands exist in phase 1. VITE_MOCK=1 is set only for
 * browser previews/screenshots; `import.meta.env.VITE_MOCK` is replaced at
 * build time, so normal builds contain no mock data at all.
 */
export async function getAppInfo(): Promise<AppInfo> {
  if (import.meta.env.VITE_MOCK === "1") {
    const { mockAppInfo } = await import("./mock");
    return mockAppInfo();
  }
  return invoke<AppInfo>("app_info");
}
