#!/usr/bin/env node
/** CPF-7 program R4 — golden yeşil saha kapısı (CI-safe). */
import { execSync } from "node:child_process";
import { fileURLToPath } from "node:url";
import path from "node:path";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const contract = "cpf7-extensions-r4-golden-green-field-v1";

execSync("node scripts/mac-explorer-cpf7-golden-green-field-probe.mjs", {
  stdio: "inherit",
  cwd: root,
});
execSync("bash scripts/run-extensions-reference-golden-smoke.sh", {
  stdio: "inherit",
  cwd: root,
});
execSync("cargo test -p lertiva-shell cpf7_extensions_r4_ --quiet", {
  stdio: "inherit",
  cwd: root,
});

console.log(`cpf7-extensions-r4-golden-green-field-mock-smoke: ok (${contract})`);