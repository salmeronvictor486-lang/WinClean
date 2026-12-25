import { defineConfig } from "vite";

// Tauri expects a fixed dev port. VITE_MOCK=1 builds a browser-only preview
// with simulated data (used for screenshots); real builds never set it.
export default defineConfig({
  clearScreen: false,
  server: { port: 1420, strictPort: true },
  build: { target: "es2022", sourcemap: false },
});
