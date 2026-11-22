#!/usr/bin/env node
/** CPF-8 program R5 — üretim kapısı saha sözleşmesi. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { execSync } from "node:child_process";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const errors = [];
const contract = "cpf8-devtools-r5-production-gate-field-v1";

const required = [
  "scripts/mac-explorer-cpf8-production-gate-field-smoke.sh",
  "scripts/mac-explorer-cpf8-production-gate-field-probe.mjs",
  "scripts/cpf8-devtools-r5-production-gate-field-mock-smoke.mjs",
  "crates/lertiva-shell/src/cpf8_devtools_r5_production_gate_field.rs",
  "testdata/shell/cpf8-devtools-r5-production-gate-field-fixture.json",
  "docs/CPF8_DEVTOOLS_100.md",
  "docs/DEVTOOLS.md",
];

for (const rel of required) {
  if (!fs.existsSync(path.join(root, rel))) {
    errors.push(`missing ${rel}`);
  }
}

const smoke = fs.readFileSync(
  path.join(root, "scripts/mac-explorer-cpf8-production-gate-field-smoke.sh"),
  "utf8",
);
if (!smoke.includes(contract) || !smoke.includes("cpf8-production-gate-field-last.json")) {
  errors.push("production-gate-field-smoke.sh: contract or operator record missing");
}

const shellChrome = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/ui/shell-chrome.js"),
  "utf8",
);
if (!shellChrome.includes("cpf8DevToolsProductionGateFieldLine")) {
  errors.push("shell-chrome.js: cpf8DevToolsProductionGateFieldLine missing");
}
if (!shellChrome.includes("dataset.cpf8ProductionGateFieldR5")) {
  errors.push("shell-chrome.js: cpf8ProductionGateFieldR5 dataset missing");
}

const doc = fs.readFileSync(path.join(root, "docs/CPF8_DEVTOOLS_100.md"), "utf8");
if (!doc.includes("verify-cpf8-devtools-r5-production-gate-field.mjs")) {
  errors.push("CPF8_DEVTOOLS_100.md: R5 verify missing");
}

if (errors.length) {
  console.error("verify-cpf8-devtools-r5-production-gate-field: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

execSync("node scripts/cpf8-devtools-r5-production-gate-field-mock-smoke.mjs", {
  stdio: "inherit",
  cwd: root,
});

console.log("verify-cpf8-devtools-r5-production-gate-field: ok");