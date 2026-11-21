#!/usr/bin/env node
/** CPF-7R-0 — MV3 referans golden kataloğu parity. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { execSync } from "node:child_process";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const errors = [];
const wave = "0.0.125-cpfshellchromeprogramcomplete-program-signoff";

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
if (!lib.includes('SHELL_CPF7R0_REFERENCE_CATALOG_CONTRACT: &str = "cpf7r0-catalog-v1"')) {
  errors.push("lib.rs: SHELL_CPF7R0_REFERENCE_CATALOG_CONTRACT missing");
}
for (const needle of [
  "cpf7r0_catalog_contract",
  "reference_golden_five_ready",
  "mv3_mvp_api_floor_ready",
  "settings_engine_surface_ready",
]) {
  if (!lib.includes(needle)) {
    errors.push(`lib.rs missing ${needle}`);
  }
}

if (!mainJs.includes('CPF7R0_REFERENCE_CATALOG_CONTRACT = "cpf7r0-catalog-v1"')) {
  errors.push("main.js: CPF7R0 contract missing");
}
if (!mainJs.includes("dataset.cpf7ReferenceGoldenFiveReady")) {
  errors.push("main.js: cpf7ReferenceGoldenFiveReady missing");
}

if (!shellChrome.includes("cpf7r0SettingsSurface")) {
  errors.push("shell-chrome.js: cpf7 settings surface missing");
}

if (!fs.existsSync(path.join(root, "e2e/cpf7r0-reference-catalog.spec.mjs"))) {
  errors.push("cpf7r0 e2e missing");
}
if (
  !fs.readFileSync(path.join(root, "docs/SHELL_COMPETITOR_PARITY.md"), "utf8").includes("CPF-7R-0")
) {
  errors.push("SHELL_COMPETITOR_PARITY.md: CPF-7R-0 row missing");
}
if (
  !fs
    .readFileSync(path.join(root, "docs/EXTENSIONS_COMPETITOR_PARITY.md"), "utf8")
    .includes("CPF-7R-0")
) {
  errors.push("EXTENSIONS_COMPETITOR_PARITY.md: CPF-7R-0 note missing");
}

if (errors.length) {
  console.error("verify-cpf7r0-reference-catalog: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

execSync("cargo test -p lertiva-shell cpf7r0_", { stdio: "inherit", cwd: root });

let runPlaywright = false;
try {
  execSync("bash scripts/playwright-smoke-available.sh", { stdio: "pipe", cwd: root });
  runPlaywright = fs.existsSync(path.join(root, "playwright.config.mjs"));
} catch {
  console.warn("verify-cpf7r0-reference-catalog: Playwright atlandı");
}
if (runPlaywright) {
  if (process.env.CI) {
    execSync("npx playwright install chromium", { stdio: "inherit", cwd: root });
  }
  execSync(
    "npx playwright test e2e/cpf7r0-reference-catalog.spec.mjs --config playwright.config.mjs",
    { stdio: "inherit", cwd: root, env: { ...process.env, CI: process.env.CI || "1" } },
  );
}

console.log("verify-cpf7r0-reference-catalog: ok");