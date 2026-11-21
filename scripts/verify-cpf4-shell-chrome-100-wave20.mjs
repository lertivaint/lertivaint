#!/usr/bin/env node
/** CPF-4 shell Chrome %100 — W20 çoklu pencere (sekme↔pencere, önizleme, W6/W10). */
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
const audit = path.join(root, "scripts/shell-multi-window-golden-audit.mjs");
const e2e = path.join(root, "e2e/cpf4-shell-chrome-100-w20.spec.mjs");
const fixture = path.join(root, "testdata/shell/cpf4-multi-window-depth-fixture.json");

if (!fs.readFileSync(plan, "utf8").includes("verify-cpf4-shell-chrome-100-wave20.mjs")) {
  errors.push("CPF4_SHELL_CHROME_100.md: wave20 verify missing");
}

if (!fs.existsSync(fixture)) {
  errors.push("testdata/shell/cpf4-multi-window-depth-fixture.json missing");
}

const cssBody = fs.readFileSync(css, "utf8");
for (const needle of [
  ".chrome-window-roster-target",
  ".chrome-window-hover-preview",
  ".chrome-multi-window-depth-chip",
]) {
  if (!cssBody.includes(needle)) {
    errors.push(`product-premium.css: missing ${needle}`);
  }
}

const jsBody = fs.readFileSync(chromeJs, "utf8");
for (const needle of [
  "syncChromeShellChrome100W20Markers",
  "cpf4ShellChromeMultiWindowAdvancedParityPercent",
  "initChromeTabDragBetweenWindows",
  "initChromeWindowHoverPreview",
  "showChromeWindowHoverPreview",
  "cpf4-shell-chrome-100-w20-v1",
  "CHROME_TAB_BETWEEN_WINDOWS_STAMP",
  "data-cpf4-shell-chrome-multi-window-advanced-parity-percent",
]) {
  if (!jsBody.includes(needle)) {
    errors.push(`shell-chrome.js: missing ${needle}`);
  }
}

const mainBody = fs.readFileSync(mainJs, "utf8");
for (const needle of [
  "shell_multi_window_advanced_status",
  "__lertivaShellDetachTabToWindow",
  "shell_detach_tab_to_window",
]) {
  if (!mainBody.includes(needle)) {
    errors.push(`main.js: missing ${needle}`);
  }
}

for (const id of [
  "chrome-window-roster-targets",
  "chrome-window-hover-preview",
  "chrome-multi-window-depth-status",
]) {
  if (!fs.readFileSync(html, "utf8").includes(id)) {
    errors.push(`index.html: missing ${id}`);
  }
}

if (!fs.existsSync(audit)) {
  errors.push("scripts/shell-multi-window-golden-audit.mjs missing");
}

if (!fs.existsSync(e2e)) {
  errors.push("e2e/cpf4-shell-chrome-100-w20.spec.mjs missing");
}

if (errors.length) {
  console.error("verify-cpf4-shell-chrome-100-wave20: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

try {
  execSync("cargo test -p lertiva-shell cpf4_shell_chrome_100_w20_gate --quiet", {
    cwd: root,
    stdio: "pipe",
  });
} catch {
  errors.push("cargo test cpf4_shell_chrome_100_w20_gate");
}

try {
  execSync("node scripts/shell-multi-window-golden-audit.mjs", { cwd: root, stdio: "pipe" });
} catch {
  errors.push("shell-multi-window-golden-audit.mjs");
}

let runPlaywright = false;
try {
  execSync("bash scripts/playwright-smoke-available.sh", { stdio: "pipe", cwd: root });
  runPlaywright = fs.existsSync(path.join(root, "playwright.config.mjs"));
} catch {
  console.warn("verify-cpf4-shell-chrome-100-wave20: Playwright atlandı");
}
if (runPlaywright) {
  try {
    if (process.env.CI) {
      execSync("npx playwright install chromium", { stdio: "inherit", cwd: root });
    }
    execSync(
      "npx playwright test e2e/cpf4-shell-chrome-100-w20.spec.mjs --config playwright.config.mjs",
      { cwd: root, stdio: "inherit", env: { ...process.env, CI: process.env.CI || "1" } },
    );
  } catch {
    errors.push("playwright cpf4-shell-chrome-100-w20.spec.mjs");
  }
}

if (errors.length) {
  console.error("verify-cpf4-shell-chrome-100-wave20: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

console.log("verify-cpf4-shell-chrome-100-wave20: ok");