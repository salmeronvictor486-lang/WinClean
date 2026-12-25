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
 * none: cannot be undone, so it is never pre-selected.
 */
export type Undo = "full" | "reinstall" | "none";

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
  availability: "ready" | "wrong-windows" | "no-user" | "unreadable";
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
  | "backup-failed"
  | "write-failed"
  | "incomplete"
  | "nothing-to-undo"
  | "undo-failed";

export interface Outcome {
  id: string;
  changed: boolean;
  problem: Problem | null;
  detail: string | null;
}

export type RestorePoint = "ready" | "disabled" | "failed";
