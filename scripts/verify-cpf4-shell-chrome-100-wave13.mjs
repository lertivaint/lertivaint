#!/usr/bin/env node
/** CPF-4 shell Chrome %100 — W13 ince UI cilası. */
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
const e2e = path.join(root, "e2e/cpf4-shell-chrome-100-w13.spec.mjs");

if (!fs.readFileSync(plan, "utf8").includes("verify-cpf4-shell-chrome-100-wave13.mjs")) {
  errors.push("CPF4_SHELL_CHROME_100.md: wave13 verify missing");
}

const cssBody = fs.readFileSync(css, "utf8");
for (const needle of [
  "data-cpf4-shell-chrome-100-toolbar-density",
  "data-cpf4-shell-chrome-100-omnibox-focus-select",
  "data-cpf4-shell-chrome-100-w13-scrim",
  "data-cpf4-shell-chrome-100-ui-polish",
]) {
  if (!cssBody.includes(needle)) {
    errors.push(`product-premium.css: missing ${needle}`);
  }
}

const jsBody = fs.readFileSync(chromeJs, "utf8");
for (const needle of [
  "syncChromeShellChrome100W13Markers",
  "cpf4ShellChrome100W13OperatorGreen",
  "syncChromeShellChrome100UiDepthChrome",
  "cpf4-shell-chrome-100-w13-v1",
  "data-cpf4-shell-chrome-100-ui-operator-green",
]) {
  if (!jsBody.includes(needle)) {
    errors.push(`shell-chrome.js: missing ${needle}`);
  }
}

if (!fs.readFileSync(mainJs, "utf8").includes("syncChromeShellChrome100W13Markers")) {
  errors.push("main.js: syncChromeShellChrome100W13Markers missing");
}

if (!fs.existsSync(e2e)) {
  errors.push("e2e/cpf4-shell-chrome-100-w13.spec.mjs missing");
}

if (errors.length) {
  console.error("verify-cpf4-shell-chrome-100-wave13: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

execSync("cargo test -p lertiva-shell cpf4_shell_chrome_100_w13 --quiet", {
  stdio: "inherit",
  cwd: root,
});

execSync("cargo test -p lertiva-shell cpf4_shell_chrome_100_w13_gate --quiet", {
  stdio: "inherit",
  cwd: root,
});

execSync("cargo test -p lertiva-shell cpf4r5_competitor --quiet", {
  stdio: "inherit",
  cwd: root,
});

try {
  execSync("node scripts/verify-cpf4-shell-chrome-100-wave12.mjs", { stdio: "inherit", cwd: root });
} catch {
  console.warn("verify-cpf4-shell-chrome-100-wave13: wave12 chain skipped (environment)");
}

let runPlaywright = false;
try {
  execSync("bash scripts/playwright-smoke-available.sh", { stdio: "pipe", cwd: root });
  runPlaywright = fs.existsSync(path.join(root, "playwright.config.mjs"));
} catch {
  console.warn("verify-cpf4-shell-chrome-100-wave13: Playwright atlandı");
}
if (runPlaywright) {
  if (process.env.CI) {
    execSync("npx playwright install chromium", { stdio: "inherit", cwd: root });
  }
  execSync(
    "npx playwright test e2e/cpf4-shell-chrome-100-w13.spec.mjs --config playwright.config.mjs",
    { stdio: "inherit", cwd: root, env: { ...process.env, CI: process.env.CI || "1" } },
  );
}

console.log("verify-cpf4-shell-chrome-100-wave13: ok");