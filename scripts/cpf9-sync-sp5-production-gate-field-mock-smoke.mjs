#!/usr/bin/env node
/** CPF-9 SP-5 — sync/PWA production gate field mock smoke (CI-safe). */
import { execSync } from "node:child_process";
import path from "node:path";
import { fileURLToPath } from "node:url";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");

execSync("node scripts/mac-explorer-cpf9-production-gate-field-probe.mjs", {
  stdio: "inherit",
  cwd: root,
});
execSync("cargo test -p lertiva-sync gate_strict --quiet", {
  stdio: "inherit",
  cwd: root,
});
console.log(
  "cpf9-sync-sp5-production-gate-field-mock-smoke: ok (cpf9-sync-production-gate-field-v1)",
);