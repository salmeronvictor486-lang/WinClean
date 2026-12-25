// Rewrites docs/SETTINGS.md and src/mock-settings.json from the Rust catalog.
import { execFileSync } from "node:child_process";

execFileSync("cargo", ["test", "-q", "-p", "winclean-core", "--test", "generated"], {
  env: { ...process.env, WINCLEAN_GENERATE: "1" },
  stdio: "inherit",
});
