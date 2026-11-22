#!/usr/bin/env node
/** CPF-9 SP-5 — strict üretim kapısı tam saha yolu. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { execSync } from "node:child_process";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const contract = "cpf9-sync-sp5-production-gate-v1";
const errors = [];

const required = [
  "testdata/shell/cpf9-sync-sp5-production-gate-fixture.json",
  "crates/lertiva-shell/src/cpf9_sync_sp5_production_gate.rs",
  "scripts/cpf9-sync-sp5-production-gate-field-mock-smoke.mjs",
  "scripts/mac-explorer-cpf9-production-gate-field-probe.mjs",
  "docs/CPF9_SYNC_FIELD_100_PLAN.md",
  "docs/SYNC_PWA_PRODUCTION.md",
];

for (const rel of required) {
  if (!fs.existsSync(path.join(root, rel))) {
    errors.push(`missing ${rel}`);
  }
}

const plan = fs.readFileSync(
  path.join(root, "docs/CPF9_SYNC_FIELD_100_PLAN.md"),
  "utf8",
);
if (!plan.includes(contract)) {
  errors.push(`CPF9_SYNC_FIELD_100_PLAN.md: missing ${contract}`);
}

const probe = fs.readFileSync(
  path.join(root, "scripts/mac-explorer-cpf9-production-gate-field-probe.mjs"),
  "utf8",
);
if (!probe.includes("CPF9_SYNC_PWA_PRODUCTION_GATE_FIELD_FULL")) {
  errors.push("production-gate-field-probe: CPF9_SYNC_PWA_PRODUCTION_GATE_FIELD_FULL missing");
}

const syncDoc = fs.readFileSync(path.join(root, "docs/SYNC_PWA_PRODUCTION.md"), "utf8");
if (!syncDoc.includes("LERTIVAINT_SYNC_PWA_STRICT=1")) {
  errors.push("SYNC_PWA_PRODUCTION.md: LERTIVAINT_SYNC_PWA_STRICT=1 missing");
}

if (errors.length) {
  console.error("verify-cpf9-sync-sp5-production-gate: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

execSync("node scripts/cpf9-sync-sp5-production-gate-field-mock-smoke.mjs", {
  stdio: "inherit",
  cwd: root,
});
execSync("cargo test -p lertiva-shell cpf9_sync_sp5_", {
  stdio: "inherit",
  cwd: root,
});

console.log(`verify-cpf9-sync-sp5-production-gate: ok (${contract})`);