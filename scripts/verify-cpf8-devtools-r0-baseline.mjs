#!/usr/bin/env node
/** CPF-8 program R0 — DevTools saha baz çizgi (IPC + export JSON). */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const errors = [];

const lib = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/src-tauri/src/lib.rs"),
  "utf8",
);
const devtoolsRs = fs.readFileSync(
  path.join(root, "crates/lertiva-core/src/devtools.rs"),
  "utf8",
);
const doc = path.join(root, "docs/CPF8_DEVTOOLS_100.md");

const requiredLib = [
  'SHELL_DEVTOOLS_BASELINE_CONTRACT: &str = "cpf8-devtools-baseline-v1"',
  "field_tier",
  "field_completeness_percent",
  "fn shell_export_devtools_parity_status_json",
  "fn shell_export_developer_cursor_bundle_json",
  "shell-developer-cursor-bundle-v1",
  "cpf8-devtools-status-last.json",
  "fn build_shell_devtools_parity_status",
];

for (const needle of requiredLib) {
  if (!lib.includes(needle)) {
    errors.push(`lib.rs: missing ${needle}`);
  }
}

const requiredCore = ["devtools_field_tier", "cpf8_field_completeness_percent"];

for (const needle of requiredCore) {
  if (!devtoolsRs.includes(needle)) {
    errors.push(`devtools.rs: missing ${needle}`);
  }
}

const shellChrome = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/ui/shell-chrome.js"),
  "utf8",
);
if (!shellChrome.includes("shell-settings-devtools-field-summary")) {
  errors.push("shell-chrome.js: devtools field summary line missing");
}
if (!shellChrome.includes("dataset.cpf8FieldTier")) {
  errors.push("shell-chrome.js: cpf8FieldTier dataset missing");
}

if (!fs.existsSync(doc)) {
  errors.push("docs/CPF8_DEVTOOLS_100.md missing");
} else {
  const text = fs.readFileSync(doc, "utf8");
  if (!text.includes("cpf8-devtools-baseline-v1")) {
    errors.push("CPF8_DEVTOOLS_100.md: baseline contract missing");
  }
}

const gateRs = path.join(root, "crates/lertiva-shell/src/cpf8_devtools_r0_baseline.rs");
if (!fs.existsSync(gateRs)) {
  errors.push("cpf8_devtools_r0_baseline.rs missing");
}

const tauriConf = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/src-tauri/tauri.conf.json"),
  "utf8",
);
const cspMatch = tauriConf.match(/"csp":\s*"([^"]+)"/);
if (!cspMatch) {
  errors.push("tauri.conf.json: csp missing");
} else {
  const csp = cspMatch[1];
  if (!csp.includes("connect-src")) {
    errors.push("tauri.conf.json: connect-src directive missing in csp");
  }
  if (!csp.includes("ipc:")) {
    errors.push("tauri.conf.json: connect-src must include ipc: (Tauri invoke)");
  }
  if (!csp.includes("http://ipc.localhost")) {
    errors.push("tauri.conf.json: connect-src must include http://ipc.localhost");
  }
  if (!csp.includes("connect-src 'self'")) {
    errors.push("tauri.conf.json: connect-src must include 'self'");
  }
}

if (errors.length) {
  console.error("verify-cpf8-devtools-r0-baseline: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

console.log("verify-cpf8-devtools-r0-baseline: ok");