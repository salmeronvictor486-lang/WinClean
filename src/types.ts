// These types mirror the Rust ones in crates/winclean-core.

export type CategoryId =
  | "privacy"
  | "ai"
  | "preinstalled-apps"
  | "startup-services"
  | "performance";

export type WindowsGeneration = "windows10" | "windows11" | "unsupported";

export interface AppInfo {
  version: string;
  isWindows: boolean;
  windowsBuild: number | null;
  windowsGeneration: WindowsGeneration;
  edition: "home" | "pro-or-higher" | "other";
  isElevated: boolean;
}

/** Beginner-friendly presets. Each level includes the previous ones. */
export type LevelId = "basic" | "medium" | "max";

/** A preset level, or picking every setting by hand. */
export type Mode = LevelId | "manual";

export type Risk = "low" | "medium" | "high";

/**
 * full: the exact previous value comes back.
 * reinstall: the app can be installed again, but its data may be lost.
 * data-loss: the setting goes back, but Windows deletes something for good.
 * Only "full" is ever ticked for the user.
 */
export type Undo = "full" | "reinstall" | "data-loss";

export interface Text {
  es: string;
  en: string;
}

/** One setting of the catalog with its current state. */
export interface Setting {
  id: string;
  category: CategoryId;
  level: LevelId;
  risk: Risk;
  undo: Undo;
  name: Text;
  about: Text;
  /** What the user loses, in plain words. */
  loses: Text;
  allowed: Text;
  blocked: Text;
  source: string;
  availability: "ready" | "wrong-windows" | "no-user" | "other-account" | "unreadable";
  isBlocked: boolean;
  /** WinClean changed it and has its previous values. */
  canUndo: boolean;
  /** Microsoft documents it for this edition of Windows. */
  documentedHere: boolean;
}

export type Problem =
  | "unknown-setting"
  | "not-admin"
  | "wrong-windows"
  | "no-user"
  | "other-account"
  | "backup-failed"
  | "write-failed"
  | "incomplete"
  | "nothing-to-undo"
  | "undo-failed"
  /** Not an error: the Store is open so the user can install the app. */
  | "finish-in-store";

export interface Outcome {
  id: string;
  changed: boolean;
  problem: Problem | null;
  detail: string | null;
}

export interface Usage {
  memoryUsedMb: number;
  memoryTotalMb: number;
  processes: number;
  startupPrograms: number;
}

export interface HistoryEntry {
  /** Seconds since 1970. */
  at: number;
  id: string;
  kind: "apply" | "undo";
  ok: boolean;
}

export interface Overview {
  settings: Setting[];
  /** Newest first. */
  history: HistoryEntry[];
  /** Measured just before the first change that is still active. */
  before: { at: number; usage: Usage } | null;
  now: Usage | null;
}

export type RestorePoint = "ready" | "disabled" | "failed";
