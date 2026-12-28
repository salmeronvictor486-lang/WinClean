// These types mirror the Rust ones in crates/winclean-core.

export type CategoryId =
  | "privacy"
  | "ai"
  | "preinstalled-apps"
  | "startup-services"
  | "performance"
  | "gaming";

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
  /** "gaming" is in no preset: only in the games page. */
  level: LevelId | "gaming";
  risk: Risk;
  undo: Undo;
  name: Text;
  about: Text;
  /** What the user loses, in plain words. */
  loses: Text;
  allowed: Text;
  blocked: Text;
  source: string;
  availability: "ready" | "wrong-windows" | "no-user" | "other-account" | "not-offered" | "unreadable";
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
  | "not-offered"
  | "backup-failed"
  | "write-failed"
  | "incomplete"
  | "nothing-to-undo"
  | "undo-failed"
  /** Not an error: the Store is open so the user can install the app. */
  | "finish-in-store"
  | "clean-failed";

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
  kind: "apply" | "undo" | "clean" | "uninstall" | "leftovers" | "startup-off" | "startup-on";
  ok: boolean;
  /** Only when files were removed. */
  bytes?: number;
  /** Name of the program, for "uninstall" and "leftovers". */
  name?: string;
}

export interface Overview {
  settings: Setting[];
  /** Newest first. */
  history: HistoryEntry[];
  /** Measured just before the first change that is still active. */
  before: { at: number; usage: Usage } | null;
  now: Usage | null;
  cleanup: CleanupItem[];
  /** Main screen. `null` if the driver does not say. */
  display: { hz: number; maxHz: number } | null;
  /** The drive that has Windows. */
  disk: { freeBytes: number; totalBytes: number } | null;
  startup: StartupProgram[];
  /** Entries of the history whose registry keys can still come back. */
  restorable: string[];
  /** Name of a program uninstalled before WinClean could look for its leftovers. */
  unfinished: string | null;
}

/** Something that starts with Windows. */
export interface StartupProgram {
  id: string;
  name: string;
  command: string;
  everyone: boolean;
  /** `false`: WinClean switched it off and has its exact value. */
  on: boolean;
  /** Only Windows can switch it. */
  fixed: boolean;
}

/** Something that can be deleted. This cannot be undone. */
export interface CleanupItem {
  id: string;
  name: Text;
  about: Text;
  loses: Text;
  ticked: boolean;
  source: string;
  places: string[];
}

export interface Found {
  id: string;
  availability: Setting["availability"];
  bytes: number;
  files: number;
}

export interface Cleaned {
  id: string;
  bytes: number;
  files: number;
  /** Files or folders in use or protected, so they stay. */
  kept: number;
  problem: Problem | null;
}

export type UpdateCheck =
  | { status: "up-to-date" }
  | { status: "available"; version: string }
  /** No connection, or GitHub did not answer. */
  | { status: "failed" }
  /** Built by hand: it does not know where to look. */
  | { status: "unsupported" };

export type UpdateProblem = "not-admin" | "nothing-new" | "download-failed" | "wrong-file" | "start-failed";

/** Something installed. All of its texts come from this PC. */
export interface Program {
  id: string;
  name: string;
  publisher: string;
  version: string;
  bytes: number | null;
  /** 2026-12-25 */
  installed: string | null;
  store: boolean;
  /** Other programs may need it. */
  shared: boolean;
  /** Its uninstaller is gone. */
  broken: boolean;
  /** It can go without asking anything. */
  quiet: boolean;
  /** Its files can be removed without its uninstaller. */
  force: boolean;
  folder: string | null;
}

/** The program of the window that the user opened. */
export type Pointed = { status: "program"; id: string } | { status: "unknown"; name: string } | { status: "nothing" };

/** open: its own uninstaller is open. done: nothing else to do. */
export type Started = "open" | "done" | "no-uninstaller";

export type UninstallProblem =
  | "not-admin"
  | "not-found"
  | "start-failed"
  | "remove-failed"
  | "still-installed"
  | "other-account"
  | "read-failed";

export type LeftoverKind = "program" | "shortcut" | "startup" | "background" | "registry" | "data";

export interface Leftover {
  id: number;
  kind: LeftoverKind;
  place: string;
  bytes: number;
  files: number;
  ticked: boolean;
}

export interface Removed {
  done: Leftover[];
  /** In use or protected, so they stay. */
  kept: Leftover[];
}

export type SettingsPage = "storage" | "display" | "game-mode" | "startup-apps" | "installed-apps";

export type RestorePoint = "ready" | "disabled" | "failed";
