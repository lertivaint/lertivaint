#!/usr/bin/env node
/** CPF-6R-4 — golden canlı 50 URL kataloğu. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { execSync } from "node:child_process";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const errors = [];
const wave = "0.0.126-cpfshellrealcompetitorprogram-program-signoff";
const target = 50;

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
if (!lib.includes('SHELL_CPF6R4_GOLDEN_FIFTY_CONTRACT: &str = "cpf6r4-golden-fifty-v1"')) {
  errors.push("lib.rs: SHELL_CPF6R4_GOLDEN_FIFTY_CONTRACT missing");
}
for (const needle of [
  "cpf6r4_golden_fifty_contract",
  "golden_fifty_catalog_ready",
  "golden_live_target",
]) {
  if (!lib.includes(needle)) {
    errors.push(`lib.rs missing ${needle}`);
  }
}

if (!mainJs.includes('CPF6R4_GOLDEN_FIFTY_CONTRACT = "cpf6r4-golden-fifty-v1"')) {
  errors.push("main.js: CPF6R4 contract missing");
}
if (!mainJs.includes("dataset.cpf6GoldenFiftyReady")) {
  errors.push("main.js: golden fifty bootstrap markers missing");
}

if (!shellChrome.includes("cpf6r4SettingsSurface")) {
  errors.push("shell-chrome.js: cpf6r4 settings surface missing");
}

const goldenPath = path.join(root, "testdata/web-compat/cpf6-golden-live-urls.json");
if (!fs.existsSync(goldenPath)) {
  errors.push("cpf6-golden-live-urls.json missing");
} else {
  const g = JSON.parse(fs.readFileSync(goldenPath, "utf8"));
  if (!Array.isArray(g.urls) || g.urls.length !== target) {
    errors.push(`golden urls must be exactly ${target}`);
  }
}

if (!fs.existsSync(path.join(root, "scripts/sync-cpf6-golden-live-50.mjs"))) {
  errors.push("sync-cpf6-golden-live-50.mjs missing");
}

if (!fs.existsSync(path.join(root, "e2e/cpf6r4-golden-fifty.spec.mjs"))) {
  errors.push("cpf6r4 e2e missing");
}
if (!fs.readFileSync(path.join(root, "docs/SHELL_COMPETITOR_PARITY.md"), "utf8").includes("CPF-6R-4")) {
  errors.push("SHELL_COMPETITOR_PARITY.md: CPF-6R-4 row missing");
}

if (errors.length) {
  console.error("verify-cpf6r4-golden-fifty: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

execSync("cargo test -p lertiva-shell cpf6r4_", { stdio: "inherit", cwd: root });

let runPlaywright = false;
try {
  execSync("bash scripts/playwright-smoke-available.sh", { stdio: "pipe", cwd: root });
  runPlaywright = fs.existsSync(path.join(root, "playwright.config.mjs"));
} catch {
  console.warn("verify-cpf6r4-golden-fifty: Playwright atlandı");
}
if (runPlaywright) {
  if (process.env.CI) {
    execSync("npx playwright install chromium", { stdio: "inherit", cwd: root });
  }
  execSync("npx playwright test e2e/cpf6r4-golden-fifty.spec.mjs --config playwright.config.mjs", {
    stdio: "inherit",
    cwd: root,
    env: { ...process.env, CI: process.env.CI || "1" },
  });
}

console.log("verify-cpf6r4-golden-fifty: ok");