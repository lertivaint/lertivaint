#!/usr/bin/env node
/** CPF-8 DT-4 — C11 competitor tam saha üretim yolu. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { execSync } from "node:child_process";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const contract = "cpf8-devtools-dt4-c11-production-v1";
const errors = [];

const required = [
  "testdata/shell/cpf8-devtools-dt4-c11-production-fixture.json",
  "crates/lertiva-shell/src/cpf8_devtools_dt4_c11_production.rs",
  "docs/DEVTOOLS_COMPETITOR_PARITY.md",
  "scripts/mac-explorer-cpf8-c11-field-probe.mjs",
  "docs/CPF8_DEVTOOLS_FIELD_100_PLAN.md",
];

for (const rel of required) {
  if (!fs.existsSync(path.join(root, rel))) {
    errors.push(`missing ${rel}`);
  }
}

const plan = fs.readFileSync(
  path.join(root, "docs/CPF8_DEVTOOLS_FIELD_100_PLAN.md"),
  "utf8",
);
if (!plan.includes(contract)) {
  errors.push(`CPF8_DEVTOOLS_FIELD_100_PLAN.md: missing ${contract}`);
}

const probe = fs.readFileSync(
  path.join(root, "scripts/mac-explorer-cpf8-c11-field-probe.mjs"),
  "utf8",
);
if (!probe.includes("CPF8_C11_FIELD_COMPETITOR_FULL")) {
  errors.push("c11-field-probe: CPF8_C11_FIELD_COMPETITOR_FULL missing");
}

const c11 = fs.readFileSync(
  path.join(root, "scripts/verify-c11-devtools-competitor.mjs"),
  "utf8",
);
for (const needle of [
  "verify-b11-devtools-smoke.mjs",
  "verify-product-finish-pf11b-devtools.mjs",
]) {
  if (!c11.includes(needle)) {
    errors.push(`verify-c11-devtools-competitor: missing ${needle}`);
  }
}

if (errors.length) {
  console.error("verify-cpf8-devtools-dt4-c11-production-gate: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

execSync("node scripts/verify-c11-devtools-competitor.mjs", {
  stdio: "inherit",
  cwd: root,
});
execSync("cargo test -p lertiva-shell cpf8_devtools_dt4_", {
  stdio: "inherit",
  cwd: root,
});
execSync("node scripts/verify-cpf8-devtools-dt4-chain.mjs", {
  stdio: "inherit",
  cwd: root,
});

console.log(`verify-cpf8-devtools-dt4-c11-production-gate: ok (${contract})`);