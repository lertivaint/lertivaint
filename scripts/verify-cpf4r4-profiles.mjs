#!/usr/bin/env node
/** CPF-4R-4 — profil izolasyonu, kayıt defteri, başlangıç modu ayarları. */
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
  path.join(root, "apps/explorer-desktop/ui/shell-chrome.js"),
  "utf8",
);
const cpf4r4Rs = fs.readFileSync(
  path.join(root, "crates/lertiva-shell/src/cpf4r4_profiles.rs"),
  "utf8",
);

const wave = "0.0.128-cpfshellb2programkapanis-program-signoff";
if (!lib.includes(`EXPLORER_SHELL_FIX_WAVE: &str = "${wave}"`)) {
  errors.push(`lib.rs: EXPLORER_SHELL_FIX_WAVE must be ${wave}`);
}
if (!lib.includes('SHELL_CPF4R4_PROFILES_CONTRACT: &str = "cpf4r4-profiles-v1"')) {
  errors.push("lib.rs: SHELL_CPF4R4_PROFILES_CONTRACT missing");
}
if (!lib.includes("shell_profiles_parity_status")) {
  errors.push("lib.rs: shell_profiles_parity_status command missing");
}
for (const cmd of [
  "shell_switch_profile",
  "shell_create_profile",
  "shell_rename_profile",
  "shell_set_profile_color",
  "shell_delete_profile",
  "shell_profile_insight",
  "shell_export_profile_bundle",
  "shell_reveal_profile_data_folder",
  "shell_update_settings",
]) {
  if (!lib.includes(cmd)) {
    errors.push(`lib.rs: missing ${cmd}`);
  }
}

if (!mainJs.includes('CPF4R4_PROFILES_CONTRACT = "cpf4r4-profiles-v1"')) {
  errors.push("main.js: CPF4R4_PROFILES_CONTRACT missing");
}
if (!mainJs.includes("shell_profiles_parity_status")) {
  errors.push("main.js: shell_profiles_parity_status bootstrap missing");
}

if (!indexHtml.includes('id="shell-profile-badge"')) {
  errors.push("index.html: shell-profile-badge missing");
}
if (!indexHtml.includes('id="settings-startup-mode"')) {
  errors.push("index.html: settings-startup-mode missing");
}
if (!indexHtml.includes('id="settings-startup-pages"')) {
  errors.push("index.html: settings-startup-pages missing");
}
if (!indexHtml.includes('id="settings-profile-summary"')) {
  errors.push("index.html: settings-profile-summary missing");
}
if (!indexHtml.includes('id="settings-profile-summary-extensions"')) {
  errors.push("index.html: settings-profile-summary-extensions missing");
}
if (!indexHtml.includes('id="shell-profile-export-bundle"')) {
  errors.push("index.html: shell-profile-export-bundle missing");
}
if (!indexHtml.includes('data-cpf4-profile-summary-extensions="1"')) {
  errors.push("index.html: data-cpf4-profile-summary-extensions marker missing");
}
if (!indexHtml.includes('id="settings-profile"')) {
  errors.push("index.html: settings-profile missing");
}
if (!indexHtml.includes('id="settings-search-input"')) {
  errors.push("index.html: settings-search-input missing");
}
if (!indexHtml.includes("settings-site-permissions-rows")) {
  errors.push("index.html: settings hub embed missing");
}

for (const needle of [
  "updateShellProfileBadge",
  "shell-profile-badge",
  "applySettingsSearchFilter",
  "initSettingsSearchFilter",
  "settings-site-permissions-rows",
]) {
  if (!shellChrome.includes(needle)) {
    errors.push(`shell-chrome.js: missing ${needle}`);
  }
}

for (const needle of ["cpf4r4SettingsSearchReady", "cpf4r4SettingsHubReady"]) {
  if (!mainJs.includes(needle)) {
    errors.push(`main.js: missing ${needle}`);
  }
}

if (!cpf4r4Rs.includes("cpf4r4_competitor_contract_ready")) {
  errors.push("cpf4r4_profiles.rs: cpf4r4_competitor_contract_ready missing");
}
if (!cpf4r4Rs.includes("settings_search_ready")) {
  errors.push("cpf4r4_profiles.rs: settings search gate missing");
}

const fixture = path.join(root, "testdata/shell/cpf4r4-profiles-fixture.json");
if (!fs.existsSync(fixture)) {
  errors.push("testdata/shell/cpf4r4-profiles-fixture.json missing");
}

const e2e = path.join(root, "e2e/cpf4r4-profiles-settings.spec.mjs");
if (!fs.existsSync(e2e)) {
  errors.push("e2e/cpf4r4-profiles-settings.spec.mjs missing");
}

const shellDoc = path.join(root, "docs/SHELL_COMPETITOR_PARITY.md");
if (!fs.readFileSync(shellDoc, "utf8").includes("CPF-4R-4")) {
  errors.push("SHELL_COMPETITOR_PARITY.md: CPF-4R-4 row missing");
}

if (errors.length) {
  console.error("verify-cpf4r4-profiles: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

execSync("cargo test -p lertiva-shell cpf4r4_", { stdio: "inherit", cwd: root });

let runPlaywright = false;
try {
  execSync("bash scripts/playwright-smoke-available.sh", {
    stdio: "pipe",
    cwd: root,
  });
  runPlaywright = fs.existsSync(path.join(root, "playwright.config.mjs"));
} catch {
  console.warn("verify-cpf4r4-profiles: Playwright atlandı (Big Sur / SKIP / npx)");
}
if (runPlaywright) {
  if (process.env.CI) {
    execSync("npx playwright install chromium", { stdio: "inherit", cwd: root });
  }
  execSync(
    "npx playwright test e2e/cpf4r4-profiles-settings.spec.mjs --config playwright.config.mjs",
    { stdio: "inherit", cwd: root, env: { ...process.env, CI: process.env.CI || "1" } },
  );
}

console.log("verify-cpf4r4-profiles: ok");