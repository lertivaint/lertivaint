#!/usr/bin/env node
/**
 * S9 — Playwright klavye turu (B2.1).
 */
import { existsSync, readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const required = [
  "e2e/shell-keyboard-tour.spec.mjs",
  "playwright.config.mjs",
  "scripts/serve-explorer-ui.mjs",
];
for (const f of required) {
  if (!existsSync(f)) {
    console.error(`run-shell-keyboard-tour: missing ${f}`);
    process.exit(1);
  }
}

const main = readFileSync("apps/explorer-desktop/ui/main.js", "utf8");
if (!main.includes('ev.key.toLowerCase() === "p"')) {
  console.error("run-shell-keyboard-tour: pin shortcut expected in main.js");
  process.exit(1);
}

if (process.env.CI) {
  execSync("npx playwright install chromium", { stdio: "inherit" });
}

execSync("npx playwright test e2e/shell-keyboard-tour.spec.mjs --config playwright.config.mjs", {
  stdio: "inherit",
  env: { ...process.env, CI: process.env.CI || "1" },
});
console.log("run-shell-keyboard-tour: ok");
