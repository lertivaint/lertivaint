#!/usr/bin/env node
/** CPF-4R-2 — sekme şeridi grup + orta tık + yatay kaydırma. */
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
const cpf4r2Rs = fs.readFileSync(
  path.join(root, "crates/lertiva-shell/src/cpf4r2_tabs.rs"),
  "utf8",
);

const wave = "0.0.126-cpfshellrealcompetitorprogram-program-signoff";
if (!lib.includes(`EXPLORER_SHELL_FIX_WAVE: &str = "${wave}"`)) {
  errors.push(`lib.rs: EXPLORER_SHELL_FIX_WAVE must be ${wave}`);
}
if (!lib.includes('SHELL_CPF4R2_TABS_CONTRACT: &str = "cpf4r2-tabs-v1"')) {
  errors.push("lib.rs: SHELL_CPF4R2_TABS_CONTRACT missing");
}
if (!lib.includes("shell_tab_group_parity_status")) {
  errors.push("lib.rs: shell_tab_group_parity_status command missing");
}

if (!mainJs.includes('CPF4R2_TABS_CONTRACT = "cpf4r2-tabs-v1"')) {
  errors.push("main.js: CPF4R2_TABS_CONTRACT missing");
}
if (!mainJs.includes("shell_tab_group_parity_status")) {
  errors.push("main.js: bootstrap tab group parity missing");
}
if (!mainJs.includes("onToggleTabGroupCollapsed")) {
  errors.push("main.js: onToggleTabGroupCollapsed missing");
}

for (const needle of [
  "appendTabGroupChip",
  "bindTabStripHorizontalWheel",
  "CPF4R2_MIDDLE_CLICK_CLOSE_BUTTON",
  "auxclick",
  "tab-group-chip",
  "tab-group-color-dot",
]) {
  if (!shellChrome.includes(needle)) {
    errors.push(`shell-chrome.js: missing ${needle}`);
  }
}

if (!cpf4r2Rs.includes("cpf4r2_competitor_contract_ready")) {
  errors.push("cpf4r2_tabs.rs: cpf4r2_competitor_contract_ready missing");
}

const fixture = path.join(root, "testdata/shell/cpf4r2-tabs-fixture.json");
if (!fs.existsSync(fixture)) {
  errors.push("testdata/shell/cpf4r2-tabs-fixture.json missing");
}

const e2e = path.join(root, "e2e/cpf4r2-tabs-strip.spec.mjs");
if (!fs.existsSync(e2e)) {
  errors.push("e2e/cpf4r2-tabs-strip.spec.mjs missing");
}

const shellDoc = path.join(root, "docs/SHELL_COMPETITOR_PARITY.md");
if (!fs.readFileSync(shellDoc, "utf8").includes("CPF-4R-2")) {
  errors.push("SHELL_COMPETITOR_PARITY.md: CPF-4R-2 row missing");
}

if (errors.length) {
  console.error("verify-cpf4r2-tabs: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

execSync("cargo test -p lertiva-shell cpf4r2_", { stdio: "inherit", cwd: root });

let runPlaywright = false;
try {
  execSync("bash scripts/playwright-smoke-available.sh", {
    stdio: "pipe",
    cwd: root,
  });
  runPlaywright = fs.existsSync(path.join(root, "playwright.config.mjs"));
} catch {
  console.warn("verify-cpf4r2-tabs: Playwright atlandı (Big Sur / SKIP / npx)");
}
if (runPlaywright) {
  if (process.env.CI) {
    execSync("npx playwright install chromium", { stdio: "inherit", cwd: root });
  }
  execSync(
    "npx playwright test e2e/cpf4r2-tabs-strip.spec.mjs --config playwright.config.mjs",
    { stdio: "inherit", cwd: root, env: { ...process.env, CI: process.env.CI || "1" } },
  );
}

console.log("verify-cpf4r2-tabs: ok");