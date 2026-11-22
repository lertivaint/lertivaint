#!/usr/bin/env node
/** CPF-7 program R3 — sideload Mac saha sözleşmesi. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { execSync } from "node:child_process";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const errors = [];
const contract = "cpf7-extensions-r3-sideload-field-v1";

const required = [
  "scripts/mac-explorer-cpf7-sideload-field-smoke.sh",
  "scripts/mac-explorer-cpf7-sideload-field-probe.mjs",
  "scripts/cpf7-extensions-r3-sideload-field-mock-smoke.mjs",
  "crates/lertiva-shell/src/cpf7_extensions_r3_sideload_field.rs",
  "testdata/shell/cpf7-extensions-r3-sideload-field-fixture.json",
  "docs/CPF7_EXTENSIONS_100.md",
  "docs/EXTENSIONS_SIDELOAD_SIGNATURE.md",
  ".github/ISSUE_TEMPLATE/extensions-sideload-regression.yml",
];

for (const rel of required) {
  if (!fs.existsSync(path.join(root, rel))) {
    errors.push(`missing ${rel}`);
  }
}

const smoke = fs.readFileSync(
  path.join(root, "scripts/mac-explorer-cpf7-sideload-field-smoke.sh"),
  "utf8",
);
if (!smoke.includes(contract) || !smoke.includes("cpf7-sideload-field-last.json")) {
  errors.push("sideload-field-smoke.sh: contract or operator record missing");
}

const shellChrome = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/ui/shell-chrome.js"),
  "utf8",
);
if (!shellChrome.includes("cpf7ExtensionsSideloadFieldLine")) {
  errors.push("shell-chrome.js: cpf7ExtensionsSideloadFieldLine missing");
}
if (!shellChrome.includes("dataset.cpf7SideloadFieldR3")) {
  errors.push("shell-chrome.js: cpf7SideloadFieldR3 dataset missing");
}

const doc = fs.readFileSync(path.join(root, "docs/CPF7_EXTENSIONS_100.md"), "utf8");
if (!doc.includes("verify-cpf7-extensions-r3-sideload-field.mjs")) {
  errors.push("CPF7_EXTENSIONS_100.md: R3 verify missing");
}

if (errors.length) {
  console.error("verify-cpf7-extensions-r3-sideload-field: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

execSync("node scripts/cpf7-extensions-r3-sideload-field-mock-smoke.mjs", {
  stdio: "inherit",
  cwd: root,
});

console.log("verify-cpf7-extensions-r3-sideload-field: ok");