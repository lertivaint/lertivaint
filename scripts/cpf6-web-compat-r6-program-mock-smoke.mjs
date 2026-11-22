#!/usr/bin/env node
/** CPF-6 program R6 — R0–R5 saha kapıları (CI-safe aggregate). */
import { execSync } from "node:child_process";
import { fileURLToPath } from "node:url";
import path from "node:path";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const contract = "cpf6-web-compat-r6-program-v1";

execSync("node scripts/verify-cpf6-web-compat-r0-baseline.mjs", {
  stdio: "inherit",
  cwd: root,
});

const fieldVerifies = [
  "verify-cpf6-web-compat-r1-macos-ui.mjs",
  "verify-cpf6-web-compat-r2-golden-field.mjs",
  "verify-cpf6-web-compat-r3-wpt-field.mjs",
  "verify-cpf6-web-compat-r4-golden-fifty-field.mjs",
  "verify-cpf6-web-compat-r5-breakage-field.mjs",
];

for (const script of fieldVerifies) {
  execSync(`node scripts/${script}`, { stdio: "inherit", cwd: root });
}

execSync("cargo test -p lertiva-shell cpf6_web_compat_r --quiet", {
  stdio: "inherit",
  cwd: root,
});
execSync("cargo test -p lertiva-shell cpf6r7_program_gate --quiet", {
  stdio: "inherit",
  cwd: root,
});

console.log(`cpf6-web-compat-r6-program-mock-smoke: ok (${contract})`);