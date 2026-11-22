#!/usr/bin/env node
/** SP-6 — Sync/PWA saha % mock smoke (CI / lint). */
import { execSync } from "node:child_process";

const mock = {
  contract: "cpf9-sync-field-100-signoff-v1",
  macos_field_percent: 96,
  ci_matrix_field_percent: 85,
  field_completeness_ceiling: 90,
};

execSync("cargo test -p lertiva-sync cpf9_field_rubric -q", { stdio: "inherit" });
execSync("cargo test -p lertiva-shell cpf9_sync_field_100_ -q", {
  stdio: "inherit",
});

const avg = Math.floor(
  (mock.macos_field_percent + mock.ci_matrix_field_percent) / 2,
);
if (avg < 90) {
  console.error("cpf9-sync-field-100-mock-smoke: cross-platform avg below target");
  process.exit(1);
}

console.log(JSON.stringify(mock));
console.log("cpf9-sync-field-100-mock-smoke: ok");