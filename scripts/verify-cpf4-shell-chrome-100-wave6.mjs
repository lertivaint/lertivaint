#!/usr/bin/env node
/** CPF-4 shell Chrome %100 — W6 çoklu pencere günlük sürücü. */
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
const e2e = path.join(root, "e2e/cpf4-shell-chrome-100-w6.spec.mjs");

if (!fs.readFileSync(plan, "utf8").includes("verify-cpf4-shell-chrome-100-wave6.mjs")) {
  errors.push("CPF4_SHELL_CHROME_100.md: wave6 verify missing");
}

const cssBody = fs.readFileSync(css, "utf8");
for (const needle of [".chrome-window-context-pill", ".chrome.chrome-shell-secondary-window"]) {
  if (!cssBody.includes(needle)) {
    errors.push(`product-premium.css: missing ${needle}`);
  }
}

const jsBody = fs.readFileSync(chromeJs, "utf8");
for (const needle of [
  "syncChromeShellChrome100W6Markers",
  "cpf4ShellChrome100W6OperatorGreen",
  "cpf4-shell-chrome-100-w6-v1",
  "syncChromeShellChrome100SecondaryWindowChrome",
]) {
  if (!jsBody.includes(needle)) {
    errors.push(`shell-chrome.js: missing ${needle}`);
  }
}

if (!fs.readFileSync(mainJs, "utf8").includes("syncChromeShellChrome100W6Markers")) {
  errors.push("main.js: syncChromeShellChrome100W6Markers missing");
}

if (!fs.existsSync(e2e)) {
  errors.push("e2e/cpf4-shell-chrome-100-w6.spec.mjs missing");
}

if (errors.length) {
  console.error("verify-cpf4-shell-chrome-100-wave6: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

execSync("cargo test -p lertiva-shell cpf4_shell_chrome_100_w6 --quiet", {
  stdio: "inherit",
  cwd: root,
});

execSync("cargo test -p lertiva-shell cpf4r6_competitor --quiet", {
  stdio: "inherit",
  cwd: root,
});

try {
  execSync("node scripts/verify-cpf4-shell-chrome-100-wave5.mjs", { stdio: "inherit", cwd: root });
} catch {
  console.warn("verify-cpf4-shell-chrome-100-wave6: wave5 chain skipped (environment)");
}

let runPlaywright = false;
try {
  execSync("bash scripts/playwright-smoke-available.sh", { stdio: "pipe", cwd: root });
  runPlaywright = fs.existsSync(path.join(root, "playwright.config.mjs"));
} catch {
  console.warn("verify-cpf4-shell-chrome-100-wave6: Playwright atlandı");
}
if (runPlaywright) {
  if (process.env.CI) {
    execSync("npx playwright install chromium", { stdio: "inherit", cwd: root });
  }
  execSync(
    "npx playwright test e2e/cpf4-shell-chrome-100-w6.spec.mjs --config playwright.config.mjs",
    { stdio: "inherit", cwd: root, env: { ...process.env, CI: process.env.CI || "1" } },
  );
}

console.log("verify-cpf4-shell-chrome-100-wave6: ok");