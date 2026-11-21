#!/usr/bin/env node
/** CPF-8R-0 — DevTools inspect fixture kataloğu parity. */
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

if (!lib.includes(`EXPLORER_SHELL_FIX_WAVE: &str = "${wave}"`)) {
  errors.push(`lib.rs: wave must be ${wave}`);
}
if (!lib.includes('SHELL_CPF8R0_DEVTOOLS_CATALOG_CONTRACT: &str = "cpf8r0-catalog-v1"')) {
  errors.push("lib.rs: SHELL_CPF8R0_DEVTOOLS_CATALOG_CONTRACT missing");
}
for (const needle of [
  "cpf8r0_catalog_contract",
  "inspect_fixture_catalog_ready",
  "secure_defaults_floor_ready",
  "c11_fixture_floor_ready",
]) {
  if (!lib.includes(needle)) {
    errors.push(`lib.rs missing ${needle}`);
  }
}

if (!mainJs.includes('CPF8R0_DEVTOOLS_CATALOG_CONTRACT = "cpf8r0-catalog-v1"')) {
  errors.push("main.js: CPF8R0 contract missing");
}
if (!mainJs.includes("dataset.cpf8InspectFixtureCatalogReady")) {
  errors.push("main.js: cpf8InspectFixtureCatalogReady missing");
}

if (!shellChrome.includes("cpf8r0SettingsSurface")) {
  errors.push("shell-chrome.js: cpf8 settings surface missing");
}

if (!fs.existsSync(path.join(root, "e2e/cpf8r0-devtools-catalog.spec.mjs"))) {
  errors.push("cpf8r0 e2e missing");
}
if (
  !fs.readFileSync(path.join(root, "docs/SHELL_COMPETITOR_PARITY.md"), "utf8").includes("CPF-8R-0")
) {
  errors.push("SHELL_COMPETITOR_PARITY.md: CPF-8R-0 row missing");
}
if (
  !fs
    .readFileSync(path.join(root, "docs/DEVTOOLS_COMPETITOR_PARITY.md"), "utf8")
    .includes("CPF-8R-0")
) {
  errors.push("DEVTOOLS_COMPETITOR_PARITY.md: CPF-8R-0 note missing");
}

if (errors.length) {
  console.error("verify-cpf8r0-devtools-catalog: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

execSync("cargo test -p lertiva-shell cpf8r0_", { stdio: "inherit", cwd: root });

let runPlaywright = false;
try {
  execSync("bash scripts/playwright-smoke-available.sh", { stdio: "pipe", cwd: root });
  runPlaywright = fs.existsSync(path.join(root, "playwright.config.mjs"));
} catch {
  console.warn("verify-cpf8r0-devtools-catalog: Playwright atlandı");
}
if (runPlaywright) {
  if (process.env.CI) {
    execSync("npx playwright install chromium", { stdio: "inherit", cwd: root });
  }
  execSync(
    "npx playwright test e2e/cpf8r0-devtools-catalog.spec.mjs --config playwright.config.mjs",
    { stdio: "inherit", cwd: root, env: { ...process.env, CI: process.env.CI || "1" } },
  );
}

console.log("verify-cpf8r0-devtools-catalog: ok");