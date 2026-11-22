#!/usr/bin/env node
/** CPF-8 program R5 — production gate field mock smoke (CI-safe). */
import { execSync } from "node:child_process";
import path from "node:path";
import { fileURLToPath } from "node:url";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");

execSync("node scripts/mac-explorer-cpf8-production-gate-field-probe.mjs", {
  stdio: "inherit",
  cwd: root,
});
execSync("cargo test -p lertiva-shell cpf8_devtools_r5_ --quiet", {
  stdio: "inherit",
  cwd: root,
});
console.log(
  "cpf8-devtools-r5-production-gate-field-mock-smoke: ok (cpf8-devtools-r5-production-gate-field-v1)",
);