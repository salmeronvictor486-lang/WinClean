// SIMULATED data, only bundled when VITE_MOCK=1 (screenshots / browser preview).
// These rows illustrate the design. They are NOT the verified catalog.
import type { AppInfo, PlannedChange } from "./types";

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

const on = { es: "Activado", en: "On" };
const off = { es: "Desactivado", en: "Off" };
const installed = { es: "Instalada", en: "Installed" };
const removed = { es: "Desinstalada", en: "Uninstalled" };

export const mockChanges: PlannedChange[] = [
  {
    id: "ads-id", category: "privacy", level: "basic", risk: "low", undo: "full",
    name: { es: "Identificador de publicidad", en: "Advertising ID" },
    before: on, after: off,
    loses: { es: "Verás los mismos anuncios, pero menos personalizados.", en: "You see the same ads, but less personalised." },
  },
  {
    id: "optional-data", category: "privacy", level: "basic", risk: "low", undo: "full",
    name: { es: "Datos de diagnóstico opcionales", en: "Optional diagnostic data" },
    before: { es: "Se envían", en: "Sent" }, after: { es: "Solo los obligatorios", en: "Required only" },
    loses: { es: "Nada en el uso diario. Los obligatorios se siguen enviando.", en: "Nothing day to day. Required data is still sent." },
  },
  {
    id: "start-tips", category: "privacy", level: "basic", risk: "low", undo: "full",
    name: { es: "Sugerencias en el menú Inicio", en: "Suggestions in the Start menu" },
    before: on, after: off,
    loses: { es: "Dejan de aparecer apps recomendadas.", en: "Recommended apps stop appearing." },
  },
  {
    id: "copilot", category: "ai", level: "medium", risk: "medium", undo: "reinstall",
    name: { es: "App Copilot", en: "Copilot app" },
    before: installed, after: removed,
    loses: { es: "Pierdes el asistente. Para volver, se reinstala desde la Store.", en: "You lose the assistant. To go back, reinstall it from the Store." },
  },
  {
    id: "preinstalled", category: "preinstalled-apps", level: "medium", risk: "medium", undo: "reinstall",
    name: { es: "App del Tiempo", en: "Weather app" },
    before: installed, after: removed,
    loses: { es: "Pierdes la app y sus ajustes. Se puede reinstalar.", en: "You lose the app and its settings. It can be reinstalled." },
  },
  {
    id: "effects", category: "performance", level: "max", risk: "low", undo: "full",
    name: { es: "Animaciones y transparencias", en: "Animations and transparency" },
    before: on, after: off,
    loses: { es: "Windows se ve más simple.", en: "Windows looks plainer." },
  },
  {
    id: "recall", category: "ai", level: "max", risk: "high", undo: "none",
    name: { es: "Recall", en: "Recall" },
    before: { es: "Disponible", en: "Available" }, after: { es: "Eliminado", en: "Removed" },
    loses: { es: "Se borran las capturas guardadas y no se pueden recuperar.", en: "Saved snapshots are deleted and cannot be recovered." },
  },
];
