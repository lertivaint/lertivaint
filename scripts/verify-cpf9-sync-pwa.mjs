#!/usr/bin/env node
/** CPF-9 — Sync/PWA local-first + C13/B13 zinciri. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { execSync } from "node:child_process";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const errors = [];

const lib = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/src-tauri/src/lib.rs"),
  "utf8",
);
const mainJs = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/ui/main.js"),
  "utf8",
);
const syncRs = fs.readFileSync(
  path.join(root, "crates/lertiva-sync/src/lib.rs"),
  "utf8",
);

if (!lib.includes('SHELL_SYNC_CPF9_CONTRACT: &str = "cpf9-sync-pwa-v1"')) {
  errors.push("lib.rs: SHELL_SYNC_CPF9_CONTRACT missing");
}
if (!lib.includes("shell_sync_pwa_parity_status")) {
  errors.push("lib.rs: shell_sync_pwa_parity_status command missing");
}
if (!lib.includes("shell_export_sync_pwa_parity_status_json")) {
  errors.push("lib.rs: shell_export_sync_pwa_parity_status_json command missing");
}
if (!lib.includes("field_completeness_percent")) {
  errors.push("lib.rs: Sync/PWA field_completeness_percent missing");
}

if (!mainJs.includes('CPF9_SYNC_PWA_CONTRACT = "cpf9-sync-pwa-v1"')) {
  errors.push("main.js: CPF9_SYNC_PWA_CONTRACT missing");
}
if (!mainJs.includes("shell_sync_pwa_parity_status")) {
  errors.push("main.js: bootstrap sync-pwa parity missing");
}
for (const needle of ["initPwaSyncSettings", "sync_pwa_production_gate"]) {
  if (!mainJs.includes(needle)) {
    errors.push(`main.js: missing ${needle}`);
  }
}

for (const needle of [
  "cpf9_roundtrip_fixture",
  "cpf9_local_first_default",
  "cpf9_two_device_roundtrip_ready",
]) {
  if (!syncRs.includes(needle)) {
    errors.push(`lertiva-sync: missing ${needle}`);
  }
}

const fixture = path.join(root, "testdata/sync/cpf9-roundtrip-fixture.json");
if (!fs.existsSync(fixture)) {
  errors.push("testdata/sync/cpf9-roundtrip-fixture.json missing");
}

const doc = path.join(root, "docs/SYNC_COMPETITOR_PARITY.md");
if (!fs.existsSync(doc)) {
  errors.push("SYNC_COMPETITOR_PARITY.md missing");
} else if (!fs.readFileSync(doc, "utf8").includes("CPF-9")) {
  errors.push("SYNC_COMPETITOR_PARITY.md: CPF-9 note missing");
}

if (errors.length) {
  console.error("verify-cpf9-sync-pwa: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

execSync("node scripts/verify-cpf9-sync-field-100-plan.mjs", {
  stdio: "inherit",
  cwd: root,
});
execSync("node scripts/verify-cpf9-sync-sp2-b13-production-gate.mjs", {
  stdio: "inherit",
  cwd: root,
});
execSync("node scripts/verify-cpf9-sync-sp3-pwa-production-gate.mjs", {
  stdio: "inherit",
  cwd: root,
});
execSync("node scripts/verify-cpf9-sync-sp4-c13-production-gate.mjs", {
  stdio: "inherit",
  cwd: root,
});
execSync("node scripts/verify-cpf9-sync-sp5-production-gate.mjs", {
  stdio: "inherit",
  cwd: root,
});
execSync("node scripts/verify-cpf9-sync-sp6-field-100-signoff.mjs", {
  stdio: "inherit",
  cwd: root,
});
console.log("verify-cpf9-sync-pwa: ok");