#!/usr/bin/env node
/** CPF-4 shell Chrome %100 — W16 omnibox gelişmiş parity (zengin arama, entity/lens, geçmiş derinliği). */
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
const e2e = path.join(root, "e2e/cpf4-shell-chrome-100-w16.spec.mjs");

if (!fs.readFileSync(plan, "utf8").includes("verify-cpf4-shell-chrome-100-wave16.mjs")) {
  errors.push("CPF4_SHELL_CHROME_100.md: wave16 verify missing");
}

const cssBody = fs.readFileSync(css, "utf8");
for (const needle of [
  ".omnibox-suggestion-lens",
  ".omnibox-suggestion-entity",
  ".omnibox-suggestion-rich_search",
  ".omnibox-lens-chip",
]) {
  if (!cssBody.includes(needle)) {
    errors.push(`product-premium.css: missing ${needle}`);
  }
}

const jsBody = fs.readFileSync(chromeJs, "utf8");
for (const needle of [
  "syncChromeShellChrome100W16Markers",
  "cpf4ShellChromeOmniboxAdvancedParityPercent",
  "initOmniboxLensChip",
  "cpf4-shell-chrome-100-w16-v1",
  "data-cpf4-shell-chrome-omnibox-advanced-parity-percent",
]) {
  if (!jsBody.includes(needle)) {
    errors.push(`shell-chrome.js: missing ${needle}`);
  }
}

if (!fs.readFileSync(mainJs, "utf8").includes("shell_omnibox_advanced_status")) {
  errors.push("main.js: missing shell_omnibox_advanced_status");
}
const enFtl = path.join(root, "apps/explorer-desktop/ui/locales/en.ftl");
if (!fs.readFileSync(enFtl, "utf8").includes("omnibox-entity-lens")) {
  errors.push("en.ftl: missing omnibox-entity-lens");
}

const htmlBody = fs.readFileSync(html, "utf8");
if (!htmlBody.includes('id="omnibox-lens-chip"')) {
  errors.push("index.html: missing omnibox-lens-chip");
}

if (!fs.existsSync(e2e)) {
  errors.push("e2e/cpf4-shell-chrome-100-w16.spec.mjs missing");
}

if (errors.length) {
  console.error("verify-cpf4-shell-chrome-100-wave16: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

try {
  execSync("cargo test -p lertiva-shell cpf4_shell_chrome_100_w16_gate --quiet", {
    cwd: root,
    stdio: "pipe",
  });
} catch {
  errors.push("cargo test cpf4_shell_chrome_100_w16_gate");
}

let runPlaywright = false;
try {
  execSync("bash scripts/playwright-smoke-available.sh", { stdio: "pipe", cwd: root });
  runPlaywright = fs.existsSync(path.join(root, "playwright.config.mjs"));
} catch {
  console.warn("verify-cpf4-shell-chrome-100-wave16: Playwright atlandı");
}
if (runPlaywright) {
  try {
    if (process.env.CI) {
      execSync("npx playwright install chromium", { stdio: "inherit", cwd: root });
    }
    execSync("npx playwright test e2e/cpf4-shell-chrome-100-w16.spec.mjs --config playwright.config.mjs", {
      cwd: root,
      stdio: "inherit",
      env: { ...process.env, CI: process.env.CI || "1" },
    });
  } catch {
    errors.push("playwright cpf4-shell-chrome-100-w16.spec.mjs");
  }
}

if (errors.length) {
  console.error("verify-cpf4-shell-chrome-100-wave16: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

console.log("verify-cpf4-shell-chrome-100-wave16: ok");