import { invoke } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window";
import type {
  AppInfo,
  Cleaned,
  Found,
  Leftover,
  Outcome,
  Overview,
  Pointed,
  Program,
  Removed,
  RestorePoint,
  SettingsPage,
  Started,
  UpdateCheck,
} from "./types";

// VITE_MOCK=1 is set only for browser previews and screenshots. It is replaced
// at build time, so normal builds contain no simulated data at all.
export const isPreview = import.meta.env.VITE_MOCK === "1";

export async function getAppInfo(): Promise<AppInfo> {
  if (import.meta.env.VITE_MOCK === "1") {
    return (await import("./mock")).mockAppInfo();
  }
  return invoke<AppInfo>("app_info");
}

export async function getOverview(): Promise<Overview> {
  if (import.meta.env.VITE_MOCK === "1") {
    return (await import("./mock")).mockOverview();
  }
  return invoke<Overview>("overview");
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

export async function scanCleanup(): Promise<Found[]> {
  if (import.meta.env.VITE_MOCK === "1") {
    return (await import("./mock")).mockScan();
  }
  return invoke<Found[]>("scan_cleanup");
}

export async function clean(ids: string[]): Promise<Cleaned[]> {
  if (import.meta.env.VITE_MOCK === "1") {
    return (await import("./mock")).mockClean(ids);
  }
  return invoke<Cleaned[]>("clean", { ids });
}

export async function getPrograms(): Promise<Program[]> {
  if (import.meta.env.VITE_MOCK === "1") {
    return (await import("./mock")).mockPrograms();
  }
  return invoke<Program[]>("programs");
}

/** Images by id. Programs without an icon are left out. */
export async function getProgramIcons(ids: string[]): Promise<Record<string, string>> {
  if (import.meta.env.VITE_MOCK === "1") {
    return (await import("./mock")).mockProgramIcons(ids);
  }
  return invoke<Record<string, string>>("program_icons", { ids });
}

/** Bytes by id. Those that could not be measured are left out. */
export async function getProgramSizes(ids: string[]): Promise<Record<string, number>> {
  if (import.meta.env.VITE_MOCK === "1") {
    return (await import("./mock")).mockProgramSizes(ids);
  }
  return invoke<Record<string, number>>("program_sizes", { ids });
}

export async function openProgramFolder(id: string): Promise<boolean> {
  if (isPreview) return true;
  return invoke<boolean>("open_program_folder", { id });
}

/** Takes up to 20 seconds: it waits for the user to open a window. */
export async function windowProgram(): Promise<Pointed> {
  if (import.meta.env.VITE_MOCK === "1") {
    return (await import("./mock")).mockWindowProgram();
  }
  return invoke<Pointed>("window_program");
}

export async function switchStartup(id: string, on: boolean): Promise<boolean> {
  if (import.meta.env.VITE_MOCK === "1") {
    return (await import("./mock")).mockSwitchStartup(id, on);
  }
  return invoke<boolean>("switch_startup", { id, on });
}

/** Fails with an `UninstallProblem`, like the next ones. */
export async function uninstall(id: string, quiet: boolean): Promise<Started> {
  if (import.meta.env.VITE_MOCK === "1") {
    return (await import("./mock")).mockUninstall(id);
  }
  return invoke<Started>("uninstall", { id, quiet });
}

/** After it, `findLeftovers` gives everything the program has. */
export async function forceUninstall(id: string): Promise<void> {
  if (import.meta.env.VITE_MOCK === "1") {
    return (await import("./mock")).mockForceUninstall(id);
  }
  return invoke<void>("force_uninstall", { id });
}

export async function uninstallFinished(): Promise<boolean> {
  if (import.meta.env.VITE_MOCK === "1") {
    return (await import("./mock")).mockUninstallFinished();
  }
  return invoke<boolean>("uninstall_finished");
}

export async function findLeftovers(): Promise<Leftover[]> {
  if (import.meta.env.VITE_MOCK === "1") {
    return (await import("./mock")).mockFindLeftovers();
  }
  return invoke<Leftover[]>("find_leftovers");
}

export async function removeLeftovers(ids: number[]): Promise<Removed> {
  if (import.meta.env.VITE_MOCK === "1") {
    return (await import("./mock")).mockRemoveLeftovers(ids);
  }
  return invoke<Removed>("remove_leftovers", { ids });
}

export async function restoreRegistry(id: string): Promise<boolean> {
  if (import.meta.env.VITE_MOCK === "1") {
    return (await import("./mock")).mockRestoreRegistry(id);
  }
  return invoke<boolean>("restore_registry", { id });
}

export async function openSettingsPage(page: SettingsPage): Promise<boolean> {
  if (isPreview) return true;
  return invoke<boolean>("open_settings_page", { page });
}

export async function checkUpdate(): Promise<UpdateCheck> {
  if (import.meta.env.VITE_MOCK === "1") {
    return (await import("./mock")).mockCheckUpdate();
  }
  return invoke<UpdateCheck>("check_update");
}

/** WinClean closes if it works, so this only comes back with an `UpdateProblem`. */
export async function installUpdate(): Promise<void> {
  if (import.meta.env.VITE_MOCK === "1") {
    return (await import("./mock")).mockInstallUpdate();
  }
  return invoke<void>("install_update");
}

export type WindowAction = "minimize" | "maximize" | "close" | "front";

export async function windowAction(action: WindowAction): Promise<void> {
  if (isPreview) return;
  const win = getCurrentWindow();
  if (action === "minimize") await win.minimize();
  else if (action === "maximize") await win.toggleMaximize();
  else if (action === "front") await win.setFocus();
  else await win.close();
}
