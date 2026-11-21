#!/usr/bin/env node
/** CPF-4 shell Chrome %100 — W1 masaüstü panel toggle + klavye turu. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { execSync } from "node:child_process";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const errors = [];

const plan = path.join(root, "docs/CPF4_SHELL_CHROME_100.md");
const css = path.join(root, "apps/explorer-desktop/ui/product-premium.css");
const chromeJs = path.join(root, "apps/explorer-desktop/ui/shell-chrome.js");
const html = path.join(root, "apps/explorer-desktop/ui/index.html");
const tour = path.join(root, "e2e/cpf4-shell-chrome-100-w1.spec.mjs");

if (!fs.existsSync(plan)) {
  errors.push("CPF4_SHELL_CHROME_100.md missing");
} else {
  const body = fs.readFileSync(plan, "utf8");
  if (!body.includes("verify-cpf4-shell-chrome-100-wave1.mjs")) {
    errors.push("CPF4_SHELL_CHROME_100.md: wave1 verify missing");
  }
}

const cssBody = fs.readFileSync(css, "utf8");
if (!cssBody.includes("@media (min-width: 1024px)") || !cssBody.includes(".toolbar-actions-proxy")) {
  errors.push("product-premium.css: trailing desktop breakpoint missing");
}

const jsBody = fs.readFileSync(chromeJs, "utf8");
for (const needle of ["syncToolbarTrailingChromeLayout", "cpf4ShellChrome100TrailingDesktop"]) {
  if (!jsBody.includes(needle)) {
    errors.push(`shell-chrome.js: missing ${needle}`);
  }
}

const htmlBody = fs.readFileSync(html, "utf8");
const trailBlock = htmlBody.match(/id="toolbar-trailing"[\s\S]{0,400}/)?.[0] ?? "";
if (trailBlock.includes('aria-hidden="true"')) {
  errors.push("index.html: toolbar-trailing must not default aria-hidden=true");
}
if (!trailBlock.includes('aria-hidden="false"')) {
  errors.push("index.html: toolbar-trailing aria-hidden=false expected");
}

if (!fs.existsSync(tour)) {
  errors.push("e2e/cpf4-shell-chrome-100-w1.spec.mjs missing");
}

if (errors.length) {
  console.error("verify-cpf4-shell-chrome-100-wave1: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

execSync("cargo test -p lertiva-shell cpf4_shell_chrome_100_w1 --quiet", {
  stdio: "inherit",
  cwd: root,
});

let runPlaywright = false;
try {
  execSync("bash scripts/playwright-smoke-available.sh", { stdio: "pipe", cwd: root });
  runPlaywright = fs.existsSync(path.join(root, "playwright.config.mjs"));
} catch {
  console.warn("verify-cpf4-shell-chrome-100-wave1: Playwright atlandı");
}
if (runPlaywright) {
  if (process.env.CI) {
    execSync("npx playwright install chromium", { stdio: "inherit", cwd: root });
  }
  execSync(
    "npx playwright test e2e/cpf4-shell-chrome-100-w1.spec.mjs --config playwright.config.mjs",
    { stdio: "inherit", cwd: root, env: { ...process.env, CI: process.env.CI || "1" } },
  );
}

console.log("verify-cpf4-shell-chrome-100-wave1: ok");