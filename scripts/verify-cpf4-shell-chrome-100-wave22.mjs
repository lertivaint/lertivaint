#!/usr/bin/env node
/** CPF-4 shell Chrome %100 — W22 core-four felt + golden 8 + ürün cilası. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { execSync } from "node:child_process";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const errors = [];

const plan = path.join(root, "docs/CPF4_SHELL_CHROME_100.md");
if (!fs.readFileSync(plan, "utf8").includes("verify-cpf4-shell-chrome-100-wave22.mjs")) {
  errors.push("CPF4_SHELL_CHROME_100.md: wave22 verify missing");
}

const chromeJs = path.join(root, "apps/explorer-desktop/ui/shell-chrome.js");
const jsBody = fs.readFileSync(chromeJs, "utf8");
for (const needle of [
  "syncChromeShellChromeCoreFourFeltMarkers",
  "cpf4ShellChromeCoreFourParityPercent",
  "cpf4ShellChromeExtendedStackParityPercent",
  "syncChromeShellChrome100W22Markers",
  "cpf4-shell-chrome-100-w22-v1",
  "data-cpf4-shell-core-four-parity-percent",
  "initChromeOmniboxLiveSearchMarker",
  "initChromeTabOverflowThumbnailHint",
  "initChromeA11yPlatformMatrix",
  "chrome-core-four-felt-v1",
  "queueMicrotask(bootChromeShellChrome100Markers)",
]) {
  if (!jsBody.includes(needle)) {
    errors.push(`shell-chrome.js: missing ${needle}`);
  }
}

const mainJs = fs.readFileSync(path.join(root, "apps/explorer-desktop/ui/main.js"), "utf8");
if (!mainJs.includes("shell_core_felt_w22_status")) {
  errors.push("main.js: shell_core_felt_w22_status");
}

const competitor = fs.readFileSync(
  path.join(root, "docs/COMPETITOR_UX_100_PHASED_PLAN.md"),
  "utf8",
);
if (!competitor.includes("wave22.mjs") || competitor.includes("wave18.mjs`")) {
  errors.push("COMPETITOR_UX_100_PHASED_PLAN.md: program-complete chain");
}

for (const script of [
  "verify-cpf4r0-golden-eight.mjs",
  "cpf4-shell-core-four-mac-signoff.mjs",
]) {
  if (!fs.existsSync(path.join(root, "scripts", script))) {
    errors.push(`missing scripts/${script}`);
  }
}

const e2e = path.join(root, "e2e/cpf4-shell-chrome-100-w22.spec.mjs");
if (!fs.existsSync(e2e)) {
  errors.push("e2e/cpf4-shell-chrome-100-w22.spec.mjs missing");
}

if (errors.length) {
  console.error("verify-cpf4-shell-chrome-100-wave22: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

try {
  execSync("cargo test -p lertiva-shell cpf4_shell_chrome_100_w22_gate --quiet", {
    cwd: root,
    stdio: "pipe",
  });
} catch {
  errors.push("cargo test cpf4_shell_chrome_100_w22_gate");
}

try {
  execSync("node scripts/verify-cpf4r0-golden-eight.mjs", { cwd: root, stdio: "pipe" });
} catch {
  errors.push("verify-cpf4r0-golden-eight.mjs");
}

let runPlaywright = false;
try {
  execSync("bash scripts/playwright-smoke-available.sh", { stdio: "pipe", cwd: root });
  runPlaywright = fs.existsSync(path.join(root, "playwright.config.mjs"));
} catch {
  console.warn("verify-cpf4-shell-chrome-100-wave22: Playwright atlandı");
}
if (runPlaywright) {
  try {
    if (process.env.CI) {
      execSync("npx playwright install chromium", { stdio: "inherit", cwd: root });
    }
    execSync(
      "npx playwright test e2e/cpf4-shell-chrome-100-w22.spec.mjs --config playwright.config.mjs",
      { cwd: root, stdio: "inherit", env: { ...process.env, CI: process.env.CI || "1" } },
    );
  } catch {
    errors.push("playwright cpf4-shell-chrome-100-w22.spec.mjs");
  }
}

if (errors.length) {
  console.error("verify-cpf4-shell-chrome-100-wave22: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

console.log("verify-cpf4-shell-chrome-100-wave22: ok");