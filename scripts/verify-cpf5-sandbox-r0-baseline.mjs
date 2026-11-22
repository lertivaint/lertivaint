#!/usr/bin/env node
/** CPF-5R-0 — sandbox saha baz çizgi (effective IPC + export JSON). */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const errors = [];

const lib = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/src-tauri/src/lib.rs"),
  "utf8",
);
const sandboxRs = fs.readFileSync(
  path.join(root, "crates/lertiva-core/src/sandbox.rs"),
  "utf8",
);
const doc = path.join(root, "docs/CPF5_SANDBOX_100.md");

const requiredLib = [
  'SHELL_SANDBOX_BASELINE_CONTRACT: &str = "cpf5-sandbox-baseline-v1"',
  "sandbox_enforce_effective",
  "macos_seatbelt_effective",
  "field_tier",
  "field_completeness_percent",
  "fn shell_export_sandbox_parity_status_json",
  "cpf5-sandbox-status-last.json",
  "fn build_shell_sandbox_parity_status",
];

for (const needle of requiredLib) {
  if (!lib.includes(needle)) {
    errors.push(`lib.rs: missing ${needle}`);
  }
}

const requiredCore = [
  "sandbox_enforcement_effective",
  "macos_seatbelt_effective",
  "sandbox_field_tier",
  "cpf5_field_completeness_percent",
];

for (const needle of requiredCore) {
  if (!sandboxRs.includes(needle)) {
    errors.push(`sandbox.rs: missing ${needle}`);
  }
}

if (!fs.existsSync(doc)) {
  errors.push("docs/CPF5_SANDBOX_100.md missing");
} else {
  const text = fs.readFileSync(doc, "utf8");
  if (!text.includes("cpf5-sandbox-baseline-v1")) {
    errors.push("CPF5_SANDBOX_100.md: baseline contract missing");
  }
}

if (errors.length) {
  console.error("verify-cpf5-sandbox-r0-baseline: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

console.log("verify-cpf5-sandbox-r0-baseline: ok");