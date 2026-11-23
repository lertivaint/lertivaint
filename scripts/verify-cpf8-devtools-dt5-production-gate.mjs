#!/usr/bin/env node
/** CPF-8 DT-5 — strict üretim kapısı tam saha yolu (R5 ile hizalı). */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { execSync } from "node:child_process";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const contract = "cpf8-devtools-dt5-production-gate-v1";
const errors = [];

const required = [
  "testdata/shell/cpf8-devtools-dt5-production-gate-fixture.json",
  "crates/lertiva-shell/src/cpf8_devtools_dt5_production_gate.rs",
  "scripts/cpf8-devtools-r5-production-gate-field-mock-smoke.mjs",
  "scripts/mac-explorer-cpf8-production-gate-field-probe.mjs",
  "docs/CPF8_DEVTOOLS_FIELD_100_PLAN.md",
  "docs/DEVTOOLS.md",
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
  path.join(root, "scripts/mac-explorer-cpf8-production-gate-field-probe.mjs"),
  "utf8",
);
if (!probe.includes("CPF8_PRODUCTION_GATE_FIELD_FULL")) {
  errors.push("production-gate-field-probe: CPF8_PRODUCTION_GATE_FIELD_FULL missing");
}

const devtoolsDoc = fs.readFileSync(path.join(root, "docs/DEVTOOLS.md"), "utf8");
if (!devtoolsDoc.includes("LERTIVAINT_DEVTOOLS_STRICT=1")) {
  errors.push("DEVTOOLS.md: LERTIVAINT_DEVTOOLS_STRICT=1 missing");
}

if (errors.length) {
  console.error("verify-cpf8-devtools-dt5-production-gate: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

execSync("node scripts/cpf8-devtools-r5-production-gate-field-mock-smoke.mjs", {
  stdio: "inherit",
  cwd: root,
});
execSync("cargo test -p lertiva-shell cpf8_devtools_dt5_", {
  stdio: "inherit",
  cwd: root,
});
execSync("node scripts/verify-cpf8-devtools-dt5-chain.mjs", {
  stdio: "inherit",
  cwd: root,
});

console.log(`verify-cpf8-devtools-dt5-production-gate: ok (${contract})`);