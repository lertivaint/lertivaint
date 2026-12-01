#!/usr/bin/env node
/**
 * S9 — Playwright klavye turu (B2.1).
 */
import { existsSync, readFileSync } from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { execSync } from "node:child_process";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");

const required = [
  "e2e/shell-keyboard-tour.spec.mjs",
  "playwright.config.mjs",
  "scripts/serve-explorer-ui.mjs",
];
for (const f of required) {
  const p = path.join(root, f);
  if (!existsSync(p)) {
    console.error(`run-shell-keyboard-tour: missing ${f}`);
    process.exit(1);
  }
}

const main = readFileSync(path.join(root, "apps/explorer-desktop/ui/main.js"), "utf8");
if (!main.includes('ev.key.toLowerCase() === "p"')) {
  console.error("run-shell-keyboard-tour: pin shortcut expected in main.js");
  process.exit(1);
}

let runPlaywright = false;
try {
  execSync("bash scripts/playwright-smoke-available.sh", { stdio: "pipe", cwd: root });
  runPlaywright = existsSync(path.join(root, "playwright.config.mjs"));
} catch {
  console.warn("run-shell-keyboard-tour: Playwright atlandı");
}

if (!runPlaywright) {
  console.log("run-shell-keyboard-tour: ok");
  process.exit(0);
}

if (process.env.CI) {
  execSync("npx playwright install chromium", { stdio: "inherit", cwd: root });
}

execSync(
  'npx playwright test e2e/shell-keyboard-tour.spec.mjs --config playwright.config.mjs -g "shortcut setting gates"',
  {
    stdio: "inherit",
    cwd: root,
    env: { ...process.env, CI: process.env.CI || "1" },
  },
);
if (process.env.LERTIVAINT_SHELL_KEYBOARD_TOUR_FULL === "1") {
  execSync('npx playwright test e2e/shell-keyboard-tour.spec.mjs -g "S9 B2.1" --config playwright.config.mjs', {
    stdio: "inherit",
    cwd: root,
    env: { ...process.env, CI: process.env.CI || "1" },
  });
}
console.log("run-shell-keyboard-tour: ok");