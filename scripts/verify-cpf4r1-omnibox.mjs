#!/usr/bin/env node
/** CPF-4R-1 — omnibox R5 sıralama + chip + Playwright chip turu. */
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
const cpf4r1Rs = fs.readFileSync(
  path.join(root, "crates/lertiva-shell/src/cpf4r1_omnibox.rs"),
  "utf8",
);

const wave = "0.0.126-cpfshellrealcompetitorprogram-program-signoff";
if (!lib.includes(`EXPLORER_SHELL_FIX_WAVE: &str = "${wave}"`)) {
  errors.push(`lib.rs: EXPLORER_SHELL_FIX_WAVE must be ${wave}`);
}
if (!lib.includes('SHELL_CPF4R1_OMNIBOX_CONTRACT: &str = "cpf4r1-omnibox-v1"')) {
  errors.push("lib.rs: SHELL_CPF4R1_OMNIBOX_CONTRACT missing");
}
if (!lib.includes("shell_omnibox_parity_status")) {
  errors.push("lib.rs: shell_omnibox_parity_status command missing");
}
if (lib.includes("#[tauri::command]\n#[tauri::command]\nfn shell_omnibox_parity_status")) {
  errors.push("lib.rs: duplicate #[tauri::command] on shell_omnibox_parity_status");
}
const goldenSmoke = fs.readFileSync(
  path.join(root, "scripts/mac-explorer-golden-url-smoke.sh"),
  "utf8",
);
if (goldenSmoke.includes("mapfile -t URLS")) {
  errors.push("mac-explorer-golden-url-smoke.sh: mapfile breaks macOS bash 3.2");
}

if (!mainJs.includes('CPF4R1_OMNIBOX_CONTRACT = "cpf4r1-omnibox-v1"')) {
  errors.push("main.js: CPF4R1_OMNIBOX_CONTRACT missing");
}
if (!mainJs.includes("shell_omnibox_parity_status")) {
  errors.push("main.js: bootstrap omnibox parity missing");
}

for (const needle of [
  "omniboxChipModeFromInput",
  "omnibox-page-info-insecure",
  "omniboxLooksLikeUrl",
]) {
  if (!shellChrome.includes(needle)) {
    errors.push(`shell-chrome.js: missing ${needle}`);
  }
}

if (!cpf4r1Rs.includes("build_suggestions_cpf4r1")) {
  errors.push("cpf4r1_omnibox.rs: build_suggestions_cpf4r1 missing");
}
const omniboxRs = fs.readFileSync(
  path.join(root, "crates/lertiva-shell/src/omnibox_history.rs"),
  "utf8",
);
if (!omniboxRs.includes("Search")) {
  errors.push("omnibox_history.rs: Search suggestion source missing");
}

const fixture = path.join(root, "testdata/shell/cpf4r1-omnibox-fixture.json");
if (!fs.existsSync(fixture)) {
  errors.push("testdata/shell/cpf4r1-omnibox-fixture.json missing");
}

const e2e = path.join(root, "e2e/cpf4r1-omnibox-chip.spec.mjs");
if (!fs.existsSync(e2e)) {
  errors.push("e2e/cpf4r1-omnibox-chip.spec.mjs missing");
}

const shellDoc = path.join(root, "docs/SHELL_COMPETITOR_PARITY.md");
if (!fs.readFileSync(shellDoc, "utf8").includes("CPF-4R-1")) {
  errors.push("SHELL_COMPETITOR_PARITY.md: CPF-4R-1 row missing");
}

if (errors.length) {
  console.error("verify-cpf4r1-omnibox: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

execSync("cargo test -p lertiva-shell cpf4r1_", { stdio: "inherit", cwd: root });
execSync("node scripts/verify-cpf4r0-shell-mac-daily.mjs", { stdio: "inherit", cwd: root });

let runPlaywright = false;
try {
  execSync("bash scripts/playwright-smoke-available.sh", {
    stdio: "pipe",
    cwd: root,
  });
  runPlaywright = fs.existsSync(path.join(root, "playwright.config.mjs"));
} catch {
  console.warn("verify-cpf4r1-omnibox: Playwright atlandı (Big Sur / SKIP / npx)");
}
if (runPlaywright) {
  if (process.env.CI) {
    execSync("npx playwright install chromium", { stdio: "inherit", cwd: root });
  }
  execSync(
    "npx playwright test e2e/cpf4r1-omnibox-chip.spec.mjs --config playwright.config.mjs",
    { stdio: "inherit", cwd: root, env: { ...process.env, CI: process.env.CI || "1" } },
  );
}

console.log("verify-cpf4r1-omnibox: ok");