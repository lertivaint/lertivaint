#!/usr/bin/env node
/** CPF-7 EX-4 — sideload üretim yüzeyi + operatör rules digest yolu. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { execSync } from "node:child_process";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const contract = "cpf7-extensions-ex4-sideload-production-v1";
const errors = [];

const required = [
  "testdata/shell/cpf7-extensions-ex4-sideload-production-fixture.json",
  "crates/lertiva-shell/src/cpf7_extensions_ex4_sideload_production.rs",
  ".github/ISSUE_TEMPLATE/extensions-sideload-regression.yml",
  "scripts/mac-explorer-cpf7-sideload-field-probe.mjs",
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
  path.join(root, "scripts/mac-explorer-cpf7-sideload-field-probe.mjs"),
  "utf8",
);
for (const env of [
  "CPF7_SIDELOAD_EXTENSION_ID",
  "CPF7_SIDELOAD_RULES_SHA256",
  "CPF7_SIDELOAD_FIELD_RULES_DIGEST",
]) {
  if (!probe.includes(env)) {
    errors.push(`sideload-field-probe: ${env} missing`);
  }
}

const template = fs.readFileSync(
  path.join(root, ".github/ISSUE_TEMPLATE/extensions-sideload-regression.yml"),
  "utf8",
);
for (const key of ["extension_id", "rules_sha256_hex", "shell_fix_wave"]) {
  if (!template.includes(key)) {
    errors.push(`extensions-sideload-regression.yml: missing ${key}`);
  }
}

if (errors.length) {
  console.error("verify-cpf7-extensions-ex4-sideload-production-gate: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

execSync("cargo test -p lertiva-shell cpf7r2_", { stdio: "inherit", cwd: root });
execSync("cargo test -p lertiva-shell cpf7_extensions_ex4_", {
  stdio: "inherit",
  cwd: root,
});

console.log(`verify-cpf7-extensions-ex4-sideload-production-gate: ok (${contract})`);