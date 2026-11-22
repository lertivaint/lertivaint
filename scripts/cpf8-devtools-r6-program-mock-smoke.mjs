#!/usr/bin/env node
/** CPF-8 program R6 — R0–R5 saha kapıları (CI-safe aggregate). */
import { execSync } from "node:child_process";
import { fileURLToPath } from "node:url";
import path from "node:path";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const contract = "cpf8-devtools-r6-program-v1";

execSync("node scripts/verify-cpf8-devtools-r0-baseline.mjs", {
  stdio: "inherit",
  cwd: root,
});

const fieldVerifies = [
  "verify-cpf8-devtools-r1-macos-ui.mjs",
  "verify-cpf8-devtools-r2-b11-field.mjs",
  "verify-cpf8-devtools-r3-e11-field.mjs",
  "verify-cpf8-devtools-r4-c11-field.mjs",
  "verify-cpf8-devtools-r5-production-gate-field.mjs",
];

for (const script of fieldVerifies) {
  execSync(`node scripts/${script}`, { stdio: "inherit", cwd: root });
}

execSync("cargo test -p lertiva-shell cpf8_devtools_r --quiet", {
  stdio: "inherit",
  cwd: root,
});
execSync("cargo test -p lertiva-shell cpf8r7_program_gate --quiet", {
  stdio: "inherit",
  cwd: root,
});

console.log(`cpf8-devtools-r6-program-mock-smoke: ok (${contract})`);