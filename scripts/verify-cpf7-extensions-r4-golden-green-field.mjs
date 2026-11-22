#!/usr/bin/env node
/** CPF-7 program R4 — golden yeşil Mac saha sözleşmesi. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { execSync } from "node:child_process";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const errors = [];
const contract = "cpf7-extensions-r4-golden-green-field-v1";

const required = [
  "scripts/mac-explorer-cpf7-golden-green-field-smoke.sh",
  "scripts/mac-explorer-cpf7-golden-green-field-probe.mjs",
  "scripts/cpf7-extensions-r4-golden-green-field-mock-smoke.mjs",
  "crates/lertiva-shell/src/cpf7_extensions_r4_golden_green_field.rs",
  "testdata/shell/cpf7-extensions-r4-golden-green-field-fixture.json",
  "docs/CPF7_EXTENSIONS_100.md",
  "scripts/run-extensions-reference-golden-smoke.sh",
  "testdata/extensions/cpf7-reference-golden-manifests.json",
];

for (const rel of required) {
  if (!fs.existsSync(path.join(root, rel))) {
    errors.push(`missing ${rel}`);
  }
}

const smoke = fs.readFileSync(
  path.join(root, "scripts/mac-explorer-cpf7-golden-green-field-smoke.sh"),
  "utf8",
);
if (!smoke.includes(contract) || !smoke.includes("cpf7-golden-green-field-last.json")) {
  errors.push("golden-green-field-smoke.sh: contract or operator record missing");
}

const shellChrome = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/ui/shell-chrome.js"),
  "utf8",
);
if (!shellChrome.includes("cpf7ExtensionsGoldenGreenFieldLine")) {
  errors.push("shell-chrome.js: cpf7ExtensionsGoldenGreenFieldLine missing");
}
if (!shellChrome.includes("dataset.cpf7GoldenGreenFieldR4")) {
  errors.push("shell-chrome.js: cpf7GoldenGreenFieldR4 dataset missing");
}

const doc = fs.readFileSync(path.join(root, "docs/CPF7_EXTENSIONS_100.md"), "utf8");
if (!doc.includes("verify-cpf7-extensions-r4-golden-green-field.mjs")) {
  errors.push("CPF7_EXTENSIONS_100.md: R4 verify missing");
}

if (errors.length) {
  console.error("verify-cpf7-extensions-r4-golden-green-field: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

execSync("node scripts/cpf7-extensions-r4-golden-green-field-mock-smoke.mjs", {
  stdio: "inherit",
  cwd: root,
});

console.log("verify-cpf7-extensions-r4-golden-green-field: ok");