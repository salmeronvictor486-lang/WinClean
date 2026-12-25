// Mirrors the Rust types in crates/winclean-core (serde, camelCase).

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
