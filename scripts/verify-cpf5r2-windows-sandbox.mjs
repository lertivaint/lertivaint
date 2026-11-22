#!/usr/bin/env node
/** CPF-5R-2 — Windows stub roadmap + site-per-process IPC. */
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
const processModel = fs.readFileSync(
  path.join(root, "crates/lertiva-core/src/process_model.rs"),
  "utf8",
);

if (!lib.includes(`EXPLORER_SHELL_FIX_WAVE: &str = "${wave}"`)) {
  errors.push(`lib.rs: EXPLORER_SHELL_FIX_WAVE must be ${wave}`);
}
if (!lib.includes('SHELL_CPF5R2_WINDOWS_CONTRACT: &str = "cpf5r2-windows-v1"')) {
  errors.push("lib.rs: SHELL_CPF5R2_WINDOWS_CONTRACT missing");
}
for (const needle of [
  "cpf5r2_windows_contract",
  "windows_stub_roadmap_ready",
  "active_site_slots",
  "site_per_process_status",
]) {
  if (!lib.includes(needle)) {
    errors.push(`lib.rs missing ${needle}`);
  }
}

if (!mainJs.includes('CPF5R2_WINDOWS_SANDBOX_CONTRACT = "cpf5r2-windows-v1"')) {
  errors.push("main.js: CPF5R2 contract missing");
}
if (!mainJs.includes("dataset.cpf5ActiveSiteSlots")) {
  errors.push("main.js: cpf5ActiveSiteSlots missing");
}

if (!shellChrome.includes("windows_stub_roadmap_ready")) {
  errors.push("shell-chrome.js: windows stub row missing");
}

if (!processModel.includes("site_per_process_model_ready")) {
  errors.push("process_model.rs: site_per_process_model_ready missing");
}

if (!fs.existsSync(path.join(root, "e2e/cpf5r2-windows-sandbox-settings.spec.mjs"))) {
  errors.push("cpf5r2 e2e missing");
}
if (!fs.readFileSync(path.join(root, "docs/SHELL_COMPETITOR_PARITY.md"), "utf8").includes("CPF-5R-2")) {
  errors.push("SHELL_COMPETITOR_PARITY.md: CPF-5R-2 row missing");
}
if (!fs.existsSync(path.join(root, "crates/lertiva-core/src/windows_sandbox.rs"))) {
  errors.push("windows_sandbox.rs missing (SF-4)");
}
if (
  !fs
    .readFileSync(path.join(root, "crates/lertiva-core/src/sandbox.rs"), "utf8")
    .includes("WindowsJobObject")
) {
  errors.push("sandbox.rs: WindowsJobObject phase missing");
}

if (errors.length) {
  console.error("verify-cpf5r2-windows-sandbox: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

execSync("cargo test -p lertiva-core cpf5r2_", { stdio: "inherit", cwd: root });
execSync("cargo test -p lertiva-shell cpf5r2_", { stdio: "inherit", cwd: root });

let runPlaywright = false;
try {
  execSync("bash scripts/playwright-smoke-available.sh", { stdio: "pipe", cwd: root });
  runPlaywright = fs.existsSync(path.join(root, "playwright.config.mjs"));
} catch {
  console.warn("verify-cpf5r2-windows-sandbox: Playwright atlandı");
}
if (runPlaywright) {
  if (process.env.CI) {
    execSync("npx playwright install chromium", { stdio: "inherit", cwd: root });
  }
  execSync(
    "npx playwright test e2e/cpf5r2-windows-sandbox-settings.spec.mjs --config playwright.config.mjs",
    { stdio: "inherit", cwd: root, env: { ...process.env, CI: process.env.CI || "1" } },
  );
}

console.log("verify-cpf5r2-windows-sandbox: ok");