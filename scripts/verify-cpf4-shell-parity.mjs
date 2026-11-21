#!/usr/bin/env node
/** CPF-4 — R5 kabuk: oturum, omnibox, klavye sözleşmesi. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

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
const omniboxBoot = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/ui/chrome-omnibox-boot.js"),
  "utf8",
);

if (!lib.includes('EXPLORER_SHELL_FIX_WAVE: &str = "0.0.71-cpf4-shell-parity"')) {
  errors.push("lib.rs: EXPLORER_SHELL_FIX_WAVE must be 0.0.71-cpf4-shell-parity");
}
if (!lib.includes('SHELL_CHROME_PARITY_CONTRACT: &str = "cpf4-r5-v1"')) {
  errors.push("lib.rs: SHELL_CHROME_PARITY_CONTRACT missing");
}
if (!lib.includes("shell_chrome_parity_status")) {
  errors.push("lib.rs: shell_chrome_parity_status command missing");
}
if (!lib.includes("shell_session_restore_snapshot")) {
  errors.push("lib.rs: shell_session_restore_snapshot must stay registered");
}

if (!mainJs.includes('CPF4_CHROME_KEYBOARD_CONTRACT = "cpf4-r5-v1"')) {
  errors.push("main.js: CPF4_CHROME_KEYBOARD_CONTRACT missing");
}
if (!mainJs.includes("shell_session_restore_snapshot")) {
  errors.push("main.js: bootstrap session restore snapshot call missing");
}
if (!mainJs.includes("dataset.cpf4SessionTabs")) {
  errors.push("main.js: cpf4SessionTabs telemetry missing");
}

if (!shellChrome.includes("highlightOmniboxUrlForEdit")) {
  errors.push("shell-chrome.js: highlightOmniboxUrlForEdit missing");
}
if (!shellChrome.includes("setSelectionRange")) {
  errors.push("shell-chrome.js: omnibox URL highlight selection missing");
}
if (!shellChrome.includes("bindTabsStripDnD")) {
  errors.push("shell-chrome.js: tab DnD missing");
}
for (const needle of ["shell_reopen_closed_tab", "shell_reorder_tab"]) {
  if (!mainJs.includes(needle)) {
    errors.push(`main.js: missing ${needle}`);
  }
}

if (!omniboxBoot.includes('dataset.omniboxBootReady = "1"')) {
  errors.push("chrome-omnibox-boot.js: omniboxBootReady marker missing");
}

const shellDoc = fs.readFileSync(
  path.join(root, "docs/SHELL_COMPETITOR_PARITY.md"),
  "utf8",
);
if (!shellDoc.includes("CPF-4")) {
  errors.push("SHELL_COMPETITOR_PARITY.md: CPF-4 section missing");
}

if (errors.length) {
  console.error("verify-cpf4-shell-parity: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}
console.log("verify-cpf4-shell-parity: ok");