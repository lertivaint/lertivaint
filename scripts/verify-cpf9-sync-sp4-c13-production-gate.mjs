#!/usr/bin/env node
/** CPF-9 SP-4 — C13 competitor tam saha üretim yolu. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { execSync } from "node:child_process";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const contract = "cpf9-sync-sp4-c13-production-v1";
const errors = [];

const required = [
  "testdata/shell/cpf9-sync-sp4-c13-production-fixture.json",
  "crates/lertiva-shell/src/cpf9_sync_sp4_c13_production.rs",
  "testdata/sync/cpf9-c13-competitor-fixture.json",
  "scripts/mac-explorer-cpf9-c13-field-probe.mjs",
  "docs/CPF9_SYNC_FIELD_100_PLAN.md",
  "docs/SYNC_COMPETITOR_PARITY.md",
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
  path.join(root, "scripts/mac-explorer-cpf9-c13-field-probe.mjs"),
  "utf8",
);
if (!probe.includes("CPF9_C13_FIELD_COMPETITOR_FULL")) {
  errors.push("c13-field-probe: CPF9_C13_FIELD_COMPETITOR_FULL missing");
}

const c13 = fs.readFileSync(
  path.join(root, "scripts/verify-c13-sync-competitor.mjs"),
  "utf8",
);
for (const needle of [
  "verify-b13-sync-mvp.mjs",
  "verify-product-finish-pf13-sync.mjs",
  "c13_",
]) {
  if (!c13.includes(needle)) {
    errors.push(`verify-c13-sync-competitor: missing ${needle}`);
  }
}

if (errors.length) {
  console.error("verify-cpf9-sync-sp4-c13-production-gate: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

execSync("node scripts/verify-c13-sync-competitor.mjs", {
  stdio: "inherit",
  cwd: root,
});
execSync("cargo test -p lertiva-shell cpf9_sync_sp4_", {
  stdio: "inherit",
  cwd: root,
});

console.log(`verify-cpf9-sync-sp4-c13-production-gate: ok (${contract})`);