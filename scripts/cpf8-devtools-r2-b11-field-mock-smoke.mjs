#!/usr/bin/env node
/** CPF-8 program R2 — B11 saha kapısı (CI-safe). */
import { execSync } from "node:child_process";
import { fileURLToPath } from "node:url";
import path from "node:path";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const contract = "cpf8-devtools-r2-b11-field-v1";

execSync("node scripts/mac-explorer-cpf8-b11-field-probe.mjs", {
  stdio: "inherit",
  cwd: root,
});
execSync("node scripts/verify-b11-devtools-smoke.mjs", {
  stdio: "inherit",
  cwd: root,
});
execSync("cargo test -p lertiva-shell cpf8_devtools_r2_ --quiet", {
  stdio: "inherit",
  cwd: root,
});

console.log(`cpf8-devtools-r2-b11-field-mock-smoke: ok (${contract})`);