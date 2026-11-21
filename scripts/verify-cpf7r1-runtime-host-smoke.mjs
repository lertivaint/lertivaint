#!/usr/bin/env node
/** CPF-7R-1 — MVP runtime host smoke + sideload IPC parity. */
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
if (!lib.includes('SHELL_CPF7R1_RUNTIME_HOST_CONTRACT: &str = "cpf7r1-runtime-host-v1"')) {
  errors.push("lib.rs: SHELL_CPF7R1_RUNTIME_HOST_CONTRACT missing");
}
for (const needle of [
  "cpf7r1_runtime_host_contract",
  "mvp_smoke_script_ready",
  "runtime_host_ipc_ready",
  "sideload_ack_flow_ready",
]) {
  if (!lib.includes(needle)) {
    errors.push(`lib.rs missing ${needle}`);
  }
}

if (!mainJs.includes('CPF7R1_RUNTIME_HOST_CONTRACT = "cpf7r1-runtime-host-v1"')) {
  errors.push("main.js: CPF7R1 contract missing");
}
if (!mainJs.includes("dataset.cpf7MvpSmokeScriptReady")) {
  errors.push("main.js: MVP smoke bootstrap markers missing");
}
if (!mainJs.includes("extension_runtime_host_status")) {
  errors.push("main.js: extension_runtime_host_status invoke missing");
}

if (!shellChrome.includes("cpf7r1SettingsSurface")) {
  errors.push("shell-chrome.js: cpf7r1 settings surface missing");
}
if (!shellChrome.includes("mvp_smoke_script_ready")) {
  errors.push("shell-chrome.js: cpf7 smoke bit missing");
}

const productSmoke = path.join(root, "scripts/run-extensions-product-smoke.sh");
if (!fs.existsSync(productSmoke)) {
  errors.push("run-extensions-product-smoke.sh missing");
}

if (!fs.existsSync(path.join(root, "e2e/cpf7r1-runtime-host-smoke.spec.mjs"))) {
  errors.push("cpf7r1 e2e missing");
}
if (
  !fs.readFileSync(path.join(root, "docs/SHELL_COMPETITOR_PARITY.md"), "utf8").includes("CPF-7R-1")
) {
  errors.push("SHELL_COMPETITOR_PARITY.md: CPF-7R-1 row missing");
}
if (
  !fs
    .readFileSync(path.join(root, "docs/EXTENSIONS_COMPETITOR_PARITY.md"), "utf8")
    .includes("CPF-7R-1")
) {
  errors.push("EXTENSIONS_COMPETITOR_PARITY.md: CPF-7R-1 note missing");
}

if (errors.length) {
  console.error("verify-cpf7r1-runtime-host-smoke: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

execSync("cargo test -p lertiva-shell cpf7r1_", { stdio: "inherit", cwd: root });
execSync("bash scripts/run-extensions-product-smoke.sh", { stdio: "inherit", cwd: root });

let runPlaywright = false;
try {
  execSync("bash scripts/playwright-smoke-available.sh", { stdio: "pipe", cwd: root });
  runPlaywright = fs.existsSync(path.join(root, "playwright.config.mjs"));
} catch {
  console.warn("verify-cpf7r1-runtime-host-smoke: Playwright atlandı");
}
if (runPlaywright) {
  if (process.env.CI) {
    execSync("npx playwright install chromium", { stdio: "inherit", cwd: root });
  }
  execSync(
    "npx playwright test e2e/cpf7r1-runtime-host-smoke.spec.mjs --config playwright.config.mjs",
    { stdio: "inherit", cwd: root, env: { ...process.env, CI: process.env.CI || "1" } },
  );
}

console.log("verify-cpf7r1-runtime-host-smoke: ok");