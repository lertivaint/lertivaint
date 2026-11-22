#!/usr/bin/env node
/** CPF-8 program R4 — C11 competitor bundle saha sözleşmesi. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { execSync } from "node:child_process";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const errors = [];
const contract = "cpf8-devtools-r4-c11-field-v1";

const required = [
  "scripts/mac-explorer-cpf8-c11-field-smoke.sh",
  "scripts/mac-explorer-cpf8-c11-field-probe.mjs",
  "scripts/cpf8-devtools-r4-c11-field-mock-smoke.mjs",
  "crates/lertiva-shell/src/cpf8_devtools_r4_c11_field.rs",
  "testdata/shell/cpf8-devtools-r4-c11-field-fixture.json",
  "docs/CPF8_DEVTOOLS_100.md",
  "scripts/verify-c11-devtools-competitor.mjs",
  "docs/DEVTOOLS_COMPETITOR_PARITY.md",
];

for (const rel of required) {
  if (!fs.existsSync(path.join(root, rel))) {
    errors.push(`missing ${rel}`);
  }
}

const smoke = fs.readFileSync(
  path.join(root, "scripts/mac-explorer-cpf8-c11-field-smoke.sh"),
  "utf8",
);
if (!smoke.includes(contract) || !smoke.includes("cpf8-c11-field-last.json")) {
  errors.push("c11-field-smoke.sh: contract or operator record missing");
}

const shellChrome = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/ui/shell-chrome.js"),
  "utf8",
);
if (!shellChrome.includes("cpf8DevToolsC11FieldLine")) {
  errors.push("shell-chrome.js: cpf8DevToolsC11FieldLine missing");
}
if (!shellChrome.includes("dataset.cpf8C11FieldR4")) {
  errors.push("shell-chrome.js: cpf8C11FieldR4 dataset missing");
}

const doc = fs.readFileSync(path.join(root, "docs/CPF8_DEVTOOLS_100.md"), "utf8");
if (!doc.includes("verify-cpf8-devtools-r4-c11-field.mjs")) {
  errors.push("CPF8_DEVTOOLS_100.md: R4 verify missing");
}

if (errors.length) {
  console.error("verify-cpf8-devtools-r4-c11-field: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

execSync("node scripts/cpf8-devtools-r4-c11-field-mock-smoke.mjs", {
  stdio: "inherit",
  cwd: root,
});

console.log("verify-cpf8-devtools-r4-c11-field: ok");