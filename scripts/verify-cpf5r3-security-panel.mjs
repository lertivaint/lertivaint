#!/usr/bin/env node
/** CPF-5R-3 — site izinleri güvenlik paneli parity. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { execSync } from "node:child_process";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const errors = [];
const wave = "0.0.126-cpfshellrealcompetitorprogram-program-signoff";

const lib = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/src-tauri/src/lib.rs"),
  "utf8",
);
const mainJs = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/ui/main.js"),
  "utf8",
);
const shellChrome = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/ui/shell-chrome.js"),
  "utf8",
);
const indexHtml = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/ui/index.html"),
  "utf8",
);

if (!lib.includes(`EXPLORER_SHELL_FIX_WAVE: &str = "${wave}"`)) {
  errors.push(`lib.rs: wave must be ${wave}`);
}
if (!lib.includes('SHELL_CPF5R3_SECURITY_CONTRACT: &str = "cpf5r3-security-v1"')) {
  errors.push("lib.rs: SHELL_CPF5R3_SECURITY_CONTRACT missing");
}
for (const needle of [
  "cpf5r3_security_contract",
  "site_permission_catalog_ready",
  "permission_kind_count",
  "shell_site_permissions_panel",
]) {
  if (!lib.includes(needle)) {
    errors.push(`lib.rs missing ${needle}`);
  }
}

if (!mainJs.includes('CPF5R3_SECURITY_PANEL_CONTRACT = "cpf5r3-security-v1"')) {
  errors.push("main.js: CPF5R3 contract missing");
}
if (!mainJs.includes("dataset.cpf5PermissionCatalogReady")) {
  errors.push("main.js: cpf5PermissionCatalogReady missing");
}

if (!shellChrome.includes("cpf5r3PermissionsSurface")) {
  errors.push("shell-chrome.js: permissions surface marker missing");
}
if (!shellChrome.includes("shell_site_permissions_panel")) {
  errors.push("shell-chrome.js: site permissions IPC missing");
}

if (!indexHtml.includes("site-permissions-panel")) {
  errors.push("index.html: site-permissions-panel missing");
}
if (!indexHtml.includes("settings-site-permissions-rows")) {
  errors.push("index.html: settings hub permissions embed missing");
}
if (!mainJs.includes("cpf5SettingsHubEmbedReady")) {
  errors.push("main.js: cpf5SettingsHubEmbedReady missing");
}

if (!fs.existsSync(path.join(root, "e2e/cpf5r3-security-panel.spec.mjs"))) {
  errors.push("e2e/cpf5r3-security-panel.spec.mjs missing");
}
if (!fs.readFileSync(path.join(root, "docs/SHELL_COMPETITOR_PARITY.md"), "utf8").includes("CPF-5R-3")) {
  errors.push("SHELL_COMPETITOR_PARITY.md: CPF-5R-3 row missing");
}

if (errors.length) {
  console.error("verify-cpf5r3-security-panel: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

execSync("cargo test -p lertiva-shell cpf5r3_", { stdio: "inherit", cwd: root });
execSync("cargo test -p lertiva-shell cpf5r3_permission", { stdio: "inherit", cwd: root });

let runPlaywright = false;
try {
  execSync("bash scripts/playwright-smoke-available.sh", { stdio: "pipe", cwd: root });
  runPlaywright = fs.existsSync(path.join(root, "playwright.config.mjs"));
} catch {
  console.warn("verify-cpf5r3-security-panel: Playwright atlandı");
}
if (runPlaywright) {
  if (process.env.CI) {
    execSync("npx playwright install chromium", { stdio: "inherit", cwd: root });
  }
  execSync(
    "npx playwright test e2e/cpf5r3-security-panel.spec.mjs --config playwright.config.mjs",
    { stdio: "inherit", cwd: root, env: { ...process.env, CI: process.env.CI || "1" } },
  );
}

console.log("verify-cpf5r3-security-panel: ok");