#!/usr/bin/env node
/** CPF-4R-6 — çoklu pencere (ikincil Tauri penceresi). */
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
const indexHtml = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/ui/index.html"),
  "utf8",
);
const cap = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/src-tauri/capabilities/default.json"),
  "utf8",
);
const cpf4r6Rs = fs.readFileSync(
  path.join(root, "crates/lertiva-shell/src/cpf4r6_windows.rs"),
  "utf8",
);

const wave = "0.0.125-cpfshellchromeprogramcomplete-program-signoff";
if (!lib.includes(`EXPLORER_SHELL_FIX_WAVE: &str = "${wave}"`)) {
  errors.push(`lib.rs: EXPLORER_SHELL_FIX_WAVE must be ${wave}`);
}
if (!lib.includes('SHELL_CPF4R6_WINDOWS_CONTRACT: &str = "cpf4r6-windows-v1"')) {
  errors.push("lib.rs: SHELL_CPF4R6_WINDOWS_CONTRACT missing");
}
if (!lib.includes("shell_multi_window_parity_status")) {
  errors.push("lib.rs: shell_multi_window_parity_status missing");
}
if (!lib.includes("shell_open_secondary_window")) {
  errors.push("lib.rs: shell_open_secondary_window missing");
}
if (!lib.includes("WebviewWindowBuilder")) {
  errors.push("lib.rs: WebviewWindowBuilder import/use missing");
}

if (!mainJs.includes('CPF4R6_WINDOWS_CONTRACT = "cpf4r6-windows-v1"')) {
  errors.push("main.js: CPF4R6_WINDOWS_CONTRACT missing");
}
if (!mainJs.includes("shell_multi_window_parity_status")) {
  errors.push("main.js: shell_multi_window_parity_status bootstrap missing");
}
if (!mainJs.includes("shell_open_secondary_window")) {
  errors.push("main.js: shell_open_secondary_window invoke missing");
}
if (!mainJs.includes("shell_current_window_label")) {
  errors.push("main.js: shell_current_window_label bootstrap missing");
}
if (!mainJs.includes("cpf4r6SecondaryPersistIsolatedReady")) {
  errors.push("main.js: cpf4r6SecondaryPersistIsolatedReady missing");
}
if (!lib.includes("secondary_persist_isolated_ready")) {
  errors.push("lib.rs: secondary_persist_isolated_ready missing");
}
if (!cpf4r6Rs.includes("cpf4r6_secondary_persist_paths_differ")) {
  errors.push("cpf4r6_windows.rs: secondary persist gate missing");
}
if (!mainJs.includes("chromeMultiWindowKeyboardShortcutEnabled")) {
  errors.push("main.js: Ctrl+Shift+N chord missing");
}
if (!mainJs.includes('data-shell-action="openNewWindow"') && !indexHtml.includes('data-shell-action="openNewWindow"')) {
  if (!indexHtml.includes('data-shell-action="openNewWindow"')) {
    errors.push("index.html: overflow openNewWindow action missing");
  }
}

if (!cap.includes("explorer-secondary-*")) {
  errors.push("capabilities/default.json: explorer-secondary-* window glob missing");
}

if (!cpf4r6Rs.includes("cpf4r6_competitor_contract_ready")) {
  errors.push("cpf4r6_windows.rs: cpf4r6_competitor_contract_ready missing");
}

const fixture = path.join(root, "testdata/shell/cpf4r6-windows-fixture.json");
if (!fs.existsSync(fixture)) {
  errors.push("testdata/shell/cpf4r6-windows-fixture.json missing");
}

const e2e = path.join(root, "e2e/cpf4r6-multi-window.spec.mjs");
if (!fs.existsSync(e2e)) {
  errors.push("e2e/cpf4r6-multi-window.spec.mjs missing");
}

const shellDoc = path.join(root, "docs/SHELL_COMPETITOR_PARITY.md");
if (!fs.readFileSync(shellDoc, "utf8").includes("CPF-4R-6")) {
  errors.push("SHELL_COMPETITOR_PARITY.md: CPF-4R-6 row missing");
}

if (errors.length) {
  console.error("verify-cpf4r6-windows: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

execSync("cargo test -p lertiva-shell cpf4r6_", { stdio: "inherit", cwd: root });

let runPlaywright = false;
try {
  execSync("bash scripts/playwright-smoke-available.sh", {
    stdio: "pipe",
    cwd: root,
  });
  runPlaywright = fs.existsSync(path.join(root, "playwright.config.mjs"));
} catch {
  console.warn("verify-cpf4r6-windows: Playwright atlandı (Big Sur / SKIP / npx)");
}
if (runPlaywright) {
  if (process.env.CI) {
    execSync("npx playwright install chromium", { stdio: "inherit", cwd: root });
  }
  execSync(
    "npx playwright test e2e/cpf4r6-multi-window.spec.mjs --config playwright.config.mjs",
    { stdio: "inherit", cwd: root, env: { ...process.env, CI: process.env.CI || "1" } },
  );
}

console.log("verify-cpf4r6-windows: ok");