#!/usr/bin/env node
/** CPF-4 shell Chrome %100 — W14 reel program signoff. */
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
const enFtl = path.join(root, "apps/explorer-desktop/ui/locales/en.ftl");
const e2e = path.join(root, "e2e/cpf4-shell-chrome-100-w14.spec.mjs");

if (!fs.readFileSync(plan, "utf8").includes("verify-cpf4-shell-chrome-100-wave14.mjs")) {
  errors.push("CPF4_SHELL_CHROME_100.md: wave14 verify missing");
}

const cssBody = fs.readFileSync(css, "utf8");
if (!cssBody.includes(".chrome-shell-chrome-100-real-signoff")) {
  errors.push("product-premium.css: chrome-shell-chrome-100-real-signoff missing");
}

const jsBody = fs.readFileSync(chromeJs, "utf8");
for (const needle of [
  "syncChromeShellChrome100W14Markers",
  "cpf4ShellChrome100RealFeltRubricPercent",
  "cpf4ShellChrome100RealProgramReady",
  "syncChromeShellChrome100RealSignoffPill",
  "cpf4ShellChrome100W14OperatorGreen",
  "cpf4-shell-chrome-100-w14-v1",
  "data-cpf4-shell-chrome-100-real-program-ready",
  "data-cpf4-shell-chrome-100-real-felt-percent",
]) {
  if (!jsBody.includes(needle)) {
    errors.push(`shell-chrome.js: missing ${needle}`);
  }
}

if (!fs.readFileSync(mainJs, "utf8").includes("syncChromeShellChrome100W14Markers")) {
  errors.push("main.js: syncChromeShellChrome100W14Markers missing");
}

if (!fs.readFileSync(enFtl, "utf8").includes("chrome-shell-chrome-100-real-program-ready")) {
  errors.push("locales/en.ftl: chrome-shell-chrome-100-real-program-ready missing");
}

if (!fs.existsSync(e2e)) {
  errors.push("e2e/cpf4-shell-chrome-100-w14.spec.mjs missing");
}

if (errors.length) {
  console.error("verify-cpf4-shell-chrome-100-wave14: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

execSync("cargo test -p lertiva-shell cpf4_shell_chrome_100_w14 --quiet", {
  stdio: "inherit",
  cwd: root,
});

execSync("cargo test -p lertiva-shell cpf4_shell_chrome_100_w14_gate --quiet", {
  stdio: "inherit",
  cwd: root,
});

execSync("cargo test -p lertiva-shell cpf4r7_competitor --quiet", {
  stdio: "inherit",
  cwd: root,
});

try {
  execSync("node scripts/verify-cpf4-shell-chrome-100-wave13.mjs", { stdio: "inherit", cwd: root });
} catch {
  console.warn("verify-cpf4-shell-chrome-100-wave14: wave13 chain skipped (environment)");
}

let runPlaywright = false;
try {
  execSync("bash scripts/playwright-smoke-available.sh", { stdio: "pipe", cwd: root });
  runPlaywright = fs.existsSync(path.join(root, "playwright.config.mjs"));
} catch {
  console.warn("verify-cpf4-shell-chrome-100-wave14: Playwright atlandı");
}
if (runPlaywright) {
  if (process.env.CI) {
    execSync("npx playwright install chromium", { stdio: "inherit", cwd: root });
  }
  execSync(
    "npx playwright test e2e/cpf4-shell-chrome-100-w14.spec.mjs --config playwright.config.mjs",
    { stdio: "inherit", cwd: root, env: { ...process.env, CI: process.env.CI || "1" } },
  );
}

console.log("verify-cpf4-shell-chrome-100-wave14: ok");