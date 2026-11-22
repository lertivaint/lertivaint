#!/usr/bin/env node
/** CPF-7 program R2 — runtime host saha kapısı (CI-safe). */
import { execSync } from "node:child_process";
import { fileURLToPath } from "node:url";
import path from "node:path";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const contract = "cpf7-extensions-r2-runtime-host-field-v1";

execSync("node scripts/mac-explorer-cpf7-runtime-host-field-probe.mjs", {
  stdio: "inherit",
  cwd: root,
});
execSync("bash scripts/run-extensions-product-smoke.sh", {
  stdio: "inherit",
  cwd: root,
});
execSync("cargo test -p lertiva-shell cpf7_extensions_r2_ --quiet", {
  stdio: "inherit",
  cwd: root,
});

console.log(`cpf7-extensions-r2-runtime-host-field-mock-smoke: ok (${contract})`);