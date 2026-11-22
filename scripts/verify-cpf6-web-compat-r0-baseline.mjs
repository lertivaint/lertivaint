#!/usr/bin/env node
/** CPF-6 program R0 — web uyumluluk saha baz çizgi (IPC + export JSON). */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const errors = [];

const lib = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/src-tauri/src/lib.rs"),
  "utf8",
);
const webCompatRs = fs.readFileSync(
  path.join(root, "crates/lertiva-core/src/web_compat.rs"),
  "utf8",
);
const doc = path.join(root, "docs/CPF6_WEB_COMPAT_100.md");

const requiredLib = [
  'SHELL_WEB_COMPAT_BASELINE_CONTRACT: &str = "cpf6-web-compat-baseline-v1"',
  "field_tier",
  "field_completeness_percent",
  "fn shell_export_web_compat_parity_status_json",
  "cpf6-web-compat-status-last.json",
  "fn build_shell_web_compat_parity_status",
];

for (const needle of requiredLib) {
  if (!lib.includes(needle)) {
    errors.push(`lib.rs: missing ${needle}`);
  }
}

const requiredCore = [
  "web_compat_field_tier",
  "cpf6_field_completeness_percent",
];

for (const needle of requiredCore) {
  if (!webCompatRs.includes(needle)) {
    errors.push(`web_compat.rs: missing ${needle}`);
  }
}

const shellChrome = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/ui/shell-chrome.js"),
  "utf8",
);
if (!shellChrome.includes("shell-settings-web-compat-field-summary")) {
  errors.push("shell-chrome.js: web compat field summary line missing");
}
if (!shellChrome.includes("dataset.cpf6FieldTier")) {
  errors.push("shell-chrome.js: cpf6FieldTier dataset missing");
}

if (!fs.existsSync(doc)) {
  errors.push("docs/CPF6_WEB_COMPAT_100.md missing");
} else {
  const text = fs.readFileSync(doc, "utf8");
  if (!text.includes("cpf6-web-compat-baseline-v1")) {
    errors.push("CPF6_WEB_COMPAT_100.md: baseline contract missing");
  }
}

if (errors.length) {
  console.error("verify-cpf6-web-compat-r0-baseline: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

console.log("verify-cpf6-web-compat-r0-baseline: ok");