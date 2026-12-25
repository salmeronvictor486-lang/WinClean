// AppInfo and CategoryId mirror the Rust types in crates/winclean-core.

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

/** One line of the "what is going to change" screen. */
export interface PlannedChange {
  id: string;
  category: CategoryId;
  level: LevelId;
  name: Text;
  before: Text;
  after: Text;
  /** What the user loses, in plain words. */
  loses: Text;
  risk: Risk;
  undo: Undo;
}
