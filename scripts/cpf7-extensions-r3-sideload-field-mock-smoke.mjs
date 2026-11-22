#!/usr/bin/env node
/** CPF-7 program R3 — sideload saha kapısı (CI-safe). */
import { execSync } from "node:child_process";
import { fileURLToPath } from "node:url";
import path from "node:path";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const contract = "cpf7-extensions-r3-sideload-field-v1";

execSync("node scripts/mac-explorer-cpf7-sideload-field-probe.mjs", {
  stdio: "inherit",
  cwd: root,
});
execSync("cargo test -p lertiva-shell cpf7_extensions_r3_ --quiet", {
  stdio: "inherit",
  cwd: root,
});

console.log(`cpf7-extensions-r3-sideload-field-mock-smoke: ok (${contract})`);