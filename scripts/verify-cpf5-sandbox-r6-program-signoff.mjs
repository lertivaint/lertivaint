#!/usr/bin/env node
/** CPF-5 program R6 — R0–R5 saha + CPF-5R-7 kapanış bundle. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { execSync } from "node:child_process";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const errors = [];
const contract = "cpf5-sandbox-r6-program-v1";

const required = [
  "scripts/cpf5-sandbox-r6-program-mock-smoke.mjs",
  "scripts/mac-explorer-cpf5-sandbox-program-r6-signoff.sh",
  "crates/lertiva-shell/src/cpf5_sandbox_r6_program_signoff.rs",
  "testdata/shell/cpf5-sandbox-r6-program-fixture.json",
  "docs/CPF5_SANDBOX_100.md",
  "scripts/verify-cpf5r7-program-signoff.mjs",
];

for (const rel of required) {
  if (!fs.existsSync(path.join(root, rel))) {
    errors.push(`missing ${rel}`);
  }
}

const doc = fs.readFileSync(path.join(root, "docs/CPF5_SANDBOX_100.md"), "utf8");
if (!doc.includes(contract) || !doc.includes("cpf5-sandbox-program-signoff-last.json")) {
  errors.push("CPF5_SANDBOX_100.md: R6 program signoff doc incomplete");
}

const shellChrome = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/ui/shell-chrome.js"),
  "utf8",
);
if (!shellChrome.includes("cpf5SandboxProgramFieldLine")) {
  errors.push("shell-chrome.js: cpf5SandboxProgramFieldLine missing");
}

if (errors.length) {
  console.error("verify-cpf5-sandbox-r6-program-signoff: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

execSync("node scripts/cpf5-sandbox-r6-program-mock-smoke.mjs", {
  stdio: "inherit",
  cwd: root,
});
execSync("cargo test -p lertiva-shell cpf5_sandbox_r6_", {
  stdio: "inherit",
  cwd: root,
});

console.log("verify-cpf5-sandbox-r6-program-signoff: ok");