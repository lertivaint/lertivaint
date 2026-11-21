#!/usr/bin/env node
/** CPF-4 shell Chrome %100 — W21 indirme rafı + bookmark %100 (4.3–4.4). */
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
const audit = path.join(root, "scripts/shell-downloads-bookmarks-field-audit.mjs");
const e2e = path.join(root, "e2e/cpf4-shell-chrome-100-w21.spec.mjs");

if (!fs.readFileSync(plan, "utf8").includes("verify-cpf4-shell-chrome-100-wave21.mjs")) {
  errors.push("CPF4_SHELL_CHROME_100.md: wave21 verify missing");
}

const cssBody = fs.readFileSync(css, "utf8");
for (const needle of [
  ".download-shelf-summary",
  ".download-row-meta",
  ".chrome-bookmarks-all",
  ".chrome-bookmark-folder-chevron",
]) {
  if (!cssBody.includes(needle)) {
    errors.push(`product-premium.css: missing ${needle}`);
  }
}

const jsBody = fs.readFileSync(chromeJs, "utf8");
for (const needle of [
  "syncChromeShellChrome100W21Markers",
  "cpf4ShellChromeDownloadsBookmarksAdvancedParityPercent",
  "formatChromeDownloadBytes",
  "syncChromeDownloadShelfToolbarSummary",
  "initChromeDownloadShelfDepth",
  "initChromeBookmarkBarDepth",
  "cpf4-shell-chrome-100-w21-v1",
  "CHROME_DOWNLOAD_SHELF_DEPTH_STAMP",
  "data-cpf4-shell-chrome-downloads-bookmarks-advanced-parity-percent",
]) {
  if (!jsBody.includes(needle)) {
    errors.push(`shell-chrome.js: missing ${needle}`);
  }
}

if (!fs.readFileSync(mainJs, "utf8").includes("shell_downloads_bookmarks_advanced_status")) {
  errors.push("main.js: missing shell_downloads_bookmarks_advanced_status");
}

for (const id of [
  "download-shelf-summary",
  "chrome-downloads-bookmarks-depth-status",
  "data-cpf4-chrome-bookmarks-all-slot",
]) {
  const htmlBody = fs.readFileSync(html, "utf8");
  if (id.startsWith("data-") ? !htmlBody.includes(id) : !htmlBody.includes(id)) {
    errors.push(`index.html: missing ${id}`);
  }
}

if (!fs.existsSync(audit)) errors.push("shell-downloads-bookmarks-field-audit.mjs missing");
if (!fs.existsSync(e2e)) errors.push("e2e/cpf4-shell-chrome-100-w21.spec.mjs missing");

if (errors.length) {
  console.error("verify-cpf4-shell-chrome-100-wave21: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

try {
  execSync("cargo test -p lertiva-shell cpf4_shell_chrome_100_w21_gate --quiet", {
    cwd: root,
    stdio: "pipe",
  });
} catch {
  errors.push("cargo test cpf4_shell_chrome_100_w21_gate");
}

try {
  execSync("node scripts/shell-downloads-bookmarks-field-audit.mjs", { cwd: root, stdio: "pipe" });
} catch {
  errors.push("shell-downloads-bookmarks-field-audit.mjs");
}

let runPlaywright = false;
try {
  execSync("bash scripts/playwright-smoke-available.sh", { stdio: "pipe", cwd: root });
  runPlaywright = fs.existsSync(path.join(root, "playwright.config.mjs"));
} catch {
  console.warn("verify-cpf4-shell-chrome-100-wave21: Playwright atlandı");
}
if (runPlaywright) {
  try {
    if (process.env.CI) {
      execSync("npx playwright install chromium", { stdio: "inherit", cwd: root });
    }
    execSync(
      "npx playwright test e2e/cpf4-shell-chrome-100-w21.spec.mjs --config playwright.config.mjs",
      { cwd: root, stdio: "inherit", env: { ...process.env, CI: process.env.CI || "1" } },
    );
  } catch {
    errors.push("playwright cpf4-shell-chrome-100-w21.spec.mjs");
  }
}

if (errors.length) {
  console.error("verify-cpf4-shell-chrome-100-wave21: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

console.log("verify-cpf4-shell-chrome-100-wave21: ok");