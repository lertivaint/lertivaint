#!/usr/bin/env node
/** CPF-7 EX-5 — golden 5/5 üretim doğrulaması + tam matris operatör yolu. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { execSync } from "node:child_process";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const contract = "cpf7-extensions-ex5-golden-green-production-v1";
const errors = [];

const required = [
  "testdata/shell/cpf7-extensions-ex5-golden-green-production-fixture.json",
  "crates/lertiva-shell/src/cpf7_extensions_ex5_golden_green_production.rs",
  "scripts/verify-cpf7r3-golden-green.mjs",
  "scripts/mac-explorer-cpf7-golden-green-field-probe.mjs",
  "docs/CPF7_EXTENSIONS_FIELD_100_PLAN.md",
];

for (const rel of required) {
  if (!fs.existsSync(path.join(root, rel))) {
    errors.push(`missing ${rel}`);
  }
}

const plan = fs.readFileSync(
  path.join(root, "docs/CPF7_EXTENSIONS_FIELD_100_PLAN.md"),
  "utf8",
);
if (!plan.includes(contract)) {
  errors.push(`CPF7_EXTENSIONS_FIELD_100_PLAN.md: missing ${contract}`);
}

const probe = fs.readFileSync(
  path.join(root, "scripts/mac-explorer-cpf7-golden-green-field-probe.mjs"),
  "utf8",
);
for (const env of [
  "CPF7_GOLDEN_GREEN_FIELD_FULL_LIMIT",
  "CPF7_GOLDEN_GREEN_FIELD_ID_LIMIT",
]) {
  if (!probe.includes(env)) {
    errors.push(`golden-green-field-probe: ${env} missing`);
  }
}

const goldenPath = path.join(root, "testdata/extensions/cpf7-reference-golden.json");
const golden = JSON.parse(fs.readFileSync(goldenPath, "utf8"));
if (!Array.isArray(golden.extension_ids) || golden.extension_ids.length !== 5) {
  errors.push("cpf7-reference-golden.json must list exactly 5 extension ids");
}

const manifestsPath = path.join(
  root,
  "testdata/extensions/cpf7-reference-golden-manifests.json",
);
const manifests = JSON.parse(fs.readFileSync(manifestsPath, "utf8"));
if (!Array.isArray(manifests.entries) || manifests.entries.length !== 5) {
  errors.push("cpf7-reference-golden-manifests.json must list exactly 5 entries");
}

if (errors.length) {
  console.error("verify-cpf7-extensions-ex5-golden-green-production-gate: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

execSync("cargo test -p lertiva-shell cpf7r3_", { stdio: "inherit", cwd: root });
execSync("cargo test -p lertiva-shell cpf7_extensions_ex5_", {
  stdio: "inherit",
  cwd: root,
});
execSync("bash scripts/run-extensions-reference-golden-smoke.sh", {
  stdio: "inherit",
  cwd: root,
});

console.log(`verify-cpf7-extensions-ex5-golden-green-production-gate: ok (${contract})`);