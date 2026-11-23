#!/usr/bin/env node
/** CPF-8 DT-3 — E11 inspect fixture tam saha üretim yolu. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { execSync } from "node:child_process";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const contract = "cpf8-devtools-dt3-e11-production-v1";
const errors = [];

const required = [
  "testdata/shell/cpf8-devtools-dt3-e11-production-fixture.json",
  "crates/lertiva-shell/src/cpf8_devtools_dt3_e11_production.rs",
  "testdata/devtools/cpf8-inspect-fixture.json",
  "scripts/mac-explorer-cpf8-e11-field-probe.mjs",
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
  path.join(root, "scripts/mac-explorer-cpf8-e11-field-probe.mjs"),
  "utf8",
);
if (!probe.includes("CPF8_E11_FIELD_INSPECT_FULL")) {
  errors.push("e11-field-probe: CPF8_E11_FIELD_INSPECT_FULL missing");
}

const fx = JSON.parse(
  fs.readFileSync(path.join(root, "testdata/devtools/cpf8-inspect-fixture.json"), "utf8"),
);
for (const key of ["url", "selector", "expected_title_substring"]) {
  if (!fx[key]) {
    errors.push(`cpf8-inspect-fixture.json: missing ${key}`);
  }
}

if (errors.length) {
  console.error("verify-cpf8-devtools-dt3-e11-production-gate: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

execSync("node scripts/verify-e11-devtools.mjs", { stdio: "inherit", cwd: root });
execSync("cargo test -p lertiva-shell cpf8_devtools_dt3_", {
  stdio: "inherit",
  cwd: root,
});
execSync("node scripts/verify-cpf8-devtools-dt3-chain.mjs", {
  stdio: "inherit",
  cwd: root,
});

console.log(`verify-cpf8-devtools-dt3-e11-production-gate: ok (${contract})`);