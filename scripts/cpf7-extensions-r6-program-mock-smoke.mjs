#!/usr/bin/env node
/** CPF-7 program R6 — R0–R4 saha kapıları (CI-safe aggregate). */
import { execSync } from "node:child_process";
import { fileURLToPath } from "node:url";
import path from "node:path";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const contract = "cpf7-extensions-r6-program-v1";

execSync("node scripts/verify-cpf7-extensions-r0-baseline.mjs", {
  stdio: "inherit",
  cwd: root,
});

const fieldVerifies = [
  "verify-cpf7-extensions-r1-macos-ui.mjs",
  "verify-cpf7-extensions-r2-runtime-host-field.mjs",
  "verify-cpf7-extensions-r3-sideload-field.mjs",
  "verify-cpf7-extensions-r4-golden-green-field.mjs",
];

for (const script of fieldVerifies) {
  execSync(`node scripts/${script}`, { stdio: "inherit", cwd: root });
}

execSync("cargo test -p lertiva-shell cpf7_extensions_r --quiet", {
  stdio: "inherit",
  cwd: root,
});
execSync("cargo test -p lertiva-shell cpf7r7_program_gate --quiet", {
  stdio: "inherit",
  cwd: root,
});

console.log(`cpf7-extensions-r6-program-mock-smoke: ok (${contract})`);