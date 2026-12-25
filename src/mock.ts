// SIMULATED data, only bundled when VITE_MOCK=1 (screenshots / browser preview).
import type { AppInfo } from "./types";

export function mockAppInfo(): AppInfo {
  const params = new URLSearchParams(location.search);
  return {
    version: "0.1.0",
    isWindows: true,
    windowsBuild: 26100,
    windowsGeneration: "windows11",
    isElevated: params.get("admin") !== "0",
  };
}
