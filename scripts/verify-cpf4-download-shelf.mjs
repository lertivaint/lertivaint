#!/usr/bin/env node
/** CPF-4.4 — indirme rafı: ilerleme, aç, iptal. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { execSync } from "node:child_process";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const errors = [];
const wave = "0.0.126-cpfshellrealcompetitorprogram-program-signoff";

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
const shelfRs = fs.readFileSync(
  path.join(root, "crates/lertiva-shell/src/cpf4_download_shelf.rs"),
  "utf8",
);

if (!lib.includes(`EXPLORER_SHELL_FIX_WAVE: &str = "${wave}"`)) {
  errors.push(`lib.rs: EXPLORER_SHELL_FIX_WAVE must be ${wave}`);
}
for (const needle of [
  "shell_cancel_download",
  "shell_download_shelf_parity_status",
  "SHELL_CPF4_DOWNLOAD_SHELF_CONTRACT",
]) {
  if (!lib.includes(needle)) errors.push(`lib.rs: missing ${needle}`);
}

for (const needle of [
  "CPF4_DOWNLOAD_SHELF_CONTRACT",
  "__lertivaShellCancelDownload",
  "cpf4DownloadCancelReady",
]) {
  if (!mainJs.includes(needle)) errors.push(`main.js: missing ${needle}`);
}

for (const needle of [
  "download-progress-percent",
  "__lertivaShellCancelDownload",
  "__lertivaShellOpenDownload",
  "cancelled",
]) {
  if (!shellChrome.includes(needle)) errors.push(`shell-chrome.js: missing ${needle}`);
}

if (!shelfRs.includes("cpf4_download_shelf_contract_ready")) {
  errors.push("cpf4_download_shelf.rs: contract gate missing");
}

const fixture = path.join(root, "testdata/shell/cpf4-download-shelf-fixture.json");
if (!fs.existsSync(fixture)) {
  errors.push("testdata/shell/cpf4-download-shelf-fixture.json missing");
}

const shellDoc = path.join(root, "docs/SHELL_COMPETITOR_PARITY.md");
if (!fs.readFileSync(shellDoc, "utf8").includes("CPF-4.4")) {
  errors.push("SHELL_COMPETITOR_PARITY.md: CPF-4.4 row missing");
}

if (errors.length) {
  console.error("verify-cpf4-download-shelf: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

execSync("cargo test -p lertiva-shell cpf4_download_shelf_gate --quiet", {
  stdio: "inherit",
  cwd: root,
});
execSync("cargo test -p lertiva-shell s6_download_cancel --quiet", {
  stdio: "inherit",
  cwd: root,
});

let runPlaywright = false;
try {
  execSync("bash scripts/playwright-smoke-available.sh", { stdio: "pipe", cwd: root });
  runPlaywright = fs.existsSync(path.join(root, "playwright.config.mjs"));
} catch {
  console.warn("verify-cpf4-download-shelf: Playwright skipped");
}
if (runPlaywright) {
  if (process.env.CI) {
    execSync("npx playwright install chromium", { stdio: "inherit", cwd: root });
  }
  execSync(
    "npx playwright test e2e/cpf4-download-shelf.spec.mjs --config playwright.config.mjs",
    { stdio: "inherit", cwd: root, env: { ...process.env, CI: process.env.CI || "1" } },
  );
}

console.log("verify-cpf4-download-shelf: ok");