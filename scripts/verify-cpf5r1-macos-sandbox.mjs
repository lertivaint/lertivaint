#!/usr/bin/env node
/** CPF-5R-1 — macOS CEF helper + seatbelt ürün yüzeyi. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { execSync } from "node:child_process";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const errors = [];

const wave = "0.0.128-cpfshellb2programkapanis-program-signoff";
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
const cpf5r1Rs = fs.readFileSync(
  path.join(root, "crates/lertiva-shell/src/cpf5r1_macos_sandbox.rs"),
  "utf8",
);

if (!lib.includes(`EXPLORER_SHELL_FIX_WAVE: &str = "${wave}"`)) {
  errors.push(`lib.rs: EXPLORER_SHELL_FIX_WAVE must be ${wave}`);
}
if (!lib.includes('SHELL_CPF5R1_MACOS_CONTRACT: &str = "cpf5r1-macos-v1"')) {
  errors.push("lib.rs: SHELL_CPF5R1_MACOS_CONTRACT missing");
}
for (const needle of [
  "cpf5r1_macos_contract",
  "cef_subprocess_helper_ready",
  "macos_seatbelt_profile_ready",
]) {
  if (!lib.includes(needle)) {
    errors.push(`lib.rs: ShellSandboxParityStatus missing ${needle}`);
  }
}

if (!mainJs.includes('CPF5R1_MACOS_SANDBOX_CONTRACT = "cpf5r1-macos-v1"')) {
  errors.push("main.js: CPF5R1_MACOS_SANDBOX_CONTRACT missing");
}
if (!mainJs.includes("dataset.cpf5CefHelperReady")) {
  errors.push("main.js: cpf5CefHelperReady marker missing");
}

if (!shellChrome.includes("cef_subprocess_helper_ready")) {
  errors.push("shell-chrome.js: CPF-5R-1 helper row missing");
}
if (!shellChrome.includes("cpf5SandboxTierLine")) {
  errors.push("shell-chrome.js: CPF-5R-1 honest tier UI missing");
}

if (!cpf5r1Rs.includes("cpf5r1_competitor_contract_ready")) {
  errors.push("cpf5r1_macos_sandbox.rs: gate missing");
}

if (!fs.existsSync(path.join(root, "testdata/shell/cpf5r1-macos-sandbox-fixture.json"))) {
  errors.push("cpf5r1 macos fixture missing");
}
if (!fs.existsSync(path.join(root, "e2e/cpf5r1-macos-sandbox-settings.spec.mjs"))) {
  errors.push("cpf5r1 e2e missing");
}
if (!fs.readFileSync(path.join(root, "docs/SHELL_COMPETITOR_PARITY.md"), "utf8").includes("CPF-5R-1")) {
  errors.push("SHELL_COMPETITOR_PARITY.md: CPF-5R-1 row missing");
}

if (errors.length) {
  console.error("verify-cpf5r1-macos-sandbox: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

execSync("node scripts/verify-cpf5-sandbox-r1-macos-ui.mjs", { stdio: "inherit", cwd: root });
execSync("cargo test -p lertiva-shell cpf5r1_", { stdio: "inherit", cwd: root });

let runPlaywright = false;
try {
  execSync("bash scripts/playwright-smoke-available.sh", { stdio: "pipe", cwd: root });
  runPlaywright = fs.existsSync(path.join(root, "playwright.config.mjs"));
} catch {
  console.warn("verify-cpf5r1-macos-sandbox: Playwright atlandı");
}
if (runPlaywright) {
  if (process.env.CI) {
    execSync("npx playwright install chromium", { stdio: "inherit", cwd: root });
  }
  execSync(
    "npx playwright test e2e/cpf5r1-macos-sandbox-settings.spec.mjs --config playwright.config.mjs",
    { stdio: "inherit", cwd: root, env: { ...process.env, CI: process.env.CI || "1" } },
  );
}

console.log("verify-cpf5r1-macos-sandbox: ok");