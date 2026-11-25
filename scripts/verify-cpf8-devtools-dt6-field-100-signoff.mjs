#!/usr/bin/env node
/** CPF-8 DT-6 — DevTools saha %100 signoff. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { execSync } from "node:child_process";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const contract = "cpf8-devtools-field-100-signoff-v1";
const errors = [];

for (const rel of [
  "crates/lertiva-shell/src/cpf8_devtools_dt6_field_100_signoff.rs",
  "testdata/shell/cpf8-devtools-field-100-signoff-fixture.json",
  "scripts/cpf8-devtools-field-100-mock-smoke.mjs",
  "scripts/mac-explorer-cpf8-devtools-field-100-signoff.sh",
  "scripts/mac-explorer-cpf8-devtools-field-100-terminal.sh",
  "docs/CPF8_DEVTOOLS_100.md",
]) {
  if (!fs.existsSync(path.join(root, rel))) {
    errors.push(`missing ${rel}`);
  }
}

const plan = fs.readFileSync(
  path.join(root, "docs/CPF8_DEVTOOLS_FIELD_100_PLAN.md"),
  "utf8",
);
if (!plan.includes(contract)) {
  errors.push(`plan missing ${contract}`);
}

const devtoolsRs = fs.readFileSync(
  path.join(root, "crates/lertiva-core/src/devtools.rs"),
  "utf8",
);
for (const needle of [
  "cpf8_field_completeness_ceiling",
  "CPF8_FIELD_MACOS_DAILY_MIN_PERCENT",
  "cpf8_field_100_operator_targets_met",
]) {
  if (!devtoolsRs.includes(needle)) {
    errors.push(`devtools.rs missing ${needle}`);
  }
}

if (errors.length) {
  console.error("verify-cpf8-devtools-dt6-field-100-signoff: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

execSync("node scripts/cpf8-devtools-field-100-mock-smoke.mjs", {
  stdio: "inherit",
  cwd: root,
});
execSync("cargo test -p lertiva-shell cpf8_devtools_dt6_", {
  stdio: "inherit",
  cwd: root,
});
execSync("node scripts/verify-cpf8-devtools-dt6-chain.mjs", {
  stdio: "inherit",
  cwd: root,
});

console.log(`verify-cpf8-devtools-dt6-field-100-signoff: ok (${contract})`);