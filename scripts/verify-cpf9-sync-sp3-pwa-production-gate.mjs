#!/usr/bin/env node
/** CPF-9 SP-3 — PWA install tam saha üretim yolu. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { execSync } from "node:child_process";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const contract = "cpf9-sync-sp3-pwa-production-v1";
const errors = [];

const required = [
  "testdata/shell/cpf9-sync-sp3-pwa-production-fixture.json",
  "crates/lertiva-shell/src/cpf9_sync_sp3_pwa_production.rs",
  "testdata/sync/cpf9-pwa-install-fixture.json",
  "scripts/mac-explorer-cpf9-pwa-field-probe.mjs",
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
  path.join(root, "scripts/mac-explorer-cpf9-pwa-field-probe.mjs"),
  "utf8",
);
if (!probe.includes("CPF9_PWA_FIELD_INSTALL_FULL")) {
  errors.push("pwa-field-probe: CPF9_PWA_FIELD_INSTALL_FULL missing");
}

const fx = JSON.parse(
  fs.readFileSync(path.join(root, "testdata/sync/cpf9-pwa-install-fixture.json"), "utf8"),
);
for (const key of [
  "manifest_path",
  "service_worker_path",
  "opt_in_local_storage_key",
  "expected_short_name",
  "expected_display",
]) {
  if (!fx[key]) {
    errors.push(`cpf9-pwa-install-fixture.json: missing ${key}`);
  }
}

if (errors.length) {
  console.error("verify-cpf9-sync-sp3-pwa-production-gate: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

execSync("node scripts/verify-e13-sync-pwa.mjs", { stdio: "inherit", cwd: root });
execSync("cargo test -p lertiva-shell cpf9_sync_sp3_", {
  stdio: "inherit",
  cwd: root,
});

console.log(`verify-cpf9-sync-sp3-pwa-production-gate: ok (${contract})`);