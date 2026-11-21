#!/usr/bin/env node
/** CPF-6R-1 — golden canlı URL smoke + ayarlar kısayolları. */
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
if (!lib.includes('SHELL_CPF6R1_GOLDEN_SMOKE_CONTRACT: &str = "cpf6r1-golden-smoke-v1"')) {
  errors.push("lib.rs: SHELL_CPF6R1_GOLDEN_SMOKE_CONTRACT missing");
}
for (const needle of [
  "cpf6r1_golden_smoke_contract",
  "golden_smoke_script_ready",
  "settings_golden_smoke_links_ready",
]) {
  if (!lib.includes(needle)) {
    errors.push(`lib.rs missing ${needle}`);
  }
}

if (!mainJs.includes('CPF6R1_GOLDEN_SMOKE_CONTRACT = "cpf6r1-golden-smoke-v1"')) {
  errors.push("main.js: CPF6R1 contract missing");
}
if (!mainJs.includes("dataset.cpf6GoldenSmokeScriptReady")) {
  errors.push("main.js: golden smoke bootstrap markers missing");
}

if (!shellChrome.includes("cpf6r1SettingsSurface")) {
  errors.push("shell-chrome.js: cpf6r1 settings surface missing");
}
if (!shellChrome.includes("settings_golden_smoke_links_ready")) {
  errors.push("shell-chrome.js: golden smoke link merge missing");
}

const goldenSmoke = path.join(root, "scripts/mac-explorer-golden-url-smoke.sh");
if (!fs.existsSync(goldenSmoke)) {
  errors.push("mac-explorer-golden-url-smoke.sh missing");
}

if (!fs.existsSync(path.join(root, "e2e/cpf6r1-golden-smoke.spec.mjs"))) {
  errors.push("cpf6r1 e2e missing");
}
if (!fs.readFileSync(path.join(root, "docs/SHELL_COMPETITOR_PARITY.md"), "utf8").includes("CPF-6R-1")) {
  errors.push("SHELL_COMPETITOR_PARITY.md: CPF-6R-1 row missing");
}

if (errors.length) {
  console.error("verify-cpf6r1-golden-smoke: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

execSync("cargo test -p lertiva-shell cpf6r1_", { stdio: "inherit", cwd: root });

let runPlaywright = false;
try {
  execSync("bash scripts/playwright-smoke-available.sh", { stdio: "pipe", cwd: root });
  runPlaywright = fs.existsSync(path.join(root, "playwright.config.mjs"));
} catch {
  console.warn("verify-cpf6r1-golden-smoke: Playwright atlandı");
}
if (runPlaywright) {
  if (process.env.CI) {
    execSync("npx playwright install chromium", { stdio: "inherit", cwd: root });
  }
  execSync("npx playwright test e2e/cpf6r1-golden-smoke.spec.mjs --config playwright.config.mjs", {
    stdio: "inherit",
    cwd: root,
    env: { ...process.env, CI: process.env.CI || "1" },
  });
}

console.log("verify-cpf6r1-golden-smoke: ok");