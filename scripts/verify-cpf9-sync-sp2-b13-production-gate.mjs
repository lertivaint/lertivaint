#!/usr/bin/env node
/** CPF-9 SP-2 — B13 round-trip tam saha üretim yolu. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { execSync } from "node:child_process";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const contract = "cpf9-sync-sp2-b13-production-v1";
const errors = [];

const required = [
  "testdata/shell/cpf9-sync-sp2-b13-production-fixture.json",
  "crates/lertiva-shell/src/cpf9_sync_sp2_b13_production.rs",
  "testdata/sync/cpf9-roundtrip-fixture.json",
  "scripts/mac-explorer-cpf9-b13-field-probe.mjs",
  "docs/CPF9_SYNC_FIELD_100_PLAN.md",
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
  path.join(root, "scripts/mac-explorer-cpf9-b13-field-probe.mjs"),
  "utf8",
);
if (!probe.includes("CPF9_B13_FIELD_ROUNDTRIP_FULL")) {
  errors.push("b13-field-probe: CPF9_B13_FIELD_ROUNDTRIP_FULL missing");
}

const fx = JSON.parse(
  fs.readFileSync(path.join(root, "testdata/sync/cpf9-roundtrip-fixture.json"), "utf8"),
);
for (const key of ["profile_a", "profile_b", "expected_imported", "expected_on_b"]) {
  if (fx[key] === undefined || fx[key] === "") {
    errors.push(`cpf9-roundtrip-fixture.json: missing ${key}`);
  }
}

if (errors.length) {
  console.error("verify-cpf9-sync-sp2-b13-production-gate: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

execSync("bash scripts/run-sync-pwa-product-smoke.sh", { stdio: "inherit", cwd: root });
execSync("node scripts/verify-b13-sync-mvp.mjs", { stdio: "inherit", cwd: root });
execSync("cargo test -p lertiva-shell cpf9_sync_sp2_", {
  stdio: "inherit",
  cwd: root,
});

console.log(`verify-cpf9-sync-sp2-b13-production-gate: ok (${contract})`);