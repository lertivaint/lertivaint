#!/usr/bin/env node
/** CPF-5R-0 — Linux capability matrisi + stub kapısı parity. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { execSync } from "node:child_process";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const errors = [];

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
const cpf5r0Rs = fs.readFileSync(
  path.join(root, "crates/lertiva-shell/src/cpf5r0_sandbox.rs"),
  "utf8",
);

const wave = "0.0.125-cpfshellchromeprogramcomplete-program-signoff";
if (!lib.includes(`EXPLORER_SHELL_FIX_WAVE: &str = "${wave}"`)) {
  errors.push(`lib.rs: EXPLORER_SHELL_FIX_WAVE must be ${wave}`);
}
if (!lib.includes('SHELL_CPF5R0_SANDBOX_CONTRACT: &str = "cpf5r0-platform-v1"')) {
  errors.push("lib.rs: SHELL_CPF5R0_SANDBOX_CONTRACT missing");
}
for (const needle of [
  "cpf5r0_platform_contract",
  "linux_capability_matrix_ready",
  "seccomp_profile_ready",
]) {
  if (!lib.includes(needle)) {
    errors.push(`lib.rs: ShellSandboxParityStatus missing ${needle}`);
  }
}

if (!mainJs.includes('CPF5R0_SANDBOX_CONTRACT = "cpf5r0-platform-v1"')) {
  errors.push("main.js: CPF5R0_SANDBOX_CONTRACT missing");
}
if (!mainJs.includes("dataset.cpf5LinuxMatrixReady")) {
  errors.push("main.js: cpf5LinuxMatrixReady marker missing");
}

if (!shellChrome.includes("cpf5r0SettingsSurface")) {
  errors.push("shell-chrome.js: settings sandbox surface marker missing");
}

if (!cpf5r0Rs.includes("cpf5r0_competitor_contract_ready")) {
  errors.push("cpf5r0_sandbox.rs: cpf5r0_competitor_contract_ready missing");
}

const fixture = path.join(root, "testdata/shell/cpf5r0-sandbox-fixture.json");
if (!fs.existsSync(fixture)) {
  errors.push("testdata/shell/cpf5r0-sandbox-fixture.json missing");
}

const e2e = path.join(root, "e2e/cpf5r0-sandbox-settings.spec.mjs");
if (!fs.existsSync(e2e)) {
  errors.push("e2e/cpf5r0-sandbox-settings.spec.mjs missing");
}

const shellDoc = path.join(root, "docs/SHELL_COMPETITOR_PARITY.md");
if (!fs.readFileSync(shellDoc, "utf8").includes("CPF-5R-0")) {
  errors.push("SHELL_COMPETITOR_PARITY.md: CPF-5R-0 row missing");
}

if (errors.length) {
  console.error("verify-cpf5r0-sandbox-platform: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

execSync("cargo test -p lertiva-shell cpf5r0_", { stdio: "inherit", cwd: root });

let runPlaywright = false;
try {
  execSync("bash scripts/playwright-smoke-available.sh", { stdio: "pipe", cwd: root });
  runPlaywright = fs.existsSync(path.join(root, "playwright.config.mjs"));
} catch {
  console.warn("verify-cpf5r0-sandbox-platform: Playwright atlandı");
}
if (runPlaywright) {
  if (process.env.CI) {
    execSync("npx playwright install chromium", { stdio: "inherit", cwd: root });
  }
  execSync(
    "npx playwright test e2e/cpf5r0-sandbox-settings.spec.mjs --config playwright.config.mjs",
    { stdio: "inherit", cwd: root, env: { ...process.env, CI: process.env.CI || "1" } },
  );
}

console.log("verify-cpf5r0-sandbox-platform: ok");