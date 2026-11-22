#!/usr/bin/env node
/** CPF-5 program R6 — R0–R5 saha kapıları (CI-safe aggregate). */
import { execSync } from "node:child_process";
import { fileURLToPath } from "node:url";
import path from "node:path";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const contract = "cpf5-sandbox-r6-program-v1";

const fieldVerifies = [
  "verify-cpf5-sandbox-r1-macos-ui.mjs",
  "verify-cpf5-sandbox-r2-cef-helper-field.mjs",
  "verify-cpf5-sandbox-r3-site-isolation-field.mjs",
  "verify-cpf5-sandbox-r4-security-panel-field.mjs",
  "verify-cpf5-sandbox-r5-seatbelt-field.mjs",
];

for (const script of fieldVerifies) {
  execSync(`node scripts/${script}`, { stdio: "inherit", cwd: root });
}

execSync("cargo test -p lertiva-shell cpf5_sandbox_r --quiet", {
  stdio: "inherit",
  cwd: root,
});
execSync("cargo test -p lertiva-shell cpf5r7_competitor_contract_gate --quiet", {
  stdio: "inherit",
  cwd: root,
});

console.log(`cpf5-sandbox-r6-program-mock-smoke: ok (${contract})`);