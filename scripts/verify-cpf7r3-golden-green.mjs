#!/usr/bin/env node
/** CPF-7R-3 — 5 referans manifest yeşil parity. */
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
if (!lib.includes('SHELL_CPF7R3_GOLDEN_GREEN_CONTRACT: &str = "cpf7r3-golden-green-v1"')) {
  errors.push("lib.rs: SHELL_CPF7R3_GOLDEN_GREEN_CONTRACT missing");
}
for (const needle of [
  "cpf7r3_golden_green_contract",
  "golden_five_manifests_ready",
  "reference_golden_smoke_script_ready",
]) {
  if (!lib.includes(needle)) {
    errors.push(`lib.rs missing ${needle}`);
  }
}

if (!mainJs.includes('CPF7R3_GOLDEN_GREEN_CONTRACT = "cpf7r3-golden-green-v1"')) {
  errors.push("main.js: CPF7R3 contract missing");
}
if (!mainJs.includes("dataset.cpf7GoldenFiveManifestsReady")) {
  errors.push("main.js: golden green bootstrap markers missing");
}

if (!shellChrome.includes("cpf7r3SettingsSurface")) {
  errors.push("shell-chrome.js: cpf7r3 settings surface missing");
}
if (!shellChrome.includes("green=")) {
  errors.push("shell-chrome.js: green bit missing");
}

const indexPath = path.join(root, "testdata/extensions/cpf7-reference-golden-manifests.json");
if (!fs.existsSync(indexPath)) {
  errors.push("cpf7-reference-golden-manifests.json missing");
}
const smoke = path.join(root, "scripts/run-extensions-reference-golden-smoke.sh");
if (!fs.existsSync(smoke)) {
  errors.push("run-extensions-reference-golden-smoke.sh missing");
}
const sync = path.join(root, "scripts/sync-cpf7-reference-golden-five.mjs");
if (!fs.existsSync(sync)) {
  errors.push("sync-cpf7-reference-golden-five.mjs missing");
}

if (!fs.existsSync(path.join(root, "e2e/cpf7r3-golden-green.spec.mjs"))) {
  errors.push("cpf7r3 e2e missing");
}
if (
  !fs.readFileSync(path.join(root, "docs/SHELL_COMPETITOR_PARITY.md"), "utf8").includes("CPF-7R-3")
) {
  errors.push("SHELL_COMPETITOR_PARITY.md: CPF-7R-3 row missing");
}
if (
  !fs
    .readFileSync(path.join(root, "docs/EXTENSIONS_COMPETITOR_PARITY.md"), "utf8")
    .includes("CPF-7R-3")
) {
  errors.push("EXTENSIONS_COMPETITOR_PARITY.md: CPF-7R-3 note missing");
}

if (errors.length) {
  console.error("verify-cpf7r3-golden-green: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

execSync("node scripts/sync-cpf7-reference-golden-five.mjs", { stdio: "inherit", cwd: root });
execSync("cargo test -p lertiva-shell cpf7r3_", { stdio: "inherit", cwd: root });
execSync("bash scripts/run-extensions-reference-golden-smoke.sh", { stdio: "inherit", cwd: root });

let runPlaywright = false;
try {
  execSync("bash scripts/playwright-smoke-available.sh", { stdio: "pipe", cwd: root });
  runPlaywright = fs.existsSync(path.join(root, "playwright.config.mjs"));
} catch {
  console.warn("verify-cpf7r3-golden-green: Playwright atlandı");
}
if (runPlaywright) {
  if (process.env.CI) {
    execSync("npx playwright install chromium", { stdio: "inherit", cwd: root });
  }
  execSync(
    "npx playwright test e2e/cpf7r3-golden-green.spec.mjs --config playwright.config.mjs",
    { stdio: "inherit", cwd: root, env: { ...process.env, CI: process.env.CI || "1" } },
  );
}

console.log("verify-cpf7r3-golden-green: ok");