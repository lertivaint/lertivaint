#!/usr/bin/env node
/** CPF-4R-5 — Chrome kabuk UI ince cilası. */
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
const shellChrome = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/ui/product-premium.css"),
  "utf8",
);
const baseChrome = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/ui/shell-chrome.js"),
  "utf8",
);
const cpf4r5Rs = fs.readFileSync(
  path.join(root, "crates/lertiva-shell/src/cpf4r5_ui.rs"),
  "utf8",
);

const wave = "0.0.128-cpfshellb2programkapanis-program-signoff";
if (!lib.includes(`EXPLORER_SHELL_FIX_WAVE: &str = "${wave}"`)) {
  errors.push(`lib.rs: EXPLORER_SHELL_FIX_WAVE must be ${wave}`);
}
if (!lib.includes('SHELL_CPF4R5_UI_CONTRACT: &str = "cpf4r5-ui-v1"')) {
  errors.push("lib.rs: SHELL_CPF4R5_UI_CONTRACT missing");
}
if (!lib.includes("shell_ui_parity_status")) {
  errors.push("lib.rs: shell_ui_parity_status command missing");
}

if (!mainJs.includes('CPF4R5_UI_CONTRACT = "cpf4r5-ui-v1"')) {
  errors.push("main.js: CPF4R5_UI_CONTRACT missing");
}
if (!mainJs.includes("shell_ui_parity_status")) {
  errors.push("main.js: shell_ui_parity_status bootstrap missing");
}

if (!indexHtml.includes('id="chrome-side-panel-scrim"')) {
  errors.push("index.html: chrome-side-panel-scrim missing");
}

for (const needle of [
  "highlightOmniboxUrlForEdit",
  "CPF4R5_SIDE_PANEL_SCRIM_ID",
  "syncChromeSidePanelScrim",
  "markCpf4r5TabStripPolish",
  "syncProductShellConsumerChrome",
  "cpf4-product-consumer-shell-v1",
]) {
  if (!baseChrome.includes(needle)) {
    errors.push(`shell-chrome.js: missing ${needle}`);
  }
}
for (const needle of [
  "cpf4-shell-boot-in-progress-v1",
  "cpf4-shell-boot-chain-v1",
  "cpf4ShellBootInProgress",
  "cpf5-shell-boot-parity-v1",
  "cpf5ShellBootParityReady",
  "cpf6-shell-boot-parity-v1",
  "cpf6ShellBootParityReady",
  "cpf7-shell-boot-parity-v1",
  "cpf7ShellBootParityReady",
  "cpf8-shell-boot-parity-v1",
  "cpf8ShellBootParityReady",
  "cpf9-shell-boot-parity-v1",
  "cpf9ShellBootParityReady",
  "cpf10-shell-boot-parity-v1",
  "cpf10ShellBootParityReady",
  "cpf11-shell-boot-parity-v1",
  "cpf11ShellBootParityReady",
  "cpf12-shell-boot-parity-v1",
  "cpf12ShellBootParityReady",
  "cpf-consumer-surface-boot-v1",
  "cpfConsumerSurfaceBootReady",
  "cpf-consumer-surface-program-v1",
  "cpfConsumerSurfaceProgramReady",
]) {
  if (!mainJs.includes(needle)) {
    errors.push(`main.js: missing ${needle}`);
  }
}
if (!indexHtml.includes("bootWatchdogMaxMs")) {
  errors.push("index.html: bootWatchdogMaxMs missing");
}

if (!shellChrome.includes(".tab:not(:hover):not(.active):not(.pinned) .tab-close")) {
  errors.push("product-premium.css: tab close hover reveal missing");
}

if (!cpf4r5Rs.includes("cpf4r5_competitor_contract_ready")) {
  errors.push("cpf4r5_ui.rs: cpf4r5_competitor_contract_ready missing");
}
for (const needle of [
  "cpf4r5_daily_rubric_percent",
  "CPF4R5_DAILY_RUBRIC_MIN",
  "daily_rubric_ready",
]) {
  if (!cpf4r5Rs.includes(needle)) {
    errors.push(`cpf4r5_ui.rs: missing ${needle}`);
  }
}
if (!mainJs.includes("cpf4r5DailyRubricPercent")) {
  errors.push("main.js: cpf4r5DailyRubricPercent missing");
}
if (!fs.readFileSync(path.join(root, "docs/SHELL_DAILY_DRIVER_CHECKLIST.md"), "utf8").includes("CPF-4R-5 UI rubriği")) {
  errors.push("SHELL_DAILY_DRIVER_CHECKLIST.md: CPF-4R-5 rubric missing");
}

const fixture = path.join(root, "testdata/shell/cpf4r5-ui-fixture.json");
if (!fs.existsSync(fixture)) {
  errors.push("testdata/shell/cpf4r5-ui-fixture.json missing");
}

const e2e = path.join(root, "e2e/cpf4r5-ui-polish.spec.mjs");
if (!fs.existsSync(e2e)) {
  errors.push("e2e/cpf4r5-ui-polish.spec.mjs missing");
}

const shellDoc = path.join(root, "docs/SHELL_COMPETITOR_PARITY.md");
if (!fs.readFileSync(shellDoc, "utf8").includes("CPF-4R-5")) {
  errors.push("SHELL_COMPETITOR_PARITY.md: CPF-4R-5 row missing");
}

if (errors.length) {
  console.error("verify-cpf4r5-ui: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

execSync("cargo test -p lertiva-shell cpf4r5_", { stdio: "inherit", cwd: root });

let runPlaywright = false;
try {
  execSync("bash scripts/playwright-smoke-available.sh", {
    stdio: "pipe",
    cwd: root,
  });
  runPlaywright = fs.existsSync(path.join(root, "playwright.config.mjs"));
} catch {
  console.warn("verify-cpf4r5-ui: Playwright atlandı (Big Sur / SKIP / npx)");
}
if (runPlaywright) {
  if (process.env.CI) {
    execSync("npx playwright install chromium", { stdio: "inherit", cwd: root });
  }
  execSync(
    "npx playwright test e2e/cpf4r5-ui-polish.spec.mjs --config playwright.config.mjs",
    { stdio: "inherit", cwd: root, env: { ...process.env, CI: process.env.CI || "1" } },
  );
}

console.log("verify-cpf4r5-ui: ok");