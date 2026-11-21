#!/usr/bin/env node
/** CPF-6R-3 — WPT alt küme manifest + CI workflow parity. */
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
if (!lib.includes('SHELL_CPF6R3_WPT_SUBSET_CONTRACT: &str = "cpf6r3-wpt-subset-v1"')) {
  errors.push("lib.rs: SHELL_CPF6R3_WPT_SUBSET_CONTRACT missing");
}
for (const needle of [
  "cpf6r3_wpt_subset_contract",
  "wpt_subset_count",
  "settings_wpt_subset_surface_ready",
]) {
  if (!lib.includes(needle)) {
    errors.push(`lib.rs missing ${needle}`);
  }
}

if (!mainJs.includes('CPF6R3_WPT_SUBSET_CONTRACT = "cpf6r3-wpt-subset-v1"')) {
  errors.push("main.js: CPF6R3 contract missing");
}
if (!mainJs.includes("dataset.cpf6WptSubsetReady")) {
  errors.push("main.js: wpt subset bootstrap markers missing");
}

if (!shellChrome.includes("cpf6r3SettingsSurface")) {
  errors.push("shell-chrome.js: cpf6r3 settings surface missing");
}
if (!shellChrome.includes("wpt=")) {
  errors.push("shell-chrome.js: wpt bit missing");
}

if (!fs.existsSync(path.join(root, "testdata/web-compat/cpf6-wpt-subset.json"))) {
  errors.push("cpf6-wpt-subset.json missing");
}

if (!fs.existsSync(path.join(root, "e2e/cpf6r3-wpt-subset.spec.mjs"))) {
  errors.push("cpf6r3 e2e missing");
}
if (!fs.readFileSync(path.join(root, "docs/SHELL_COMPETITOR_PARITY.md"), "utf8").includes("CPF-6R-3")) {
  errors.push("SHELL_COMPETITOR_PARITY.md: CPF-6R-3 row missing");
}

if (errors.length) {
  console.error("verify-cpf6r3-wpt-subset: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

execSync("node scripts/verify-cpf6-wpt-subset.mjs", { stdio: "inherit", cwd: root });
execSync("cargo test -p lertiva-shell cpf6r3_", { stdio: "inherit", cwd: root });

let runPlaywright = false;
try {
  execSync("bash scripts/playwright-smoke-available.sh", { stdio: "pipe", cwd: root });
  runPlaywright = fs.existsSync(path.join(root, "playwright.config.mjs"));
} catch {
  console.warn("verify-cpf6r3-wpt-subset: Playwright atlandı");
}
if (runPlaywright) {
  if (process.env.CI) {
    execSync("npx playwright install chromium", { stdio: "inherit", cwd: root });
  }
  execSync("npx playwright test e2e/cpf6r3-wpt-subset.spec.mjs --config playwright.config.mjs", {
    stdio: "inherit",
    cwd: root,
    env: { ...process.env, CI: process.env.CI || "1" },
  });
}

console.log("verify-cpf6r3-wpt-subset: ok");