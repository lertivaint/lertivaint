#!/usr/bin/env node
/** CPF-5R-4 — SDL üretim gate sandbox parity. */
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
const waveMatch = lib.match(
  /EXPLORER_SHELL_FIX_WAVE:\s*&str\s*=\s*"([^"]+)"/,
);
const wave = waveMatch?.[1];
const uiQuery = lib.match(/SHELL_UI_MAIN_CACHE_QUERY:\s*&str\s*=\s*"([^"]+)"/)?.[1];
const mainJs = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/ui/main.js"),
  "utf8",
);
const shellChrome = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/ui/shell-chrome.js"),
  "utf8",
);

if (!wave) {
  errors.push("lib.rs: EXPLORER_SHELL_FIX_WAVE missing");
} else if (uiQuery && uiQuery !== wave) {
  errors.push("lib.rs: SHELL_UI_MAIN_CACHE_QUERY must match EXPLORER_SHELL_FIX_WAVE");
}
if (!lib.includes('SHELL_CPF5R4_SDL_CONTRACT: &str = "cpf5r4-sdl-v1"')) {
  errors.push("lib.rs: SHELL_CPF5R4_SDL_CONTRACT missing");
}
for (const needle of ["cpf5r4_sdl_contract", "sdl_production_ready", "sdl_production_gate"]) {
  if (!lib.includes(needle)) {
    errors.push(`lib.rs missing ${needle}`);
  }
}

if (!mainJs.includes('CPF5R4_SDL_RELEASE_CONTRACT = "cpf5r4-sdl-v1"')) {
  errors.push("main.js: CPF5R4 contract missing");
}
if (!mainJs.includes("dataset.cpf5SdlProductionReady")) {
  errors.push("main.js: cpf5SdlProductionReady missing");
}

if (!shellChrome.includes("cpf5r4SdlSettingsSurface")) {
  errors.push("shell-chrome.js: SDL settings surface missing");
}

if (!fs.existsSync(path.join(root, "e2e/cpf5r4-sdl-release-settings.spec.mjs"))) {
  errors.push("cpf5r4 e2e missing");
}
if (!fs.readFileSync(path.join(root, "docs/SHELL_COMPETITOR_PARITY.md"), "utf8").includes("CPF-5R-4")) {
  errors.push("SHELL_COMPETITOR_PARITY.md: CPF-5R-4 row missing");
}

if (errors.length) {
  console.error("verify-cpf5r4-sdl-release: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

execSync("cargo test -p lertiva-shell cpf5r4_", { stdio: "inherit", cwd: root });

let runPlaywright = false;
try {
  execSync("bash scripts/playwright-smoke-available.sh", { stdio: "pipe", cwd: root });
  runPlaywright = fs.existsSync(path.join(root, "playwright.config.mjs"));
} catch {
  console.warn("verify-cpf5r4-sdl-release: Playwright atlandı");
}
if (runPlaywright) {
  if (process.env.CI) {
    execSync("npx playwright install chromium", { stdio: "inherit", cwd: root });
  }
  execSync(
    "npx playwright test e2e/cpf5r4-sdl-release-settings.spec.mjs --config playwright.config.mjs",
    { stdio: "inherit", cwd: root, env: { ...process.env, CI: process.env.CI || "1" } },
  );
}

console.log("verify-cpf5r4-sdl-release: ok");