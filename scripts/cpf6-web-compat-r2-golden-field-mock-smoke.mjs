#!/usr/bin/env node
/** CPF-6 program R2 — golden saha kapısı (CI-safe). */
import { execSync } from "node:child_process";
import { fileURLToPath } from "node:url";
import path from "node:path";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const contract = "cpf6-web-compat-r2-golden-field-v1";

execSync("node scripts/mac-explorer-cpf6-golden-field-probe.mjs", {
  stdio: "inherit",
  cwd: root,
});
execSync("cargo test -p lertiva-shell cpf6_web_compat_r2_ --quiet", {
  stdio: "inherit",
  cwd: root,
});

console.log(`cpf6-web-compat-r2-golden-field-mock-smoke: ok (${contract})`);