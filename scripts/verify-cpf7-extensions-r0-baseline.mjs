#!/usr/bin/env node
/** CPF-7 program R0 — extensions saha baz çizgi (IPC + export JSON). */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const errors = [];

const lib = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/src-tauri/src/lib.rs"),
  "utf8",
);
const extLib = fs.readFileSync(
  path.join(root, "crates/lertiva-extensions/src/lib.rs"),
  "utf8",
);
const doc = path.join(root, "docs/CPF7_EXTENSIONS_100.md");

const requiredLib = [
  'SHELL_EXTENSIONS_BASELINE_CONTRACT: &str = "cpf7-extensions-baseline-v1"',
  "field_tier",
  "field_completeness_percent",
  "fn shell_export_extensions_parity_status_json",
  "cpf7-extensions-status-last.json",
  "fn build_shell_extensions_parity_status",
];

for (const needle of requiredLib) {
  if (!lib.includes(needle)) {
    errors.push(`lib.rs: missing ${needle}`);
  }
}

const requiredExt = ["extensions_field_tier", "cpf7_field_completeness_percent"];

for (const needle of requiredExt) {
  if (!extLib.includes(needle)) {
    errors.push(`lertiva-extensions: missing ${needle}`);
  }
}

const shellChrome = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/ui/shell-chrome.js"),
  "utf8",
);
if (!shellChrome.includes("shell-settings-extensions-field-summary")) {
  errors.push("shell-chrome.js: extensions field summary line missing");
}
if (!shellChrome.includes("dataset.cpf7FieldTier")) {
  errors.push("shell-chrome.js: cpf7FieldTier dataset missing");
}

if (!fs.existsSync(doc)) {
  errors.push("docs/CPF7_EXTENSIONS_100.md missing");
} else {
  const text = fs.readFileSync(doc, "utf8");
  if (!text.includes("cpf7-extensions-baseline-v1")) {
    errors.push("CPF7_EXTENSIONS_100.md: baseline contract missing");
  }
}

const gateRs = path.join(root, "crates/lertiva-shell/src/cpf7_extensions_r0_baseline.rs");
if (!fs.existsSync(gateRs)) {
  errors.push("cpf7_extensions_r0_baseline.rs missing");
}

if (errors.length) {
  console.error("verify-cpf7-extensions-r0-baseline: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

console.log("verify-cpf7-extensions-r0-baseline: ok");