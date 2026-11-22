#!/usr/bin/env node
/** CPF-7 EX-6 — uzantılar saha %100 signoff. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { execSync } from "node:child_process";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const contract = "cpf7-extensions-field-100-signoff-v1";
const errors = [];

for (const rel of [
  "crates/lertiva-shell/src/cpf7_extensions_ex6_field_100_signoff.rs",
  "testdata/shell/cpf7-extensions-field-100-signoff-fixture.json",
  "scripts/cpf7-extensions-field-100-mock-smoke.mjs",
  "scripts/mac-explorer-cpf7-extensions-field-100-signoff.sh",
  "docs/CPF7_EXTENSIONS_100.md",
]) {
  if (!fs.existsSync(path.join(root, rel))) {
    errors.push(`missing ${rel}`);
  }
}

const plan = fs.readFileSync(
  path.join(root, "docs/CPF7_EXTENSIONS_FIELD_100_PLAN.md"),
  "utf8",
);
if (!plan.includes(contract)) {
  errors.push(`plan missing ${contract}`);
}

const extRs = fs.readFileSync(
  path.join(root, "crates/lertiva-extensions/src/lib.rs"),
  "utf8",
);
for (const needle of [
  "cpf7_field_completeness_ceiling",
  "CPF7_FIELD_MACOS_DAILY_MIN_PERCENT",
  "cpf7_field_100_operator_targets_met",
]) {
  if (!extRs.includes(needle)) {
    errors.push(`lertiva-extensions lib.rs missing ${needle}`);
  }
}

if (errors.length) {
  console.error("verify-cpf7-extensions-ex6-field-100-signoff: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

execSync("node scripts/cpf7-extensions-field-100-mock-smoke.mjs", {
  stdio: "inherit",
  cwd: root,
});
execSync("cargo test -p lertiva-shell cpf7_extensions_ex6_", {
  stdio: "inherit",
  cwd: root,
});

console.log(`verify-cpf7-extensions-ex6-field-100-signoff: ok (${contract})`);