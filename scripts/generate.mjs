// Rewrites docs/SETTINGS.md, src/mock-settings.json and src/mock-cleanup.json from the Rust catalog.
import { execFileSync } from "node:child_process";

execFileSync("cargo", ["test", "-q", "-p", "winclean-core", "--test", "generated"], {
  env: { ...process.env, WINCLEAN_GENERATE: "1" },
  stdio: "inherit",
});
