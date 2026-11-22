#!/usr/bin/env node
/** CPF-6 WC-6 — web uyumluluk saha %100 signoff. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { execSync } from "node:child_process";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const contract = "cpf6-web-compat-field-100-signoff-v1";
const errors = [];

for (const rel of [
  "crates/lertiva-shell/src/cpf6_web_compat_wc6_field_100_signoff.rs",
  "testdata/shell/cpf6-web-compat-wc6-field-100-signoff-fixture.json",
  "scripts/cpf6-web-compat-field-100-mock-smoke.mjs",
  "scripts/mac-explorer-cpf6-web-compat-field-100-signoff.sh",
  "docs/CPF6_WEB_COMPAT_100.md",
]) {
  if (!fs.existsSync(path.join(root, rel))) {
    errors.push(`missing ${rel}`);
  }
}

const plan = fs.readFileSync(
  path.join(root, "docs/CPF6_WEB_COMPAT_FIELD_100_PLAN.md"),
  "utf8",
);
if (!plan.includes(contract)) {
  errors.push(`plan missing ${contract}`);
}

const webCompatRs = fs.readFileSync(
  path.join(root, "crates/lertiva-core/src/web_compat.rs"),
  "utf8",
);
for (const needle of [
  "cpf6_field_completeness_ceiling",
  "CPF6_FIELD_MACOS_DAILY_MIN_PERCENT",
  "cpf6_field_100_operator_targets_met",
]) {
  if (!webCompatRs.includes(needle)) {
    errors.push(`web_compat.rs missing ${needle}`);
  }
}

if (errors.length) {
  console.error("verify-cpf6-web-compat-wc6-field-100-signoff: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

execSync("node scripts/cpf6-web-compat-field-100-mock-smoke.mjs", {
  stdio: "inherit",
  cwd: root,
});
execSync("cargo test -p lertiva-shell cpf6_web_compat_wc6_", {
  stdio: "inherit",
  cwd: root,
});

console.log(`verify-cpf6-web-compat-wc6-field-100-signoff: ok (${contract})`);