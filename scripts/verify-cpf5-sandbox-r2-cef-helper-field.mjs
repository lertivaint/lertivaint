#!/usr/bin/env node
/** CPF-5 program R2 — CEF helper saha smoke sözleşmesi (repo kapısı). */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { execSync } from "node:child_process";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const errors = [];
const contract = "cpf5-sandbox-r2-cef-field-v1";

const smoke = path.join(root, "scripts/mac-explorer-cpf5-cef-helper-smoke.sh");
const spawnMjs = path.join(root, "scripts/mac-explorer-cpf5-cef-helper-spawn.mjs");
const r2Rs = path.join(root, "crates/lertiva-shell/src/cpf5_sandbox_r2_cef_helper.rs");
const doc = path.join(root, "docs/CPF5_SANDBOX_100.md");
const fixture = path.join(root, "testdata/shell/cpf5-sandbox-r2-cef-helper-fixture.json");

for (const [label, filePath] of [
  ["smoke script", smoke],
  ["spawn helper", spawnMjs],
  ["r2 rust gate", r2Rs],
  ["fixture", fixture],
  ["doc", doc],
]) {
  if (!fs.existsSync(filePath)) {
    errors.push(`${label} missing: ${path.relative(root, filePath)}`);
  }
}

if (fs.existsSync(smoke)) {
  const text = fs.readFileSync(smoke, "utf8");
  if (!text.includes(contract)) {
    errors.push("mac-explorer-cpf5-cef-helper-smoke.sh: contract string missing");
  }
  if (!text.includes("cpf5-cef-helper-smoke-last.json")) {
    errors.push("smoke script: operator record path missing");
  }
}

if (fs.existsSync(r2Rs)) {
  const text = fs.readFileSync(r2Rs, "utf8");
  if (!text.includes(contract)) {
    errors.push("cpf5_sandbox_r2_cef_helper.rs: contract missing");
  }
  if (!text.includes("mac-explorer-cpf5-cef-helper-smoke.sh")) {
    errors.push("r2 gate: smoke script reference missing");
  }
}

if (fs.existsSync(doc)) {
  const text = fs.readFileSync(doc, "utf8");
  if (!text.includes("mac-explorer-cpf5-cef-helper-smoke.sh")) {
    errors.push("CPF5_SANDBOX_100.md: R2 smoke script reference missing");
  }
  if (!text.includes("verify-cpf5-sandbox-r2-cef-helper-field.mjs")) {
    errors.push("CPF5_SANDBOX_100.md: R2 verify script missing");
  }
}

const adr = path.join(root, "docs/adr/014-cef-subprocess-helper.md");
if (!fs.existsSync(adr)) {
  errors.push("ADR-014 missing");
}

if (errors.length) {
  console.error("verify-cpf5-sandbox-r2-cef-helper-field: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

execSync("cargo test -p lertiva-shell cpf5_sandbox_r2_", { stdio: "inherit", cwd: root });

console.log("verify-cpf5-sandbox-r2-cef-helper-field: ok");