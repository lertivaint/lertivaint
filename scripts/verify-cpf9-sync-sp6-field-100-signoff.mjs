#!/usr/bin/env node
/** CPF-9 SP-6 — Sync/PWA saha %100 signoff. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { execSync } from "node:child_process";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const contract = "cpf9-sync-field-100-signoff-v1";
const errors = [];

for (const rel of [
  "crates/lertiva-shell/src/cpf9_sync_field_100_signoff.rs",
  "testdata/shell/cpf9-sync-field-100-signoff-fixture.json",
  "scripts/cpf9-sync-field-100-mock-smoke.mjs",
  "scripts/mac-explorer-cpf9-sync-field-100-signoff.sh",
  "docs/CPF9_SYNC_100.md",
]) {
  if (!fs.existsSync(path.join(root, rel))) {
    errors.push(`missing ${rel}`);
  }
}

const plan = fs.readFileSync(
  path.join(root, "docs/CPF9_SYNC_FIELD_100_PLAN.md"),
  "utf8",
);
if (!plan.includes(contract)) {
  errors.push(`plan missing ${contract}`);
}

const syncRs = fs.readFileSync(
  path.join(root, "crates/lertiva-sync/src/lib.rs"),
  "utf8",
);
for (const needle of [
  "cpf9_field_completeness_ceiling",
  "CPF9_FIELD_MACOS_DAILY_MIN_PERCENT",
  "cpf9_field_100_operator_targets_met",
]) {
  if (!syncRs.includes(needle)) {
    errors.push(`lertiva-sync missing ${needle}`);
  }
}

const lib = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/src-tauri/src/lib.rs"),
  "utf8",
);
for (const needle of [
  "field_completeness_percent",
  "shell_export_sync_pwa_parity_status_json",
]) {
  if (!lib.includes(needle)) {
    errors.push(`lib.rs missing ${needle}`);
  }
}

if (errors.length) {
  console.error("verify-cpf9-sync-sp6-field-100-signoff: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

execSync("node scripts/cpf9-sync-field-100-mock-smoke.mjs", {
  stdio: "inherit",
  cwd: root,
});
execSync("cargo test -p lertiva-shell cpf9_sync_field_100_ -q", {
  stdio: "inherit",
  cwd: root,
});

console.log(`verify-cpf9-sync-sp6-field-100-signoff: ok (${contract})`);