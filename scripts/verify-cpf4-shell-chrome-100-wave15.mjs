#!/usr/bin/env node
/** CPF-4 shell Chrome %100 — W15 sekme gelişmiş parity (arama, ses, pencere, önizleme). */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { execSync } from "node:child_process";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const errors = [];

const plan = path.join(root, "docs/CPF4_SHELL_CHROME_100.md");
const css = path.join(root, "apps/explorer-desktop/ui/product-premium.css");
const chromeJs = path.join(root, "apps/explorer-desktop/ui/shell-chrome.js");
const mainJs = path.join(root, "apps/explorer-desktop/ui/main.js");
const html = path.join(root, "apps/explorer-desktop/ui/index.html");
const e2e = path.join(root, "e2e/cpf4-shell-chrome-100-w15.spec.mjs");

if (!fs.readFileSync(plan, "utf8").includes("verify-cpf4-shell-chrome-100-wave15.mjs")) {
  errors.push("CPF4_SHELL_CHROME_100.md: wave15 verify missing");
}

const cssBody = fs.readFileSync(css, "utf8");
for (const needle of [
  ".chrome-tab-search",
  ".tab-audio-indicator",
  ".chrome-tab-drag-new-window",
  ".chrome-tab-hover-preview",
]) {
  if (!cssBody.includes(needle)) {
    errors.push(`product-premium.css: missing ${needle}`);
  }
}

const jsBody = fs.readFileSync(chromeJs, "utf8");
for (const needle of [
  "syncChromeShellChrome100W15Markers",
  "cpf4ShellChromeTabAdvancedParityPercent",
  "initChromeTabSearch",
  "initChromeTabHoverPreview",
  "initChromeTabDragNewWindow",
  "cpf4-shell-chrome-100-w15-v1",
  "data-cpf4-shell-chrome-tab-advanced-parity-percent",
]) {
  if (!jsBody.includes(needle)) {
    errors.push(`shell-chrome.js: missing ${needle}`);
  }
}

for (const needle of [
  "shell_detach_tab_to_new_window",
  "shell_toggle_tab_audio_mute",
  "openChromeTabSearch",
  "__lertivaShellDetachTabToNewWindow",
]) {
  if (!fs.readFileSync(mainJs, "utf8").includes(needle)) {
    errors.push(`main.js: missing ${needle}`);
  }
}

const htmlBody = fs.readFileSync(html, "utf8");
for (const id of [
  "chrome-tab-search",
  "chrome-tab-search-input",
  "chrome-tab-drag-new-window",
  "chrome-tab-hover-preview",
  "chrome-tab-search-toggle",
]) {
  if (!htmlBody.includes(`id="${id}"`)) {
    errors.push(`index.html: missing ${id}`);
  }
}

if (!fs.existsSync(e2e)) {
  errors.push("e2e/cpf4-shell-chrome-100-w15.spec.mjs missing");
}

if (errors.length) {
  console.error("verify-cpf4-shell-chrome-100-wave15: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

try {
  execSync("cargo test -p lertiva-shell cpf4_shell_chrome_100_w15_gate --quiet", {
    cwd: root,
    stdio: "pipe",
  });
} catch {
  errors.push("cargo test cpf4_shell_chrome_100_w15_gate");
}

let runPlaywright = false;
try {
  execSync("bash scripts/playwright-smoke-available.sh", { stdio: "pipe", cwd: root });
  runPlaywright = fs.existsSync(path.join(root, "playwright.config.mjs"));
} catch {
  console.warn("verify-cpf4-shell-chrome-100-wave15: Playwright atlandı");
}
if (runPlaywright) {
  try {
    if (process.env.CI) {
      execSync("npx playwright install chromium", { stdio: "inherit", cwd: root });
    }
    execSync("npx playwright test e2e/cpf4-shell-chrome-100-w15.spec.mjs --config playwright.config.mjs", {
      cwd: root,
      stdio: "inherit",
      env: { ...process.env, CI: process.env.CI || "1" },
    });
  } catch {
    errors.push("playwright cpf4-shell-chrome-100-w15.spec.mjs");
  }
}

if (errors.length) {
  console.error("verify-cpf4-shell-chrome-100-wave15: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

console.log("verify-cpf4-shell-chrome-100-wave15: ok");